//! Scoped issue reads and task progress over a broker data socket.

use std::collections::BTreeSet;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::github_writer::{ProgressWriteFailure, valid_commit};
use super::settings::path_within;
use super::unix_broker::{
    encode_frame, invalid, private_socket, read_frame, read_frame_until, refused, write_encoded,
    write_frame,
};
use super::{AgentTarget, ScopedGitHubIssueReader, SeatbeltGrant};

type IssueLookup<'a> = dyn Fn(&IssueRef) -> io::Result<Value> + Sync + 'a;
pub(super) type ProgressWrite<'a> = dyn Fn(&str) -> Result<(), ProgressWriteFailure> + Sync + 'a;

enum IssueReader<'a> {
    Lookup(&'a IssueLookup<'a>),
    GitHub(&'a ScopedGitHubIssueReader),
}

/// Serves read-only issue requests for one grant.
///
/// The caller supplies the grant's repository scope and a reader that uses
/// the authorized credential. The service never gives that credential to
/// the confined process.
pub struct UnixBrokerIssueService<'a> {
    repositories: &'a BTreeSet<Repo>,
    deadline: IssueDeadline<'a>,
    socket_id: (u64, u64),
    reader: IssueReader<'a>,
    progress: Option<&'a ProgressWrite<'a>>,
}

// Issue lookup may renew the installation token and verify several inventory pages.
const ISSUE_REPLY_TIMEOUT: Duration = Duration::from_secs(30);

enum IssueDeadline<'a> {
    Fixed(Instant),
    Session(&'a OnceLock<Instant>),
}

impl IssueDeadline<'_> {
    fn is_live(&self) -> bool {
        let deadline = match self {
            Self::Fixed(deadline) => Some(deadline),
            Self::Session(deadline) => deadline.get(),
        };
        deadline.is_some_and(|at| *at > Instant::now())
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct IssueRequest {
    issue: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProgressRequest {
    commit: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum BrokerRequest {
    Issue(IssueRequest),
    Progress(ProgressRequest),
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
enum IssueReply {
    Read {
        issue: String,
        data: Value,
    },
    Progress {
        commit: String,
    },
    Unconfirmed,
    /// The reply would exceed the broker frame limit, so none of it is sent.
    TooLarge,
    Denied,
}

impl<'a> UnixBrokerIssueService<'a> {
    /// Bind issue reads to the approved repositories and granted socket.
    ///
    /// # Errors
    /// Refuses expired grants, unauthorized targets, and sockets in the worktree.
    pub fn new(
        target: &'a AgentTarget<'a>,
        grant: &SeatbeltGrant,
        reader: &'a IssueLookup<'a>,
    ) -> io::Result<Self> {
        Self::bind(
            target,
            &grant.socket,
            IssueDeadline::Fixed(grant.credential_valid_until),
            IssueReader::Lookup(reader),
        )
    }

    /// Bind the data socket to a scope-verified GitHub issue reader.
    ///
    /// # Errors
    /// Refuses if the reader's verified repository scope or validity cannot
    /// cover the grant, or if the grant's data socket cannot be admitted.
    pub fn with_github(
        target: &'a AgentTarget<'a>,
        grant: &SeatbeltGrant,
        reader: &'a ScopedGitHubIssueReader,
    ) -> io::Result<Self> {
        if !reader.covers(target.repositories, grant.credential_valid_until) {
            return Err(refused(
                "GitHub installation credential does not cover the issue service grant",
            ));
        }
        Self::bind(
            target,
            &grant.socket,
            IssueDeadline::Fixed(grant.credential_valid_until),
            IssueReader::GitHub(reader),
        )
    }

    pub(super) fn with_session(
        target: &'a AgentTarget<'a>,
        socket: &Path,
        deadline: &'a OnceLock<Instant>,
        reader: &'a IssueLookup<'a>,
        progress: Option<&'a ProgressWrite<'a>>,
    ) -> io::Result<Self> {
        let mut service = Self::bind(
            target,
            socket,
            IssueDeadline::Session(deadline),
            IssueReader::Lookup(reader),
        )?;
        service.progress = progress;
        Ok(service)
    }

    fn bind(
        target: &'a AgentTarget<'a>,
        socket: &Path,
        deadline: IssueDeadline<'a>,
        reader: IssueReader<'a>,
    ) -> io::Result<Self> {
        if (matches!(deadline, IssueDeadline::Fixed(_)) && !deadline.is_live())
            || !target.repositories.contains(&Repo::of(target.issue))
        {
            return Err(refused(
                "issue service requires an unexpired authorized grant",
            ));
        }
        let (socket, metadata) = private_socket(socket)?;
        if path_within(&socket, target.worktree)? {
            return Err(refused("issue service socket must be outside the worktree"));
        }
        Ok(Self {
            repositories: target.repositories,
            deadline,
            socket_id: (metadata.dev(), metadata.ino()),
            reader,
            progress: None,
        })
    }

    /// Serve one issue lookup on the grant's data socket.
    ///
    /// # Errors
    /// Refuses an expired grant, an unauthorized repository, a malformed
    /// frame, or a listener other than the one bound to this grant.
    pub fn serve_next(&self, listener: &UnixListener) -> io::Result<()> {
        let address = listener.local_addr()?;
        let (_, metadata) = private_socket(
            address
                .as_pathname()
                .ok_or_else(|| invalid("issue listener needs a socket path"))?,
        )?;
        if (metadata.dev(), metadata.ino()) != self.socket_id {
            return Err(refused("issue listener does not match the grant"));
        }
        let (mut stream, _) = listener.accept()?;
        stream.set_nonblocking(false)?;
        let started = Instant::now();
        match self.reply(&mut stream, started) {
            Ok(reply) => match encode_frame(&reply) {
                Ok(frame) => write_encoded(&mut stream, &frame, Instant::now()),
                Err(error) if error.kind() == io::ErrorKind::FileTooLarge => {
                    let _ = write_frame(&mut stream, &IssueReply::TooLarge, Instant::now());
                    Err(error)
                }
                Err(error) => {
                    let _ = write_frame(&mut stream, &IssueReply::Denied, Instant::now());
                    Err(error)
                }
            },
            Err(error) => {
                let _ = write_frame(&mut stream, &IssueReply::Denied, Instant::now());
                Err(error)
            }
        }
    }

    fn reply(&self, stream: &mut UnixStream, started: Instant) -> io::Result<IssueReply> {
        let request: BrokerRequest = read_frame(stream, started)?;
        if !self.deadline.is_live() {
            return Err(refused("broker grant expired"));
        }
        let request = match request {
            BrokerRequest::Issue(request) => request,
            BrokerRequest::Progress(request) => return self.progress_reply(request.commit),
        };
        let issue =
            IssueRef::parse(&request.issue).ok_or_else(|| invalid("invalid issue reference"))?;
        if !self.repositories.contains(&Repo::of(&issue)) {
            return Err(refused("issue is outside the active broker grant"));
        }
        let data = match self.reader {
            IssueReader::Lookup(read) => read(&issue)?,
            IssueReader::GitHub(reader) => reader.read(&issue)?,
        };
        if !self.deadline.is_live() {
            return Err(refused("broker grant expired during issue lookup"));
        }
        Ok(IssueReply::Read {
            issue: issue.to_string(),
            data,
        })
    }

    fn progress_reply(&self, commit: String) -> io::Result<IssueReply> {
        if !valid_commit(&commit) {
            return Err(invalid("expected a full commit SHA"));
        }
        let write = self
            .progress
            .ok_or_else(|| refused("broker grant does not permit progress writes"))?;
        match write(&commit) {
            Ok(()) => Ok(IssueReply::Progress { commit }),
            Err(ProgressWriteFailure::Refused(error)) => Err(error),
            Err(ProgressWriteFailure::Unconfirmed(_)) => Ok(IssueReply::Unconfirmed),
        }
    }
}

/// Read a GitHub issue through the grant's data socket.
///
/// # Errors
/// Returns an error for an invalid endpoint, a denial, or an invalid reply.
pub fn read_broker_issue(socket: &Path, issue: &IssueRef) -> io::Result<Value> {
    if !socket.is_absolute() {
        return Err(invalid("issue service socket needs an absolute path"));
    }
    let started = Instant::now();
    let mut stream = UnixStream::connect(socket)?;
    write_frame(
        &mut stream,
        &IssueRequest {
            issue: issue.to_string(),
        },
        started,
    )?;
    match read_frame_until(&mut stream, started + ISSUE_REPLY_TIMEOUT)? {
        IssueReply::Read {
            issue: reference,
            data,
        } if IssueRef::parse(&reference).as_ref() == Some(issue) => Ok(data),
        IssueReply::Read { .. } | IssueReply::Progress { .. } | IssueReply::Unconfirmed => {
            Err(invalid("broker did not confirm the requested issue"))
        }
        IssueReply::TooLarge => Err(io::Error::new(
            io::ErrorKind::FileTooLarge,
            "issue reply exceeds the broker frame limit",
        )),
        IssueReply::Denied => Err(refused("broker refused the issue lookup")),
    }
}

/// The best-known outcome of a progress submission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProgressSubmissionError {
    /// The client could not connect or validate the request locally.
    NotSent,
    /// The broker explicitly rejected the request before attempting a write.
    Refused,
    /// The client cannot tell whether GitHub recorded the write.
    Unconfirmed,
}

impl std::fmt::Display for ProgressSubmissionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NotSent => "the progress request was not sent",
            Self::Refused => "the broker refused the progress request",
            Self::Unconfirmed => "progress write unconfirmed; check the draft before retrying",
        })
    }
}

impl std::error::Error for ProgressSubmissionError {}

/// Submit the current task head SHA through an admitted broker grant.
///
/// # Errors
/// Classifies local failures, broker refusal, and unconfirmed writes separately.
/// Reconcile an unconfirmed write before repeating the request.
pub fn post_broker_progress(socket: &Path, commit: &str) -> Result<(), ProgressSubmissionError> {
    if !socket.is_absolute() || !valid_commit(commit) {
        return Err(ProgressSubmissionError::NotSent);
    }
    let started = Instant::now();
    let mut stream = UnixStream::connect(socket).map_err(|_| ProgressSubmissionError::NotSent)?;
    write_frame(
        &mut stream,
        &ProgressRequest {
            commit: commit.to_owned(),
        },
        started,
    )
    .map_err(|_| ProgressSubmissionError::Unconfirmed)?;
    match read_frame_until(&mut stream, started + ISSUE_REPLY_TIMEOUT)
        .map_err(|_| ProgressSubmissionError::Unconfirmed)?
    {
        IssueReply::Progress { commit: recorded } if recorded == commit => Ok(()),
        IssueReply::Denied => Err(ProgressSubmissionError::Refused),
        _ => Err(ProgressSubmissionError::Unconfirmed),
    }
}
