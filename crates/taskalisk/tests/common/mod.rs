//! What the renderer's tests share: saved Python fixtures, the bundles
//! they plan, and the
//! display input read from the Python's lines.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use issue_dag_bundle::load;
use issue_dag_core::{IssueRef, Outcome, Parameters, RecordedForge, plan};
use serde_json::Value;
use taskalisk::render::Display;

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn fixtures() -> PathBuf {
    root().join("tests/fixtures/render")
}

/// The bundle a fixture plans: a variant's, written by
/// the saved compatibility captures, or a corpus
/// case's; `<case>--titles` is `<case>` with titles that hold what JSON
/// must escape or what attacks a rendered view.
pub fn bundle_text(case: &str) -> String {
    let variant = |name: &str| fixtures().join("bundles").join(format!("{name}.json"));
    if let Ok(text) = fs::read_to_string(variant(case)) {
        return text;
    }
    let case = case.strip_suffix("--titles").unwrap_or(case);
    if let Ok(text) = fs::read_to_string(variant(case)) {
        return text;
    }
    let path = root()
        .join("tests/fixtures/issue-dag/corpus/cases/graph")
        .join(case)
        .join("bundle.json");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A fixture's bundle, planned by `issue-dag-core` from its recorded
/// observations.
pub fn planned(case: &str) -> Result<(Parameters, Outcome), String> {
    let bundle = load(&bundle_text(case)).map_err(|e| format!("bundle rejected: {e}"))?;
    let forge = RecordedForge::new(&bundle.observations);
    let outcome = plan(&bundle.parameters, &forge).map_err(|e| e.to_string())?;
    Ok((bundle.parameters, outcome))
}

pub fn lines(text: &str) -> Vec<Value> {
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
}

/// The fixtures, by name: one per Python capture.
pub fn cases() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(fixtures().join("python"))
        .expect("the Python fixtures are present")
        .filter_map(|e| {
            let name = e.expect("entry").file_name().into_string().expect("UTF-8");
            name.strip_suffix(".jsonl").map(str::to_owned)
        })
        .collect();
    names.sort();
    names
}

/// The Python's result lines for a fixture.
pub fn python(case: &str) -> Vec<Value> {
    let path = fixtures().join("python").join(format!("{case}.jsonl"));
    lines(&fs::read_to_string(path).expect("the Python fixture"))
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn reference(value: &Value) -> Option<IssueRef> {
    value.as_str().and_then(IssueRef::parse)
}

fn string_lists(value: &Value) -> BTreeMap<String, Vec<String>> {
    value
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| {
            let items = v.as_array().into_iter().flatten().filter_map(text);
            (k.clone(), items.collect())
        })
        .collect()
}

/// The display input the Python's lines show: what the adapters will read.
pub fn display_of(python: &[Value]) -> Display {
    let mut d = Display::default();
    let mut issue = |id: &Value, title: &Value, url: &Value| {
        let Some(id) = reference(id) else { return };
        if let Some(title) = text(title).filter(|t| t != "(untrusted issue)") {
            d.titles.insert(id.clone(), title);
        }
        if let Some(url) = text(url) {
            d.urls.insert(id, url);
        }
    };
    for line in python {
        let detail = &line["detail"];
        match (line["event"].as_str(), line["code"].as_str()) {
            (Some("frontier_node" | "node"), _) => {
                issue(&line["id"], &line["title"], &line["url"]);
            }
            (Some("finding"), Some("container.excluded" | "issue.unmodeled" | "issue.opaque")) => {
                issue(&detail["id"], &detail["title"], &detail["url"]);
            }
            (Some("finding"), Some("parent.not_planned")) => {
                issue(&detail["parent"], &detail["title"], &Value::Null);
            }
            (Some("finding"), Some("issue.untrusted")) => {
                issue(&detail["id"], &Value::Null, &detail["url"]);
            }
            _ => {}
        }
    }
    for line in python {
        if matches!(line["event"].as_str(), Some("frontier_node" | "node")) {
            let Some(id) = reference(&line["id"]) else {
                continue;
            };
            for pr in line["linked_open_prs"].as_array().into_iter().flatten() {
                if let (Some(n), Some(url)) = (pr["number"].as_u64(), text(&pr["url"])) {
                    d.pull_request_urls.insert(n, url);
                }
            }
            let branches: Vec<String> = line["recoverable_branches"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(text)
                .collect();
            if !branches.is_empty() {
                d.recoverable_branches.insert(id, branches);
            }
        }
        if line["code"] == "pull_request.untrusted" {
            let pr = &line["detail"];
            if let (Some(n), Some(url)) = (pr["number"].as_u64(), text(&pr["url"])) {
                d.pull_request_urls.insert(n, url);
            }
        }
        if line["event"] == "plan" {
            let trust = &line["source"]["trust"];
            d.codeowners = string_lists(&trust["codeowners"]);
            d.codeowners_teams_not_expanded = string_lists(&trust["codeowners_teams_not_expanded"]);
        }
    }
    d
}

/// Whether the case's 1.x document holds an intended difference: then the
/// Rust `artifact_hash` digests the Rust document, and is not the Python's
/// (`docs/topics/output/README.md`). Only its form is asserted. A plan that
/// did not compile is no exception: its document lists what discovery read
/// (decision D13), the trust gate's reasons included.
pub fn hash_differs(python: &[Value]) -> bool {
    python.iter().any(|l| {
        matches!(
            l["code"].as_str(),
            Some("frontmatter.violation" | "frontmatter.warning")
        )
    })
}

/// A graph of `dag.json`'s shape (`taskalisk.dag` 1.0.0) with `n` open
/// nodes `flyingrobots/echo#1` to `#n` in waves of 50, each node `i`
/// unlocking `i + 50`, every title and milestone from the given functions
/// (of the node's index, from 0). The viewer tests draw it.
#[allow(dead_code, reason = "only the viewer tests draw it")]
pub fn synthetic(
    n: usize,
    title: impl Fn(usize) -> String,
    milestone: impl Fn(usize) -> Value,
) -> Value {
    use serde_json::json;
    let ids: Vec<String> = (1..=n).map(|i| format!("flyingrobots/echo#{i}")).collect();
    let nodes: Vec<Value> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let wave = i / 50;
            let state = if wave == 0 { "open" } else { "blocked" };
            json!({
                "id": id, "title": title(i), "url": null, "state": state, "status": state,
                "wave": wave, "rank": if wave == 0 { json!(i + 1) } else { Value::Null },
                "milestone": milestone(i), "opaque": false, "untrusted": false,
            })
        })
        .collect();
    let reduced: Vec<Value> = (0..n.saturating_sub(50))
        .map(|i| json!({"from": ids[i], "to": ids[i + 50]}))
        .collect();
    let waves: Vec<Value> = ids
        .chunks(50)
        .enumerate()
        .map(|(k, chunk)| json!({"wave": k, "label": format!("Wave {k}"), "ids": chunk}))
        .collect();
    json!({
        "_schema": {"id": "taskalisk.dag", "version": "1.0.0"},
        "artifact_hash": "0".repeat(64),
        "source": {"repository": "flyingrobots/echo", "roots": []},
        "nodes": nodes,
        "edges": {"declared": reduced, "reduced": reduced, "redundant": [], "completed": []},
        "waves": waves,
        "frontier": ids.iter().take(50).collect::<Vec<_>>(),
        "critical_path": [],
    })
}

/// Standard base64 with padding, the encoding of a CSP hash source.
#[allow(dead_code, reason = "only the viewer tests hash scripts")]
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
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

/// The CSP hash source of an inline script's text.
#[allow(dead_code, reason = "only the viewer tests hash scripts")]
pub fn script_hash(script: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("'sha256-{}'", base64(&Sha256::digest(script.as_bytes())))
}
