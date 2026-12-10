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
