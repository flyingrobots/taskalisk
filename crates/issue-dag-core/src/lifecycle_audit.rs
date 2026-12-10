//! Read-only lifecycle findings for tasks, branches and pull requests.

use crate::{Checkout, Worktree};

/// How an operator should treat local state belonging to a closed task.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Cleanup {
    /// The checkout is clean, unprotected and its work is accounted for.
    Removable,
    /// At least one removal condition failed or could not be observed.
    NeedsAttention,
}

/// Classify a worktree already associated with a closed task.
///
/// The caller checks the observed head's reachability against an authorized remote
/// revision, or verifies merge evidence covering that exact head.
#[must_use]
pub fn classify_closed_worktree(
    tree: &Worktree,
    main_worktree: bool,
    accounted_for_head: Option<bool>,
) -> Cleanup {
    if !main_worktree
        && tree.path_exists
        && !tree.locked
        && !tree.prunable
        && tree.head.is_some()
        && matches!(tree.checkout, Checkout::Branch(_))
        && tree.dirty == Some(false)
        && accounted_for_head == Some(true)
    {
        Cleanup::Removable
    } else {
        Cleanup::NeedsAttention
    }
}

/// The L2 finding for a branch known to belong to an open task.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum BranchVisibility {
    /// There is no outgoing work, or a trusted open PR covers it.
    Clear,
    /// The inventory confirms that work lacks its required PR.
    MissingPullRequest,
    /// An unavailable inventory prevents dispatch while work is present.
    InventoryUnavailable,
}

/// The only lifecycle finding that withholds a task from dispatch.
#[must_use]
pub const fn branch_visibility(
    ahead: u64,
    linked_open_pr: &crate::Observed<bool>,
) -> BranchVisibility {
    match (ahead, linked_open_pr) {
        (0, _) | (_, crate::Observed::Value(true)) => BranchVisibility::Clear,
        (_, crate::Observed::Value(false)) => BranchVisibility::MissingPullRequest,
        (_, crate::Observed::Unavailable(_)) => BranchVisibility::InventoryUnavailable,
    }
}

/// Whether a completed task has the evidence its type admits under ADR
/// 0001, decision 7.
///
/// Both inputs refer to facts with verified source,
/// association and author. Unavailable observations retain their reason.
#[must_use]
pub fn completion_evidence(
    kind: crate::TaskType,
    trusted_closing_merge: &crate::Observed<bool>,
    trusted_closing_record: &crate::Observed<bool>,
) -> crate::Observed<bool> {
    use crate::{Observed, TaskType};
    match kind {
        TaskType::Feature | TaskType::Bug | TaskType::Task => trusted_closing_merge.clone(),
        TaskType::Decision | TaskType::Research | TaskType::Investigation | TaskType::Spike => {
            match (trusted_closing_merge, trusted_closing_record) {
                (Observed::Value(true), _) | (_, Observed::Value(true)) => Observed::Value(true),
                (Observed::Unavailable(reason), _) => Observed::Unavailable(reason.clone()),
                (Observed::Value(false), record) => record.clone(),
            }
        }
    }
}
