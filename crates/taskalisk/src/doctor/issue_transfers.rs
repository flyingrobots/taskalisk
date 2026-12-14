//! Preview individual address changes using only lookups visited by doctor.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{
    Bundle, Discovered, FormatVersion, Issue, IssueRef, IssueState, Observed, Outcome, Parse,
    PlanningProfile, Repo, Slot, Value as Field, decode, parse,
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{human::hs, parley};

pub(super) const RESULT: (&str, &str) = ("taskalisk.doctor.issue_transfers", "1.0.0");

type Visits<'a> = BTreeMap<&'a IssueRef, &'a Issue>;
type Transfers<'a> = BTreeMap<&'a IssueRef, Result<&'a IssueRef, Unresolved>>;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Unresolved {
    OutOfScope,
    AmbiguousDestination,
    UntrustedDestination,
    Unwitnessed,
    AddressConflict,
}

/// D3 visits can have unused slots in a supplied bundle. Never consult them.
fn visits<'a>(bundle: &'a Bundle, discovered: &'a Discovered) -> Visits<'a> {
    discovered
        .visit_order
        .iter()
        .filter(|source| bundle.parameters.read_scope.contains(&Repo::of(source)))
        .filter_map(|source| match bundle.observations.issues.get(source)? {
            Observed::Value(issue) => Some((source, issue)),
            Observed::Unavailable(_) => None,
        })
        .collect()
}

/// Mirror the planner's inventory selection. Extra slots in a replay
/// bundle must not change a preview for a profile that never read them.
fn pull_addresses(
    visited: &Visits<'_>,
    bundle: &Bundle,
    discovered: &Discovered,
    profile: PlanningProfile,
) -> BTreeSet<(Repo, u64)> {
    let home = &bundle.parameters.home;
    let observations = &bundle.observations;
    let mut repositories = BTreeSet::from([home.clone()]);
    if profile.reads_repository_pulls() {
        for (&source, &issue) in visited {
            if issue.address != *source
                || issue.pull_request
                || issue.state != IssueState::Open
                || discovered.untrusted_issue_reasons.contains_key(source)
            {
                continue;
            }
            if let Some(Observed::Value(body)) = observations.bodies.get(source)
                && let Parse::Block(block) = parse(&body.text)
                && let Slot::One(Field::String(kind)) = block.slot(".kind")
                && kind == "task"
            {
                repositories.insert(Repo::of(source));
            }
        }
    }
    let mut addresses = BTreeSet::new();
    for repo in repositories {
        let inventory = if &repo == home {
            observations.home_open_pull_requests.as_ref()
        } else {
            observations.repository_open_pull_requests.get(&repo)
        };
        if let Some(Observed::Value(pulls)) = inventory {
            for pull in pulls {
                addresses.insert((repo.clone(), pull.number));
            }
        }
    }
    addresses
}

/// Only a non-PR lookup returning another address witnesses a transfer (D5).
/// Reject both legs of chains and every source of a shared destination.
fn witnesses<'a>(
    visited: &Visits<'a>,
    bundle: &Bundle,
    discovered: &Discovered,
    pulls: &BTreeSet<(Repo, u64)>,
) -> Transfers<'a> {
    let mut destinations = BTreeSet::new();
    let mut shared = BTreeSet::new();
    let mut redirects = Vec::new();
    for (&source, &issue) in visited {
        if *source == issue.address {
            continue;
        }
        // A PR cannot support a rewrite, but it can contradict one.
        if !issue.pull_request {
            redirects.push((source, &issue.address));
        }
        if !destinations.insert(&issue.address) {
            shared.insert(&issue.address);
        }
    }
    let scope = &bundle.parameters.read_scope;
    redirects
        .into_iter()
        .map(|(source, destination)| {
            let resolution = if !scope.contains(&Repo::of(destination)) {
                Err(Unresolved::OutOfScope)
            } else if shared.contains(destination)
                || [source, destination]
                    .iter()
                    .any(|id| pulls.contains(&(Repo::of(id), u64::from(id.number()))))
                || destinations.contains(source)
                || visited
                    .get(destination)
                    .is_some_and(|target| target.pull_request || target.address != *destination)
            {
                Err(Unresolved::AmbiguousDestination)
            } else if discovered.untrusted_issue_reasons.contains_key(destination) {
                Err(Unresolved::UntrustedDestination)
            } else {
                Ok(destination)
            };
            (source, resolution)
        })
        .collect()
}

#[derive(Default)]
struct Preview {
    groups: BTreeMap<(IssueRef, IssueRef), Vec<Value>>,
    unresolved: Vec<Value>,
}

impl Preview {
    fn document(
        &mut self,
        subject: &IssueRef,
        body: &str,
        latest: FormatVersion,
        transfers: &Transfers<'_>,
        discovered: &Discovered,
    ) {
        let Parse::Block(block) = parse(body) else {
            return;
        };
        // Check the declared format independently of X1, so a stale self ID
        // can be compared to a witnessed destination. Keep the written case.
        let (validation, Some(record)) = decode(&block, None) else {
            return;
        };
        if !validation.violations.is_empty() || !latest.admitted().contains(&record.version()) {
            return;
        }
        if record.id != *subject
            && let Some(Field::String(original)) = block.value(".id")
        {
            let resolution = match transfers.get(&record.id) {
                Some(Ok(destination))
                    if *destination != subject
                        || [&record.children, &record.blocked_by]
                            .into_iter()
                            .flatten()
                            .any(|refs| refs.contains(subject)) =>
                {
                    Err(Unresolved::AddressConflict)
                }
                Some(&result) => result,
                None => Err(Unresolved::Unwitnessed),
            };
            self.location(subject, ".id", original, &record.id, resolution);
        }
        for (field, references) in [
            (".children", record.children),
            (".blocked_by", record.blocked_by),
        ] {
            let (Some(Field::List(originals)), Some(references)) = (block.value(field), references)
            else {
                continue;
            };
            let existing: BTreeSet<_> = references.iter().collect();
            for (original, source) in originals.iter().zip(&references) {
                let resolution = match transfers.get(source) {
                    Some(Ok(destination))
                        if *destination == subject
                            || **destination == record.id
                            || (field == ".blocked_by"
                                && discovered.containers.contains_key(*destination))
                            || existing.contains(*destination) =>
                    {
                        Err(Unresolved::AddressConflict)
                    }
                    Some(&result) => result,
                    None => continue,
                };
                self.location(subject, field, original, source, resolution);
            }
        }
    }

    fn location(
        &mut self,
        subject: &IssueRef,
        field: &str,
        original: &str,
        source: &IssueRef,
        resolution: Result<&IssueRef, Unresolved>,
    ) {
        let mut location =
            json!({"issue": subject.to_string(), "field": field, "original": original});
        match resolution {
            Ok(destination) => {
                location["proposed"] = json!(destination.to_string());
                self.groups
                    .entry((source.clone(), destination.clone()))
                    .or_default()
                    .push(location);
            }
            Err(reason) => {
                location["reason"] = json!(reason);
                self.unresolved.push(location);
            }
        }
    }
}

pub(super) fn preview(
    bundle: &Bundle,
    outcome: &Outcome,
    profile: PlanningProfile,
) -> Option<Value> {
    let mut preview = Preview::default();
    match outcome {
        Outcome::Rejected(_) | Outcome::Incomplete { .. } => return None,
        // D5 and X1 are errors, so a successful plan needs no inventory.
        Outcome::Planned { .. } => {}
        Outcome::Invalid { discovered, .. } => {
            let visited = visits(bundle, discovered);
            let pulls = pull_addresses(&visited, bundle, discovered, profile);
            let transfers = witnesses(&visited, bundle, discovered, &pulls);
            let latest = profile.latest_format();
            for (subject, issue) in visited {
                if issue.address != *subject
                    || pulls.contains(&(Repo::of(subject), u64::from(subject.number())))
                    || issue.pull_request
                    || issue.state != IssueState::Open
                    || discovered.untrusted_issue_reasons.contains_key(subject)
                {
                    continue;
                }
                if let Some(Observed::Value(body)) = bundle.observations.bodies.get(subject) {
                    preview.document(subject, &body.text, latest, &transfers, discovered);
                }
            }
        }
    }
    let transfers: Vec<_> = preview.groups.into_iter().map(|((source, destination), changes)| {
        json!({"source": source.to_string(), "destination": destination.to_string(), "changes": changes})
    }).collect();
    Some(json!({
        "event": "doctor.issue_transfers",
        "_schema": parley::schema_ref(RESULT),
        "transfers": transfers,
        "unresolved": preview.unresolved,
    }))
}

pub(super) fn prose(line: &Value) -> String {
    let mut lines = vec!["\nIssue transfer preview (read-only)".to_owned()];
    for group in line["transfers"].as_array().into_iter().flatten() {
        lines.push(format!(
            "{} -> {}",
            hs(&group["source"]),
            hs(&group["destination"])
        ));
        for change in group["changes"].as_array().into_iter().flatten() {
            lines.push(format!(
                "  {} {} {} -> {}",
                hs(&change["issue"]),
                hs(&change["field"]),
                hs(&change["original"]),
                hs(&change["proposed"])
            ));
        }
    }
    for entry in line["unresolved"].as_array().into_iter().flatten() {
        lines.push(format!(
            "  Unresolved {} {} {} ({})",
            hs(&entry["issue"]),
            hs(&entry["field"]),
            hs(&entry["original"]),
            hs(&entry["reason"])
        ));
    }
    if lines.len() == 1 {
        lines.push("No affected references found.".to_owned());
    }
    lines.join("\n")
}
