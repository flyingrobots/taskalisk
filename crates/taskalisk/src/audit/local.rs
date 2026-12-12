//! Associate local work with tasks and compare exact tips to the observed default branch.
use super::{finding, inventory::Inventory};
use issue_dag_core::lifecycle_audit::{
    BranchVisibility, Cleanup, branch_visibility, classify_closed_worktree,
};
use issue_dag_core::{BranchScope, Checkout, IssueRef, LocalRepository, Observed, Repo, Worktree};
use issue_dag_gh::LifecyclePull;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn value<T>(observed: Observed<T>) -> Result<T, String> {
    match observed {
        Observed::Value(v) => Ok(v),
        Observed::Unavailable(e) => Err(e),
    }
}

fn worktree_finding(
    home: &Repo,
    id: &IssueRef,
    tree: &Worktree,
    main: bool,
    accounted: bool,
    base: &str,
) -> Value {
    let class = classify_closed_worktree(tree, main, Some(accounted));
    finding(
        home,
        "L4",
        &id.to_string(),
        match class {
            Cleanup::Removable => "removable",
            Cleanup::NeedsAttention => "needs_attention",
        },
        &json!({"object":"worktree","path":tree.path,"head":tree.head,"base":base,"dirty":tree.dirty,"locked":tree.locked,"exists":tree.path_exists,"prunable":tree.prunable,"main":main,"work_accounted_for":accounted}),
    )
}

fn task_associations(
    home: &Repo,
    inv: &Inventory,
    pulls: &[LifecyclePull],
    branch: &issue_dag_core::Branch,
) -> BTreeSet<IssueRef> {
    let mut ids = BTreeSet::new();
    for row in pulls
        .iter()
        .filter(|row| row.head_ref == branch.name && row.head_oid == branch.head)
    {
        ids.extend(
            row.pull
                .closes
                .iter()
                .filter(|id| inv.tasks.contains_key(*id))
                .cloned(),
        );
    }
    if let Some(id) = issue_dag_core::lifecycle_audit::named_task(home, &branch.name)
        .filter(|id| inv.tasks.contains_key(id))
    {
        ids.insert(id);
    }
    ids
}

pub fn findings(
    home: &Repo,
    inv: &Inventory,
    pulls: &[LifecyclePull],
    local: &impl LocalRepository,
) -> Result<Vec<Value>, String> {
    let mut result = Vec::new();
    let branches = value(local.branches())?;
    let trees = value(local.worktrees())?;
    let mut associated = BTreeMap::<String, BTreeSet<IssueRef>>::new();
    for branch in branches
        .iter()
        .filter(|b| b.scope == BranchScope::Local && b.name != inv.default_branch)
    {
        let counts = value(local.ahead_behind(&branch.head, &inv.default_tip))?;
        let ids = task_associations(home, inv, pulls, branch);
        let base = json!({"object":"branch","branch":branch.name,"head":branch.head,"base":inv.default_tip,"ahead":counts.ahead,"behind":counts.behind});
        if ids.is_empty() && counts.ahead > 0 {
            result.push(finding(home, "L1", &branch.name, "violation", &base));
        }
        for id in &ids {
            let task = &inv.tasks[id];
            if task.closed {
                let accounted = counts.ahead == 0
                    || pulls.iter().any(|row| {
                        row.merged_at.is_some()
                            && row.head_oid == branch.head
                            && row.pull.closes.contains(id)
                    });
                let mut checked_out = false;
                for (index, tree) in trees.iter().enumerate() {
                    if tree.checkout != Checkout::Branch(branch.name.clone()) {
                        continue;
                    }
                    checked_out = true;
                    result.push(worktree_finding(
                        home,
                        id,
                        tree,
                        index == 0,
                        accounted && tree.head.as_ref() == Some(&branch.head),
                        &inv.default_tip,
                    ));
                }
                let mut evidence = base.clone();
                evidence["work_accounted_for"] = json!(accounted);
                evidence["checked_out"] = json!(checked_out);
                result.push(finding(
                    home,
                    "L4",
                    &id.to_string(),
                    if accounted && !checked_out {
                        "removable"
                    } else {
                        "needs_attention"
                    },
                    &evidence,
                ));
            } else {
                let linked = pulls
                    .iter()
                    .any(|row| row.merged_at.is_none() && row.pull.closes.contains(id));
                if branch_visibility(counts.ahead, &Observed::Value(linked))
                    == BranchVisibility::MissingPullRequest
                {
                    result.push(finding(home, "L2", &id.to_string(), "violation", &base));
                }
            }
        }
        associated
            .entry(branch.head.clone())
            .or_default()
            .extend(ids);
    }
    for (index, tree) in trees
        .iter()
        .enumerate()
        .filter(|(_, tree)| tree.checkout == Checkout::Detached)
    {
        let Some(head) = tree.head.as_ref() else {
            continue;
        };
        let counts = value(local.ahead_behind(head, &inv.default_tip))?;
        let ids: BTreeSet<_> = pulls
            .iter()
            .filter(|row| &row.head_oid == head)
            .flat_map(|row| &row.pull.closes)
            .chain(associated.get(head).into_iter().flatten())
            .filter(|id| inv.tasks.contains_key(*id))
            .collect();
        if ids.is_empty() && counts.ahead > 0 {
            result.push(finding(home,"L1",&tree.path,"violation",&json!({"object":"worktree","head":head,"base":inv.default_tip,"ahead":counts.ahead})));
        }
        for id in ids.into_iter().filter(|id| inv.tasks[*id].closed) {
            result.push(worktree_finding(
                home,
                id,
                tree,
                index == 0,
                counts.ahead == 0,
                &inv.default_tip,
            ));
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::super::inventory::Task;
    use super::*;
    use issue_dag_core::Observed::Value as Read;
    use issue_dag_core::{AheadBehind, Branch, IssueRef, PullRequest, TaskType};

    struct Local;
    impl LocalRepository for Local {
        fn branch_names(&self) -> Observed<Vec<String>> {
            Read(vec!["task/33-work".into()])
        }
        fn branches(&self) -> Observed<Vec<Branch>> {
            Read(vec![Branch {
                scope: BranchScope::Local,
                name: "task/33-work".into(),
                head: "new".into(),
                tip_subject: String::new(),
            }])
        }
        fn worktrees(&self) -> Observed<Vec<Worktree>> {
            Read(vec![])
        }
        fn ahead_behind(&self, revision: &str, base: &str) -> Observed<AheadBehind> {
            assert_eq!((revision, base), ("new", "base"));
            Read(AheadBehind {
                ahead: 2,
                behind: 1,
            })
        }
    }

    #[test]
    fn open_task_branch_without_a_pull_is_held_and_an_admitted_draft_clears_it() {
        let home = Repo::parse("o/r").unwrap();
        let id = IssueRef::parse("o/r#33").unwrap();
        let mut inv = Inventory {
            default_branch: "main".into(),
            default_tip: "base".into(),
            history: BTreeMap::new(),
            tasks: BTreeMap::from([(
                id.clone(),
                Task {
                    kind: TaskType::Task,
                    closed: false,
                    reason: None,
                },
            )]),
            invalid: Vec::new(),
        };
        let got = findings(&home, &inv, &[], &Local).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0]["rule"], "L2");
        assert_eq!(got[0]["withhold_dispatch"], true);
        assert_eq!(got[0]["evidence"]["ahead"], 2);
        let pull = LifecyclePull {
            pull: PullRequest {
                number: 44,
                repository: home.clone(),
                head_repository: Some(home.clone()),
                cross_repository: Some(false),
                author: None,
                draft: Read(true),
                closes: vec![id],
            },
            head_ref: "task/33-work".into(),
            head_oid: "new".into(),
            merged_at: None,
        };
        assert_eq!(
            findings(&home, &inv, &[pull], &Local).unwrap(),
            Vec::<Value>::new()
        );
        inv.tasks.clear();
        let got = findings(&home, &inv, &[], &Local).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0]["rule"], "L1");
        assert_eq!(got[0]["withhold_dispatch"], false);
    }

    #[test]
    fn a_closed_task_branch_tip_on_main_is_removable_and_a_dirty_worktree_needs_attention() {
        let home = Repo::parse("o/r").unwrap();
        let id = IssueRef::parse("o/r#33").unwrap();
        let removable = worktree_finding(
            &home,
            &id,
            &Worktree {
                path: "linked".into(),
                path_exists: true,
                head: Some("base".into()),
                checkout: Checkout::Branch("task/33-work".into()),
                locked: false,
                prunable: false,
                dirty: Some(false),
            },
            false,
            true,
            "base",
        );
        assert_eq!(removable["rule"], "L4");
        assert_eq!(removable["classification"], "removable");
        let attention = worktree_finding(
            &home,
            &id,
            &Worktree {
                path: "linked".into(),
                path_exists: true,
                head: Some("base".into()),
                checkout: Checkout::Branch("task/33-work".into()),
                locked: false,
                prunable: false,
                dirty: Some(true),
            },
            false,
            true,
            "base",
        );
        assert_eq!(attention["classification"], "needs_attention");
    }
}
