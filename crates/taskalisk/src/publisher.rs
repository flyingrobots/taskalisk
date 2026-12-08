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

use std::path::{Path, PathBuf};

use issue_dag_core::IssueRef;
use serde::{Deserialize, Serialize};

use crate::claim_authority::{AcquisitionId, OperationId};
use crate::claim_watch::{ClaimWatch, StopReason, Supervised};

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
    /// [`PublisherError::Unavailable`] when the directory cannot be used.
    pub fn open(ledger: &Path, forge: F) -> Result<Self, PublisherError> {
        let _ = (ledger, forge);
        Err(PublisherError::Unavailable)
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
        let _ = (task, from, to, &self.ledger);
        Err(PublisherError::Unavailable)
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
        let _ = (task, acquisition);
        Err(PublisherError::Unavailable)
    }

    /// Runs one protected setup step, such as creating the worktree.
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
        let _ = (request, watch, op);
        Err(PublisherError::Unavailable)
    }

    /// Launches the worker under the watch. The worker receives only the
    /// cancellation test, never a credential.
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
        let _ = (request, watch, run);
        Err(PublisherError::Unavailable)
    }

    /// Admits, records and sends one protected write.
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
        let _ = (request, watch, publication);
        Err(PublisherError::Unavailable)
    }

    /// Looks up every pending write of the task at the forge and records
    /// each one whose disposition is now established.
    ///
    /// # Errors
    ///
    /// [`PublisherError::Unavailable`] when the ledger cannot be used.
    pub fn reconcile(&self, task: &IssueRef) -> Result<Reconciled, PublisherError> {
        let _ = task;
        Err(PublisherError::Unavailable)
    }
}

/// Reads one task's ledger without taking its guard, for inspection. The
/// ledger is replaced atomically, so a read sees one complete version.
///
/// # Errors
///
/// [`PublisherError::Unavailable`] when the ledger cannot be read or parsed.
pub fn inspect(ledger: &Path, task: &IssueRef) -> Result<TaskLedger, PublisherError> {
    let _ = (ledger, task);
    Err(PublisherError::Unavailable)
}
