//! Client for the operator's macOS broker control socket.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use issue_dag_core::Repo;
use rustix::process::geteuid;
use serde::{Deserialize, Serialize};

use super::settings::path_within;
use super::{AgentTarget, SeatbeltBroker, SeatbeltGrant};

const MAX_FRAME: usize = 128 * 1024;
const REPLY_TIMEOUT: Duration = Duration::from_secs(3);

/// Talks to a trusted service over a private Unix control socket.
///
/// Each connection carries one newline-terminated JSON request and reply.
/// The service authenticates the request, enforces the repository set and
/// returns a separate, scoped data socket for grant requests.
pub struct UnixSeatbeltBroker {
    control: PathBuf,
}

#[derive(Serialize)]
struct Request {
    operation: &'static str,
    issue: String,
    repositories: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout_ms: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    repositories: Vec<String>,
    socket: Option<PathBuf>,
    valid_for_ms: Option<u64>,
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
        operation: &'static str,
        timeout_ms: Option<u64>,
    ) -> io::Result<(Reply, Instant)> {
        let (control, _) = private_socket(&self.control)?;
        if control != self.control || path_within(&control, target.worktree)? {
            return Err(refused(
                "broker control socket is not outside the task worktree",
            ));
        }
        let mut frame = serde_json::to_vec(&Request {
            operation,
            issue: target.issue.to_string(),
            repositories: target
                .repositories
                .iter()
                .map(ToString::to_string)
                .collect(),
            timeout_ms,
        })
        .map_err(|_| invalid("could not encode broker request"))?;
        frame.push(b'\n');
        if frame.len() > MAX_FRAME {
            return Err(invalid("broker request exceeds the frame limit"));
        }

        let started = Instant::now();
        let mut stream = UnixStream::connect(control)?;
        stream.set_write_timeout(Some(remaining(started)?))?;
        stream.write_all(&frame)?;
        let reply = read_reply(&mut stream, started)?;
        let scope = reply
            .repositories
            .iter()
            .map(|name| Repo::parse(name))
            .collect::<Option<BTreeSet<_>>>();
        if scope.as_ref() != Some(target.repositories)
            || reply.repositories.len() != target.repositories.len()
        {
            return Err(refused("broker replied with a different repository scope"));
        }
        Ok((reply, started))
    }
}

impl SeatbeltBroker for UnixSeatbeltBroker {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        let (reply, _) = self.request(target, "verify", None)?;
        if reply.socket.is_some() || reply.valid_for_ms.is_some() {
            return Err(invalid("broker verification returned an unsolicited grant"));
        }
        Ok(())
    }

    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        let timeout_ms = u64::try_from(timeout.as_nanos().div_ceil(1_000_000))
            .map_err(|_| invalid("broker timeout exceeds the protocol range"))?;
        let (reply, started) = self.request(target, "grant", Some(timeout_ms))?;
        let socket = reply
            .socket
            .ok_or_else(|| invalid("broker omitted the data socket"))?;
        let (socket, data_metadata) = private_socket(&socket)?;
        let control_metadata = self.control.metadata()?;
        if (data_metadata.dev(), data_metadata.ino())
            == (control_metadata.dev(), control_metadata.ino())
            || path_within(&socket, target.worktree)?
        {
            return Err(refused(
                "broker must provide a separate data socket outside the task worktree",
            ));
        }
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

fn private_socket(socket: &Path) -> io::Result<(PathBuf, fs::Metadata)> {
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

fn read_reply(stream: &mut UnixStream, started: Instant) -> io::Result<Reply> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        stream.set_read_timeout(Some(remaining(started)?))?;
        let length = stream.read(&mut buffer)?;
        if length == 0 {
            return Err(invalid("broker reply ended before the frame delimiter"));
        }
        let received = &buffer[..length];
        if let Some(end) = received.iter().position(|&byte| byte == b'\n') {
            bytes.extend_from_slice(&received[..end]);
            if bytes.len() >= MAX_FRAME
                || received[end + 1..]
                    .iter()
                    .any(|byte| !byte.is_ascii_whitespace())
            {
                return Err(invalid("invalid broker reply frame"));
            }
            return serde_json::from_slice(&bytes)
                .map_err(|_| invalid("invalid broker reply JSON"));
        }
        bytes.extend_from_slice(received);
        if bytes.len() >= MAX_FRAME {
            return Err(invalid("broker reply exceeds the frame limit"));
        }
    }
}

fn remaining(started: Instant) -> io::Result<Duration> {
    let remaining = REPLY_TIMEOUT.saturating_sub(started.elapsed());
    if remaining.is_zero() {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "broker reply timed out",
        ));
    }
    Ok(remaining)
}

fn refused(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, reason)
}

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}
