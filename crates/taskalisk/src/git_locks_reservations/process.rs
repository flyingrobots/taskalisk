//! Explicit-store admission through a supervised Git Locks hold process.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use issue_dag_core::{IssueRef, MeterClaim};
use serde_json::Value;

use crate::claim_authority::Lease;

use super::grant::{Expected, Found};
use super::snapshot::Snapshot;
use super::{ReservationError, wrapper_args};

const READY: &str = "taskalisk-reserved-v1";
const WAIT: Duration = Duration::from_secs(5);

/// A configured, existing Git Locks store and its trusted client.
pub struct GitLocksStore {
    executable: PathBuf,
    directory: PathBuf,
    utilities: OsString,
    identity: StoreIdentity,
}

impl GitLocksStore {
    /// Opens one configured store. The client and store paths come from
    /// operator configuration. The utilities path is part of that trust.
    ///
    /// # Errors
    ///
    /// Refuses missing paths, an incompatible client, or unavailable store.
    pub fn open(
        executable: &Path,
        directory: &Path,
        utilities: &std::ffi::OsStr,
    ) -> Result<Self, ReservationError> {
        if !executable.is_absolute() || !directory.is_absolute() {
            return Err(ReservationError::InvalidRequest);
        }
        let executable = fs::canonicalize(executable).map_err(|_| ReservationError::Unavailable)?;
        let directory = fs::canonicalize(directory).map_err(|_| ReservationError::Unavailable)?;
        if !executable.is_file()
            || utilities.is_empty()
            || !std::env::split_paths(utilities).all(|entry| entry.is_absolute())
        {
            return Err(ReservationError::Unavailable);
        }
        let store = Self {
            executable,
            identity: store_identity(&directory)?,
            directory,
            utilities: utilities.to_owned(),
        };
        let version = store.read(&["version"])?;
        if version["name"] != "git-locks" || version["version"] != "0.9.0" {
            return Err(ReservationError::Unavailable);
        }
        let location = store.read(&["store"])?;
        if location["store"].as_str().map(Path::new) != Some(store.directory.as_path()) {
            return Err(ReservationError::Unavailable);
        }
        Ok(store)
    }

    fn command(&self) -> Result<Command, ReservationError> {
        if store_identity(&self.directory)? != self.identity || !self.executable.is_file() {
            return Err(ReservationError::Unavailable);
        }
        let mut command = Command::new(&self.executable);
        command
            .env_clear()
            .env("PATH", &self.utilities)
            .env("GIT_LOCKS_STORE", &self.directory)
            .current_dir(&self.directory)
            .stdin(Stdio::null());
        Ok(command)
    }

    fn read(&self, args: &[&str]) -> Result<Value, ReservationError> {
        let output = self
            .command()?
            .args(args)
            .output()
            .map_err(|_| ReservationError::Unavailable)?;
        if !output.status.success() {
            return Err(ReservationError::Unavailable);
        }
        let text =
            std::str::from_utf8(&output.stdout).map_err(|_| ReservationError::Unavailable)?;
        issue_dag_bundle::parse_strict_json(text, "Git Locks store observation")
            .map_err(|_| ReservationError::Unavailable)
    }

    /// Holds the canonical task key, holds, and meters together.
    ///
    /// The wrapper starts an internal hold process after verifying the grant.
    /// The caller keeps this handle until protected work and cleanup end.
    ///
    /// # Errors
    ///
    /// Refuses an invalid request, an unavailable store, or incomplete evidence.
    pub fn reserve(
        &self,
        task: &IssueRef,
        holder: &str,
        ttl_seconds: u64,
        holds: &BTreeSet<String>,
        meters: &[MeterClaim],
    ) -> Result<Reservation, ReservationError> {
        let args = wrapper_args(task, holder, ttl_seconds, holds, meters)
            .ok_or(ReservationError::InvalidRequest)?;
        let expected = Expected::from_args(&args)?;
        let mut command = self.command()?;
        command.args(args).args([
            "/bin/sh",
            "-c",
            "printf '%s\n' taskalisk-reserved-v1; /bin/cat >/dev/null",
        ]);
        let (mut process, messages) = HeldProcess::start(command)?;
        let (private_handle, lease) = match await_grant(&expected, &messages) {
            Ok(grant) => grant,
            Err((error, observed_refusal)) => {
                let exists = process.finish();
                return match exists {
                    Ok(1) if observed_refusal => Err(ReservationError::Contended),
                    _ => Err(error),
                };
            }
        };
        let mut reservation = Reservation {
            process,
            store: self.identity,
            expected,
            private_handle,
            lease,
        };
        self.verify_current(&mut reservation)?;
        Ok(reservation)
    }

    /// Checks ownership against the current store before the protected effect.
    ///
    /// # Errors
    ///
    /// Refuses an unavailable store, lost process, or stale acquisition.
    pub fn verify_current(&self, grant: &mut Reservation) -> Result<(), ReservationError> {
        if grant.store != self.identity || !grant.process.is_running() || !is_live(&grant.lease) {
            return Err(ReservationError::Unconfirmed);
        }
        let snapshot = Snapshot::open(&self.directory, &self.utilities)?;
        snapshot.verify(
            &grant.expected,
            &grant.private_handle,
            grant.lease.expires_at,
        )?;
        if store_identity(&self.directory)? == self.identity
            && grant.process.is_running()
            && is_live(&grant.lease)
        {
            Ok(())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }
}

/// The lifetime of a verified reservation held by the Git Locks wrapper.
pub struct Reservation {
    process: HeldProcess,
    store: StoreIdentity,
    expected: Expected,
    private_handle: String,
    lease: Lease,
}

impl Reservation {
    /// Returns the public acquisition fingerprint and original deadline.
    #[must_use]
    pub const fn lease(&self) -> &Lease {
        &self.lease
    }

    /// Closes the hold process and waits for acquisition-guarded cleanup.
    ///
    /// # Errors
    ///
    /// Reports an unconfirmed result when cleanup cannot be established.
    pub fn release(mut self) -> Result<(), ReservationError> {
        if self.process.finish()? == 0 {
            Ok(())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }
}

enum Output {
    Ready,
    Lifecycle(String),
    StdoutClosed,
    LifecycleClosed,
    Invalid,
}

fn await_grant(
    expected: &Expected,
    messages: &Receiver<Output>,
) -> Result<(String, Lease), (ReservationError, bool)> {
    let deadline = Instant::now() + WAIT;
    let mut found = Found::default();
    let mut ready = false;
    let mut stdout_closed = false;
    let mut lifecycle_closed = false;
    loop {
        let timeout = deadline.saturating_duration_since(Instant::now());
        match messages.recv_timeout(timeout) {
            Ok(Output::Ready) if !ready => ready = true,
            Ok(Output::StdoutClosed) => stdout_closed = true,
            Ok(Output::LifecycleClosed) => lifecycle_closed = true,
            Ok(Output::Lifecycle(line)) => {
                found.observe(expected, &line).map_err(|e| (e, false))?;
            }
            _ => return Err((ReservationError::Unconfirmed, false)),
        }
        if lifecycle_closed && (ready || stdout_closed) {
            return Err((
                ReservationError::Unconfirmed,
                !ready && found.definitely_refused(),
            ));
        }
        if ready && expected.complete(&found) {
            return found.finish().map_err(|error| (error, false));
        }
    }
}

fn is_live(lease: &Lease) -> bool {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .is_ok_and(|now| now.as_millis() < u128::from(lease.expires_at))
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct StoreIdentity {
    device: u64,
    inode: u64,
}

#[cfg(unix)]
fn store_identity(path: &Path) -> Result<StoreIdentity, ReservationError> {
    use std::os::unix::fs::MetadataExt;

    let metadata = fs::metadata(path).map_err(|_| ReservationError::Unavailable)?;
    if !metadata.is_dir() {
        return Err(ReservationError::Unavailable);
    }
    Ok(StoreIdentity {
        device: metadata.dev(),
        inode: metadata.ino(),
    })
}

#[cfg(not(unix))]
fn store_identity(_path: &Path) -> Result<StoreIdentity, ReservationError> {
    Err(ReservationError::Unavailable)
}

struct HeldProcess {
    child: Option<Child>,
    input: Option<ChildStdin>,
}

impl HeldProcess {
    fn start(mut command: Command) -> Result<(Self, Receiver<Output>), ReservationError> {
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| ReservationError::Unavailable)?;
        let mut process = Self {
            child: Some(child),
            input: None,
        };
        let child = process
            .child
            .as_mut()
            .ok_or(ReservationError::Unavailable)?;
        process.input = child.stdin.take();
        let stdout = child.stdout.take().ok_or(ReservationError::Unconfirmed)?;
        let stderr = child.stderr.take().ok_or(ReservationError::Unconfirmed)?;
        let (sender, receiver) = mpsc::channel();
        let ready = sender.clone();
        thread::spawn(move || {
            let event = match BufReader::new(stdout).lines().next() {
                None => Output::StdoutClosed,
                Some(Ok(line)) if line == READY => Output::Ready,
                _ => Output::Invalid,
            };
            let _ = ready.send(event);
        });
        thread::spawn(move || drain_lifecycle(stderr, &sender));
        Ok((process, receiver))
    }

    fn is_running(&mut self) -> bool {
        self.child
            .as_mut()
            .is_some_and(|child| matches!(child.try_wait(), Ok(None)))
    }

    fn finish(&mut self) -> Result<i32, ReservationError> {
        self.input.take();
        let deadline = Instant::now() + WAIT;
        let child = self.child.as_mut().ok_or(ReservationError::Unconfirmed)?;
        loop {
            match child
                .try_wait()
                .map_err(|_| ReservationError::Unconfirmed)?
            {
                Some(status) => {
                    self.child.take();
                    return status.code().ok_or(ReservationError::Unconfirmed);
                }
                None if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                None => return Err(ReservationError::Unconfirmed),
            }
        }
    }
}

impl Drop for HeldProcess {
    fn drop(&mut self) {
        self.input.take();
        if let Some(mut child) = self.child.take() {
            thread::spawn(move || {
                let _ = child.wait();
            });
        }
    }
}

fn drain_lifecycle(reader: impl Read, sender: &Sender<Output>) {
    for line in BufReader::new(reader).lines() {
        let event = line.map_or(Output::Invalid, Output::Lifecycle);
        // Drain the pipe even after the admission side stops reading.
        let _ = sender.send(event);
    }
    let _ = sender.send(Output::LifecycleClosed);
}
