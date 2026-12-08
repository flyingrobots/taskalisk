//! This module owns the build artifacts of a plan (flyingrobots/taskalisk#234).
//!
//! They are the graph `dag.json`, the two diagrams rendered from it,
//! `dag.md` and `dag.dot`, the self-contained viewer `dag.html`
//! ([`viewer`], flyingrobots/taskalisk#236), and the `manifest.json` that
//! names them.
//!
//! A plan that is `ok` writes all five into the run's own directory beside
//! its receipt, `.parley/receipts/<run>/`, where `--capture-bundle` writes
//! its bundle: `.parley/.gitignore` keeps them out of git, and retention
//! deletes them with the receipt. A plan that is not `ok` writes none
//! (doctrine 4).
//!
//! The graph is the compiler's result as data ([`graph`]); every renderer
//! reads the graph alone, so no artifact recomputes readiness, rank or the
//! critical path. `dag.md` is the status-coloured Mermaid diagram the
//! `--emit-mermaid` line carries, drawn by [`crate::views`] from the same
//! graph, with its legend. Titles are escaped by each renderer for its own
//! language (threat model C5), and an untrusted issue's title never reaches
//! the graph (C3).
//!
//! Nothing here but [`write`] does I/O.

mod dot;
mod files;
mod graph;
pub mod viewer;

use issue_dag_core::{Outcome, Parameters};
use serde_json::Value;

use crate::render::{Display, NotRendered};
use crate::views::{self, LEGEND};

pub use dot::dot;
pub(crate) use files::write;
pub(crate) use graph::project;
pub use viewer::html;

/// The schema of `dag.json`.
pub const GRAPH_SCHEMA: (&str, &str) = ("taskalisk.dag", "1.0.0");
/// The schema of `manifest.json`.
pub const MANIFEST_SCHEMA: (&str, &str) = ("taskalisk.artifact_manifest", "1.0.0");
/// The schema of the `taskalisk.artifact` result line.
pub const ARTIFACT_SCHEMA: (&str, &str) = ("taskalisk.artifact", "1.0.0");

/// What `plan` declares it may write beside its receipt, in the order it
/// writes them.
pub const WRITES: [&str; 5] = [
    ".parley/receipts/<run>/dag.json",
    ".parley/receipts/<run>/dag.md",
    ".parley/receipts/<run>/dag.dot",
    ".parley/receipts/<run>/dag.html",
    ".parley/receipts/<run>/manifest.json",
];

/// The graph of a plan, `dag.json`'s value (`taskalisk.dag` 1.0.0):
/// `None` when the plan is not `ok`, which has no artifacts.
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

/// The text of `dag.json`: the graph as JSON indented by two spaces, keys
/// in sorted order, with a final line feed.
#[must_use]
pub fn json(graph: &Value) -> String {
    let mut text = serde_json::to_string_pretty(graph).unwrap_or_default();
    text.push('\n');
    text
}

/// The text of `dag.md`: the status-coloured Mermaid diagram and its legend.
///
/// The diagram is in a `mermaid` fence, then the legend follows, as the
/// skill's `--emit-mermaid` recipe writes them. The diagram is the `text` of
/// the `--emit-mermaid` line for the same plan.
#[must_use]
pub fn markdown(graph: &Value) -> String {
    format!(
        "```mermaid\n{}\n```\n\n{LEGEND}\n",
        views::status_flowchart(graph)
    )
}
