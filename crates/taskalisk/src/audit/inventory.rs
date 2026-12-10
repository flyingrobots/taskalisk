//! Establish issue identities and authorize each body read before decoding it.
use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{
    Admission, Forge, IssueRef, IssueState, Judgement, Lookup, Observed, Parameters, Repo,
    TaskType, admit,
};
use issue_dag_gh::{GhForge, LifecycleIssue, LifecyclePull};

pub struct Task {
    pub kind: TaskType,
    pub closed: bool,
    pub reason: Option<String>,
}

pub struct Inventory {
    pub invalid: Vec<IssueRef>,
    pub default_branch: String,
    pub default_tip: String,
    pub history: BTreeMap<IssueRef, LifecycleIssue>,
    pub tasks: BTreeMap<IssueRef, Task>,
}

fn observed<T>(slot: Lookup<T>) -> Result<T, String> {
    match slot.map_err(|e| e.to_string())? {
        Observed::Value(value) => Ok(value),
        Observed::Unavailable(reason) => Err(reason),
    }
}

fn read_history(forge: &GhForge) -> Result<Inventory, String> {
    let mut history = BTreeMap::new();
    let mut cursor = None;
    let mut cursors = BTreeSet::new();
    let mut base = None;
    loop {
        let page = forge
            .lifecycle_issue_page(cursor.as_deref())
            .map_err(|e| e.to_string())?;
        let pinned =
            base.get_or_insert_with(|| (page.default_branch.clone(), page.default_tip.clone()));
        if *pinned != (page.default_branch, page.default_tip) {
            return Err("default branch advanced while reading issue inventory".into());
        }
        for row in page.issues {
            if history.insert(row.id.clone(), row).is_some() {
                return Err("issue listed twice across history pages".into());
            }
        }
        let Some(next) = page.next else {
            break;
        };
        if !cursors.insert(next.clone()) || cursors.len() >= 200 {
            return Err("repeated cursor or issue history page bound reached".into());
        }
        cursor = Some(next);
    }
    let (default_branch, default_tip) = base.ok_or("issue inventory returned no page")?;
    Ok(Inventory {
        invalid: Vec::new(),
        default_branch,
        default_tip,
        history,
        tasks: BTreeMap::new(),
    })
}

pub fn read(
    forge: &GhForge,
    parameters: &Parameters,
    pulls: &[LifecyclePull],
) -> Result<Inventory, String> {
    let mut inventory = read_history(forge)?;
    let mut admission = Admission::new(
        forge,
        &parameters.read_scope,
        &parameters.trust.logins,
        parameters.trust.codeowners,
    );
    let mut ids: BTreeSet<_> = inventory.history.keys().cloned().collect();
    ids.extend(
        pulls
            .iter()
            .flat_map(|row| &row.pull.closes)
            .filter(|id| parameters.read_scope.contains(&Repo::of(id)))
            .cloned(),
    );
    let ids: Vec<_> = ids.into_iter().collect();
    forge.prepare_issues(&ids);
    let mut issues = BTreeMap::new();
    for id in ids {
        let issue = observed(forge.issue(&id))?;
        if issue.pull_request || id != issue.address {
            continue;
        }
        let repo = Repo::of(&id);
        if admission
            .trusted(
                issue.author.as_ref(),
                &repo,
                issue.author_association.as_deref(),
            )
            .map_err(|e| format!("admission unavailable for {id}: {e:?}"))?
        {
            issues.insert(id, issue);
        }
    }
    forge.prepare_bodies(&issues.keys().cloned().collect::<Vec<_>>());
    for (id, issue) in issues {
        let body = observed(forge.body(&id))?;
        if !admission
            .editors_trusted(issue.author.as_ref(), &body, &Repo::of(&id))
            .map_err(|e| format!("editor admission unavailable for {id}: {e:?}"))?
        {
            continue;
        }
        match admit(&body.text, Some(&id)) {
            Judgement::Valid { record, .. } => {
                if let Some(kind) = record.task_type {
                    let closed = issue.state == IssueState::Closed;
                    if inventory
                        .history
                        .get(&id)
                        .is_some_and(|row| row.closed_at.is_some() != closed)
                    {
                        return Err(format!("issue state changed during audit: {id}"));
                    }
                    inventory.tasks.insert(
                        id,
                        Task {
                            kind,
                            closed,
                            reason: issue.state_reason,
                        },
                    );
                }
            }
            Judgement::NoDocument => {}
            Judgement::Invalid(_) => inventory.invalid.push(id),
        }
    }
    Ok(inventory)
}
