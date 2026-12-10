use issue_dag_core::lifecycle_audit::{Cleanup, classify_closed_worktree};
use issue_dag_core::{Checkout, Worktree};

fn linked() -> Worktree {
    Worktree {
        path: "linked".into(),
        path_exists: true,
        head: Some("123".into()),
        checkout: Checkout::Branch("task/33-audit".into()),
        locked: false,
        prunable: false,
        dirty: Some(false),
    }
}

#[test]
fn cleanup_requires_an_accounted_for_tip_and_a_clean_linked_checkout() {
    let mut tree = linked();
    assert_eq!(
        classify_closed_worktree(&tree, false, Some(true)),
        Cleanup::Removable
    );
    assert_eq!(
        classify_closed_worktree(&tree, true, Some(true)),
        Cleanup::NeedsAttention
    );
    for ancestry in [None, Some(false)] {
        assert_eq!(
            classify_closed_worktree(&tree, false, ancestry),
            Cleanup::NeedsAttention
        );
    }
    for dirty in [None, Some(true)] {
        tree.dirty = dirty;
        assert_eq!(
            classify_closed_worktree(&tree, false, Some(true)),
            Cleanup::NeedsAttention
        );
    }
}

#[test]
fn abnormal_worktrees_always_need_attention() {
    for tree in [
        Worktree {
            locked: true,
            ..linked()
        },
        Worktree {
            prunable: true,
            ..linked()
        },
        Worktree {
            head: None,
            ..linked()
        },
        Worktree {
            path_exists: false,
            ..linked()
        },
        Worktree {
            checkout: Checkout::Detached,
            ..linked()
        },
        Worktree {
            checkout: Checkout::Bare,
            ..linked()
        },
    ] {
        assert_eq!(
            classify_closed_worktree(&tree, false, Some(true)),
            Cleanup::NeedsAttention
        );
    }
}

#[test]
fn completion_evidence_tracks_delivery_and_record_types() {
    use issue_dag_core::lifecycle_audit::completion_evidence;
    use issue_dag_core::{Observed, TaskType::*};
    let yes = Observed::Value(true);
    let no = Observed::Value(false);
    let missing = Observed::Unavailable("closing history unavailable".into());
    for kind in [Feature, Bug, Task, Decision, Research, Investigation, Spike] {
        assert_eq!(completion_evidence(kind, &yes, &missing), yes);
        assert_eq!(completion_evidence(kind, &no, &no), no);
        assert_eq!(completion_evidence(kind, &missing, &no), missing);
    }
    for kind in [Feature, Bug, Task] {
        assert_eq!(completion_evidence(kind, &no, &yes), no);
        assert_eq!(completion_evidence(kind, &missing, &yes), missing);
    }
    for kind in [Decision, Research, Investigation, Spike] {
        assert_eq!(completion_evidence(kind, &no, &yes), yes);
        assert_eq!(completion_evidence(kind, &missing, &yes), yes);
        assert_eq!(completion_evidence(kind, &no, &missing), missing);
    }
}

#[test]
fn branch_visibility_distinguishes_absent_and_unavailable_prs() {
    use issue_dag_core::Observed::{Unavailable, Value};
    use issue_dag_core::lifecycle_audit::{BranchVisibility, branch_visibility};
    let missing = Unavailable("open PR query failed".into());
    for prs in [&Value(true), &Value(false), &missing] {
        assert_eq!(branch_visibility(0, prs), BranchVisibility::Clear);
    }
    assert_eq!(branch_visibility(1, &Value(true)), BranchVisibility::Clear);
    assert_eq!(
        branch_visibility(1, &Value(false)),
        BranchVisibility::MissingPullRequest
    );
    assert_eq!(
        branch_visibility(1, &missing),
        BranchVisibility::InventoryUnavailable
    );
}
