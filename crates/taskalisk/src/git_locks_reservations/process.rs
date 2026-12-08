//! Explicit-store admission through a supervised Git Locks hold process.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread;
use std::time::Duration;

use issue_dag_core::{IssueRef, MeterClaim};
use serde_json::Value;

use crate::claim_authority::{AttemptId, Lease};
use crate::sha256;

use super::barrier::{self, Barrier};
use super::clock::{Clock, Deadline};
use super::grant::{Expected, Found};
use super::observer::read_output;
use super::snapshot::Snapshot;
use super::{ReservationError, in_task_namespace, task_job, wrapper_args};

mod renewal;

pub use renewal::RenewalError;

const READY: &str = "taskalisk-reserved-v1";
const WAIT: Duration = Duration::from_secs(5);
const MAX_LIFECYCLE_LINE: u64 = 64 * 1024;

/// A configured, existing Git Locks store and its trusted client.
pub struct GitLocksStore {
    executable: PathBuf,
    directory: PathBuf,
    utilities: OsString,
    identity: StoreIdentity,
    clock: Clock,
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
        Self::open_on(executable, directory, utilities, Clock::system())
    }

    /// Opens a store whose deadlines and lease checks use `clock`, such as
    /// [`Clock::manual`]. Available only to tests.
    ///
    /// # Errors
    ///
    /// The same refusals as [`GitLocksStore::open`].
    #[cfg(any(test, feature = "test-clock"))]
    pub fn open_with_clock(
        executable: &Path,
        directory: &Path,
        utilities: &std::ffi::OsStr,
        clock: Clock,
    ) -> Result<Self, ReservationError> {
        Self::open_on(executable, directory, utilities, clock)
    }

    fn open_on(
        executable: &Path,
        directory: &Path,
        utilities: &std::ffi::OsStr,
        clock: Clock,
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
            clock,
        };
        let deadline = store.clock.deadline(WAIT);
        let version = store.read_version(&deadline)?;
        if version["name"] != "git-locks" || version["version"] != "0.9.0" {
            return Err(ReservationError::Unavailable);
        }
        let mut git = Command::new("git");
        git.env_clear()
            .env("PATH", &store.utilities)
            .current_dir(&store.directory)
            .args([
                "--git-dir=.",
                "rev-parse",
                "--path-format=absolute",
                "--git-common-dir",
            ]);
        let location =
            read_output(git, None, &deadline).map_err(|_| ReservationError::Unavailable)?;
        if Path::new(
            location
                .strip_suffix('\n')
                .ok_or(ReservationError::Unavailable)?,
        ) != store.directory
            || store_identity(&store.directory)? != store.identity
        {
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
            // Discover the configured Git directory through the process cwd.
            // Git Locks 0.9.0 can still initialize a vanished resolved path.
            // Store maintenance requires the deployment to be frozen and drained.
            .env("GIT_LOCKS_STORE", "self")
            .env("GIT_DIR", ".")
            .current_dir(&self.directory)
            .stdin(Stdio::null());
        Ok(command)
    }

    fn read_version(&self, deadline: &Deadline) -> Result<Value, ReservationError> {
        let mut command = self.command()?;
        command.arg("version");
        let text =
            read_output(command, None, deadline).map_err(|_| ReservationError::Unavailable)?;
        issue_dag_bundle::parse_strict_json(&text, "Git Locks store observation")
            .map_err(|_| ReservationError::Unavailable)
    }

    /// Observes the durable intent for a task without making an admission decision.
    ///
    /// # Errors
    /// An unreadable, malformed, or foreign intent requires recovery.
    pub fn pending_attempt(&self, task: &IssueRef) -> Result<Option<AttemptId>, ReservationError> {
        self.identity.require(&self.directory)?;
        let result = barrier::pending_attempt(&self.directory, task)?;
        self.identity.require(&self.directory)?;
        Ok(result)
    }

    /// Looks for the pending attempt's task lease using read-only observations.
    ///
    /// An observed lease identifies one stored acquisition. It does not establish
    /// worker shutdown, settlement of another resource authority, or eligibility.
    ///
    /// # Errors
    /// If a marker exists, a missing or unrelated Git Locks job leaves its
    /// disposition unconfirmed. Unavailable observations are errors.
    pub fn observe_pending_task_lease(
        &self,
        task: &IssueRef,
    ) -> Result<Option<(AttemptId, Lease)>, ReservationError> {
        let deadline = self.clock.deadline(WAIT);
        let Some(attempt) = self.pending_attempt(task)? else {
            return Ok(None);
        };
        let key = crate::task_lease::key(task);
        let snapshot = Snapshot::open(&self.directory, &self.utilities, &deadline)?;
        let lease = snapshot.task_lease(&task_job(&key), &key, &attempt_note(attempt))?;
        if self.pending_attempt(task)? != Some(attempt) || deadline.expired() {
            return Err(ReservationError::Unconfirmed);
        }
        Ok(Some((attempt, lease)))
    }

    /// Holds the canonical task key, holds, and meters together.
    ///
    /// The wrapper starts an internal hold process after verifying the grant.
    /// The caller keeps this handle until protected work and cleanup end.
    ///
    /// # Errors
    ///
    /// An invalid request or a definitive refusal is returned as rejected.
    /// Retain a pending operation until its outcome is reconciled.
    pub fn reserve(
        &self,
        task: &IssueRef,
        attempt: AttemptId,
        holder: &str,
        ttl_seconds: u64,
        holds: &BTreeSet<String>,
        meters: &[MeterClaim],
    ) -> Result<Reservation, ReserveFailure> {
        let deadline = self.clock.deadline(WAIT);
        if holds.iter().any(|hold| in_task_namespace(hold)) {
            return Err(ReservationError::TaskNamespaceHold.into());
        }
        let mut args = wrapper_args(task, holder, ttl_seconds, holds, meters)
            .ok_or(ReservationError::InvalidRequest)?;
        let note = attempt_note(attempt);
        args.splice(7..7, ["--note".to_owned(), note]);
        let expected = Expected::from_args(&args)?;
        let mut command = self.command()?;
        command.args(args).args([
            "/bin/sh",
            "-c",
            "printf '%s\n' taskalisk-reserved-v1; /bin/cat >/dev/null",
        ]);
        // Dispatch reads a missing store as holding no lease only until a
        // lease was taken from it (flyingrobots/taskalisk#10).
        crate::task_lease::record_taken(&self.directory)
            .map_err(|_| ReservationError::Unavailable)?;
        let mut barrier = Barrier::acquire(&self.directory, self.identity, task, attempt)?;
        if deadline.expired() {
            self.identity.require(&self.directory)?;
            barrier.clear()?;
            return Err(ReservationError::Unavailable.into());
        }
        let (mut process, messages) = match HeldProcess::start(command) {
            Ok(process) => process,
            Err(ReservationError::Unavailable) => {
                self.identity.require(&self.directory)?;
                barrier.clear()?;
                return Err(ReservationError::Unavailable.into());
            }
            Err(_) => return Err(ReservationError::RecoveryRequired.into()),
        };
        let mut found = Found::default();
        let mut lifecycle_closed = false;
        let mut stdout_seen = false;
        let mut stdout_closed = false;
        let (private_handle, lease) = match await_grant(
            &expected,
            &messages,
            &mut found,
            &mut lifecycle_closed,
            &mut stdout_seen,
            &mut stdout_closed,
            &deadline,
        ) {
            Ok(grant) => grant,
            Err(observed_refusal) => {
                process.request_stop();
                if observed_refusal
                    && process.finish_by(&deadline) == Ok(1)
                    && store_identity(&self.directory).ok() == Some(self.identity)
                    && barrier.clear().is_ok()
                {
                    return Err(found.refusal().into());
                }
                // A failed intent clear keeps this handle, so poll_cleanup can
                // retry it without submitting another request.
                return Err(ReserveFailure::Pending(Box::new(PendingReservation {
                    process,
                    barrier: Some(barrier),
                    messages,
                    expected,
                    found,
                    lifecycle_closed,
                    stdout_seen,
                    stdout_closed,
                    store: self.identity,
                    directory: self.directory.clone(),
                })));
            }
        };
        let mut reservation = Reservation {
            process,
            barrier,
            store: self.identity,
            directory: self.directory.clone(),
            expected,
            private_handle,
            lease,
            clock: self.clock.clone(),
        };
        if self.verify_before(&mut reservation, &deadline).is_err() {
            reservation.process.request_stop();
            return Err(ReserveFailure::Pending(Box::new(PendingReservation {
                process: reservation.process,
                barrier: Some(reservation.barrier),
                messages,
                expected: reservation.expected,
                found,
                lifecycle_closed,
                stdout_seen: true,
                stdout_closed,
                store: self.identity,
                directory: self.directory.clone(),
            })));
        }
        Ok(reservation)
    }

    /// Checks ownership against the current store before the protected effect.
    ///
    /// # Errors
    ///
    /// Refuses an unavailable store, lost process, or stale acquisition.
    pub fn verify_current(&self, grant: &mut Reservation) -> Result<(), ReservationError> {
        self.verify_before(grant, &self.clock.deadline(WAIT))
    }

    /// Checks ownership like [`GitLocksStore::verify_current`], but reports
    /// a read that ran past the operation deadline as `Unavailable`: the
    /// store may still hold the grant, so the outcome is unknown rather
    /// than lost. Every other refusal stays `Unconfirmed`.
    ///
    /// # Errors
    ///
    /// `Unavailable` for an unavailable store or a read out of time;
    /// `Unconfirmed` for a lost process or a stale acquisition.
    pub fn confirm_current(&self, grant: &mut Reservation) -> Result<(), ReservationError> {
        let deadline = self.clock.deadline(WAIT);
        match self.verify_before(grant, &deadline) {
            Err(ReservationError::Unconfirmed) if deadline.expired() => {
                Err(ReservationError::Unavailable)
            }
            verified => verified,
        }
    }

    fn is_live(&self, lease: &Lease) -> bool {
        self.clock
            .wall_millis()
            .is_some_and(|now| now < u128::from(lease.expires_at))
    }

    fn verify_before(
        &self,
        grant: &mut Reservation,
        deadline: &Deadline,
    ) -> Result<(), ReservationError> {
        if grant.store != self.identity
            || store_identity(&self.directory)? != self.identity
            || !grant.process.is_running()
            || !self.is_live(&grant.lease)
        {
            return Err(ReservationError::Unconfirmed);
        }
        // Unrelated commits can move the state ref during the read. Verify
        // again on the newer tree until one whole read sees a current tree.
        while !Snapshot::open(&self.directory, &self.utilities, deadline)?.verify(
            &grant.expected,
            &grant.private_handle,
            grant.lease.expires_at,
        )? {
            if deadline.expired() {
                return Err(ReservationError::Unconfirmed);
            }
        }
        if store_identity(&self.directory)? == self.identity
            && grant.process.is_running()
            && self.is_live(&grant.lease)
            && !deadline.expired()
        {
            Ok(())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }
}

/// The reservation was rejected before its effect, or requires reconciliation.
pub enum ReserveFailure {
    /// The request was invalid, unavailable before submission, or definitively refused.
    Rejected(ReservationError),
    /// A submitted operation might have acquired resources.
    Pending(Box<PendingReservation>),
}

impl std::fmt::Debug for ReserveFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rejected(error) => formatter.debug_tuple("Rejected").field(error).finish(),
            Self::Pending(_) => formatter.write_str("Pending"),
        }
    }
}

impl From<ReservationError> for ReserveFailure {
    fn from(error: ReservationError) -> Self {
        Self::Rejected(error)
    }
}

/// Owns a submitted reservation whose cleanup has not been confirmed.
#[must_use = "retain the operation until cleanup is established"]
pub struct PendingReservation {
    process: HeldProcess,
    barrier: Option<Barrier>,
    messages: Receiver<Output>,
    expected: Expected,
    found: Found,
    lifecycle_closed: bool,
    /// The wrapper printed on stdout (readiness or anything else), so a
    /// refusal can no longer settle this operation.
    stdout_seen: bool,
    /// The wrapper's stdout closed without output. A refusal settles only
    /// after this, as in `await_grant`.
    stdout_closed: bool,
    store: StoreIdentity,
    directory: PathBuf,
}

impl PendingReservation {
    /// Returns observed acquisition evidence without authorizing protected work.
    #[must_use]
    pub fn acquisition(&self) -> Option<Lease> {
        self.found.evidence().ok().map(|(_, lease)| lease)
    }

    /// Polls cleanup of this exact wrapper without starting a new operation.
    ///
    /// # Errors
    /// A still-running wrapper or an unsuccessful exit leaves cleanup unknown.
    pub fn poll_cleanup(&mut self) -> Result<(), ReservationError> {
        for message in self.messages.try_iter().take(32) {
            match message {
                Output::Lifecycle(line) => {
                    // A rejected line is recorded in `found` and blocks settlement.
                    let _ = self.found.observe(&self.expected, &line);
                }
                Output::LifecycleClosed => self.lifecycle_closed = true,
                Output::Ready | Output::Invalid => self.stdout_seen = true,
                Output::StdoutClosed => self.stdout_closed = true,
            }
        }
        let exit = self.process.poll_exit()?;
        if self.lifecycle_closed
            && (exit == Some(0)
                || (exit == Some(1)
                    && self.stdout_closed
                    && !self.stdout_seen
                    && self.found.definitely_refused()))
            && store_identity(&self.directory).ok() == Some(self.store)
        {
            if let Some(barrier) = &mut self.barrier {
                barrier.clear()?;
            }
            Ok(())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }
}

/// The lifetime of a verified reservation held by the Git Locks wrapper.
#[must_use = "retain the reservation until cleanup is established"]
pub struct Reservation {
    process: HeldProcess,
    barrier: Barrier,
    store: StoreIdentity,
    directory: PathBuf,
    expected: Expected,
    private_handle: String,
    lease: Lease,
    clock: Clock,
}

impl Reservation {
    /// Returns the public acquisition fingerprint and the current deadline:
    /// the granted one, the last renewal a state tree confirmed, or the
    /// conservative deadline left by an unconfirmed renewal
    /// ([`GitLocksStore::renew`]).
    #[must_use]
    pub const fn lease(&self) -> &Lease {
        &self.lease
    }

    /// Closes the hold process and waits for acquisition-guarded cleanup.
    ///
    /// # Errors
    ///
    /// Reports an unconfirmed result when cleanup cannot be established.
    /// Retain the reservation and retry this stop-and-observe operation.
    pub fn release(&mut self) -> Result<(), ReservationError> {
        self.process.request_stop();
        if self.process.finish_by(&self.clock.deadline(WAIT))? == 0
            && store_identity(&self.directory).ok() == Some(self.store)
        {
            self.barrier.clear()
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
    found: &mut Found,
    lifecycle_closed: &mut bool,
    stdout_seen: &mut bool,
    stdout_closed: &mut bool,
    deadline: &Deadline,
) -> Result<(String, Lease), bool> {
    let mut ready = false;
    loop {
        if deadline.expired() {
            return Err(false);
        }
        match messages.recv_timeout(deadline.remaining()) {
            Ok(Output::Ready) if !ready => {
                ready = true;
                *stdout_seen = true;
            }
            Ok(Output::Invalid) => {
                *stdout_seen = true;
                return Err(false);
            }
            Ok(Output::StdoutClosed) => *stdout_closed = true,
            Ok(Output::LifecycleClosed) => *lifecycle_closed = true,
            Ok(Output::Lifecycle(line)) => {
                found.observe(expected, &line).map_err(|_| false)?;
            }
            _ => return Err(false),
        }
        if *lifecycle_closed && (ready || *stdout_closed) {
            return Err(!ready && found.definitely_refused());
        }
        if ready && expected.complete(found) && !deadline.expired() {
            return found
                .evidence()
                .map(|(handle, lease)| (handle.to_owned(), lease))
                .map_err(|_| false);
        }
    }
}

fn attempt_note(attempt: AttemptId) -> String {
    format!("taskalisk-attempt-v1:{}", sha256::hex(attempt.as_bytes()))
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct StoreIdentity {
    device: u64,
    inode: u64,
}

impl StoreIdentity {
    pub(super) fn require(self, directory: &Path) -> Result<(), ReservationError> {
        if store_identity(directory)? == self {
            Ok(())
        } else {
            Err(ReservationError::Unavailable)
        }
    }
}

#[cfg(unix)]
pub(super) fn store_identity(path: &Path) -> Result<StoreIdentity, ReservationError> {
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
pub(super) fn store_identity(_path: &Path) -> Result<StoreIdentity, ReservationError> {
    Err(ReservationError::Unavailable)
}

struct HeldProcess {
    child: Option<Child>,
    input: Option<ChildStdin>,
    exit: Option<i32>,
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
            exit: None,
        };
        let child = process
            .child
            .as_mut()
            .ok_or(ReservationError::Unavailable)?;
        process.input = child.stdin.take();
        let stdout = child.stdout.take().ok_or(ReservationError::Unconfirmed)?;
        let stderr = child.stderr.take().ok_or(ReservationError::Unconfirmed)?;
        let (sender, receiver) = mpsc::sync_channel(32);
        let ready = sender.clone();
        thread::spawn(move || {
            let mut line = Vec::new();
            let event = match read_line(&mut BufReader::new(stdout), &mut line) {
                Ok(Line::Closed) => Output::StdoutClosed,
                Ok(Line::Complete) if line == READY.as_bytes() => Output::Ready,
                _ => Output::Invalid,
            };
            let _ = ready.send(event);
        });
        thread::spawn(move || drain_lifecycle(stderr, &sender));
        Ok((process, receiver))
    }

    fn is_running(&mut self) -> bool {
        self.input.is_some() && matches!(self.poll_exit(), Ok(None))
    }

    fn request_stop(&mut self) {
        self.input.take();
    }

    fn poll_exit(&mut self) -> Result<Option<i32>, ReservationError> {
        let Some(child) = self.child.as_mut() else {
            return self.exit.map(Some).ok_or(ReservationError::Unconfirmed);
        };
        let Some(status) = child
            .try_wait()
            .map_err(|_| ReservationError::Unconfirmed)?
        else {
            return Ok(None);
        };
        self.child.take();
        self.exit = status.code();
        self.exit.map(Some).ok_or(ReservationError::Unconfirmed)
    }

    fn finish_by(&mut self, deadline: &Deadline) -> Result<i32, ReservationError> {
        loop {
            match self.poll_exit()? {
                Some(status) => return Ok(status),
                None if !deadline.expired() => thread::sleep(Duration::from_millis(2)),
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

enum Line {
    Closed,
    Complete,
    Invalid,
}

fn read_line(reader: &mut impl BufRead, line: &mut Vec<u8>) -> std::io::Result<Line> {
    line.clear();
    reader
        .take(MAX_LIFECYCLE_LINE + 1)
        .read_until(b'\n', line)?;
    if line.is_empty() {
        Ok(Line::Closed)
    } else if (line.len() as u64) > MAX_LIFECYCLE_LINE || !line.ends_with(b"\n") {
        if !line.ends_with(b"\n") {
            reader.skip_until(b'\n')?;
        }
        Ok(Line::Invalid)
    } else {
        line.pop();
        Ok(Line::Complete)
    }
}

fn drain_lifecycle(reader: impl Read, sender: &SyncSender<Output>) {
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();
    loop {
        let event = match read_line(&mut reader, &mut line) {
            Ok(Line::Complete) => {
                String::from_utf8(line.clone()).map_or(Output::Invalid, Output::Lifecycle)
            }
            Ok(Line::Invalid) => Output::Invalid,
            Ok(Line::Closed) => {
                let _ = sender.send(Output::LifecycleClosed);
                return;
            }
            Err(_) => {
                let _ = sender.send(Output::Invalid);
                return;
            }
        };
        let _ = sender.send(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expected_grant() -> (Expected, String) {
        let task = IssueRef::parse("example/taskalisk#12").expect("task");
        let args = wrapper_args(&task, "worker", 45, &BTreeSet::new(), &[]).expect("wrapper args");
        let expected = Expected::from_args(&args).expect("expected grant");
        let response = serde_json::json!({
            "event": "claimed",
            "job": expected.job,
            "acquisition": "original",
            "expires": 60,
            "paths": ["task/example/taskalisk#12"],
        });
        (expected, response.to_string())
    }

    #[test]
    fn an_oversized_receipt_does_not_close_the_lifecycle_pipe() {
        let mut stream = vec![b'x'; usize::try_from(MAX_LIFECYCLE_LINE).expect("line bound") + 5];
        stream.extend_from_slice(b"\nfollow-up\n");
        let (sender, receiver) = mpsc::sync_channel(4);
        drain_lifecycle(stream.as_slice(), &sender);
        assert!(matches!(receiver.try_recv(), Ok(Output::Invalid)));
        assert!(matches!(receiver.try_recv(), Ok(Output::Lifecycle(line)) if line == "follow-up"));
        assert!(matches!(receiver.try_recv(), Ok(Output::LifecycleClosed)));
    }

    #[test]
    fn a_complete_receipt_remains_available_when_readiness_fails() {
        let (expected, response) = expected_grant();
        let (sender, receiver) = mpsc::sync_channel(4);
        sender
            .send(Output::Lifecycle(response))
            .expect("send receipt");
        sender
            .send(Output::Invalid)
            .expect("send invalid readiness");
        let mut found = Found::default();
        let result = await_grant(
            &expected,
            &receiver,
            &mut found,
            &mut false,
            &mut false,
            &mut false,
            &Clock::manual().deadline(WAIT),
        );
        assert!(matches!(result, Err(false)));
        let (handle, lease) = found.evidence().expect("retain exact acquisition");
        assert_eq!(handle, "original");
        assert_eq!(lease.expires_at, 60_000);
    }

    /// A pending operation whose wrapper already exited with `exit`, with
    /// nothing observed yet: the state `reserve` leaves when its deadline
    /// passes before the lifecycle stream ends.
    fn exited_pending(exit: i32) -> (PendingReservation, mpsc::SyncSender<Output>) {
        let (expected, _) = expected_grant();
        let (sender, messages) = mpsc::sync_channel(8);
        let directory = std::env::temp_dir();
        let store = store_identity(&directory).expect("scratch directory");
        let pending = PendingReservation {
            process: HeldProcess {
                child: None,
                input: None,
                exit: Some(exit),
            },
            messages,
            barrier: None,
            expected,
            found: Found::default(),
            lifecycle_closed: false,
            stdout_seen: false,
            stdout_closed: false,
            directory,
            store,
        };
        (pending, sender)
    }

    fn refusal_of_the_task_path() -> String {
        serde_json::json!({
            "event": "refused",
            "path": "task/example/taskalisk#12",
            "holder": "other",
            "job": "other-job",
            "expires": 99,
        })
        .to_string()
    }

    #[test]
    fn a_refusal_received_after_reserve_returned_settles_cleanup() {
        let (mut pending, sender) = exited_pending(1);
        sender
            .send(Output::StdoutClosed)
            .expect("stdout closed without readiness");
        sender
            .send(Output::Lifecycle(refusal_of_the_task_path()))
            .expect("late refusal");
        sender
            .send(Output::LifecycleClosed)
            .expect("finish lifecycle stream");
        assert_eq!(pending.poll_cleanup(), Ok(()));
    }

    #[test]
    fn a_late_refusal_before_stdout_closes_stays_unconfirmed() {
        let (mut pending, sender) = exited_pending(1);
        sender
            .send(Output::Lifecycle(refusal_of_the_task_path()))
            .expect("late refusal");
        sender
            .send(Output::LifecycleClosed)
            .expect("finish lifecycle stream");
        // The stdout reader runs on its own thread and has not reported yet.
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    }

    #[test]
    fn readiness_after_lifecycle_eof_keeps_a_late_refusal_unconfirmed() {
        let (mut pending, sender) = exited_pending(1);
        sender
            .send(Output::Lifecycle(refusal_of_the_task_path()))
            .expect("late refusal");
        sender
            .send(Output::LifecycleClosed)
            .expect("finish lifecycle stream");
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
        sender
            .send(Output::Ready)
            .expect("readiness after lifecycle EOF");
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    }

    #[test]
    fn a_late_refusal_with_exit_2_stays_unconfirmed() {
        let (mut pending, sender) = exited_pending(2);
        sender
            .send(Output::Lifecycle(refusal_of_the_task_path()))
            .expect("late refusal");
        sender
            .send(Output::LifecycleClosed)
            .expect("finish lifecycle stream");
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    }

    #[test]
    fn a_late_refusal_after_readiness_stays_unconfirmed() {
        let (mut pending, sender) = exited_pending(1);
        sender.send(Output::Ready).expect("readiness");
        sender
            .send(Output::Lifecycle(refusal_of_the_task_path()))
            .expect("late refusal");
        sender
            .send(Output::LifecycleClosed)
            .expect("finish lifecycle stream");
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    }

    #[test]
    fn a_contradicted_late_refusal_stays_unconfirmed() {
        let (mut pending, sender) = exited_pending(1);
        let (_, grant) = expected_grant();
        sender
            .send(Output::Lifecycle(refusal_of_the_task_path()))
            .expect("late refusal");
        sender
            .send(Output::Lifecycle(grant))
            .expect("contradicting grant");
        sender
            .send(Output::LifecycleClosed)
            .expect("finish lifecycle stream");
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    }

    #[test]
    fn a_terminal_process_waits_for_late_receipts_before_confirming_cleanup() {
        let (expected, response) = expected_grant();
        let (sender, messages) = mpsc::sync_channel(4);
        let directory = std::env::temp_dir();
        let store = store_identity(&directory).expect("scratch directory");
        let mut pending = PendingReservation {
            process: HeldProcess {
                child: None,
                input: None,
                exit: Some(0),
            },
            messages,
            barrier: None,
            expected,
            found: Found::default(),
            lifecycle_closed: false,
            stdout_seen: false,
            stdout_closed: false,
            directory,
            store,
        };
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
        sender
            .send(Output::Lifecycle(response))
            .expect("send late receipt");
        sender
            .send(Output::LifecycleClosed)
            .expect("finish lifecycle stream");
        assert_eq!(pending.poll_cleanup(), Ok(()));
        assert_eq!(
            pending
                .acquisition()
                .expect("retain late receipt")
                .expires_at,
            60_000
        );
    }

    #[test]
    fn buffered_success_is_not_admitted_after_the_deadline() {
        let (expected, response) = expected_grant();
        let (sender, receiver) = mpsc::sync_channel(4);
        sender
            .send(Output::Lifecycle(response))
            .expect("send receipt");
        sender.send(Output::Ready).expect("send readiness");
        let mut found = Found::default();
        let expired = Clock::manual().deadline(Duration::ZERO);
        let result = await_grant(
            &expected, &receiver, &mut found, &mut false, &mut false, &mut false, &expired,
        );
        assert!(matches!(result, Err(false)));
        assert!(matches!(receiver.try_recv(), Ok(Output::Lifecycle(_))));
    }
}
