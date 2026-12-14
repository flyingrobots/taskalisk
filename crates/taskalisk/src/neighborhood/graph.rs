//! This module owns the one-hop projection of a captured taskalisk.dag.
//! It never consults titles, reduced reachability, ranking or dispatch data.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{IssueRef, Repo};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

use crate::{artifacts, parley::schema_ref};

pub(super) enum Error {
    Invalid(&'static str),
    Missing,
}

use Error::Invalid;

#[derive(Deserialize)]
struct Graph {
    #[serde(rename = "_schema")]
    schema: Schema,
    artifact_hash: String,
    #[serde(default)]
    source: Source,
    nodes: Vec<Node>,
    edges: Edges,
}

#[derive(Deserialize)]
struct Schema {
    id: String,
    version: String,
}

#[derive(Default, Deserialize)]
struct Source {
    repository: Option<String>,
    roots: Option<Vec<String>>,
}

impl Source {
    fn scope(&self, focus: &IssueRef, limit: usize) -> Result<(Value, bool), Error> {
        let home = self
            .repository
            .as_deref()
            .map(|name| {
                Repo::parse(name)
                    .filter(|_| name.len() <= MAX_REFERENCE)
                    .ok_or(Invalid("invalid home repository"))
            })
            .transpose()?;
        let roots = self.roots.as_deref();
        if roots.is_some_and(|ids| ids.iter().any(|id| parse_id(id).is_none())) {
            return Err(Invalid("invalid root reference"));
        }
        // Only the home inventory is exhaustive. Following roots or crossing
        // repositories discovers prerequisites, never all reverse references.
        let complete = matches!(roots, Some([])) && home == Some(Repo::of(focus));
        let source = json!({
            "repository": self.repository,
            "roots": roots.map(|ids| ids.iter().take(limit).collect::<Vec<_>>()),
            "roots_truncated": roots.is_some_and(|ids| ids.len() > limit),
        });
        Ok((source, complete))
    }
}

// Bound the bytes per identifier as well as the number of rows in each list.
const MAX_REFERENCE: usize = 256;

fn parse_id(text: &str) -> Option<IssueRef> {
    if text.len() > MAX_REFERENCE {
        return None;
    }
    IssueRef::parse(text)
}

fn reference<'de, D: Deserializer<'de>>(input: D) -> Result<IssueRef, D::Error> {
    parse_id(&String::deserialize(input)?).ok_or_else(|| serde::de::Error::custom("invalid issue"))
}

#[derive(Deserialize)]
struct Node {
    #[serde(deserialize_with = "reference")]
    id: IssueRef,
    state: String,
    status: Option<String>,
    wave: Option<u32>,
    opaque: Option<bool>,
    untrusted: Option<bool>,
}

impl Node {
    fn validate(&self) -> Result<(), Error> {
        let state = match (self.status.as_deref(), self.wave) {
            (None, None) => "done",
            (Some("open"), Some(0)) => "open",
            (Some("open" | "blocked"), Some(_)) => "blocked",
            (Some("parked"), Some(_)) => "parked",
            (Some("in-progress"), Some(_)) => "active",
            (Some("wip"), Some(_)) => "wip",
            (Some("in-review"), Some(_)) => "review",
            _ => return Err(Invalid("invalid task status or wave")),
        };
        if self.state != state
            || self.opaque.is_some() != self.wave.is_some()
            || self.untrusted.is_some() != self.wave.is_some()
        {
            return Err(Invalid("inconsistent node state"));
        }
        Ok(())
    }

    fn opaque(&self) -> bool {
        self.opaque == Some(true) || self.untrusted == Some(true)
    }

    // Diagram state "blocked" includes ordinary open tasks in later waves.
    // Only the resolved status or an opaque node supplies a separate hold.
    fn holds(&self) -> &[&str] {
        match self.status.as_deref() {
            _ if self.untrusted == Some(true) => &["untrusted"],
            _ if self.opaque() => &["opaque"],
            Some("parked") => &["parked"],
            Some("blocked") => &["blocked"],
            _ => &[],
        }
    }

    fn summary(&self) -> Value {
        json!({"id": self.id.to_string(), "status": self.status, "hold_reasons": self.holds()})
    }
}

#[derive(Deserialize, Eq, PartialEq, Ord, PartialOrd)]
struct Edge {
    #[serde(deserialize_with = "reference")]
    from: IssueRef,
    #[serde(deserialize_with = "reference")]
    to: IssueRef,
}

#[derive(Deserialize)]
struct Edges {
    declared: Vec<Edge>,
    completed: Vec<Edge>,
    reduced: Vec<Edge>,
    redundant: Vec<Edge>,
}

impl Edges {
    fn checked_declarations(
        &self,
        nodes: &BTreeMap<&IssueRef, &Node>,
    ) -> Result<BTreeSet<&Edge>, Error> {
        let mut classified = BTreeSet::new();
        let open = self
            .reduced
            .iter()
            .chain(&self.redundant)
            .map(|edge| (edge, false));
        let completed = self.completed.iter().map(|edge| (edge, true));
        for (edge, done) in open.chain(completed) {
            let parent = nodes
                .get(&edge.from)
                .ok_or(Invalid("an edge names a missing prerequisite"))?;
            if parent.wave.is_none() != done || !classified.insert(edge) {
                return Err(Invalid("inconsistent prerequisite classification"));
            }
        }
        let declared: BTreeSet<_> = self.declared.iter().collect();
        if declared != classified || declared.len() != self.declared.len() {
            return Err(Invalid(
                "declared edges disagree with the captured edge lists",
            ));
        }
        Ok(declared)
    }
}

struct Index<'a> {
    parents: BTreeMap<&'a IssueRef, Vec<&'a Node>>,
    successors: Vec<&'a Node>,
}

impl<'a> Index<'a> {
    fn new(
        edges: &'a Edges,
        nodes: &BTreeMap<&IssueRef, &'a Node>,
        focus: &IssueRef,
    ) -> Result<Self, Error> {
        // Check the capture's independent edge lists before removing any
        // completed prerequisite. A missing declaration can hide a blocker.
        let declared = edges.checked_declarations(nodes)?;
        let mut index = Self {
            parents: BTreeMap::new(),
            successors: Vec::new(),
        };
        for edge in declared {
            let (Some(&parent), Some(&child)) = (nodes.get(&edge.from), nodes.get(&edge.to)) else {
                return Err(Invalid("an edge names a missing node"));
            };
            if child.wave.is_none() || child.opaque() || parent.wave >= child.wave {
                return Err(Invalid(
                    "edge contradicts the captured node states or waves",
                ));
            }
            index.parents.entry(&child.id).or_default().push(parent);
            if &parent.id == focus {
                index.successors.push(child);
            }
        }
        // A removed edge can leave both lists consistent while the recorded
        // level still witnesses an additional open prerequisite (K7).
        for node in nodes.values().filter(|node| node.wave.is_some()) {
            let expected = index
                .parents(&node.id)
                .iter()
                .filter_map(|parent| parent.wave)
                .max()
                .map_or(0, |wave| wave + 1);
            if node.wave != Some(expected) {
                return Err(Invalid("node wave contradicts its open prerequisites"));
            }
        }
        Ok(index)
    }

    fn parents(&self, id: &IssueRef) -> &[&Node] {
        self.parents.get(id).map_or(&[], Vec::as_slice)
    }

    fn successor(&self, node: &Node, focus: &IssueRef, limit: usize) -> Value {
        let mut remaining = self
            .parents(&node.id)
            .iter()
            .filter(|parent| parent.wave.is_some() && &parent.id != focus)
            .peekable();
        let mut result = node.summary();
        result["after_completion"] = json!(if !node.holds().is_empty() {
            "held"
        } else if remaining.peek().is_none() {
            "unblocked"
        } else {
            "blocked"
        });
        result["remaining_blockers"] =
            bounded(remaining, limit, |parent| json!(parent.id.to_string()));
        result
    }
}

fn bounded<I: Iterator + Clone>(
    items: I,
    limit: usize,
    project: impl FnMut(I::Item) -> Value,
) -> Value {
    let observed = items.clone().count();
    let shown: Vec<_> = items.take(limit).map(project).collect();
    json!({"items": shown, "observed": observed, "truncated": observed > limit})
}

pub(super) fn report(text: &str, focus: &IssueRef, limit: usize) -> Result<Value, Error> {
    let graph: Graph = serde_json::from_str(text).map_err(|_| Invalid("invalid graph data"))?;
    if (graph.schema.id.as_str(), graph.schema.version.as_str()) != artifacts::GRAPH_SCHEMA
        || graph.artifact_hash.len() != 64
        || !graph
            .artifact_hash
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(Invalid("invalid graph schema or artifact hash"));
    }
    let (source, complete) = graph.source.scope(focus, limit)?;
    let mut nodes = BTreeMap::new();
    for node in &graph.nodes {
        node.validate()?;
        if nodes.insert(&node.id, node).is_some() {
            return Err(Invalid("duplicate node in graph"));
        }
    }
    let index = Index::new(&graph.edges, &nodes, focus)?;
    let node = nodes
        .get(focus)
        .filter(|n| n.wave.is_some())
        .ok_or(Error::Missing)?;
    let mut predecessors = bounded(
        index.parents(focus).iter(),
        limit,
        |parent| json!({"id": parent.id.to_string(), "completed": parent.wave.is_none()}),
    );
    predecessors["coverage"] = json!(if node.opaque() { "unknown" } else { "complete" });
    let mut successors = bounded(index.successors.iter(), limit, |n| {
        index.successor(n, focus, limit)
    });
    successors["coverage"] = json!(if complete { "complete" } else { "unknown" });
    Ok(json!({
        "_schema": schema_ref(super::RESULT), "event": super::COMMAND,
        "artifact_hash": graph.artifact_hash, "source": source, "focus": node.summary(),
        "limit": limit, "predecessors": predecessors, "successors": successors,
    }))
}
