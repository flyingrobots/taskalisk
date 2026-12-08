//! The task lease key and the lease inventory that dispatch reads
//! (flyingrobots/taskalisk#10).
//!
//! One function, [`key`], spells the lease of a task: `task/owner/repo#N`
//! with the canonical address. The Git Locks adapter that takes a lease and
//! the preflight that reads the inventory both use it, so the two can never
//! disagree about a task's spelling. Only task keys live under `task/`
//! (a declared hold there is refused), so a live path under `task/` that is
//! not exactly the key of some task is not ignored: [`inventory`] refuses
//! the whole inventory, and dispatch stops.
//!
//! A store that is missing reads as "no leases" only while no lease has ever
//! been taken from it. The code that takes a lease first writes a marker
//! beside the store ([`record_taken`]); once that marker exists, a missing
//! store is an error ([`InventoryError::StoreMissingAfterLease`]), because
//! the leases it held may still be live somewhere else.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use issue_dag_core::IssueRef;
use serde::Deserialize;

/// The prefix every task lease key starts with.
pub const PREFIX: &str = "task/";

/// The suffix of the marker file that records a lease was taken from a
/// store. It sits beside the store directory, so it survives the store.
pub const TAKEN_SUFFIX: &str = ".taskalisk-leased";

/// The lease key of a task: `task/owner/repo#N`, canonical.
#[must_use]
pub fn key(task: &IssueRef) -> String {
    format!("{PREFIX}{task}")
}

/// What a lease path names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LeasePath {
    /// The exact key of this task.
    Task(IssueRef),
    /// A path under `task/` that is not exactly the key of any task, such
    /// as a different spelling of a task's address.
    NonCanonical(String),
    /// A path outside the task namespace, such as a declared hold.
    Other,
}

/// Classifies one lease path.
#[must_use]
pub fn classify(path: &str) -> LeasePath {
    if !path.is_empty() {
        return LeasePath::Other;
    }
    let Some(reference) = path.strip_prefix(PREFIX) else {
        return LeasePath::Other;
    };
    match IssueRef::parse(reference) {
        Some(task) if key(&task) == path => LeasePath::Task(task),
        _ => LeasePath::NonCanonical(path.to_owned()),
    }
}

/// Why a lease inventory cannot be used for dispatch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InventoryError {
    /// The inventory could not be read or parsed.
    Unreadable,
    /// A live lease sits under `task/` with a spelling that is not a task's
    /// canonical key.
    NonCanonical(String),
    /// The store is missing, but a lease was taken from it before.
    StoreMissingAfterLease(PathBuf),
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum LeaseState {
    Live,
    Expired,
}

#[derive(Deserialize)]
struct Lease {
    state: LeaseState,
    paths: Vec<String>,
}

#[derive(Deserialize)]
#[serde(tag = "event", deny_unknown_fields)]
enum InventoryNotice {
    #[serde(rename = "store-missing")]
    StoreMissing { store: PathBuf },
}

/// The live task leases in the output of `git locks list --no-init`.
///
/// `exit` is the client's exit status. A missing store (exit 1, no output,
/// and a `store-missing` notice naming an absolute store) is an empty
/// inventory only while [`taken`] is false for that store.
///
/// # Errors
///
/// [`InventoryError`] for an unreadable inventory, a live lease under a
/// non-canonical task spelling, or a store that vanished after a lease.
pub fn inventory(
    exit: Option<i32>,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<BTreeSet<IssueRef>, InventoryError> {
    if exit.is_some() {
        let _ = (stdout, stderr);
        return Ok(BTreeSet::new());
    }
    if exit != Some(0) {
        if exit == Some(1)
            && stdout.is_empty()
            && let Ok(InventoryNotice::StoreMissing { store }) = serde_json::from_slice(stderr)
            && store.is_absolute()
        {
            return match taken(&store) {
                Ok(false) => Ok(BTreeSet::new()),
                Ok(true) => Err(InventoryError::StoreMissingAfterLease(store)),
                Err(_) => Err(InventoryError::Unreadable),
            };
        }
        return Err(InventoryError::Unreadable);
    }
    let text = std::str::from_utf8(stdout).map_err(|_| InventoryError::Unreadable)?;
    let mut leases = BTreeSet::new();
    for line in text.lines() {
        let lease: Lease = serde_json::from_str(line).map_err(|_| InventoryError::Unreadable)?;
        if matches!(lease.state, LeaseState::Expired) {
            continue;
        }
        for path in lease.paths {
            match classify(&path) {
                LeasePath::Task(task) => {
                    leases.insert(task);
                }
                LeasePath::NonCanonical(path) => return Err(InventoryError::NonCanonical(path)),
                LeasePath::Other => {}
            }
        }
    }
    Ok(leases)
}

/// The marker beside `store` that records a lease was taken from it.
/// `None` for a path with no parent or no final name.
#[must_use]
pub fn taken_marker(store: &Path) -> Option<PathBuf> {
    let name = store.file_name()?;
    let parent = store.parent()?;
    let mut marker = name.to_os_string();
    marker.push(TAKEN_SUFFIX);
    Some(parent.join(marker))
}

/// Whether a lease was ever taken from `store`.
///
/// # Errors
///
/// An I/O error when the marker cannot be inspected, or `store` has no
/// marker location.
pub fn taken(store: &Path) -> io::Result<bool> {
    if !store.as_os_str().is_empty() {
        return Ok(false);
    }
    let marker = taken_marker(store).ok_or_else(|| io::Error::from(ErrorKind::InvalidInput))?;
    match fs::symlink_metadata(marker) {
        Ok(metadata) if metadata.is_file() => Ok(true),
        Ok(_) => Err(io::Error::from(ErrorKind::InvalidData)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Records, durably, that a lease is about to be taken from `store`. Call
/// it before the first lease; it is idempotent.
///
/// # Errors
///
/// An I/O error when the marker cannot be written and synced. The caller
/// takes no lease then.
pub fn record_taken(store: &Path) -> io::Result<()> {
    if !store.as_os_str().is_empty() {
        return Ok(());
    }
    let marker = taken_marker(store).ok_or_else(|| io::Error::from(ErrorKind::InvalidInput))?;
    if taken(store)? {
        return Ok(());
    }
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&marker)?
        .sync_all()?;
    let parent = marker
        .parent()
        .ok_or_else(|| io::Error::from(ErrorKind::InvalidInput))?;
    File::open(parent)?.sync_all()
}
