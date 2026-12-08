//! The build artifacts of a plan (flyingrobots/taskalisk#234): the graph
//! `dag.json`, and `dag.md` and `dag.dot` rendered from it.
//!
//! Every fixture of the views tests is planned here too, with the display
//! input read from the Python's lines. Five fixtures' three files are
//! held by golden files in `tests/fixtures/render/artifacts/<case>/`
//! (`TASKALISK_BLESS=1` rewrites them). The rest are properties over every
//! fixture: the Mermaid text is the `--emit-mermaid` text, the graph says
//! what the compiler's result lines say, and the three files draw the same
//! nodes, edges and states. Named cases cover an empty graph, one node, an
//! opaque node, a done prerequisite, a plan that is not `ok`, hostile titles
//! (threat model C5) and an untrusted issue (C3).

#[allow(dead_code, reason = "each test crate uses part of the shared fixtures")]
mod common;
mod dot_syntax;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::process::{Command, Stdio};

use common::{bundle_text, cases, display_of, fixtures, planned, python, root};
use issue_dag_bundle::load;
use serde_json::Value;
use taskalisk::artifacts::{self, GRAPH_SCHEMA};
use taskalisk::render::{Display, lines};
use taskalisk::views::{LEGEND, View, view};

/// The three files of a fixture's plan, or `None` when it is not `ok`.
struct Files {
    graph: Value,
    json: String,
    markdown: String,
    dot: String,
    html: String,
}

fn files_with(case: &str, display: Option<&Display>) -> Option<Files> {
    let (parameters, outcome) = planned(case).unwrap_or_else(|e| panic!("{case}: {e}"));
    let graph = artifacts::graph(&parameters, &outcome, display)
        .unwrap_or_else(|e| panic!("{case}: {e:?}"))?;
    Some(Files {
        json: artifacts::json(&graph),
        markdown: artifacts::markdown(&graph),
        dot: artifacts::dot(&graph),
        html: artifacts::html(&graph),
        graph,
    })
}

fn display(case: &str) -> Display {
    display_of(&python(case))
}

fn files(case: &str) -> Option<Files> {
    files_with(case, Some(&display(case)))
}

/// What one file draws: each node's state by its issue id, and each edge
/// with whether it leaves a completed prerequisite (drawn dotted).
#[derive(Debug, PartialEq, Eq)]
struct Drawn {
    states: BTreeMap<String, String>,
    edges: BTreeSet<(String, String, bool)>,
}

fn text(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_else(|| panic!("text: {value}"))
        .to_owned()
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn graph_drawn(graph: &Value) -> Drawn {
    let states = items(&graph["nodes"])
        .iter()
        .map(|n| (text(&n["id"]), text(&n["state"])))
        .collect();
    let edge = |e: &Value, done: bool| (text(&e["from"]), text(&e["to"]), done);
    let mut edges: BTreeSet<_> = items(&graph["edges"]["reduced"])
        .iter()
        .map(|e| edge(e, false))
        .collect();
    edges.extend(
        items(&graph["edges"]["completed"])
            .iter()
            .map(|e| edge(e, true)),
    );
    Drawn { states, edges }
}

/// The diagram inside `dag.md`'s `mermaid` fence.
fn fenced(markdown: &str) -> &str {
    let start = markdown.find("```mermaid\n").expect("a mermaid fence") + "```mermaid\n".len();
    let end = markdown[start..].find("\n```").expect("a closing fence") + start;
    &markdown[start..end]
}

fn mermaid_drawn(diagram: &str) -> Drawn {
    let mut keys = BTreeMap::new();
    let mut states = BTreeMap::new();
    for line in diagram.lines().map(str::trim) {
        let Some((node, class)) = line.rsplit_once("\"]:::") else {
            continue;
        };
        let (key, label) = node.split_once("[\"").expect("a node label");
        let id = label
            .split_once(": ")
            .map_or(label, |(id, _)| id)
            .to_owned();
        keys.insert(key.to_owned(), id.clone());
        states.insert(id, class.to_owned());
    }
    let mut edges = BTreeSet::new();
    for line in diagram.lines().map(str::trim) {
        for (arrow, done) in [(" --> ", false), (" -.-> ", true)] {
            if let Some((from, to)) = line.split_once(arrow) {
                let id = |key: &str| keys.get(key).unwrap_or_else(|| panic!("{key} undeclared"));
                edges.insert((id(from).clone(), id(to).clone(), done));
            }
        }
    }
    Drawn { states, edges }
}

fn dot_drawn(dot: &str) -> Drawn {
    let parsed = dot_syntax::parse(dot).unwrap_or_else(|e| panic!("{e}:\n{dot}"));
    let states: BTreeMap<String, String> = parsed
        .nodes
        .iter()
        .map(|(id, attributes)| (id.clone(), attributes["class"].clone()))
        .collect();
    let edges = parsed
        .edges
        .iter()
        .map(|(from, to, attributes)| {
            assert!(
                states.contains_key(from) && states.contains_key(to),
                "{from} -> {to}"
            );
            let dotted = attributes.get("style").is_some_and(|s| s == "dotted");
            (from.clone(), to.clone(), dotted)
        })
        .collect();
    Drawn { states, edges }
}

/// The fixtures whose three files are held byte for byte, and which CI
/// parses with Graphviz and Mermaid: the rich plan, its hostile titles, an
/// empty graph, an opaque node and a done prerequisite.
const GOLDEN: [&str; 5] = [
    "golden-plan-rich--every-status",
    "golden-plan-rich--every-status--titles",
    "d6-not-admitted-root",
    "d7-no-frontmatter-is-opaque",
    "g2-not-planned-satisfies",
];

/// The golden directory of the rich plan with titles that hold backslashes
/// and Graphviz escape sequences ([`BACKSLASH_TITLES`]), so CI's
/// `dot -Tsvg` sees them (flyingrobots/taskalisk#234, review F-3).
const BACKSLASHES: &str = "golden-plan-rich--every-status--backslashes";

/// Titles for [`BACKSLASHES`]: a backslash inside a word, the escapes
/// Graphviz expands in a label (`\N` the node name, `\G` the graph name,
/// `\l` a line break), and a backslash at the end, which must not escape
/// the closing quote. CI checks the SVG shows each title literally.
const BACKSLASH_TITLES: [(&str, &str); 3] = [
    ("flyingrobots/geordi#3", r"Path C:\temp\new"),
    ("flyingrobots/echo#5", r"Escapes \N and \G and \l stay text"),
    ("flyingrobots/bunny#110", r"Ends with a backslash \"),
];

/// Compares the three files with the golden files in `dir`, or writes them
/// under `TASKALISK_BLESS`.
fn check_golden(dir: &std::path::Path, got: &Files, failures: &mut Vec<String>) {
    let bless = std::env::var_os("TASKALISK_BLESS").is_some();
    for (name, text) in [
        ("dag.json", &got.json),
        ("dag.md", &got.markdown),
        ("dag.dot", &got.dot),
    ] {
        let path = dir.join(name);
        if bless {
            fs::create_dir_all(dir).expect("mkdir");
            fs::write(&path, text).expect("write the golden file");
        } else if fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            failures.push(format!(
                "{}/{name} differs (TASKALISK_BLESS=1 rewrites it):\n{text}",
                dir.display()
            ));
        }
    }
}

#[test]
fn the_golden_fixtures_write_their_golden_files() {
    let root = fixtures().join("artifacts");
    let mut failures = Vec::new();
    for case in GOLDEN {
        let got = files(case).expect("an ok plan");
        check_golden(&root.join(case), &got, &mut failures);
        // The diagram is the one CI parses with Mermaid (decision 0014).
        let parsed = fs::read_to_string(
            fixtures()
                .join("views/rust")
                .join(format!("{case}.status.mmd")),
        )
        .expect("the golden status diagram");
        assert_eq!(fenced(&got.markdown), parsed, "{case}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    let on_disk: BTreeSet<String> = fs::read_dir(&root)
        .expect("the golden directory")
        .map(|e| e.expect("entry").file_name().into_string().expect("UTF-8"))
        .collect();
    let mut want: BTreeSet<String> = GOLDEN.iter().map(|c| (*c).to_owned()).collect();
    want.insert(BACKSLASHES.to_owned());
    assert_eq!(on_disk, want, "a golden directory without a case, or none");
}

#[test]
fn titles_with_backslashes_write_their_golden_files() {
    const CASE: &str = "golden-plan-rich--every-status";
    let mut display = display(CASE);
    for (id, title) in BACKSLASH_TITLES {
        let id = issue_dag_core::IssueRef::parse(id).expect("an id");
        display.titles.insert(id, title.to_owned());
    }
    let got = files_with(CASE, Some(&display)).expect("an ok plan");
    let mut failures = Vec::new();
    check_golden(
        &fixtures().join("artifacts").join(BACKSLASHES),
        &got,
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // Each title reaches its DOT label whole, as the characters it holds.
    let dot = dot_syntax::parse(&got.dot).expect("DOT");
    for (id, title) in BACKSLASH_TITLES {
        let (_, attributes) = dot.nodes.iter().find(|(n, _)| n == id).expect("the node");
        let label = dot_syntax::unescape(&attributes["label"]).expect("only \\\\");
        assert_eq!(label, format!("{id}: {title}"));
    }
}

#[test]
fn the_markdown_is_the_emit_mermaid_text_and_its_legend_for_every_fixture() {
    let mut witnesses = 0;
    for case in cases() {
        let display = display(&case);
        let (parameters, outcome) = planned(&case).expect("planned");
        let Some(diagram) =
            view(&parameters, &outcome, Some(&display), View::StatusMermaid).expect("a view")
        else {
            continue;
        };
        let got = files(&case).expect("a plan with a view has artifacts");
        assert_eq!(
            got.markdown,
            format!("```mermaid\n{diagram}\n```\n\n{LEGEND}\n"),
            "{case}"
        );
        witnesses += 1;
    }
    assert!(witnesses > 100, "too few diagrams: {witnesses}");
}

#[test]
fn a_plan_has_artifacts_exactly_when_it_is_ok() {
    let (mut ok, mut not_ok) = (0, 0);
    for case in cases() {
        let (parameters, outcome) = planned(&case).expect("planned");
        let plan = &lines(&parameters, &outcome, None).expect("rendered")[0];
        let graph = artifacts::graph(&parameters, &outcome, None).expect("a graph or none");
        assert_eq!(graph.is_some(), plan["ok"] == true, "{case}");
        if graph.is_some() {
            ok += 1;
        } else {
            not_ok += 1;
        }
    }
    assert!(ok > 100 && not_ok > 10, "ok {ok}, not ok {not_ok}");
    assert!(
        files("graph-cycle").is_none(),
        "a cyclic plan has no artifacts"
    );
}

/// The graph says what the compiler's result lines say: the renderer does
/// not recompute readiness, rank or the critical path.
#[test]
fn the_graph_is_the_compilers_result_for_every_fixture() {
    let mut witnesses = 0;
    for case in cases() {
        let display = display(&case);
        let (parameters, outcome) = planned(&case).expect("planned");
        let results = lines(&parameters, &outcome, Some(&display)).expect("rendered");
        let Some(got) = files(&case) else { continue };
        let graph = &got.graph;
        let plan = &results[0];
        let of = |event: &'static str| results.iter().filter(move |l| l["event"] == event);
        assert_eq!(graph["_schema"]["id"], GRAPH_SCHEMA.0, "{case}");
        assert_eq!(graph["artifact_hash"], plan["artifact_hash"], "{case}");
        assert_eq!(graph["frontier"], plan["frontier"], "{case}");
        assert_eq!(
            graph["critical_path"], plan["metrics"]["critical_path"],
            "{case}"
        );
        let waves: Vec<Value> = of("wave").map(|w| w["ids"].clone()).collect();
        let graph_waves: Vec<Value> = items(&graph["waves"])
            .iter()
            .map(|w| w["ids"].clone())
            .collect();
        assert_eq!(graph_waves, waves, "{case}");
        let reduced: BTreeSet<(String, String)> = of("edge")
            .map(|e| (text(&e["from"]), text(&e["to"])))
            .collect();
        let graph_reduced: BTreeSet<(String, String)> = items(&graph["edges"]["reduced"])
            .iter()
            .map(|e| (text(&e["from"]), text(&e["to"])))
            .collect();
        assert_eq!(graph_reduced, reduced, "{case}");
        for line in of("frontier_node").chain(of("node")) {
            let id = &line["id"];
            let node = items(&graph["nodes"])
                .iter()
                .find(|n| &n["id"] == id)
                .unwrap_or_else(|| panic!("{case}: {id} is not a node"));
            assert_eq!(node["wave"], line["wave"], "{case} {id}");
            assert_eq!(node["status"], line["status"], "{case} {id}");
            assert_eq!(node["title"], line["title"], "{case} {id}");
            assert_eq!(node["opaque"], line["opaque"], "{case} {id}");
            assert_eq!(node["milestone"], Value::Null, "{case} {id}");
            let rank = line.get("rank").cloned().unwrap_or(Value::Null);
            assert_eq!(node["rank"], rank, "{case} {id}");
            witnesses += 1;
        }
    }
    assert!(witnesses > 300, "too few nodes compared: {witnesses}");
}

#[test]
fn the_three_files_draw_the_same_nodes_edges_and_states_for_every_fixture() {
    let mut witnesses = 0;
    for case in cases() {
        let Some(got) = files(&case) else { continue };
        let from_graph = graph_drawn(&got.graph);
        assert_eq!(
            mermaid_drawn(fenced(&got.markdown)),
            from_graph,
            "{case}: dag.md"
        );
        assert_eq!(dot_drawn(&got.dot), from_graph, "{case}: dag.dot");
        witnesses += from_graph.states.len();
    }
    assert!(witnesses > 300, "too few nodes compared: {witnesses}");
}

#[test]
fn every_graph_validates_against_its_schema() {
    let mut child = Command::new("python3")
        .current_dir(root().join("tests"))
        .arg("validate_lines.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 runs");
    let mut count = 0;
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        for case in cases() {
            let Some(got) = files(&case) else { continue };
            writeln!(stdin, "{}", got.graph).expect("written");
            count += 1;
        }
    }
    let out = child.wait_with_output().expect("the validator ends");
    assert!(
        out.status.success(),
        "graphs do not validate:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(count > 100, "too few graphs: {count}");
}

#[test]
fn dag_json_is_the_graph_as_indented_json_with_a_final_line_feed() {
    let got = files("golden-plan-rich--every-status").expect("an ok plan");
    let reread: Value = serde_json::from_str(&got.json).expect("JSON");
    assert_eq!(reread, got.graph);
    assert!(got.json.ends_with("}\n") && got.json.starts_with("{\n  \""));
}

#[test]
fn an_empty_graph_draws_no_node() {
    let got = files("d6-not-admitted-root").expect("an ok plan with no node");
    assert_eq!(got.graph["nodes"], Value::Array(Vec::new()));
    assert_eq!(got.graph["waves"], Value::Array(Vec::new()));
    let empty = Drawn {
        states: BTreeMap::new(),
        edges: BTreeSet::new(),
    };
    assert_eq!(mermaid_drawn(fenced(&got.markdown)), empty);
    assert_eq!(dot_drawn(&got.dot), empty);
}

#[test]
fn a_single_node_is_the_frontier_and_the_critical_path() {
    let got = files("d1-seeds-are-the-open-home-issues").expect("an ok plan");
    let nodes = items(&got.graph["nodes"]);
    assert_eq!(nodes.len(), 1, "{}", got.graph);
    let id = &nodes[0]["id"];
    assert_eq!(got.graph["frontier"], Value::Array(vec![id.clone()]));
    assert_eq!(got.graph["critical_path"], Value::Array(vec![id.clone()]));
    assert_eq!(nodes[0]["state"], "open");
    assert_eq!(nodes[0]["rank"], 1);
    assert_eq!(dot_drawn(&got.dot).states.len(), 1);
}

#[test]
fn an_opaque_node_is_blocked_in_every_file() {
    let got = files("d7-no-frontmatter-is-opaque").expect("an ok plan");
    let opaque: Vec<&Value> = items(&got.graph["nodes"])
        .iter()
        .filter(|n| n["opaque"] == true)
        .collect();
    assert_eq!(opaque.len(), 1, "{}", got.graph);
    let id = text(&opaque[0]["id"]);
    assert_eq!(opaque[0]["state"], "blocked");
    assert_eq!(mermaid_drawn(fenced(&got.markdown)).states[&id], "blocked");
    assert_eq!(dot_drawn(&got.dot).states[&id], "blocked");
}

#[test]
fn a_done_prerequisite_is_a_done_node_with_a_dotted_edge_in_every_file() {
    let got = files("g2-not-planned-satisfies").expect("an ok plan");
    let done: Vec<&Value> = items(&got.graph["nodes"])
        .iter()
        .filter(|n| n["state"] == "done")
        .collect();
    assert_eq!(done.len(), 1, "{}", got.graph);
    let id = text(&done[0]["id"]);
    assert_eq!(done[0]["wave"], Value::Null);
    let completed = items(&got.graph["edges"]["completed"]);
    assert_eq!(completed.len(), 1, "{}", got.graph);
    assert_eq!(text(&completed[0]["from"]), id);
    // A completed prerequisite is declared, never reduced.
    assert!(items(&got.graph["edges"]["declared"]).contains(&completed[0]));
    assert!(!items(&got.graph["edges"]["reduced"]).contains(&completed[0]));
    let dot = dot_syntax::parse(&got.dot).expect("DOT");
    let (_, attributes) = dot
        .nodes
        .iter()
        .find(|(n, _)| *n == id)
        .expect("the done node");
    assert!(attributes["style"].contains("dashed"), "{attributes:?}");
    assert!(
        dot_drawn(&got.dot)
            .edges
            .iter()
            .any(|(from, _, dotted)| *from == id && *dotted)
    );
}

#[test]
fn hostile_titles_are_escaped_in_every_file() {
    const CASE: &str = "golden-plan-rich--every-status--titles";
    let display = display(CASE);
    assert!(
        display.titles.values().any(|t| t.contains("<script>")),
        "the fixture holds hostile titles"
    );
    let got = files(CASE).expect("an ok plan");
    // The graph holds each title as data, as the result lines do.
    for node in items(&got.graph["nodes"])
        .iter()
        .filter(|n| n["state"] != "done")
    {
        let id = issue_dag_core::IssueRef::parse(&text(&node["id"])).expect("an id");
        assert_eq!(
            node["title"].as_str(),
            display.titles.get(&id).map(String::as_str)
        );
    }
    // A DOT label holds no Graphviz escape, control or line break, and
    // starts with its issue id.
    let dot = dot_syntax::parse(&got.dot).expect("DOT");
    for (id, attributes) in &dot.nodes {
        let label = dot_syntax::unescape(&attributes["label"]).expect("only \\\\ and \\\"");
        assert!(label.starts_with(&format!("{id}: ")), "{label:?}");
        assert!(!label.chars().any(char::is_control), "{label:?}");
        assert!(
            !label
                .chars()
                .any(|c| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')),
            "{label:?}"
        );
    }
    // The Mermaid diagram is the hostile-title golden diagram.
    let parsed = fs::read_to_string(
        fixtures()
            .join("views/rust")
            .join(format!("{CASE}.status.mmd")),
    )
    .expect("the golden status diagram");
    assert_eq!(fenced(&got.markdown), parsed);
}

#[test]
fn no_untrusted_title_reaches_an_artifact() {
    const CASE: &str = "trust-untrusted-editor--untrusted-editors";
    const UNTRUSTED: &str = "flyingrobots/geordi#1";
    let bundle = load(&bundle_text(CASE)).expect("bundle");
    let mut display = Display::default();
    for id in bundle.observations.issues.keys() {
        display.titles.insert(
            id.clone(),
            format!("HOSTILE {} issue {} title", id.repo(), id.number()),
        );
    }
    let got = files_with(CASE, Some(&display)).expect("an ok plan");
    for (name, text) in [
        ("dag.json", &got.json),
        ("dag.md", &got.markdown),
        ("dag.dot", &got.dot),
        ("dag.html", &got.html),
    ] {
        assert!(
            !text.contains("HOSTILE geordi issue 1 title"),
            "{name}:\n{text}"
        );
        assert!(
            text.contains(UNTRUSTED),
            "{name}: the untrusted issue is a node:\n{text}"
        );
        assert!(text.contains("(untrusted issue)"), "{name}:\n{text}");
        assert!(
            text.contains("HOSTILE echo issue 5 title"),
            "{name}: no trusted title:\n{text}"
        );
    }
}

/// A backslash in a title is doubled in `dag.dot`, so it can never start a
/// Graphviz escape (`\N` is the node's name, `\G` the graph's, `\l` a
/// left-justified line break), and a quote can never close the string.
#[test]
fn a_title_cannot_start_a_graphviz_escape() {
    const CASE: &str = "golden-plan-rich--every-status";
    const TITLE: &str = r#"a\Nb \G "q" \\ \l end\"#;
    let mut display = display(CASE);
    let id = issue_dag_core::IssueRef::parse("flyingrobots/echo#5").expect("an id");
    display.titles.insert(id, TITLE.to_owned());
    let got = files_with(CASE, Some(&display)).expect("an ok plan");
    let dot = dot_syntax::parse(&got.dot).unwrap_or_else(|e| panic!("{e}:\n{}", got.dot));
    let (_, attributes) = dot
        .nodes
        .iter()
        .find(|(n, _)| n == "flyingrobots/echo#5")
        .expect("the node");
    // Oracle: the title as the status diagram shows it (C5: `"` becomes
    // `'`), every character kept, then each `\` doubled for DOT.
    assert_eq!(
        attributes["label"],
        r"flyingrobots/echo#5: a\\Nb \\G 'q' \\\\ \\l end\\"
    );
    assert_eq!(
        dot_syntax::unescape(&attributes["label"]).expect("only \\\\"),
        r"flyingrobots/echo#5: a\Nb \G 'q' \\ \l end\"
    );
}
