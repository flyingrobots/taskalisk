//! This module owns `dag.dot`, the Graphviz rendering of `dag.json`.
//!
//! It draws what the graph holds, in the graph's order: a cluster per
//! wave with its nodes, the completed prerequisites after the clusters, the
//! reduced edges, and the edges from completed prerequisites dotted. Each
//! node has its state as `class` and that state's colours from the Mermaid
//! diagram, and links to its canonical GitHub issue.
//!
//! # Escaping (threat model C5)
//!
//! Every ID and attribute value is a double-quoted string. A label is
//! `<id>: <title>`, with the title as the status diagram shows it
//! ([`views::shown_title`]: folded, controls and bidirectional characters
//! dropped, clipped at a whole word). Then every `\` is doubled and every
//! `"` escaped, so no title can close its string or start a Graphviz
//! escape such as `\N`, `\G` or `\l`. No label is an HTML label.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::Value;

use crate::views::{self, Palette};

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// A DOT double-quoted string holding `value`.
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn node_line(node: &Value, indent: &str) -> String {
    let id = text(&node["id"]);
    let state = text(&node["state"]);
    let title = if state == "done" {
        "done".to_owned()
    } else {
        views::shown_title(text(&node["title"]))
    };
    let label = if title.is_empty() {
        id.to_owned()
    } else {
        format!("{id}: {title}")
    };
    let mut attributes = vec![
        format!("label={}", quoted(&label)),
        format!("class={}", quoted(state)),
    ];
    if let Some(Palette {
        fill,
        stroke,
        text,
        width,
        dashed,
    }) = views::palette(state)
    {
        attributes.push(format!("fillcolor={}", quoted(fill)));
        attributes.push(format!("color={}", quoted(stroke)));
        attributes.push(format!("fontcolor={}", quoted(text)));
        attributes.push(format!("penwidth={}", quoted(width)));
        if dashed {
            attributes.push(format!("style={}", quoted("rounded,filled,dashed")));
        }
    }
    if let Some(url) = views::issue_url(id) {
        attributes.push(format!("URL={}", quoted(&url)));
    }
    format!("{indent}{} [{}];", quoted(id), attributes.join(", "))
}

/// The text of `dag.dot`.
#[must_use]
pub fn dot(graph: &Value) -> String {
    let nodes = list(&graph["nodes"]);
    let by_id: BTreeMap<&str, &Value> = nodes.iter().map(|n| (text(&n["id"]), n)).collect();
    let mut out = String::from("digraph \"taskalisk\" {\n");
    out.push_str("  graph [rankdir=\"TB\", fontname=\"Helvetica\"];\n");
    out.push_str(
        "  node [shape=\"box\", style=\"rounded,filled\", fontname=\"Helvetica\", fontsize=\"11\"];\n",
    );
    out.push_str("  edge [color=\"#57606a\"];\n");
    for wave in list(&graph["waves"]) {
        let _ = writeln!(
            out,
            "  subgraph {} {{",
            quoted(&format!("cluster_wave_{}", wave["wave"]))
        );
        let _ = writeln!(
            out,
            "    label={};",
            quoted(&views::wave_heading(text(&wave["label"])))
        );
        for id in list(&wave["ids"]) {
            if let Some(node) = by_id.get(text(id)) {
                out.push_str(&node_line(node, "    "));
                out.push('\n');
            }
        }
        out.push_str("  }\n");
    }
    for node in nodes.iter().filter(|n| n["state"] == "done") {
        out.push_str(&node_line(node, "  "));
        out.push('\n');
    }
    for (key, style) in [("reduced", ""), ("completed", " [style=\"dotted\"]")] {
        for edge in list(&graph["edges"][key]) {
            let _ = writeln!(
                out,
                "  {} -> {}{style};",
                quoted(text(&edge["from"])),
                quoted(text(&edge["to"]))
            );
        }
    }
    out.push_str("}\n");
    out
}
