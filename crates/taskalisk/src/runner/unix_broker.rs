//! Client for the operator's macOS broker control socket.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{Mode, OFlags, open};
use rustix::io::Errno;
use rustix::process::geteuid;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::settings::path_within;
use super::{AgentTarget, SeatbeltBroker, SeatbeltGrant};

/// The largest broker frame, in bytes, including its newline delimiter.
///
/// Both sockets carry one JSON frame each way per connection. A reply that
/// would exceed this limit is never sent in part.
pub const BROKER_FRAME_LIMIT: usize = 128 * 1024;
const REPLY_TIMEOUT: Duration = Duration::from_secs(3);

/// Talks to a trusted service over a private Unix control socket.
///
/// Each connection carries one newline-terminated JSON request and reply.
/// The service authenticates the request, enforces the repository set and
/// returns a separate, scoped data socket for grant requests.
pub struct UnixSeatbeltBroker {
    control: PathBuf,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Operation {
    Verify,
    Grant,
}

#[derive(Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct WorktreeIdentity {
    device: u64,
    inode: u64,
}

impl WorktreeIdentity {
    fn read(metadata: &fs::Metadata) -> io::Result<Self> {
        if !metadata.is_dir() {
            return Err(refused("broker requires a checkout directory"));
        }
        Ok(Self {
            device: metadata.dev(),
            inode: metadata.ino(),
        })
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Request {
    operation: Operation,
    issue: String,
    worktree: WorktreeIdentity,
    repositories: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout_ms: Option<u64>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    #[serde(default)]
    denied: bool,
    worktree: Option<WorktreeIdentity>,
    repositories: Vec<String>,
    socket: Option<PathBuf>,
    valid_for_ms: Option<u64>,
}

/// An authorized control request for a specific checkout.
pub struct UnixBrokerTarget<'a> {
    /// The task authorized by the operator.
    pub issue: &'a IssueRef,
    /// The repositories authorized for the task.
    pub repositories: &'a BTreeSet<Repo>,
    /// The retained checkout directory. Use this descriptor for checkout-relative operations.
    pub worktree: &'a File,
}

/// Supplies readiness and grants through the Unix control service.
pub trait UnixSeatbeltBrokerProvider: Sync {
    /// Verify readiness against the pinned checkout.
    /// # Errors
    /// Returns an error if the broker cannot establish readiness.
    fn verify(&self, target: &UnixBrokerTarget<'_>) -> io::Result<()>;

    /// Grant scoped access for the pinned checkout.
    /// # Errors
    /// Returns an error if the broker cannot furnish the required grant.
    fn grant(&self, target: &UnixBrokerTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant>;
}

/// Serves the control protocol for one operator-authorized task.
///
/// A grant provider supplies credentials and a data socket. The service
/// checks the request against the operator's target before calling it.
pub struct UnixSeatbeltBrokerService<'a> {
    approved: &'a AgentTarget<'a>,
    approved_worktree: File,
    provider: &'a dyn UnixSeatbeltBrokerProvider,
    max_duration: Duration,
}

impl<'a> UnixSeatbeltBrokerService<'a> {
    /// Bind a service to the authorized task, checkout, repositories, and duration.
    ///
    /// # Errors
    /// Refuses an unavailable checkout, missing authorization, or a maximum
    /// duration the protocol cannot encode exactly: less than one millisecond,
    /// or with a fraction of a millisecond.
    pub fn new(
        approved: &'a AgentTarget<'a>,
        provider: &'a dyn UnixSeatbeltBrokerProvider,
        max_duration: Duration,
    ) -> io::Result<Self> {
        if !approved.repositories.contains(&Repo::of(approved.issue))
            || whole_millis(max_duration).is_err()
        {
            return Err(refused(
                "broker service requires an authorized task and duration",
            ));
        }
        // Retain the directory so that its identity cannot be recycled while
        // this approval is in use.
        let approved_worktree = File::from(open(
            approved.worktree,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )?);
        Ok(Self {
            approved,
            approved_worktree,
            provider,
            max_duration,
        })
    }

    /// Accept and handle one request on the operator's private control socket.
    ///
    /// # Errors
    /// Returns the local error and, if possible, sends a generic denial to
    /// the client. Requests that fail admission never reach the provider.
    pub fn serve_next(&self, listener: &UnixListener) -> io::Result<()> {
        let address = listener.local_addr()?;
        let (control, control_metadata) = private_socket(
            address
                .as_pathname()
                .ok_or_else(|| invalid("broker listener must have a socket path"))?,
        )?;
        if path_within(&control, self.approved.worktree)? {
            return Err(refused(
                "broker control socket must be outside the task worktree",
            ));
        }
        let (mut connection, _) = listener.accept()?;
        connection.set_nonblocking(false)?;
        let started = Instant::now();
        match self.reply(&mut connection, started, &control_metadata) {
            Ok(reply) => write_frame(&mut connection, &reply, started),
            Err(error) => {
                let _ = write_frame(
                    &mut connection,
                    &Reply {
                        denied: true,
                        worktree: None,
                        repositories: Vec::new(),
                        socket: None,
                        valid_for_ms: None,
                    },
                    started,
                );
                Err(error)
            }
        }
    }

    fn reply(
        &self,
        connection: &mut UnixStream,
        started: Instant,
        control: &fs::Metadata,
    ) -> io::Result<Reply> {
        let request: Request = read_frame(connection, started)?;
        let worktree = WorktreeIdentity::read(&self.approved_worktree.metadata()?)?;
        if request.worktree != worktree
            || WorktreeIdentity::read(&self.approved.worktree.metadata()?)? != worktree
        {
            return Err(refused(
                "broker request does not match the approved checkout",
            ));
        }
        if IssueRef::parse(&request.issue).as_ref() != Some(self.approved.issue)
            || !same_scope(&request.repositories, self.approved.repositories)
        {
            return Err(refused(
                "broker request is outside the authorized task scope",
            ));
        }
        let mut reply = Reply {
            denied: false,
            worktree: None,
            repositories: self
                .approved
                .repositories
                .iter()
                .map(ToString::to_string)
                .collect(),
            socket: None,
            valid_for_ms: None,
        };
        let target = UnixBrokerTarget {
            issue: self.approved.issue,
            repositories: self.approved.repositories,
            worktree: &self.approved_worktree,
        };
        match (request.operation, request.timeout_ms) {
            (Operation::Verify, None) => self.provider.verify(&target)?,
            (Operation::Grant, Some(timeout_ms)) if timeout_ms > 0 => {
                let timeout = Duration::from_millis(timeout_ms);
                if timeout > self.max_duration {
                    return Err(refused("broker request exceeds the authorized duration"));
                }
                let grant = self.provider.grant(&target, timeout)?;
                let validity = grant
                    .credential_valid_until
                    .saturating_duration_since(Instant::now());
                if validity <= timeout {
                    return Err(refused(
                        "broker credential validity does not cover the agent deadline",
                    ));
                }
                reply.socket = Some(data_socket(&grant.socket, control, self.approved.worktree)?);
                reply.valid_for_ms = Some(u64::try_from(validity.as_millis()).map_err(|_| {
                    invalid("broker credential validity exceeds the protocol range")
                })?);
            }
            _ => return Err(invalid("invalid broker operation or duration")),
        }
        if WorktreeIdentity::read(&self.approved.worktree.metadata()?)? != worktree {
            return Err(refused("approved checkout moved during the broker request"));
        }
        reply.worktree = Some(worktree);
        Ok(reply)
    }
}

impl UnixSeatbeltBroker {
    /// Use the control socket selected by the operator.
    ///
    /// # Errors
    /// Refuses sockets outside a private directory owned by this user.
    pub fn new(control: &Path) -> io::Result<Self> {
        let (control, _) = private_socket(control)?;
        Ok(Self { control })
    }

    fn request(
        &self,
        target: &AgentTarget<'_>,
        operation: Operation,
        timeout_ms: Option<u64>,
    ) -> io::Result<(Reply, Instant)> {
        let (control, _) = private_socket(&self.control)?;
        if control != self.control || path_within(&control, target.worktree)? {
            return Err(refused(
                "broker control socket is not outside the task worktree",
            ));
        }
        let request = Request {
            operation,
            issue: target.issue.to_string(),
            worktree: WorktreeIdentity::read(&target.worktree.metadata()?)?,
            repositories: target
                .repositories
                .iter()
                .map(ToString::to_string)
                .collect(),
            timeout_ms,
        };

        let started = Instant::now();
        let mut stream = UnixStream::connect(control)
            .map_err(|error| io::Error::new(error.kind(), format!("connect to broker: {error}")))?;
        write_frame(&mut stream, &request, started)?;
        let reply: Reply = read_frame(&mut stream, started)?;
        if reply.denied {
            return Err(refused("broker refused the request"));
        }
        if reply.worktree.as_ref() != Some(&request.worktree)
            || WorktreeIdentity::read(&target.worktree.metadata()?)? != request.worktree
        {
            return Err(refused("broker replied for a different checkout"));
        }
        if !same_scope(&reply.repositories, target.repositories) {
            return Err(refused("broker replied with a different repository scope"));
        }
        Ok((reply, started))
    }
}

impl SeatbeltBroker for UnixSeatbeltBroker {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        let (reply, _) = self.request(target, Operation::Verify, None)?;
        if reply.socket.is_some() || reply.valid_for_ms.is_some() {
            return Err(invalid("broker verification returned an unsolicited grant"));
        }
        Ok(())
    }

    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        let timeout_ms = whole_millis(timeout)?;
        let (reply, started) = self.request(target, Operation::Grant, Some(timeout_ms))?;
        let socket = reply
            .socket
            .ok_or_else(|| invalid("broker omitted the data socket"))?;
        let socket = data_socket(&socket, &self.control.metadata()?, target.worktree)?;
        let duration = Duration::from_millis(
            reply
                .valid_for_ms
                .ok_or_else(|| invalid("broker omitted credential validity"))?,
        );
        let credential_valid_until = started
            .checked_add(duration)
            .ok_or_else(|| invalid("broker credential validity exceeds the supported range"))?;
        if credential_valid_until.saturating_duration_since(Instant::now()) <= timeout {
            return Err(refused(
                "broker credential validity does not cover the agent deadline",
            ));
        }
        Ok(SeatbeltGrant {
            socket,
            credential_valid_until,
        })
    }
}

fn same_scope(repositories: &[String], approved: &BTreeSet<Repo>) -> bool {
    repositories.len() == approved.len()
        && repositories
            .iter()
            .map(|name| Repo::parse(name))
            .collect::<Option<BTreeSet<_>>>()
            .as_ref()
            == Some(approved)
}

fn data_socket(
    socket: &Path,
    control_metadata: &fs::Metadata,
    worktree: &Path,
) -> io::Result<PathBuf> {
    let (socket, data) = private_socket(socket)?;
    if (data.dev(), data.ino()) == (control_metadata.dev(), control_metadata.ino())
        || path_within(&socket, worktree)?
    {
        return Err(refused(
            "broker must provide a separate data socket outside the task worktree",
        ));
    }
    Ok(socket)
}

pub(super) fn private_socket(socket: &Path) -> io::Result<(PathBuf, fs::Metadata)> {
    if !socket.is_absolute() {
        return Err(refused("broker socket must have an absolute path"));
    }
    let socket = socket.canonicalize()?;
    let parent = socket
        .parent()
        .ok_or_else(|| invalid("broker socket has no parent directory"))?
        .metadata()?;
    let entry = socket.metadata()?;
    let uid = geteuid().as_raw();
    if !entry.file_type().is_socket()
        || entry.uid() != uid
        || parent.uid() != uid
        || parent.mode() & 0o077 != 0
    {
        return Err(refused(
            "broker socket must be in a private directory owned by this user",
        ));
    }
    Ok((socket, entry))
}

pub(super) fn write_frame(
    stream: &mut UnixStream,
    value: &impl Serialize,
    started: Instant,
) -> io::Result<()> {
    write_encoded(stream, &encode_frame(value)?, started)
}

/// Encode one newline-terminated frame. A frame above the limit is an
/// `ErrorKind::FileTooLarge` error, so a caller can answer with a typed
/// result instead of sending part of it.
pub(super) fn encode_frame(value: &impl Serialize) -> io::Result<Vec<u8>> {
    let mut frame =
        serde_json::to_vec(value).map_err(|_| invalid("could not encode broker frame"))?;
    frame.push(b'\n');
    if frame.len() > BROKER_FRAME_LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::FileTooLarge,
            "broker frame exceeds the limit",
        ));
    }
    Ok(frame)
}

pub(super) fn write_encoded(
    stream: &mut UnixStream,
    frame: &[u8],
    started: Instant,
) -> io::Result<()> {
    let deadline = started + REPLY_TIMEOUT;
    stream.set_nonblocking(true)?;
    let mut pending = frame;
    while !pending.is_empty() {
        remaining(deadline)?;
        match stream.write(pending) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(written) => pending = &pending[written..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                wait_for_socket(stream, PollFlags::OUT, deadline)?;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

pub(super) fn read_frame<T: DeserializeOwned>(
    stream: &mut UnixStream,
    started: Instant,
) -> io::Result<T> {
    read_frame_until(stream, started + REPLY_TIMEOUT)
}

pub(super) fn read_frame_until<T: DeserializeOwned>(
    stream: &mut UnixStream,
    deadline: Instant,
) -> io::Result<T> {
    stream.set_nonblocking(true)?;
    let mut bytes = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        remaining(deadline)?;
        let length = match stream.read(&mut buffer) {
            Ok(length) => length,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                wait_for_socket(stream, PollFlags::IN, deadline)?;
                continue;
            }
            Err(error) => return Err(error),
        };
        if length == 0 {
            return Err(invalid("broker message ended before the frame delimiter"));
        }
        let received = &buffer[..length];
        if let Some(end) = received.iter().position(|&byte| byte == b'\n') {
            bytes.extend_from_slice(&received[..end]);
            if bytes.len() >= BROKER_FRAME_LIMIT
                || received[end + 1..]
                    .iter()
                    .any(|byte| !byte.is_ascii_whitespace())
            {
                return Err(invalid("invalid broker frame"));
            }
            return serde_json::from_slice(&bytes).map_err(|_| invalid("invalid broker JSON"));
        }
        bytes.extend_from_slice(received);
        if bytes.len() >= BROKER_FRAME_LIMIT {
            return Err(invalid("broker frame exceeds the limit"));
        }
    }
}

// Darwin can reject a socket timeout update after the peer disconnects,
// even when the complete reply is still buffered. Poll against the same
// deadline so buffered bytes and EOF can be read without changing timeouts.
fn wait_for_socket(stream: &UnixStream, interest: PollFlags, deadline: Instant) -> io::Result<()> {
    let mut fds = [PollFd::new(stream, interest)];
    loop {
        let timeout = Timespec::try_from(remaining(deadline)?)
            .map_err(|_| invalid("broker reply timeout exceeds the system range"))?;
        match poll(&mut fds, Some(&timeout)) {
            Ok(0) | Err(Errno::INTR) => {}
            Ok(_) => return Ok(()),
            Err(error) => return Err(error.into()),
        }
    }
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "broker reply timed out",
        ));
    }
    Ok(remaining)
}

/// Encode a broker duration as the control protocol carries it: a whole
/// number of milliseconds, at least one. The client and the service both
/// apply this rule, so neither side rounds a value the other would judge
/// differently.
fn whole_millis(duration: Duration) -> io::Result<u64> {
    if duration < Duration::from_millis(1) || !duration.subsec_nanos().is_multiple_of(1_000_000) {
        return Err(invalid(
            "broker durations must be a whole number of milliseconds",
        ));
    }
    u64::try_from(duration.as_millis())
        .map_err(|_| invalid("broker duration exceeds the protocol range"))
}

pub(super) fn refused(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, reason)
}

pub(super) fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_buffered_reply_after_the_peer_closes() {
        let (mut receiver, mut sender) = UnixStream::pair().expect("socket pair");
        sender.write_all(b"42\n").expect("write reply");
        drop(sender);

        let reply: u32 = read_frame(&mut receiver, Instant::now()).expect("buffered reply");
        assert_eq!(reply, 42);
    }
}
