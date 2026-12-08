//! Same-host admission intent retained until the original wrapper is settled.
//!
//! The lock store's taskalisk-admission directory has one file per canonical
//! task, named by the SHA-256 of its task key. A permanent per-task guard
//! file serializes same-task submissions and must also guard recovery. A v1 file is a UTF-8 JSON object with format, task
//! address and the 16 public attempt bytes, terminated by a newline.
//!
//! A wrapper can start only after the file and directory are synced. A crash
//! before or during that sync can leave an unreadable file, which also blocks
//! admission. A crash after submission leaves the same record for recovery,
//! even if the Git Locks lease expires or the wrapper cleans up on its own.
//! Only confirmed cleanup by the owning process clears the record here.
//! The host recovery path must settle remaining records before restart handoff.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use issue_dag_core::IssueRef;
use serde::{Deserialize, Serialize};

use crate::claim_authority::AttemptId;
use crate::sha256;

use super::ReservationError;
use super::process::StoreIdentity;

const DIRECTORY: &str = "taskalisk-admission";
const FORMAT: &str = "taskalisk.local-reservation-intent/1";
const MAX_RECORD_BYTES: u64 = 4096;

/// The exact local intent put on stable storage before a wrapper is started.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Intent {
    format: String,
    task: String,
    attempt: AttemptId,
}

pub(super) struct Barrier {
    file: File,
    path: PathBuf,
    directory: File,
    guard: Option<Guard>,
    removed: bool,
}

/// The locked per-task guard file. Dropping it unlocks the file before
/// closing it. A `flock` lock belongs to the open file description, and a
/// child that another thread forks keeps a duplicate descriptor until it
/// runs exec, so closing ours alone could leave the task locked and refuse
/// the successor with `RecoveryRequired`. Unlocking through any duplicate
/// releases the lock for all of them (flyingrobots/taskalisk#382).
struct Guard(File);

impl Drop for Guard {
    fn drop(&mut self) {
        // A failed unlock leaves the close to release the lock, as before.
        let _ = self.0.unlock();
    }
}

impl Barrier {
    pub(super) fn acquire(
        store: &Path,
        store_identity: StoreIdentity,
        task: &IssueRef,
        attempt: AttemptId,
    ) -> Result<Self, ReservationError> {
        store_identity.require(store)?;
        let directory_path = store.join(DIRECTORY);
        directory(&directory_path)?;
        let directory = File::open(&directory_path).map_err(|_| ReservationError::Unavailable)?;
        File::open(store)
            .and_then(|store| store.sync_all())
            .map_err(|_| ReservationError::Unavailable)?;
        let path = marker_path(store, task);
        let guard_path = path.with_extension("guard");
        let guard = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&guard_path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => OpenOptions::new()
                .write(true)
                .open(&guard_path)
                .map_err(|_| ReservationError::Unavailable)?,
            Err(_) => return Err(ReservationError::Unavailable),
        };
        if !same_file(&guard, &guard_path)? {
            return Err(ReservationError::Unavailable);
        }
        guard.try_lock().map_err(|error| match error {
            fs::TryLockError::WouldBlock => ReservationError::RecoveryRequired,
            fs::TryLockError::Error(_) => ReservationError::Unavailable,
        })?;
        let guard = Guard(guard);
        let encoded = serde_json::to_vec(&Intent {
            format: FORMAT.to_owned(),
            task: task.to_string(),
            attempt,
        })
        .map_err(|_| ReservationError::InvalidRequest)?;
        if encoded.len() as u64 >= MAX_RECORD_BYTES {
            return Err(ReservationError::InvalidRequest);
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| {
                if error.kind() == ErrorKind::AlreadyExists {
                    ReservationError::RecoveryRequired
                } else {
                    ReservationError::Unavailable
                }
            })?;
        // Incomplete intent blocks later submissions too. Only the exact
        // owner clears a barrier, and a write/sync failure cannot launch Git Locks.
        file.write_all(&encoded)
            .and_then(|()| file.write_all(b"\n"))
            .and_then(|()| file.sync_all())
            .and_then(|()| directory.sync_all())
            .map_err(|_| ReservationError::RecoveryRequired)?;
        store_identity.require(store)?;
        Ok(Self {
            file,
            path,
            directory,
            guard: Some(guard),
            removed: false,
        })
    }

    pub(super) fn clear(&mut self) -> Result<(), ReservationError> {
        self.clear_with_sync(File::sync_all)
    }

    fn clear_with_sync(
        &mut self,
        sync: impl FnOnce(&File) -> std::io::Result<()>,
    ) -> Result<(), ReservationError> {
        if !self.removed {
            if !same_file(&self.file, &self.path)? {
                return Err(ReservationError::Unconfirmed);
            }
            fs::remove_file(&self.path).map_err(|_| ReservationError::Unconfirmed)?;
            self.removed = true;
        }
        sync(&self.directory).map_err(|_| ReservationError::Unconfirmed)?;
        self.guard.take();
        Ok(())
    }
}

pub(super) fn pending_attempt(
    store: &Path,
    task: &IssueRef,
) -> Result<Option<AttemptId>, ReservationError> {
    let path = marker_path(store, task);
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_file() => {}
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        _ => return Err(ReservationError::RecoveryRequired),
    }
    let file = File::open(&path).map_err(|_| ReservationError::RecoveryRequired)?;
    let mut record = Vec::new();
    file.take(MAX_RECORD_BYTES + 1)
        .read_to_end(&mut record)
        .map_err(|_| ReservationError::RecoveryRequired)?;
    if record.len() as u64 > MAX_RECORD_BYTES {
        return Err(ReservationError::RecoveryRequired);
    }
    let text = std::str::from_utf8(&record).map_err(|_| ReservationError::RecoveryRequired)?;
    let text = text
        .strip_suffix('\n')
        .ok_or(ReservationError::RecoveryRequired)?;
    if text.contains('\n') {
        return Err(ReservationError::RecoveryRequired);
    }
    let parsed = issue_dag_bundle::parse_strict_json(text, "local reservation intent")
        .map_err(|_| ReservationError::RecoveryRequired)?;
    let intent: Intent =
        serde_json::from_value(parsed).map_err(|_| ReservationError::RecoveryRequired)?;
    if intent.format != FORMAT || intent.task != task.to_string() {
        return Err(ReservationError::RecoveryRequired);
    }
    Ok(Some(intent.attempt))
}

fn marker_path(store: &Path, task: &IssueRef) -> PathBuf {
    let name = sha256::hex(crate::task_lease::key(task).as_bytes());
    store.join(DIRECTORY).join(name)
}

#[cfg(unix)]
fn directory(path: &Path) -> Result<(), ReservationError> {
    use std::os::unix::fs::DirBuilderExt;

    match fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            let metadata = fs::symlink_metadata(path).map_err(|_| ReservationError::Unavailable)?;
            if metadata.is_dir() {
                Ok(())
            } else {
                Err(ReservationError::Unavailable)
            }
        }
        Err(_) => Err(ReservationError::Unavailable),
    }
}

#[cfg(not(unix))]
fn directory(_path: &Path) -> Result<(), ReservationError> {
    Err(ReservationError::Unavailable)
}

#[cfg(unix)]
fn same_file(file: &File, path: &Path) -> Result<bool, ReservationError> {
    use std::os::unix::fs::MetadataExt;

    let held = file.metadata().map_err(|_| ReservationError::Unconfirmed)?;
    let current = fs::symlink_metadata(path).map_err(|_| ReservationError::Unconfirmed)?;
    Ok(current.is_file() && held.dev() == current.dev() && held.ino() == current.ino())
}

#[cfg(not(unix))]
fn same_file(_file: &File, _path: &Path) -> Result<bool, ReservationError> {
    Err(ReservationError::Unavailable)
}

#[cfg(all(test, unix))]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::super::process::store_identity;
    use super::*;

    fn scratch_store() -> PathBuf {
        // Parallel tests share the process ID, and some clocks report only
        // microseconds, so a sequence number separates same-tick directories.
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("working clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "taskalisk-barrier-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("create scratch store");
        path
    }

    /// The scratch store goes when its test ends, and also when its test
    /// fails by panicking (flyingrobots/taskalisk#270).
    #[test]
    fn the_scratch_store_fixture_removes_its_directory() {
        for panics in [false, true] {
            let (sender, receiver) = std::sync::mpsc::channel();
            let test = std::thread::spawn(move || {
                let store = scratch_store();
                assert!(store.is_dir(), "the fixture created its store");
                sender.send(store.clone()).expect("report the store");
                assert!(!panics, "intended failure while the fixture is in scope");
            });
            assert_eq!(test.join().is_err(), panics, "the test ended as intended");
            let store = receiver.recv().expect("the fixture reported its store");
            assert!(
                !store.exists(),
                "panics={panics}: the fixture left {} behind",
                store.display()
            );
        }
    }

    #[test]
    fn stale_cleanup_cannot_remove_the_successor_intent() {
        let store = scratch_store();
        let identity = store_identity(&store).expect("scratch directory identity");
        let task = IssueRef::parse("example/taskalisk#15").expect("canonical task");
        let mut first = Barrier::acquire(&store, identity, &task, AttemptId::from_bytes([1; 16]))
            .expect("first intent");
        first.clear().expect("positive original cleanup");
        let next_attempt = AttemptId::from_bytes([2; 16]);
        let _successor = Barrier::acquire(&store, identity, &task, next_attempt)
            .expect("independent successor intent");
        first
            .clear()
            .expect("repeat original cleanup without deleting successor");
        assert_eq!(pending_attempt(&store, &task), Ok(Some(next_attempt)));
    }

    /// A child forked by another thread holds a duplicate of every open
    /// descriptor until it runs exec, and a `flock` lock belongs to the open
    /// file description. Here a child holds a duplicate of the guard for the
    /// whole cleanup: its stdout is the guard, and it lives until its stdin
    /// closes.
    #[test]
    fn a_process_holding_the_released_guard_cannot_block_the_successor() {
        use std::process::{Command, Stdio};

        let store = scratch_store();
        let identity = store_identity(&store).expect("scratch directory identity");
        let task = IssueRef::parse("example/taskalisk#15").expect("canonical task");
        let mut first = Barrier::acquire(&store, identity, &task, AttemptId::from_bytes([1; 16]))
            .expect("first intent");
        let duplicate = first
            .guard
            .as_ref()
            .expect("held guard")
            .0
            .try_clone()
            .expect("duplicate the guard descriptor");
        let mut holder = Command::new("/bin/cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::from(duplicate))
            .spawn()
            .expect("a process holding the guard");
        first.clear().expect("positive original cleanup");
        let next_attempt = AttemptId::from_bytes([2; 16]);
        let successor = Barrier::acquire(&store, identity, &task, next_attempt);
        drop(holder.stdin.take());
        assert!(holder.wait().expect("the holder exits").success());
        assert!(
            successor.is_ok(),
            "successor while another process held the released guard: {:?}",
            successor.err()
        );
        assert_eq!(pending_attempt(&store, &task), Ok(Some(next_attempt)));
    }

    #[test]
    fn the_guard_remains_owned_until_the_deleted_intent_is_synced() {
        let store = scratch_store();
        let identity = store_identity(&store).expect("scratch directory identity");
        let task = IssueRef::parse("example/taskalisk#15").expect("canonical task");
        let mut first = Barrier::acquire(&store, identity, &task, AttemptId::from_bytes([1; 16]))
            .expect("first intent");
        let next_attempt = AttemptId::from_bytes([2; 16]);
        let cleanup = first.clear_with_sync(|_| {
            assert_eq!(pending_attempt(&store, &task), Ok(None));
            assert!(matches!(
                Barrier::acquire(&store, identity, &task, next_attempt),
                Err(ReservationError::RecoveryRequired)
            ));
            Err(std::io::Error::other("fixture directory sync failure"))
        });
        assert_eq!(cleanup, Err(ReservationError::Unconfirmed));
        assert!(matches!(
            Barrier::acquire(&store, identity, &task, next_attempt),
            Err(ReservationError::RecoveryRequired)
        ));
        first.clear().expect("successfully sync the removed intent");
        let _successor = Barrier::acquire(&store, identity, &task, next_attempt)
            .expect("successor admitted after sync");
    }

    #[test]
    fn complete_json_without_the_terminator_cannot_prove_an_intent() {
        let store = scratch_store();
        let identity = store_identity(&store).expect("scratch directory identity");
        let task = IssueRef::parse("example/taskalisk#15").expect("canonical task");
        let attempt = AttemptId::from_bytes([3; 16]);
        let abandoned = Barrier::acquire(&store, identity, &task, attempt).expect("first intent");
        drop(abandoned);
        let path = marker_path(&store, &task);
        let record = fs::read(&path).expect("read the exact intent");
        fs::write(&path, record.strip_suffix(b"\n").expect("v1 terminator"))
            .expect("simulate partial record");
        assert_eq!(
            pending_attempt(&store, &task),
            Err(ReservationError::RecoveryRequired)
        );
        assert!(matches!(
            Barrier::acquire(&store, identity, &task, AttemptId::from_bytes([4; 16])),
            Err(ReservationError::RecoveryRequired)
        ));
    }
}
