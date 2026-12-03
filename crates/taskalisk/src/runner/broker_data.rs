//! Scoped issue reads over a broker's data socket.

use std::collections::BTreeSet;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::time::Instant;

use issue_dag_core::{IssueRef, Repo};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::settings::path_within;
use super::unix_broker::{invalid, private_socket, read_frame, refused, write_frame};
use super::{AgentTarget, SeatbeltGrant};

type IssueReader<'a> = dyn Fn(&IssueRef) -> io::Result<Value> + Sync + 'a;

/// Serves read-only issue requests for one grant.
///
/// The caller supplies the grant's repository scope and a reader that uses
/// the authorized credential. The service never gives that credential to
/// the confined process.
pub struct UnixBrokerIssueService<'a> {
    repositories: &'a BTreeSet<Repo>,
    expires_at: Instant,
    socket_id: (u64, u64),
    reader: &'a IssueReader<'a>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct IssueRequest {
    issue: String,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
enum IssueReply {
    Read { issue: String, data: Value },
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
        reader: &'a IssueReader<'a>,
    ) -> io::Result<Self> {
        if grant.credential_valid_until <= Instant::now()
            || !target.repositories.contains(&Repo::of(target.issue))
        {
            return Err(refused(
                "issue service requires an unexpired authorized grant",
            ));
        }
        let (socket, metadata) = private_socket(&grant.socket)?;
        if path_within(&socket, target.worktree)? {
            return Err(refused("issue service socket must be outside the worktree"));
        }
        Ok(Self {
            repositories: target.repositories,
            expires_at: grant.credential_valid_until,
            socket_id: (metadata.dev(), metadata.ino()),
            reader,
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
            Ok(reply) => write_frame(&mut stream, &reply, started),
            Err(error) => {
                let _ = write_frame(&mut stream, &IssueReply::Denied, started);
                Err(error)
            }
        }
    }

    fn reply(&self, stream: &mut UnixStream, started: Instant) -> io::Result<IssueReply> {
        let request: IssueRequest = read_frame(stream, started)?;
        let issue =
            IssueRef::parse(&request.issue).ok_or_else(|| invalid("invalid issue reference"))?;
        if self.expires_at <= Instant::now() || !self.repositories.contains(&Repo::of(&issue)) {
            return Err(refused("issue is outside the active broker grant"));
        }
        let data = (self.reader)(&issue)?;
        if self.expires_at <= Instant::now() {
            return Err(refused("broker grant expired during issue lookup"));
        }
        Ok(IssueReply::Read {
            issue: issue.to_string(),
            data,
        })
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
    match read_frame(&mut stream, started)? {
        IssueReply::Read {
            issue: reference,
            data,
        } if IssueRef::parse(&reference).as_ref() == Some(issue) => Ok(data),
        IssueReply::Read { .. } => Err(invalid("broker replied with a different issue")),
        IssueReply::Denied => Err(refused("broker refused the issue lookup")),
    }
}
