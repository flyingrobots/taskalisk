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

/// Classify a worktree already associated with a closed task. The caller
/// checks the observed head's reachability against an authorized remote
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
