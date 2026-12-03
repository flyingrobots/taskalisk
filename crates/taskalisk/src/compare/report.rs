//! Comparison fields from the shared planner's graph, ranking and batched resource decisions.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{
    Finding, Graph, IssueRef, Outcome, PlanningProfile, Severity, Skip, rank_with_profile,
    select_with_profile, separated_hold_conflicts,
};
use serde_json::{Value, json};

use super::{RESULT, RESULT_WITH_EDGES, RESULT_WITH_HOLDS, Request, TOOL, VERSION};
use crate::parley;

pub(super) fn comparison(
    request: &Request<'_>,
    digest: &str,
    capacities: &BTreeMap<String, u64>,
    before: &Outcome,
    after: &Outcome,
) -> Value {
    let (before_graph, before_findings) = evaluated(before);
    let (after_graph, after_findings) = evaluated(after);
    let plans = before_graph.zip(after_graph).and_then(|(before, after)| {
        Some((
            Snapshot::new(before, capacities, request.before)?,
            Snapshot::new(after, capacities, request.after)?,
        ))
    });
    let ready = plans
        .as_ref()
        .map(|(before, after)| difference(&after.ready, &before.ready));
    let blocked = plans
        .as_ref()
        .map(|(before, after)| difference(&before.ready, &after.ready));
    let scope = |profile| profile == PlanningProfile::RepositoryHoldsPreview;
    let compare_holds = scope(request.before) || scope(request.after);
    let compare_edges =
        [request.before, request.after].contains(&PlanningProfile::CompletedPrerequisitesPreview);
    let schema = if compare_holds {
        RESULT_WITH_HOLDS
    } else if compare_edges {
        RESULT_WITH_EDGES
    } else {
        RESULT
    };
    let mut result = json!({
        "_schema": parley::schema_ref(schema),
        "event": "plan_comparison",
        "bundle_sha256": digest,
        "evaluator": {"name": TOOL, "version": VERSION},
        "before": request.before.id(),
        "after": request.after.id(),
        "before_outcome": if before_graph.is_some() { "planned" } else { "invalid" },
        "after_outcome": if after_graph.is_some() { "planned" } else { "invalid" },
        "newly_ready": ready,
        "newly_blocked": blocked,
        "rank_changes": plans.as_ref().map(|(before, after)| changes(&before.ranks, &after.ranks)),
        "resource_conflict_changes": plans.as_ref().map(|(before, after)| changes(&before.conflicts, &after.conflicts)),
        "finding_consequence_changes": finding_changes(before_findings, after_findings),
    });
    if compare_holds {
        result["hold_conflict_changes"] =
            json!(before_graph.zip(after_graph).map(|(before, after)| {
                let removed = if !scope(request.before) && scope(request.after) {
                    hold_conflicts(before)
                } else {
                    Vec::new()
                };
                let added = if scope(request.before) && !scope(request.after) {
                    hold_conflicts(after)
                } else {
                    Vec::new()
                };
                json!({"removed": removed, "added": added})
            }));
    }
    if compare_edges {
        result["closed_prerequisite_changes"] = json!(before_graph.zip(after_graph).map(|(before, after)| {
            let edge = |edge: &issue_dag_core::Edge| json!({
                "blocker": edge.from.to_string(),
                "task": edge.to.to_string(),
            });
            json!({
                "newly_unsatisfied": after.closed_unsatisfied.difference(&before.closed_unsatisfied).map(edge).collect::<Vec<_>>(),
                "newly_satisfied": before.closed_unsatisfied.difference(&after.closed_unsatisfied).map(edge).collect::<Vec<_>>(),
            })
        }));
    }
    result
}

fn hold_conflicts(graph: &Graph) -> Vec<Value> {
    separated_hold_conflicts(graph)
        .iter()
        .map(|conflict| {
            json!({
                "first": conflict.first.to_string(),
                "first_key": conflict.first_key,
                "second": conflict.second.to_string(),
                "second_key": conflict.second_key,
            })
        })
        .collect()
}

const fn evaluated(outcome: &Outcome) -> (Option<&Graph>, Option<&BTreeSet<Finding>>) {
    match outcome {
        Outcome::Planned { graph, findings } => (Some(graph), Some(findings)),
        Outcome::Invalid { findings, .. } => (None, Some(findings)),
        _ => (None, None),
    }
}

struct Snapshot {
    ready: BTreeSet<IssueRef>,
    ranks: BTreeMap<IssueRef, Value>,
    conflicts: BTreeMap<IssueRef, Value>,
}

impl Snapshot {
    fn new(
        graph: &Graph,
        capacities: &BTreeMap<String, u64>,
        profile: PlanningProfile,
    ) -> Option<Self> {
        let ranking = rank_with_profile(graph, profile)?;
        let ranks = ranking
            .order
            .iter()
            .enumerate()
            .map(|(offset, issue)| {
                (
                    issue.clone(),
                    json!({"rank": offset + 1, "score": ranking.scores.get(issue)}),
                )
            })
            .collect();
        let dispatch_ranking;
        let dispatch_profile = profile.dispatch_ranking_profile();
        let batch_ranking = if dispatch_profile == profile {
            &ranking
        } else {
            dispatch_ranking = rank_with_profile(graph, dispatch_profile)?;
            &dispatch_ranking
        };
        let conflicts = select_with_profile(graph, batch_ranking, capacities, profile)
            .skipped
            .into_iter()
            .map(|(issue, skip)| {
                let semaphores = match &skip {
                    Skip::HoldsConflict => None,
                    Skip::SemaphoreFull(names) => Some(names),
                };
                (
                    issue,
                    json!({"reason": skip.reason(), "semaphores": semaphores}),
                )
            })
            .collect();
        Some(Self {
            ready: graph.dispatchable(),
            ranks,
            conflicts,
        })
    }
}

fn difference(left: &BTreeSet<IssueRef>, right: &BTreeSet<IssueRef>) -> Vec<String> {
    left.difference(right).map(ToString::to_string).collect()
}

fn changes(before: &BTreeMap<IssueRef, Value>, after: &BTreeMap<IssueRef, Value>) -> Vec<Value> {
    let issues: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    issues
        .into_iter()
        .filter_map(|issue| {
            let old = before.get(issue);
            let new = after.get(issue);
            (old != new).then(|| json!({"issue": issue.to_string(), "before": old, "after": new}))
        })
        .collect()
}

fn finding_changes(
    before: Option<&BTreeSet<Finding>>,
    after: Option<&BTreeSet<Finding>>,
) -> Vec<Value> {
    let findings: BTreeSet<_> = before
        .into_iter()
        .flatten()
        .chain(after.into_iter().flatten())
        .collect();
    findings
        .into_iter()
        .filter_map(|finding| {
            let consequence = |source: Option<&BTreeSet<Finding>>| {
                source
                    .and_then(|source| source.get(finding))
                    .map(|item| match item.severity() {
                        Severity::Error => "rejects_plan",
                        Severity::Warning => "advisory",
                    })
            };
            let old = consequence(before);
            let new = consequence(after);
            (old != new).then(|| {
                json!({
                    "issue": finding.subject.to_string(),
                    "code": finding.code().as_str(),
                    "concerns": finding.concerns.as_ref().map(ToString::to_string),
                    "before": old,
                    "after": new,
                })
            })
        })
        .collect()
}
