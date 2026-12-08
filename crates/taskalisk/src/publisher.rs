//! The trusted publisher for scopes enabled under ADR 0015 (C14 and D7,
//! flyingrobots/taskalisk#194).
//!
//! In an enabled scope the worker holds no protected write credential. It
//! asks the publisher, which owns the [`Forge`] and its credentials, to set
//! up, launch and publish for one exact acquisition. For each task the
//! publisher keeps a ledger on stable storage, and a per-task guard file
//! serializes claim transfer against publication admission, across threads
//! and processes.
//!
//! Every protected request names its acquisition. The publisher admits it
//! only when that acquisition is the task's current holder in the ledger, no
//! earlier effect is unresolved, and the run's [`ClaimWatch`] confirms the
//! issue, the approval and the acquisition at its authority at the point of
//! use. A stale request, early or late, starts nothing.
//!
//! Before a write is sent its intent, with the caller's operation ID, is on
//! stable storage. A confirmed or definitely refused write moves to the
//! settled history in the same atomic replacement that clears it from the
//! pending list, so its disposition is durable before the barrier clears. A
//! lost reply leaves the intent pending. While any intent is pending the task
//! admits no transfer, release, setup, launch or publication, including after
//! a restart and after the issue closes, until [`Publisher::reconcile`]
//! establishes the write's disposition from the forge. A lookup that finds
//! nothing is not absence: only [`Lookup::Applied`] and [`Lookup::Excluded`]
//! settle an intent.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use issue_dag_core::IssueRef;
use serde::{Deserialize, Serialize};

use crate::claim_authority::{AcquisitionId, OperationId};
use crate::claim_watch::{ClaimWatch, Effect, StopReason, Supervised};
use crate::sha256;

/// The format of one task's publisher ledger.
pub const LEDGER_FORMAT: &str = "taskalisk.publisher-ledger/1";

/// A protected request: the task and the exact acquisition it acts for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtectedRequest {
    /// The canonical task.
    pub task: IssueRef,
    /// The acquisition the requester holds.
    pub acquisition: AcquisitionId,
}

/// The kind of protected forge write.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PublicationKind {
    /// A Git push of the task branch.
    Push,
    /// Opening the task's draft pull request.
    DraftPullRequest,
    /// Updating the task's pull request.
    PullRequestUpdate,
    /// A comment on the task's pull request or issue.
    Comment,
}

/// One protected forge write requested by a worker.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Publication {
    /// The caller's identity for this write, reused for reconciliation.
    pub operation: OperationId,
    /// What the write does.
    pub kind: PublicationKind,
    /// Where it lands: a branch name or a pull request or issue reference.
    pub target: String,
    /// What it writes: a commit SHA for a push, or the text for a body or
    /// comment. The ledger keeps only its SHA-256.
    pub content: String,
}

/// The disposition of a settled write.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    /// The forge applied the write.
    Applied,
    /// The forge established that the write did not and cannot land.
    NotApplied,
}

/// The durable record of one protected write.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectRecord {
    /// The caller's operation ID.
    pub operation: OperationId,
    /// The acquisition the write was admitted for.
    pub acquisition: AcquisitionId,
    /// What the write does.
    pub kind: PublicationKind,
    /// Where it lands.
    pub target: String,
    /// The SHA-256 of the written content.
    pub content_sha256: String,
    /// The forge's own identifier for the operation, once known.
    pub provider_operation: Option<String>,
    /// `None` while the write is pending.
    pub disposition: Option<Disposition>,
}

/// One task's ledger as it is on stable storage.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TaskLedger {
    /// Always [`LEDGER_FORMAT`].
    pub format: String,
    /// The canonical task key.
    pub task: String,
    /// The acquisition the publisher acts for, if any.
    pub holder: Option<AcquisitionId>,
    /// Writes whose intent is recorded and whose disposition is not.
    pub pending: Vec<EffectRecord>,
    /// Writes with a recorded disposition, oldest first.
    pub settled: Vec<EffectRecord>,
}

/// The forge's reply to a sent write.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Sent {
    /// The forge confirmed the write.
    Applied {
        /// The forge's identifier, where it gives one.
        provider_operation: Option<String>,
    },
    /// The forge established that the write did not land.
    NotApplied,
    /// The reply was lost or ambiguous; the write may still land.
    Unconfirmed {
        /// The forge's identifier, if the request reached far enough to get one.
        provider_operation: Option<String>,
    },
}

/// The forge's answer to a lookup of a recorded write.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Lookup {
    /// The write landed.
    Applied {
        /// The forge's identifier, where it gives one.
        provider_operation: Option<String>,
    },
    /// Authoritative evidence that the write did not and cannot land.
    Excluded,
    /// The disposition is still unknown, including when the lookup found
    /// nothing.
    Unknown,
}

/// The protected write path. Only the publisher holds an implementation, and
/// with it the write credentials.
pub trait Forge: Sync {
    /// Sends the write. The publisher calls this only after the intent is on
    /// stable storage.
    fn send(&self, publication: &Publication) -> Sent;

    /// Looks up a recorded write without writing.
    fn reconcile(&self, effect: &EffectRecord) -> Lookup;
}

/// The result of an admitted publication.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Published {
    /// The write landed and its disposition is recorded.
    Applied {
        /// The forge's identifier, where it gives one.
        provider_operation: Option<String>,
    },
    /// The write did not land and its disposition is recorded.
    NotApplied,
    /// The write may still land. The task is held until it is reconciled.
    Unconfirmed,
}

/// The result of a reconciliation pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reconciled {
    /// Writes settled by this pass.
    pub settled: usize,
    /// Writes still pending.
    pub remaining: usize,
}

/// Why the publisher refused a request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublisherError {
    /// The request's acquisition is not the task's current holder.
    Stale,
    /// The claim watch refused the effect at its point of use.
    Stopped(StopReason),
    /// An earlier write is unresolved; reconcile it first.
    ReconciliationRequired,
    /// The request cannot be represented, or names another task.
    InvalidRequest,
    /// The ledger could not be read or written. Nothing was sent.
    Unavailable,
}

/// The trusted publisher of one deployment scope.
pub struct Publisher<F> {
    ledger: PathBuf,
    forge: F,
}

impl<F: Forge> Publisher<F> {
    /// Opens the ledger directory, creating it private to the owner.
    ///
    /// # Errors
    ///
    /// [`PublisherError::InvalidRequest`] for a relative path, and
    /// [`PublisherError::Unavailable`] when the directory cannot be used.
    pub fn open(ledger: &Path, forge: F) -> Result<Self, PublisherError> {
        if !ledger.is_absolute() {
            return Err(PublisherError::InvalidRequest);
        }
        private_directory(ledger)?;
        Ok(Self {
            ledger: ledger.to_path_buf(),
            forge,
        })
    }

    /// The forge, for the host lifecycle that owns the publisher.
    pub const fn forge(&self) -> &F {
        &self.forge
    }

    /// Moves the task to a new acquisition after the claim authority granted
    /// it. `from` must be the current holder.
    ///
    /// # Errors
    ///
    /// [`PublisherError::ReconciliationRequired`] while a write is pending,
    /// [`PublisherError::Stale`] when `from` is not the holder.
    pub fn transfer(
        &self,
        task: &IssueRef,
        from: Option<&AcquisitionId>,
        to: AcquisitionId,
    ) -> Result<(), PublisherError> {
        let locked = Locked::acquire(&self.ledger, task)?;
        let mut ledger = locked.load()?;
        settled_holder(&ledger, from)?;
        ledger.holder = Some(to);
        locked.save(&ledger)
    }

    /// Clears the holder after the exact acquisition was released.
    ///
    /// # Errors
    ///
    /// As [`Publisher::transfer`].
    pub fn release(
        &self,
        task: &IssueRef,
        acquisition: &AcquisitionId,
    ) -> Result<(), PublisherError> {
        let locked = Locked::acquire(&self.ledger, task)?;
        let mut ledger = locked.load()?;
        settled_holder(&ledger, Some(acquisition))?;
        ledger.holder = None;
        locked.save(&ledger)
    }

    /// Runs one protected setup step, such as creating the worktree. The
    /// task's guard is held while it runs, so no transfer interleaves.
    ///
    /// # Errors
    ///
    /// The refusal; `op` did not run.
    pub fn setup<T>(
        &self,
        request: &ProtectedRequest,
        watch: &ClaimWatch<'_>,
        op: impl FnOnce() -> T,
    ) -> Result<T, PublisherError> {
        let (locked, _) = self.admit(request, watch)?;
        let result = watch
            .guard(Effect::Setup, op)
            .map_err(PublisherError::Stopped);
        drop(locked);
        result
    }

    /// Launches the worker under the watch. The worker receives only the
    /// cancellation test, never a credential.
    ///
    /// The task's guard is released before the worker starts, so the worker
    /// can publish through this publisher while it runs. The watch confirms
    /// the acquisition at its authority again before launch, and a successor
    /// is granted there only after this acquisition is lost.
    ///
    /// # Errors
    ///
    /// The refusal; `run` was not called.
    pub fn launch<T>(
        &self,
        request: &ProtectedRequest,
        watch: &ClaimWatch<'_>,
        run: impl FnOnce(&dyn Fn() -> bool) -> T,
    ) -> Result<Supervised<T>, PublisherError> {
        let (locked, _) = self.admit(request, watch)?;
        drop(locked);
        watch.supervise(run).map_err(PublisherError::Stopped)
    }

    /// Admits, records and sends one protected write.
    ///
    /// The task's guard is held from admission until the write's outcome is
    /// recorded. The watch's check, the intent's sync and the send happen in
    /// that order inside it.
    ///
    /// # Errors
    ///
    /// The refusal; nothing was sent unless the result is `Ok`.
    pub fn publish(
        &self,
        request: &ProtectedRequest,
        watch: &ClaimWatch<'_>,
        publication: &Publication,
    ) -> Result<Published, PublisherError> {
        if !valid_target(&publication.target) {
            return Err(PublisherError::InvalidRequest);
        }
        let (locked, mut ledger) = self.admit(request, watch)?;
        if ledger
            .settled
            .iter()
            .any(|effect| effect.operation == publication.operation)
        {
            return Err(PublisherError::InvalidRequest);
        }
        let mut record = EffectRecord {
            operation: publication.operation,
            acquisition: request.acquisition.clone(),
            kind: publication.kind,
            target: publication.target.clone(),
            content_sha256: sha256::hex(publication.content.as_bytes()),
            provider_operation: None,
            disposition: None,
        };
        let sent = watch
            .guard(Effect::ForgeWrite, || {
                ledger.pending.push(record.clone());
                locked.save(&ledger)?;
                Ok(self.forge.send(publication))
            })
            .map_err(PublisherError::Stopped)??;
        ledger.pending.clear();
        let (provider_operation, published) = match sent {
            Sent::Applied { provider_operation } => {
                record.disposition = Some(Disposition::Applied);
                (
                    provider_operation.clone(),
                    Published::Applied { provider_operation },
                )
            }
            Sent::NotApplied => {
                record.disposition = Some(Disposition::NotApplied);
                (None, Published::NotApplied)
            }
            Sent::Unconfirmed { provider_operation } => {
                (provider_operation, Published::Unconfirmed)
            }
        };
        record.provider_operation = provider_operation;
        if record.disposition.is_some() {
            ledger.settled.push(record);
        } else {
            ledger.pending.push(record);
        }
        match locked.save(&ledger) {
            Ok(()) => Ok(published),
            // The synced intent is still pending, so the task stays held
            // until reconciliation establishes the outcome again.
            Err(_) => Ok(Published::Unconfirmed),
        }
    }

    /// Looks up every pending write of the task at the forge and records
    /// each one whose disposition is now established. A lookup that finds
    /// nothing leaves the write pending.
    ///
    /// # Errors
    ///
    /// [`PublisherError::Unavailable`] when the ledger cannot be used.
    pub fn reconcile(&self, task: &IssueRef) -> Result<Reconciled, PublisherError> {
        let locked = Locked::acquire(&self.ledger, task)?;
        let mut ledger = locked.load()?;
        let mut settled = 0;
        let mut remaining = Vec::new();
        for mut effect in std::mem::take(&mut ledger.pending) {
            match self.forge.reconcile(&effect) {
                Lookup::Applied { provider_operation } => {
                    if provider_operation.is_some() {
                        effect.provider_operation = provider_operation;
                    }
                    effect.disposition = Some(Disposition::Applied);
                }
                Lookup::Excluded => effect.disposition = Some(Disposition::NotApplied),
                Lookup::Unknown => {
                    remaining.push(effect);
                    continue;
                }
            }
            ledger.settled.push(effect);
            settled += 1;
        }
        ledger.pending = remaining;
        if settled > 0 {
            locked.save(&ledger)?;
        }
        Ok(Reconciled {
            settled,
            remaining: ledger.pending.len(),
        })
    }

    fn admit(
        &self,
        request: &ProtectedRequest,
        watch: &ClaimWatch<'_>,
    ) -> Result<(Locked, TaskLedger), PublisherError> {
        if watch.issue() != request.task {
            return Err(PublisherError::InvalidRequest);
        }
        let locked = Locked::acquire(&self.ledger, &request.task)?;
        let ledger = locked.load()?;
        settled_holder(&ledger, Some(&request.acquisition))?;
        Ok((locked, ledger))
    }
}

/// Requires no pending write, then the exact holder.
fn settled_holder(
    ledger: &TaskLedger,
    holder: Option<&AcquisitionId>,
) -> Result<(), PublisherError> {
    if !ledger.pending.is_empty() {
        Err(PublisherError::ReconciliationRequired)
    } else if ledger.holder.as_ref() == holder {
        Ok(())
    } else {
        Err(PublisherError::Stale)
    }
}

fn valid_target(target: &str) -> bool {
    !target.is_empty() && target.len() <= MAX_TARGET_BYTES && !target.chars().any(char::is_control)
}

/// Reads one task's ledger without taking its guard, for inspection. The
/// ledger is replaced atomically, so a read sees one complete version.
///
/// # Errors
///
/// [`PublisherError::Unavailable`] when the ledger cannot be read or parsed.
pub fn inspect(ledger: &Path, task: &IssueRef) -> Result<TaskLedger, PublisherError> {
    load(&Files::new(ledger, task), task)
}

const MAX_LEDGER_BYTES: u64 = 1 << 20;
const MAX_TARGET_BYTES: usize = 256;

struct Files {
    directory: PathBuf,
    record: PathBuf,
    temporary: PathBuf,
    guard: PathBuf,
}

impl Files {
    fn new(directory: &Path, task: &IssueRef) -> Self {
        let name = sha256::hex(crate::task_lease::key(task).as_bytes());
        Self {
            directory: directory.to_path_buf(),
            record: directory.join(format!("{name}.json")),
            temporary: directory.join(format!("{name}.json.next")),
            guard: directory.join(format!("{name}.guard")),
        }
    }
}

/// One task's guard, held. Dropping it unlocks the guard file before closing
/// it, so a descriptor a forked child still holds cannot keep the task
/// locked (flyingrobots/taskalisk#382).
struct Locked {
    files: Files,
    task: IssueRef,
    guard: File,
}

impl Locked {
    fn acquire(directory: &Path, task: &IssueRef) -> Result<Self, PublisherError> {
        let files = Files::new(directory, task);
        let guard = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&files.guard)
            .map_err(|_| PublisherError::Unavailable)?;
        let metadata =
            fs::symlink_metadata(&files.guard).map_err(|_| PublisherError::Unavailable)?;
        if !metadata.is_file() {
            return Err(PublisherError::Unavailable);
        }
        guard.lock().map_err(|_| PublisherError::Unavailable)?;
        Ok(Self {
            files,
            task: task.clone(),
            guard,
        })
    }

    fn load(&self) -> Result<TaskLedger, PublisherError> {
        load(&self.files, &self.task)
    }

    /// Replaces the record atomically and syncs it and its directory.
    fn save(&self, ledger: &TaskLedger) -> Result<(), PublisherError> {
        let mut encoded = serde_json::to_vec(ledger).map_err(|_| PublisherError::Unavailable)?;
        encoded.push(b'\n');
        if encoded.len() as u64 > MAX_LEDGER_BYTES {
            return Err(PublisherError::Unavailable);
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.files.temporary)
            .map_err(|_| PublisherError::Unavailable)?;
        file.write_all(&encoded)
            .and_then(|()| file.sync_all())
            .and_then(|()| fs::rename(&self.files.temporary, &self.files.record))
            .and_then(|()| File::open(&self.files.directory)?.sync_all())
            .map_err(|_| PublisherError::Unavailable)
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        // A failed unlock leaves the close to release the lock.
        let _ = self.guard.unlock();
    }
}

fn load(files: &Files, task: &IssueRef) -> Result<TaskLedger, PublisherError> {
    match fs::symlink_metadata(&files.record) {
        Ok(metadata) if metadata.is_file() => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(TaskLedger {
                format: LEDGER_FORMAT.to_owned(),
                task: task.to_string(),
                ..TaskLedger::default()
            });
        }
        _ => return Err(PublisherError::Unavailable),
    }
    let mut bytes = Vec::new();
    File::open(&files.record)
        .and_then(|file| file.take(MAX_LEDGER_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| PublisherError::Unavailable)?;
    if bytes.len() as u64 > MAX_LEDGER_BYTES {
        return Err(PublisherError::Unavailable);
    }
    let text = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| text.strip_suffix('\n'))
        .ok_or(PublisherError::Unavailable)?;
    let parsed = issue_dag_bundle::parse_strict_json(text, "publisher ledger")
        .map_err(|_| PublisherError::Unavailable)?;
    let ledger: TaskLedger =
        serde_json::from_value(parsed).map_err(|_| PublisherError::Unavailable)?;
    if ledger.format != LEDGER_FORMAT || ledger.task != task.to_string() {
        return Err(PublisherError::Unavailable);
    }
    Ok(ledger)
}

fn private_directory(path: &Path) -> Result<(), PublisherError> {
    use std::os::unix::fs::DirBuilderExt;

    match fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            match fs::symlink_metadata(path) {
                Ok(metadata) if metadata.is_dir() => Ok(()),
                _ => Err(PublisherError::Unavailable),
            }
        }
        Err(_) => Err(PublisherError::Unavailable),
    }
}
