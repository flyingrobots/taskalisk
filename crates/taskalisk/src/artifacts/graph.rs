//! This module owns the projection of a plan into `dag.json`
//! (`taskalisk.dag` 1.0.0): the compiled graph as data, for renderers that
//! draw it and never recompute it.
//!
//! The projection reads the result document [`crate::render`] emits, in the
//! 1.x shape, which the views read too. Every field is copied from that
//! document; none is computed here beyond each node's `state`, the class
//! the status-coloured diagram gives the node, which [`crate::views::state`]
//! derives from the compiler's `status` and wave alone.
//!
//! Order is part of the contract, because the diagrams draw in it:
//!
//! - `nodes`: the open nodes wave by wave, each wave in rank order, then the
//!   completed prerequisites (state `done`) by repository and number;
//! - `edges.reduced`: by the source's place in `nodes`, then in the order the
//!   compiler lists that node's `directly_unlocks`;
//! - `edges.completed`: by the target's place in `nodes`, then by
//!   prerequisite;
//! - `edges.redundant`: as the compiler lists them;
//! - `edges.declared`: every edge of the other three, by source then target,
//!   each in repository and number order.

use issue_dag_core::{Outcome, Parameters};
use serde_json::{Map, Value, json};

use super::GRAPH_SCHEMA;
use crate::render::{Display, NotRendered, result_document};
use crate::views::{self, id_order};

pub(super) fn of(
    parameters: &Parameters,
    outcome: &Outcome,
    display: Option<&Display>,
) -> Result<Option<Value>, NotRendered> {
    let document = result_document(parameters, outcome, display)?;
    Ok((document["ok"] == Value::Bool(true)).then(|| project(&document)))
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn edge(from: &str, to: &str) -> Value {
    json!({"from": from, "to": to})
}

/// The waves of the result document, in order, each with its nodes.
fn waves(document: &Value) -> Vec<(usize, &[Value])> {
    let mut out = Vec::new();
    for k in 0.. {
        match document["waves"].get(format!("Wave {k}")) {
            Some(items) => out.push((k, list(items))),
            None => break,
        }
    }
    out
}

/// `dag.json`'s value for the result document of an `ok` plan.
pub fn project(document: &Value) -> Value {
    let waves = waves(document);
    let ranks: Vec<&str> = list(&document["open_frontier_ranked"])
        .iter()
        .map(|n| text(&n["id"]))
        .collect();
    let mut nodes = Vec::new();
    let mut reduced = Vec::new();
    let mut completed = Vec::new();
    let mut done: Vec<&str> = Vec::new();
    for &(wave, items) in &waves {
        for item in items {
            let id = text(&item["id"]);
            nodes.push(open_node(item, wave, &ranks));
            for child in list(&item["directly_unlocks"]) {
                reduced.push(edge(id, text(child)));
            }
            for parent in list(&item["completed_parents"]) {
                let parent = text(parent);
                completed.push(edge(parent, id));
                if !done.contains(&parent) {
                    done.push(parent);
                }
            }
        }
    }
    done.sort_by_cached_key(|id| id_order(id));
    nodes.extend(done.iter().map(|id| done_node(id)));
    let redundant: Vec<Value> = list(&document["transitive_redundant_edges_removed"])
        .iter()
        .map(|e| json!({"from": e["from"], "to": e["to"], "implied_via": e["implied_via"]}))
        .collect();
    let mut declared: Vec<Value> = reduced
        .iter()
        .chain(&redundant)
        .chain(&completed)
        .map(|e| edge(text(&e["from"]), text(&e["to"])))
        .collect();
    declared.sort_by_cached_key(|e| (id_order(text(&e["from"])), id_order(text(&e["to"]))));
    declared.dedup();
    let metrics = &document["metrics"];
    let mut graph = json!({
        "_schema": {"id": GRAPH_SCHEMA.0, "version": GRAPH_SCHEMA.1},
        "artifact_hash": document["meta"]["artifact_hash"],
        "source": {
            "repository": document["source"]["repository"],
            "roots": document["source"]["roots"],
        },
        "nodes": nodes,
        "edges": {
            "declared": declared,
            "reduced": reduced,
            "redundant": redundant,
            "completed": completed,
        },
        "waves": waves.iter().map(|(k, items)| json!({
            "wave": k,
            "label": format!("Wave {k}"),
            "ids": items.iter().map(|n| n["id"].clone()).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "frontier": ranks,
        "critical_path": metrics["critical_path"],
    });
    if metrics["weighted_critical_path"].is_array() {
        graph["weighted_critical_path"] = metrics["weighted_critical_path"].clone();
    }
    graph
}

/// An open node: what the compiler says of it, and its state.
fn open_node(item: &Value, wave: usize, ranks: &[&str]) -> Value {
    let id = text(&item["id"]);
    let rank = ranks.iter().position(|r| *r == id).map(|i| i + 1);
    let mut node = Map::new();
    node.insert("id".into(), json!(id));
    node.insert(
        "title".into(),
        item.get("title").cloned().unwrap_or(Value::Null),
    );
    node.insert(
        "url".into(),
        item.get("url").cloned().unwrap_or(Value::Null),
    );
    node.insert("state".into(), json!(views::state(item)));
    node.insert("status".into(), item["status"].clone());
    node.insert("wave".into(), json!(wave));
    node.insert("rank".into(), json!(rank));
    node.insert("milestone".into(), item["milestone"].clone());
    node.insert("opaque".into(), item["opaque"].clone());
    node.insert("untrusted".into(), item["untrusted"].clone());
    Value::Object(node)
}

/// A completed prerequisite: the result document names it and nothing
/// more, so what it does not say is null.
fn done_node(id: &str) -> Value {
    json!({
        "id": id, "title": null, "url": null, "state": "done", "status": null,
        "wave": null, "rank": null, "milestone": null, "opaque": null, "untrusted": null,
    })
}
