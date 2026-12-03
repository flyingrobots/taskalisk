//! Explain one issue from the same open graph and selection as a live plan.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{
    Edge, Graph, Issue, IssueRef, IssueState, MeterClaim, NodeStatus, Parameters, PlanningProfile,
    Skip, Status, keys_conflict, rank_with_profile, select,
};
use serde_json::{Value, json};

use crate::render::message;

pub fn line(
    graph: &Graph,
    parameters: &Parameters,
    subject: &IssueRef,
    observed: Option<&Issue>,
    profile: PlanningProfile,
) -> Value {
    let ranked = rank_with_profile(graph, profile.dispatch_ranking_profile())
        .expect("a planned graph is acyclic");
    let batch = select(graph, &ranked, &parameters.capacities);
    let frontier = graph.ready.contains(subject);
    let selected = batch.selected.contains(subject);
    let mut fields =
        json!({"issue": subject.to_string(), "on_frontier": frontier, "in_batch": selected});
    let status = match graph.nodes.get(subject) {
        _ if graph.containers.contains_key(subject) => "container",
        Some(node) if node.complete => "closed",
        Some(node) if node.opaque => "opaque",
        Some(_) if !frontier => {
            let (edges, blockers) = blockers(graph, subject);
            fields["blocker_edges"] = json!(edges);
            fields["frontier_blockers"] = json!(blockers);
            "blocked"
        }
        Some(_) if selected => "selected",
        Some(node) if node.status == Some(NodeStatus::Blocked) => {
            if node.declared_status == Some(Status::Blocked) {
                fields["dispatch_hold"] = json!("status_blocked");
            }
            "not_dispatchable"
        }
        Some(node) => match batch.skipped.iter().find(|(id, _)| id == subject) {
            Some((_, reason)) => {
                let chosen: BTreeSet<_> = batch.selected.iter().collect();
                let earlier = ranked
                    .ready
                    .iter()
                    .take_while(|id| *id != subject)
                    .filter(|id| chosen.contains(id));
                match reason {
                    Skip::HoldsConflict => {
                        fields["hold_conflicts"] =
                            json!(hold_conflicts(graph, &node.holds, earlier));
                        "holds_conflict"
                    }
                    Skip::SemaphoreFull(names) => {
                        fields["semaphore_conflicts"] = json!(semaphore_conflicts(
                            graph,
                            parameters,
                            &node.meters,
                            names,
                            earlier,
                        ));
                        "semaphore_full"
                    }
                }
            }
            None => "not_dispatchable",
        },
        None if graph.unmodeled.contains(subject) => "unmodeled",
        None if graph.untrusted.contains(subject) => "untrusted",
        None if observed.is_some_and(|issue| !issue.pull_request && issue.address == *subject) => {
            if observed.is_some_and(|issue| issue.state == IssueState::Closed) {
                "closed"
            } else {
                "outside_plan"
            }
        }
        None => "unknown",
    };
    fields["status"] = json!(status);
    message(
        "explanation",
        fields.as_object().expect("explanation object").clone(),
    )
}

pub fn known(graph: &Graph, subject: &IssueRef) -> bool {
    graph.nodes.contains_key(subject)
        || graph.containers.contains_key(subject)
        || graph.unmodeled.contains(subject)
        || graph.untrusted.contains(subject)
}

fn blockers(graph: &Graph, subject: &IssueRef) -> (Vec<Value>, Vec<String>) {
    let mut incoming: BTreeMap<&IssueRef, Vec<&Edge>> = BTreeMap::new();
    for edge in graph.edges.difference(&graph.redundant) {
        incoming.entry(&edge.to).or_default().push(edge);
    }
    let mut pending = vec![subject];
    let mut visited = BTreeSet::new();
    let mut found = BTreeSet::new();
    let mut frontier = BTreeSet::new();
    while let Some(issue) = pending.pop() {
        if !visited.insert(issue) {
            continue;
        }
        if graph.ready.contains(issue) {
            frontier.insert(issue.to_string());
        }
        for edge in incoming.get(issue).into_iter().flatten() {
            found.insert(*edge);
            pending.push(&edge.from);
        }
    }
    let evidence = found.into_iter().map(|edge| {
        let from = edge.from.to_string();
        let to = edge.to.to_string();
        json!({"from": from, "to": to, "evidence": format!("frontmatter: {to} .blocked_by {from}")})
    }).collect();
    (evidence, frontier.into_iter().collect())
}

fn hold_conflicts<'a>(
    graph: &Graph,
    claims: &BTreeSet<String>,
    earlier: impl Iterator<Item = &'a IssueRef>,
) -> Vec<Value> {
    let mut conflicts = Vec::new();
    for holder in earlier {
        for held_key in &graph.nodes[holder].holds {
            for key in claims.iter().filter(|key| keys_conflict(key, held_key)) {
                conflicts
                    .push(json!({"key": key, "held_key": held_key, "holder": holder.to_string()}));
            }
        }
    }
    conflicts
}

fn semaphore_conflicts<'a>(
    graph: &Graph,
    parameters: &Parameters,
    claims: &[MeterClaim],
    names: &BTreeSet<String>,
    earlier: impl Iterator<Item = &'a IssueRef>,
) -> Vec<Value> {
    let earlier: Vec<_> = earlier.collect();
    let count = |meters: &[MeterClaim], name: &str| {
        meters
            .iter()
            .filter(|meter| meter.name == name)
            .map(|meter| u64::from(meter.slots))
            .sum::<u64>()
    };
    names
        .iter()
        .map(|name| {
            let holders: Vec<_> = earlier
                .iter()
                .filter_map(|id| {
                    let slots = count(&graph.nodes[*id].meters, name);
                    (slots > 0).then(|| json!({"issue": id.to_string(), "slots": slots}))
                })
                .collect();
            json!({"name": name, "capacity": parameters.capacities.get(name).copied().unwrap_or(1),
               "requested": count(claims, name), "holders": holders})
        })
        .collect()
}
