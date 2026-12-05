//! This module owns the build artifacts of a plan (flyingrobots/taskalisk#234):
//! the graph `dag.json` and the two diagrams rendered from it, `dag.md` and
//! `dag.dot`, with the `manifest.json` that names them.
//!
//! Stub: the red commit of flyingrobots/taskalisk#234.

mod dot;
mod files;
mod graph;

use issue_dag_core::{Outcome, Parameters};
use serde_json::Value;

use crate::render::{Display, NotRendered};

pub use dot::dot;
pub(crate) use files::write;

/// The schema of `dag.json`.
pub const GRAPH_SCHEMA: (&str, &str) = ("taskalisk.dag", "1.0.0");
/// The schema of `manifest.json`.
pub const MANIFEST_SCHEMA: (&str, &str) = ("taskalisk.artifact_manifest", "1.0.0");
/// The schema of the `taskalisk.artifact` result line.
pub const ARTIFACT_SCHEMA: (&str, &str) = ("taskalisk.artifact", "1.0.0");

/// The graph of a plan, `dag.json`'s value: `None` when the plan is not
/// `ok`.
///
/// # Errors
///
/// [`NotRendered`] when the run has no plan to render.
pub fn graph(
    parameters: &Parameters,
    outcome: &Outcome,
    display: Option<&Display>,
) -> Result<Option<Value>, NotRendered> {
    graph::of(parameters, outcome, display)
}

/// The text of `dag.json`.
#[must_use]
pub fn json(graph: &Value) -> String {
    let _ = graph;
    String::new()
}

/// The text of `dag.md`.
#[must_use]
pub fn markdown(graph: &Value) -> String {
    let _ = graph;
    String::new()
}
