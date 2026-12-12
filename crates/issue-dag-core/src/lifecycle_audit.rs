//! Read-only lifecycle findings for tasks, branches and pull requests.

use crate::{Checkout, IssueRef, Repo, Worktree};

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

/// A local branch at its exact observed revision.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct WorkBranch {
    /// Name under refs/heads.
    pub name: String,
    /// Full SHA of the observed branch.
    pub head: String,
    /// Commits only on this branch.
    pub ahead: u64,
    /// Commits only on the base.
    pub behind: u64,
}

/// Local branch observations retained when a profile uses them for dispatch.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct LocalWork {
    /// The forge's default branch at read time.
    pub default_branch: String,
    /// The default branch's observed tip.
    pub base: String,
    /// Local branches compared with the pinned base.
    pub branches: Vec<WorkBranch>,
}

/// The observations that withhold an open task from new dispatch.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DispatchHold {
    /// The pinned base.
    pub base: String,
    /// The branch whose commits establish local work.
    pub branch: WorkBranch,
    /// An inventory could not be read. A missing PR is unconfirmed in that case.
    pub inventory_unavailable: Option<String>,
}

/// Numbered task branches use a leading issue number following their namespace.
/// A PR at the exact tip also binds less conventional branch names.
#[must_use]
pub fn named_task(home: &Repo, branch: &str) -> Option<IssueRef> {
    let (namespace, tail) = branch.split_once('/')?;
    if !matches!(
        namespace,
        "task"
            | "feature"
            | "fix"
            | "feat"
            | "test"
            | "docs"
            | "chore"
            | "refactor"
            | "decision"
            | "proof"
            | "ci"
    ) {
        return None;
    }
    let number = tail.split_once('-').map_or(tail, |(n, _)| n);
    IssueRef::parse(&format!("{home}#{number}"))
}

/// Apply visibility findings only to admitted open tasks.
pub(crate) fn apply(
    graph: &mut crate::Graph,
    home: &Repo,
    local: LocalWork,
    unavailable: &[String],
) {
    for branch in local.branches {
        let Some(id) = named_task(home, &branch.name) else {
            continue;
        };
        let Some(node) = graph.nodes.get(&id) else {
            continue;
        };
        if node.complete
            || node.opaque
            || node.untrusted
            || node.task_type.is_none()
            || branch.name == local.default_branch
        {
            continue;
        }
        let missing = unavailable
            .first()
            .cloned()
            .filter(|_| node.pull_requests.is_empty());
        let linked = missing.clone().map_or(
            crate::Observed::Value(!node.pull_requests.is_empty()),
            crate::Observed::Unavailable,
        );
        if branch_visibility(branch.ahead, &linked) != BranchVisibility::Clear {
            graph
                .lifecycle_holds
                .entry(id)
                .or_default()
                .push(DispatchHold {
                    base: local.base.clone(),
                    branch,
                    inventory_unavailable: missing,
                });
        }
    }
}
