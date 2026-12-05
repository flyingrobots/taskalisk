//! This module owns `dag.dot`, the Graphviz rendering of `dag.json`.
//!
//! Stub: the red commit of flyingrobots/taskalisk#234.

use serde_json::Value;

/// The text of `dag.dot`.
#[must_use]
pub fn dot(graph: &Value) -> String {
    let _ = graph;
    String::new()
}
