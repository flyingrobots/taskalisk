//! `dag.html`, the self-contained DAG viewer every `ok` plan writes beside
//! its receipt (flyingrobots/taskalisk#236).
//!
//! The page inlines a pinned Pele release, its style, its script and the
//! graph's data; Pele draws the status diagram of `dag.md` with its nodes
//! grouped by milestone. These tests read the page as text: what it
//! holds, what it may load, how the data block is escaped, which nodes
//! the diagram draws and in which group. `tests/viewer_browser.rs` opens
//! the page in a browser.
//!
//! Test plan of the issue: the golden page of the fixture plan with its
//! data block compared exactly; a graph without milestones, with one node,
//! with 500 nodes; a title holding `</script>`; a milestone title with
//! markup; random titles that never add an element (C5); an untrusted
//! issue's title, which never appears (C3, in `tests/artifacts.rs`).

#[allow(dead_code, reason = "each test crate uses part of the shared fixtures")]
mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use common::{cases, display_of, fixtures, planned, python, root, script_hash, synthetic};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use taskalisk::artifacts::{self, viewer};

fn graph_of(case: &str) -> Option<Value> {
    let (parameters, outcome) = planned(case).unwrap_or_else(|e| panic!("{case}: {e}"));
    let display = display_of(&python(case));
    artifacts::graph(&parameters, &outcome, Some(&display)).unwrap_or_else(|e| panic!("{e:?}"))
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

/// The inline `<script>` elements of a page: their opening tag and their
/// text.
fn scripts(page: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find("<script") {
        let open_end = rest[start..].find('>').expect("an opening tag") + start + 1;
        let close = rest[open_end..].find("</script>").expect("a closing tag") + open_end;
        out.push((&rest[start..open_end], &rest[open_end..close]));
        rest = &rest[close + "</script>".len()..];
    }
    out
}

/// The data block's text, as it stands in the page.
fn data_text(page: &str) -> &str {
    scripts(page)
        .into_iter()
        .find(|(tag, _)| tag.contains(r#"id="dag-data""#))
        .map(|(tag, body)| {
            assert!(tag.contains(r#"type="application/json""#), "{tag}");
            body
        })
        .expect("a data block")
}

/// The data block's value.
fn data_of(page: &str) -> Value {
    serde_json::from_str(data_text(page)).expect("the data block is JSON")
}

/// What the diagram's subgraphs hold: each group's key with its label, and
/// each node key with the stack of subgraph keys it is drawn inside.
struct Nesting {
    groups: Vec<(String, String)>,
    inside: BTreeMap<String, Vec<String>>,
}

fn nesting(diagram: &str) -> Nesting {
    let mut stack: Vec<String> = Vec::new();
    let mut groups = Vec::new();
    let mut inside = BTreeMap::new();
    for line in diagram.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("subgraph ") {
            let (key, label) = rest.split_once("[\"").expect("a labelled subgraph");
            groups.push((key.to_owned(), label.trim_end_matches("\"]").to_owned()));
            stack.push(key.to_owned());
        } else if line == "end" {
            stack.pop().expect("an end closes a subgraph");
        } else if let Some((key, _)) = line.split_once("[\"") {
            assert!(
                inside.insert(key.to_owned(), stack.clone()).is_none(),
                "{key} is drawn twice"
            );
        }
    }
    assert!(stack.is_empty(), "every subgraph ends");
    Nesting { groups, inside }
}

/// The lines of a diagram that are not subgraph headers or ends, trimmed
/// and sorted: its nodes, edges, links and classes.
fn drawn_lines(diagram: &str) -> Vec<String> {
    let mut lines: Vec<String> = diagram
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("subgraph ") && *l != "end")
        .map(str::to_owned)
        .collect();
    lines.sort();
    lines
}

/// The diagram inside `dag.md`'s `mermaid` fence.
fn fenced(markdown: &str) -> &str {
    let start = markdown.find("```mermaid\n").expect("a mermaid fence") + "```mermaid\n".len();
    let end = markdown[start..].find("\n```").expect("a closing fence") + start;
    &markdown[start..end]
}

/// The tags a page opens or closes, in order: `<name` or `</name`, `<!`
/// for a doctype or comment.
fn tags(page: &str) -> Vec<String> {
    let bytes = page.as_bytes();
    let mut out = Vec::new();
    for (i, _) in page.match_indices('<') {
        let name: String = page[i + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '!' | '-'))
            .collect();
        if bytes
            .get(i + 1)
            .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'/' || *b == b'!')
        {
            out.push(name.to_ascii_lowercase());
        }
    }
    out
}

#[test]
fn the_page_loads_nothing_and_runs_only_its_own_scripts() {
    let graph = graph_of("golden-plan-rich--every-status").expect("an ok plan");
    let page = artifacts::html(&graph);
    assert!(
        page.starts_with("<!doctype html>\n"),
        "{}",
        &page[..page.len().min(200)]
    );
    // Nothing is fetched: no source, stylesheet, import, frame or URL in
    // the page's own markup or style. Links are the diagram's, made from
    // the data at run time.
    let markup: String = {
        let mut out = page.clone();
        for (_, body) in scripts(&page) {
            out = out.replacen(body, "", 1);
        }
        out
    };
    for needle in [
        " src=", "<link", "@import", "url(", "<iframe", "<object", "<embed", "srcset",
    ] {
        assert!(!markup.contains(needle), "the page's markup holds {needle}");
    }
    // A policy forbids every load and allows exactly the inline scripts.
    let policy_start = page
        .find(r#"<meta http-equiv="Content-Security-Policy" content=""#)
        .expect("a content security policy")
        + r#"<meta http-equiv="Content-Security-Policy" content=""#.len();
    let policy = &page[policy_start..policy_start + page[policy_start..].find('"').expect("end")];
    let directives: BTreeMap<&str, Vec<&str>> = policy
        .split(';')
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(|d| {
            let mut words = d.split_whitespace();
            (words.next().expect("a name"), words.collect())
        })
        .collect();
    assert_eq!(directives["default-src"], ["'none'"], "{policy}");
    assert_eq!(directives["connect-src"], ["'none'"], "{policy}");
    assert_eq!(directives["form-action"], ["'none'"], "{policy}");
    assert_eq!(directives["base-uri"], ["'none'"], "{policy}");
    let executable: BTreeSet<String> = scripts(&page)
        .iter()
        .filter(|(tag, _)| !tag.contains("application/json"))
        .map(|(_, body)| script_hash(body))
        .collect();
    let allowed: BTreeSet<String> = directives["script-src"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    assert_eq!(allowed, executable, "{policy}");
    assert_eq!(executable.len(), 2, "Pele and the viewer's own script");
}

#[test]
fn every_node_of_dag_json_is_drawn_for_every_fixture() {
    let mut witnesses = 0;
    for case in cases() {
        let Some(graph) = graph_of(&case) else {
            continue;
        };
        let page = artifacts::html(&graph);
        let data = data_of(&page);
        assert_eq!(data["graph"], graph, "{case}: the data holds dag.json");
        let drawn = nesting(text(&data["diagram"])).inside;
        let listed: Vec<&str> = items(&data["nodes"])
            .iter()
            .map(|n| text(&n["id"]))
            .collect();
        let want: Vec<&str> = items(&graph["nodes"])
            .iter()
            .map(|n| text(&n["id"]))
            .collect();
        assert_eq!(listed, want, "{case}: every node, in the graph's order");
        for node in items(&data["nodes"]) {
            assert!(
                drawn.contains_key(text(&node["key"])),
                "{case}: {} is not drawn",
                node["id"]
            );
        }
        assert_eq!(drawn.len(), want.len(), "{case}: no other node is drawn");
        witnesses += 1;
    }
    assert!(witnesses > 100, "too few pages: {witnesses}");
}

#[test]
fn the_diagram_is_dag_mds_regrouped_by_milestone_for_every_fixture() {
    for case in cases() {
        let Some(graph) = graph_of(&case) else {
            continue;
        };
        let diagram = viewer::diagram(&graph);
        let markdown = artifacts::markdown(&graph);
        assert_eq!(
            drawn_lines(&diagram),
            drawn_lines(fenced(&markdown)),
            "{case}: the same nodes, edges, links and classes as dag.md"
        );
        assert_eq!(text(&data_of(&artifacts::html(&graph))["diagram"]), diagram);
    }
}

#[test]
fn each_link_is_the_canonical_issue_url() {
    let graph = graph_of("golden-plan-rich--every-status").expect("an ok plan");
    let data = data_of(&artifacts::html(&graph));
    let diagram = text(&data["diagram"]);
    for node in items(&data["nodes"]) {
        let (repo, number) = text(&node["id"]).split_once('#').expect("an id");
        let url = format!("https://github.com/{repo}/issues/{number}");
        assert_eq!(text(&node["url"]), url);
        assert!(
            diagram.contains(&format!("  click {} \"{url}\"", text(&node["key"]))),
            "{url}"
        );
    }
    // Every link the diagram makes is on github.com.
    for line in diagram
        .lines()
        .filter(|l| l.trim_start().starts_with("click "))
    {
        assert!(line.contains(" \"https://github.com/"), "{line}");
    }
    // A display URL elsewhere never becomes a link.
    let mut graph = graph;
    graph["nodes"][0]["url"] = json!("https://evil.example/issues/1");
    let data = data_of(&artifacts::html(&graph));
    assert!(!data["diagram"].to_string().contains("evil.example"));
    assert!(
        items(&data["nodes"])
            .iter()
            .all(|n| text(&n["url"]).starts_with("https://github.com/"))
    );
}

#[test]
fn nodes_sit_inside_their_milestones_group() {
    let milestones = |i: usize| match i % 4 {
        0 | 2 => json!("Beta"),
        1 => json!("Alpha"),
        _ => Value::Null,
    };
    let mut graph = synthetic(12, |i| format!("task {i}"), milestones);
    // The same milestone title in another repository is another group.
    graph["nodes"][11]["id"] = json!("flyingrobots/bunny#12");
    graph["nodes"][11]["milestone"] = json!("Beta");
    graph["waves"][0]["ids"][11] = json!("flyingrobots/bunny#12");
    let data = data_of(&artifacts::html(&graph));
    let nested = nesting(text(&data["diagram"]));
    let labels: BTreeMap<&str, &str> = items(&data["groups"])
        .iter()
        .map(|g| (text(&g["key"]), text(&g["label"])))
        .collect();
    let mut want_labels: Vec<&str> = labels.values().copied().collect();
    want_labels.sort_unstable();
    assert_eq!(
        want_labels,
        [
            "No milestone",
            "flyingrobots/bunny: Beta",
            "flyingrobots/echo: Alpha",
            "flyingrobots/echo: Beta",
        ]
    );
    let milestone_of: BTreeMap<&str, &Value> = items(&graph["nodes"])
        .iter()
        .map(|n| (text(&n["id"]), &n["milestone"]))
        .collect();
    for node in items(&data["nodes"]) {
        let key = text(&node["key"]);
        let group = text(&node["group"]);
        let id = text(&node["id"]);
        let repo = id.split_once('#').expect("an id").0;
        let want = match milestone_of[id] {
            Value::String(m) => format!("{repo}: {m}"),
            _ => "No milestone".to_owned(),
        };
        assert_eq!(labels[group], want, "{id}");
        assert_eq!(
            nested.inside[key].first().map(String::as_str),
            Some(group),
            "{id} sits inside its group"
        );
    }
    // Each group's label is in the diagram, and grouping draws no edge.
    for (key, label) in &nested.groups {
        if let Some(want) = labels.get(key.as_str()) {
            assert_eq!(label.replace("#58;", ":"), *want);
        }
    }
    let edges = text(&data["diagram"])
        .lines()
        .filter(|l| l.contains("-->") || l.contains("-.->"))
        .count();
    assert_eq!(edges, items(&graph["edges"]["reduced"]).len());
}

#[test]
fn a_graph_without_milestones_is_one_group() {
    let graph = synthetic(7, |i| format!("task {i}"), |_| Value::Null);
    let data = data_of(&artifacts::html(&graph));
    let groups = items(&data["groups"]);
    assert_eq!(groups.len(), 1, "{groups:?}");
    assert_eq!(groups[0]["label"], "No milestone");
    assert!(
        items(&data["nodes"])
            .iter()
            .all(|n| n["group"] == groups[0]["key"])
    );
}

#[test]
fn one_node_is_drawn() {
    let graph = synthetic(1, |_| "the only task".to_owned(), |_| Value::Null);
    let data = data_of(&artifacts::html(&graph));
    assert_eq!(nesting(text(&data["diagram"])).inside.len(), 1);
    assert_eq!(items(&data["nodes"]).len(), 1);
}

#[test]
fn five_hundred_nodes_are_drawn_none_dropped() {
    let graph = synthetic(
        500,
        |i| format!("task {i} with a title long enough to wrap in its box"),
        |i| json!(format!("M{}", i % 12)),
    );
    let page = artifacts::html(&graph);
    let data = data_of(&page);
    let nested = nesting(text(&data["diagram"]));
    assert_eq!(nested.inside.len(), 500);
    assert_eq!(items(&data["nodes"]).len(), 500);
    assert_eq!(items(&data["groups"]).len(), 12);
}

#[test]
fn a_title_holding_a_script_end_tag_stays_text() {
    let hostile = "</script><script>alert(1)</script><img src=x onerror=alert(2)>&amp;\u{2028}";
    let graph = synthetic(
        3,
        |_| hostile.to_owned(),
        |_| json!("<b>bold</b> & </script>"),
    );
    let page = artifacts::html(&graph);
    let plain = artifacts::html(&synthetic(3, |_| "x".to_owned(), |_| json!("m")));
    assert_eq!(tags(&page), tags(&plain), "no element is added");
    let block = data_text(&page);
    for byte in ['<', '>', '&', '\u{2028}'] {
        assert!(!block.contains(byte), "the data block holds {byte:?} raw");
    }
    let data = data_of(&page);
    assert_eq!(
        data["graph"]["nodes"][0]["title"], hostile,
        "the title survives as data"
    );
    assert_eq!(
        text(&data["groups"][0]["label"]),
        "flyingrobots/echo: <b>bold</b> & </script>"
    );
    // The diagram's group label holds no markup Mermaid could read.
    let diagram = text(&data["diagram"]);
    let group = nesting(diagram).groups[0].1.clone();
    assert!(!group.contains('<') && !group.contains('>'), "{group}");
}

/// A deterministic generator: xorshift64*.
struct Random(u64);

impl Random {
    const fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn title(&mut self) -> String {
        const PIECES: [&str; 16] = [
            "<",
            ">",
            "&",
            "\"",
            "'",
            "</script>",
            "<!--",
            "-->",
            "<svg onload=x>",
            "]]>",
            "\u{2028}",
            "\u{202e}",
            "\\",
            "#58;",
            "`",
            "a",
        ];
        let len = self.next() % 12;
        (0..len)
            .map(|_| {
                let r = self.next();
                if r.is_multiple_of(3) {
                    char::from_u32(u32::try_from(r >> 8).unwrap_or(0) % 0x3000)
                        .map_or_else(String::new, String::from)
                } else {
                    PIECES[usize::try_from(r >> 4).unwrap_or(0) % PIECES.len()].to_owned()
                }
            })
            .collect()
    }
}

#[test]
fn random_titles_never_add_an_element() {
    let plain = tags(&artifacts::html(&synthetic(
        6,
        |_| "x".to_owned(),
        |_| json!("m"),
    )));
    let mut random = Random(0x5eed_0236);
    for round in 0..200 {
        let titles: Vec<String> = (0..6).map(|_| random.title()).collect();
        let milestone = random.title();
        let graph = synthetic(6, |i| titles[i].clone(), |_| json!(milestone.clone()));
        let page = artifacts::html(&graph);
        assert_eq!(
            tags(&page),
            plain,
            "round {round}: {titles:?} {milestone:?}"
        );
        assert_eq!(data_of(&page)["graph"], graph, "round {round}");
    }
}

/// The WCAG 2 relative luminance of `#rrggbb`.
fn luminance(hex: &str) -> f64 {
    let hex = hex.strip_prefix('#').expect("a #rrggbb colour");
    let channel = |i: usize| {
        let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).expect("hex")) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.0722f64.mul_add(
        channel(4),
        0.2126f64.mul_add(channel(0), 0.7152 * channel(2)),
    )
}

fn contrast(a: &str, b: &str) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn the_legend_passes_wcag_aa_in_light_and_dark_themes() {
    // The oracle is right: black on white is 21:1.
    assert!((contrast("#000000", "#ffffff") - 21.0).abs() < 1e-9);
    let page = artifacts::html(&graph_of("golden-plan-rich--every-status").expect("ok"));
    assert_eq!(viewer::THEMES.len(), 2);
    for theme in viewer::THEMES {
        for (name, colour) in [("text", theme.text), ("muted", theme.muted)] {
            let ratio = contrast(colour, theme.background);
            assert!(ratio >= 4.5, "{}: {name} text {ratio:.2}:1", theme.name);
            assert!(
                page.contains(colour),
                "{}: the page uses {colour}",
                theme.name
            );
        }
        for entry in viewer::LEGEND {
            // The swatch's edge is a graphic (3:1); its mark and words are
            // text on its fill (4.5:1).
            let edge = contrast(entry.stroke, theme.background);
            assert!(
                edge >= 3.0,
                "{} {}: edge {edge:.2}:1",
                theme.name,
                entry.state
            );
            let mark = contrast(entry.text, entry.fill);
            assert!(mark >= 4.5, "{}: mark {mark:.2}:1", entry.state);
        }
    }
    // Every state has its colours, a mark that is not a colour, and words.
    let states: Vec<&str> = viewer::LEGEND.iter().map(|e| e.state).collect();
    assert_eq!(
        states,
        [
            "done", "open", "wip", "active", "review", "blocked", "parked"
        ]
    );
    let marks: BTreeSet<&str> = viewer::LEGEND.iter().map(|e| e.mark).collect();
    assert_eq!(marks.len(), viewer::LEGEND.len(), "each mark is its own");
    for entry in viewer::LEGEND {
        assert!(!entry.mark.trim().is_empty() && !entry.words.is_empty());
        assert!(
            page.contains(entry.words),
            "the legend says {}",
            entry.words
        );
        assert!(page.contains(entry.mark), "the legend shows {}", entry.mark);
    }
    assert!(viewer::LEGEND.iter().any(|e| e.state == "done" && e.dashed));
}

#[test]
fn the_page_is_usable_by_keyboard() {
    let page = artifacts::html(&graph_of("golden-plan-rich--every-status").expect("ok"));
    for control in ["zoom-in", "zoom-out", "fit"] {
        assert!(
            page.contains(&format!(r#"<button type="button" id="{control}""#)),
            "a {control} button"
        );
    }
    assert!(
        page.contains(r#"id="viewport" tabindex="0""#),
        "the diagram takes focus"
    );
    assert!(page.contains(":focus-visible"), "focus is visible");
}

/// The search box (flyingrobots/taskalisk#237) is a labelled combobox
/// over a listbox of results, with a live region for their count;
/// `tests/viewer_browser.rs` works it in a browser.
#[test]
fn the_page_has_a_labelled_search_box() {
    let page = artifacts::html(&graph_of("golden-plan-rich--every-status").expect("ok"));
    assert!(page.contains(r#"<form role="search""#), "a search landmark");
    assert!(page.contains(r#"<label for="search">"#), "a label");
    let input = page
        .find(r#"<input id="search""#)
        .map(|i| &page[i..i + page[i..].find('>').expect("an end")])
        .expect("a search box");
    for attribute in [
        r#"type="search""#,
        r#"role="combobox""#,
        r#"aria-autocomplete="list""#,
        r#"aria-expanded="false""#,
        r#"aria-controls="search-results""#,
    ] {
        assert!(input.contains(attribute), "{attribute} in {input}");
    }
    assert!(page.contains(r#"<ul id="search-results" role="listbox""#));
    assert!(page.contains(r#"<p id="search-status" role="status""#));
}

/// The vendored Pele and its recorded release, `vendor/pele/RELEASE`.
#[test]
fn the_vendored_pele_matches_its_recorded_release() {
    let dir: PathBuf = root().join("crates/taskalisk/vendor/pele");
    let release = fs::read_to_string(dir.join("RELEASE")).expect("the recorded release");
    let field = |name: &str| -> String {
        release
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{name}=")))
            .unwrap_or_else(|| panic!("RELEASE names {name}"))
            .to_owned()
    };
    let script = fs::read(dir.join("pele.global.js")).expect("the vendored script");
    assert_eq!(field("version"), "1.13.0");
    assert_eq!(field("file_sha256"), sha256_hex(&script));
    assert_eq!(
        field("tarball"),
        "https://registry.npmjs.org/pele/-/pele-1.13.0.tgz"
    );
    assert_eq!(
        field("tarball_sha256"),
        "00f879d86c5a6ece897ef70e18fd228a9952bba338a0cb1293b373900d7414bd"
    );
    assert_eq!(field("file"), "package/dist/pele.global.js");
    assert_eq!(viewer::PELE.version, field("version"));
    assert_eq!(viewer::PELE.sha256, field("file_sha256"));
    assert_eq!(viewer::PELE.source.as_bytes(), script.as_slice());
    // The page carries the script byte for byte, and the full licence.
    let page = artifacts::html(&synthetic(1, |_| "x".to_owned(), |_| Value::Null));
    assert!(
        scripts(&page)
            .iter()
            .any(|(_, body)| body.as_bytes() == script.as_slice())
    );
    let licence = fs::read_to_string(dir.join("LICENSE")).expect("the licence");
    assert!(licence.starts_with("MIT License\n\nCopyright (c) 2026 kepano"));
    let escaped = licence
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    assert!(page.contains(&escaped), "the page inlines the licence");
    let notice = fs::read_to_string(root().join("NOTICE")).expect("NOTICE");
    assert!(
        notice.contains("Pele 1.13.0"),
        "NOTICE names the vendored file"
    );
    assert!(notice.contains("crates/taskalisk/vendor/pele/LICENSE"));
}

/// The golden page of the fixture plan, with Pele left out, and the data
/// block of every golden fixture, compared exactly
/// (`TASKALISK_BLESS=1` rewrites them).
#[test]
fn the_golden_fixtures_write_their_golden_page_and_data() {
    let bless = std::env::var_os("TASKALISK_BLESS").is_some();
    let mut failures = Vec::new();
    let mut check = |path: PathBuf, got: &str| {
        if bless {
            fs::write(&path, got).expect("write the golden file");
        } else if fs::read_to_string(&path).ok().as_deref() != Some(got) {
            failures.push(format!(
                "{} differs (TASKALISK_BLESS=1 rewrites it)",
                path.display()
            ));
        }
    };
    for case in [
        "golden-plan-rich--every-status",
        "golden-plan-rich--every-status--titles",
        "d6-not-admitted-root",
        "d7-no-frontmatter-is-opaque",
        "g2-not-planned-satisfies",
    ] {
        let dir = fixtures().join("artifacts").join(case);
        let graph = graph_of(case).expect("an ok plan");
        let page = artifacts::html(&graph);
        check(
            dir.join("dag.html.json"),
            &format!("{}\n", data_text(&page)),
        );
        if case == "golden-plan-rich--every-status" {
            let page = page.replacen(viewer::PELE.source, "/* Pele 1.13.0 */", 1);
            check(dir.join("dag.html"), &page);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
