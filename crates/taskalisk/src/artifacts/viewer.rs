//! This module owns `dag.html` (flyingrobots/taskalisk#236): one
//! self-contained page that draws a plan's graph as an SVG, written beside
//! `dag.json` by every `ok` plan.
//!
//! The page holds everything it needs and loads nothing: the vendored Pele
//! release ([`PELE`], pinned by SHA-256 in `vendor/pele/RELEASE`), the
//! style, the viewer's script and the data block, inline. A content
//! security policy forbids every load and allows exactly the two inline
//! scripts, by hash.
//!
//! Pele draws [`diagram`]: the status diagram of `dag.md`, line for line,
//! with its nodes grouped by milestone (each group named
//! `owner/repo: milestone`, one group for the nodes without one) and, inside
//! a group, by wave. Grouping draws no edge. The data block
//! ([`data`]) holds `dag.json` whole, the diagram, and for each node its
//! key in the diagram, its state, its canonical issue link and its group:
//! the page computes nothing about readiness, rank or the critical path.
//!
//! Titles never reach the markup. They are in the data block, a JSON text
//! whose `<`, `>`, `&` and line separators are escaped, and in the
//! diagram, whose labels the status diagram's encoder has already made
//! safe for Mermaid (threat model C5); Pele escapes them again as SVG
//! text, and the viewer's script sets text only as text or attribute
//! values. An untrusted issue's title is not in the graph (C3).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Value, json};

use crate::sha256;
use crate::views::{
    issue_url, node_key, status_done_node, status_heading, status_node, status_tail, wave_heading,
};

/// A vendored third-party script and its recorded release.
#[derive(Clone, Copy, Debug)]
pub struct Vendored {
    /// The release the file comes from.
    pub version: &'static str,
    /// The SHA-256 of the file's bytes, lower-case hexadecimal.
    pub sha256: &'static str,
    /// The file's text.
    pub source: &'static str,
    /// The licence the file is distributed under, in full.
    pub licence: &'static str,
}

/// Pele 1.13.0's `dist/pele.global.js` (MIT), as `vendor/pele/RELEASE`
/// records it; CI's provenance job compares it with the published
/// release.
pub const PELE: Vendored = Vendored {
    version: "1.13.0",
    sha256: "0b0a46c57a5a6971670c09f5ec4066705bd78505f90fd11adf6260325efa0910",
    source: include_str!("../../vendor/pele/pele.global.js"),
    licence: include_str!("../../vendor/pele/LICENSE"),
};

/// A colour theme of the page: the browser picks it from the reader's
/// `prefers-color-scheme`.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// `light` or `dark`.
    pub name: &'static str,
    /// The page's background.
    pub background: &'static str,
    /// The page's text, the legend's words among it.
    pub text: &'static str,
    /// Secondary text: the summary, the help and the notice.
    pub muted: &'static str,
}

/// The page's two themes.
pub const THEMES: [Theme; 2] = [
    Theme {
        name: "light",
        background: "#ffffff",
        text: "#1f2328",
        muted: "#59636e",
    },
    Theme {
        name: "dark",
        background: "#0d1117",
        text: "#e6edf3",
        muted: "#9198a1",
    },
];

/// One state of the legend: the status diagram's colours for it, and a
/// mark that does not depend on colour, which the page also draws on each
/// node in that state.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// The node `state` of `dag.json`.
    pub state: &'static str,
    /// What the legend says of it.
    pub words: &'static str,
    /// Its mark: one character, distinct for each state.
    pub mark: &'static str,
    /// The node's fill.
    pub fill: &'static str,
    /// The node's outline.
    pub stroke: &'static str,
    /// The node's text, and its mark's.
    pub text: &'static str,
    /// Whether the outline is dashed.
    pub dashed: bool,
}

/// The legend, in the order the page lists it. The colours are the status
/// diagram's classes (`crate::views::CLASSES`).
pub const LEGEND: [Entry; 7] = [
    Entry {
        state: "done",
        words: "Done: grey, dashed outline",
        mark: "\u{2713}",
        fill: "#f6f8fa",
        stroke: "#8c959f",
        text: "#57606a",
        dashed: true,
    },
    Entry {
        state: "open",
        words: "Open frontier, unclaimed: green",
        mark: "\u{25ba}",
        fill: "#aceebb",
        stroke: "#1a7f37",
        text: "#0f2e17",
        dashed: false,
    },
    Entry {
        state: "wip",
        words: "Work in progress, draft pull request: blue",
        mark: "\u{270e}",
        fill: "#b6e3ff",
        stroke: "#0969da",
        text: "#0a2540",
        dashed: false,
    },
    Entry {
        state: "active",
        words: "Active work in progress: teal",
        mark: "\u{25cf}",
        fill: "#a2f2ef",
        stroke: "#1b7c83",
        text: "#07383c",
        dashed: false,
    },
    Entry {
        state: "review",
        words: "In review: purple",
        mark: "\u{25ce}",
        fill: "#e2d4ff",
        stroke: "#8250df",
        text: "#2e1065",
        dashed: false,
    },
    Entry {
        state: "blocked",
        words: "Blocked: dark grey",
        mark: "\u{25a0}",
        fill: "#d0d7de",
        stroke: "#6e7781",
        text: "#1f2328",
        dashed: false,
    },
    Entry {
        state: "parked",
        words: "Parked or deferred: yellow",
        mark: "\u{2016}",
        fill: "#fff8c5",
        stroke: "#9a6700",
        text: "#3b2300",
        dashed: false,
    },
];

const PAGE: &str = include_str!("viewer/page.html");
const STYLE: &str = include_str!("viewer/viewer.css");
const SCRIPT: &str = include_str!("viewer/viewer.js");

/// The label of the group of nodes without a milestone.
const NO_MILESTONE: &str = "No milestone";

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// A node's milestone title: the `milestone` of `dag.json`, a string or an
/// object with a `title`, when it holds more than white space.
fn milestone(node: &Value) -> Option<&str> {
    let title = match &node["milestone"] {
        Value::String(title) => title.as_str(),
        Value::Object(fields) => fields.get("title").and_then(Value::as_str)?,
        _ => return None,
    };
    (!title.trim().is_empty()).then_some(title)
}

/// One milestone group: its key in the diagram, its label and its nodes'
/// ids, in the graph's order.
struct Group<'a> {
    key: String,
    label: String,
    ids: Vec<&'a str>,
}

/// The groups of a graph, in the order their first node appears: one per
/// repository and milestone title, and one for the nodes without a
/// milestone.
fn groups(graph: &Value) -> Vec<Group<'_>> {
    let mut index: BTreeMap<Option<(&str, &str)>, usize> = BTreeMap::new();
    let mut out: Vec<Group<'_>> = Vec::new();
    for node in list(&graph["nodes"]) {
        let id = text(&node["id"]);
        let repo = id.split_once('#').map_or(id, |(repo, _)| repo);
        let named = milestone(node).map(|m| (repo, m));
        let at = *index.entry(named).or_insert_with(|| {
            out.push(Group {
                key: format!("M{}", out.len() + 1),
                label: named.map_or_else(|| NO_MILESTONE.to_owned(), |(r, m)| format!("{r}: {m}")),
                ids: Vec::new(),
            });
            out.len() - 1
        });
        out[at].ids.push(id);
    }
    out
}

/// The viewer's diagram: the status diagram of `dag.md`, regrouped.
///
/// Its nodes are grouped by milestone, and inside a group by wave, then
/// come the group's completed prerequisites. Every line but a subgraph's
/// header and end is a line of `dag.md`'s diagram.
#[must_use]
pub fn diagram(graph: &Value) -> String {
    let nodes = list(&graph["nodes"]);
    let by_id: BTreeMap<&str, &Value> = nodes.iter().map(|n| (text(&n["id"]), n)).collect();
    let mut waved: BTreeMap<&str, usize> = BTreeMap::new();
    for (k, wave) in list(&graph["waves"]).iter().enumerate() {
        for id in list(&wave["ids"]) {
            waved.insert(text(id), k);
        }
    }
    let mut lines = vec!["flowchart TD".to_owned()];
    for group in groups(graph) {
        lines.push(format!(
            "  subgraph {}[\"{}\"]",
            group.key,
            status_heading(&group.label)
        ));
        for (k, wave) in list(&graph["waves"]).iter().enumerate() {
            let members: Vec<&str> = list(&wave["ids"])
                .iter()
                .map(text)
                .filter(|id| group.ids.contains(id))
                .collect();
            if members.is_empty() {
                continue;
            }
            lines.push(format!(
                "    subgraph {}W{k}[\"{}\"]",
                group.key,
                wave_heading(text(&wave["label"]))
            ));
            for id in members {
                let node = by_id.get(id).copied().unwrap_or(&Value::Null);
                lines.push(format!("      {}", status_node(id, node)));
            }
            lines.push("    end".to_owned());
        }
        for &id in &group.ids {
            let node = by_id.get(id).copied().unwrap_or(&Value::Null);
            if node["state"] == "done" {
                lines.push(format!("    {}", status_done_node(id)));
            } else if !waved.contains_key(id) {
                // An open node no wave lists is still drawn, never dropped.
                lines.push(format!("    {}", status_node(id, node)));
            }
        }
        lines.push("  end".to_owned());
    }
    lines.extend(status_tail(graph));
    lines.join("\n")
}

/// The data block's value: `dag.json` whole, the diagram, its groups, each
/// node's key, state, canonical issue link and group, the legend, and the
/// vendored Pele's release.
#[must_use]
pub fn data(graph: &Value) -> Value {
    let groups = groups(graph);
    let group_of: BTreeMap<&str, &str> = groups
        .iter()
        .flat_map(|g| g.ids.iter().map(|id| (*id, g.key.as_str())))
        .collect();
    let nodes: Vec<Value> = list(&graph["nodes"])
        .iter()
        .map(|node| {
            let id = text(&node["id"]);
            json!({
                "id": id,
                "key": node_key(id),
                "state": node["state"],
                "url": issue_url(id),
                "group": group_of.get(id),
            })
        })
        .collect();
    json!({
        "graph": graph,
        "diagram": diagram(graph),
        "groups": groups.iter().map(|g| json!({"key": g.key, "label": g.label})).collect::<Vec<_>>(),
        "nodes": nodes,
        "legend": LEGEND.iter().map(|e| json!({
            "state": e.state, "words": e.words, "mark": e.mark, "text": e.text,
        })).collect::<Vec<_>>(),
        "pele": {"version": PELE.version, "sha256": PELE.sha256},
    })
}

/// JSON text that is safe inside a `<script>` element: `<`, `>` and `&`
/// (which can only stand in strings) as `\u` escapes, and the line and
/// paragraph separators too.
fn script_json(value: &Value) -> String {
    let text = serde_json::to_string_pretty(value).unwrap_or_default();
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}

/// Text as HTML element content.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    out
}

/// Standard base64 with padding.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A CSP hash source for an inline script's text.
fn script_hash(script: &str) -> String {
    let hex = sha256::hex(script.as_bytes());
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect();
    format!("'sha256-{}'", base64(&bytes))
}

/// Replaces each `{{name}}` of `template` with its value, in one pass, so
/// no value is read as a template.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out =
        String::with_capacity(template.len() + values.iter().map(|(_, v)| v.len()).sum::<usize>());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        let Some(len) = rest[start..].find("}}") else {
            break;
        };
        let name = &rest[start + 2..start + len];
        out.push_str(&rest[..start]);
        match values.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[start..start + len + 2]),
        }
        rest = &rest[start + len + 2..];
    }
    out.push_str(rest);
    out
}

/// The legend's list items.
fn legend_items() -> String {
    LEGEND.iter().fold(String::new(), |mut out, e| {
        let _ = writeln!(
            out,
            "<li><span class=\"swatch swatch-{}\" aria-hidden=\"true\">{}</span> {}</li>",
            e.state,
            e.mark,
            escape(e.words)
        );
        out
    })
}

/// The legend's swatch styles.
fn legend_style() -> String {
    LEGEND.iter().fold(String::new(), |mut out, e| {
        let _ = writeln!(
            out,
            ".swatch-{} {{ background: {}; color: {}; border: 2px {} {}; }}",
            e.state,
            e.fill,
            e.text,
            if e.dashed { "dashed" } else { "solid" },
            e.stroke
        );
        out
    })
}

/// The text of `dag.html` for a graph (`dag.json`'s value).
#[must_use]
pub fn html(graph: &Value) -> String {
    let [light, dark] = THEMES;
    let style = fill(
        STYLE,
        &[
            ("light_background", light.background),
            ("light_text", light.text),
            ("light_muted", light.muted),
            ("dark_background", dark.background),
            ("dark_text", dark.text),
            ("dark_muted", dark.muted),
            ("legend_style", &legend_style()),
        ],
    );
    let policy = format!(
        "default-src 'none'; script-src {} {}; style-src 'unsafe-inline'; connect-src 'none'; form-action 'none'; base-uri 'none'",
        script_hash(PELE.source),
        script_hash(SCRIPT)
    );
    let repository = text(&graph["source"]["repository"]);
    let title = if repository.is_empty() {
        "Taskalisk DAG".to_owned()
    } else {
        format!("Taskalisk DAG: {repository}")
    };
    let count = list(&graph["nodes"]).len();
    let hash = text(&graph["artifact_hash"]);
    let summary = format!(
        "{count} {}; artifact hash {}",
        if count == 1 { "node" } else { "nodes" },
        hash.get(..16).unwrap_or(hash)
    );
    fill(
        PAGE,
        &[
            ("policy", &policy),
            ("title", &escape(&title)),
            ("style", &style),
            ("summary", &escape(&summary)),
            ("legend", &legend_items()),
            ("pele_version", PELE.version),
            ("pele_sha256", PELE.sha256),
            ("licence", &escape(PELE.licence)),
            ("pele", PELE.source),
            ("data", &script_json(&data(graph))),
            ("script", SCRIPT),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::{LEGEND, PELE, base64, fill, script_hash};
    use crate::sha256;
    use crate::views::palette;

    #[test]
    fn the_legend_has_the_status_diagrams_colours() {
        for entry in LEGEND {
            let palette = palette(entry.state).expect("a class");
            assert_eq!(
                (entry.fill, entry.stroke, entry.text, entry.dashed),
                (palette.fill, palette.stroke, palette.text, palette.dashed),
                "{}",
                entry.state
            );
        }
    }

    #[test]
    fn the_recorded_digest_is_the_vendored_files() {
        assert_eq!(sha256::hex(PELE.source.as_bytes()), PELE.sha256);
    }

    #[test]
    fn base64_is_rfc_4648() {
        for (bytes, want) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (b"fooba", "Zm9vYmE="),
            (b"foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(bytes), want);
        }
        // The CSP hash of an empty script, as browsers compute it.
        assert_eq!(
            script_hash(""),
            "'sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU='"
        );
    }

    #[test]
    fn a_value_is_never_read_as_a_template() {
        assert_eq!(
            fill("<{{a}}|{{b}}|{{a}}|{{c}}>", &[("a", "{{b}}"), ("b", "B")]),
            "<{{b}}|B|{{b}}|{{c}}>"
        );
    }
}
