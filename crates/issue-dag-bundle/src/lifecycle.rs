//! Strict retained observations for the lifecycle planning profile.
use crate::{Read, exact, fail, list, text};
use issue_dag_core::lifecycle_audit::{LocalWork, WorkBranch};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn sha(value: &Value, at: &str) -> Read<String> {
    let s = text(value, at)?;
    if s.len() != 40
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return fail(at, "expected full lowercase Git SHA");
    }
    Ok(s.to_owned())
}

pub fn load(v: &Value, at: &str) -> Read<LocalWork> {
    let row = exact(v, at, &["default_branch", "base", "branches"], &[])?;
    let mut names = BTreeSet::new();
    let mut branches = Vec::new();
    for item in list(&row["branches"], at)? {
        let record = exact(item, at, &["name", "head", "ahead", "behind"], &[])?;
        let name = text(&record["name"], at)?.to_owned();
        if name.is_empty() || !names.insert(name.clone()) {
            return fail(at, "empty or duplicated branch name");
        }
        let count = |key: &str| {
            record[key].as_u64().ok_or_else(|| crate::BundleError {
                at: at.into(),
                problem: format!("invalid {key} count"),
            })
        };
        branches.push(WorkBranch {
            name,
            head: sha(&record["head"], at)?,
            ahead: count("ahead")?,
            behind: count("behind")?,
        });
    }
    Ok(LocalWork {
        default_branch: text(&row["default_branch"], at)?.to_owned(),
        base: sha(&row["base"], at)?,
        branches,
    })
}

pub fn dump(work: &LocalWork) -> Value {
    json!({"base": work.base,"default_branch":work.default_branch,"branches":work.branches.iter().map(|b|json!({"name":b.name,"head":b.head,"ahead":b.ahead,"behind":b.behind})).collect::<Vec<_>>()})
}
