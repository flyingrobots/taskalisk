//! `dag.html` in a browser (flyingrobots/taskalisk#236): the page loads
//! from `file://` with the network disabled, makes no request, logs
//! nothing to the console, draws every node inside its milestone's group,
//! and its links open GitHub issues in a new tab.
//!
//! The tests are ignored by default: they need `TASKALISK_TEST_CHROME` to
//! name a headless Chrome (`chrome-headless-shell` or Google Chrome). CI's
//! `viewer` job installs a pinned one and runs them with `--ignored`.
//! Chrome runs with name resolution disabled and every request sent to a
//! closed proxy, and prints each console message on stderr; the page's
//! content security policy turns any load it attempts into a console
//! error, so a quiet console is also the "no request" witness.

#[allow(dead_code, reason = "each test crate uses part of the shared fixtures")]
mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{display_of, planned, python, synthetic};
use serde_json::{Value, json};
use taskalisk::artifacts;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// One browser at a time: headless Chrome instances started together stall
/// one another.
static BROWSER: Mutex<()> = Mutex::new(());

fn chrome() -> PathBuf {
    PathBuf::from(std::env::var_os("TASKALISK_TEST_CHROME").expect("a headless Chrome"))
}

/// A scratch directory, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-viewer-browser-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a scratch directory");
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What the browser made of a page: the DOM after its scripts ran, and
/// what Chrome printed.
struct Loaded {
    dom: String,
    log: String,
}

fn load(page: &str) -> Loaded {
    let _one = BROWSER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new();
    let file = scratch.0.join("dag.html");
    fs::write(&file, page).expect("the page is written");
    let profile = scratch.0.join("profile");
    let output = Command::new(chrome())
        .args([
            "--headless",
            "--disable-gpu",
            "--no-first-run",
            "--no-default-browser-check",
            "--disable-background-networking",
            "--disable-component-update",
            "--disable-extensions",
            "--disable-sync",
            "--host-resolver-rules=MAP * ~NOTFOUND",
            "--proxy-server=127.0.0.1:9",
            "--enable-logging=stderr",
            "--v=0",
            "--window-size=1280,900",
            "--virtual-time-budget=10000",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--dump-dom")
        .arg(url(&file))
        .output()
        .expect("Chrome runs");
    let log = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "Chrome failed:\n{log}");
    Loaded {
        dom: String::from_utf8(output.stdout).expect("UTF-8"),
        log,
    }
}

fn url(path: &Path) -> String {
    format!(
        "file://{}",
        path.canonicalize().expect("canonical").display()
    )
}

/// Everything the page itself said on the console, failed to load, or was
/// refused by its policy.
fn complaints(log: &str) -> Vec<&str> {
    log.lines()
        .filter(|l| {
            l.contains("CONSOLE")
                || l.contains("Uncaught")
                || l.contains("Refused")
                || l.contains("net::ERR")
                || l.contains("Content Security Policy")
        })
        .collect()
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[start..start + tag[start..].find('"')?])
}

/// The opening tags of `name` elements in `dom`.
fn opening<'a>(dom: &'a str, name: &str) -> Vec<&'a str> {
    let needle = format!("<{name} ");
    dom.match_indices(&needle)
        .map(|(i, _)| &dom[i..i + dom[i..].find('>').expect("a tag ends")])
        .collect()
}

/// The rendered diagram: what the page wrote into its `#diagram` element.
fn diagram(dom: &str) -> &str {
    let start = dom.find(r#"id="diagram""#).expect("the diagram element");
    let end = dom[start..].find("</svg>").expect("an svg") + start;
    &dom[start..end]
}

/// Checks what every page must show: it rendered, quietly, every node,
/// with a mark, and links that open GitHub issues in a new tab.
fn assert_drawn(loaded: &Loaded, nodes: usize) -> &str {
    let complaints = complaints(&loaded.log);
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
    let html = opening(&loaded.dom, "html");
    let html = html.first().expect("the page marks its html element");
    assert_eq!(attribute(html, "data-viewer"), Some("ok"), "{html}");
    let svg = diagram(&loaded.dom);
    let drawn = opening(svg, "g")
        .into_iter()
        .filter(|t| attribute(t, "class").is_some_and(|c| c.starts_with("pele-node ")))
        .count();
    assert_eq!(drawn, nodes, "every node is drawn");
    let marks = opening(svg, "text")
        .into_iter()
        .filter(|t| attribute(t, "class") == Some("viewer-mark"))
        .count();
    assert_eq!(marks, nodes, "every node has its mark");
    let links = opening(svg, "a");
    assert_eq!(links.len(), nodes, "every node is a link");
    for link in links {
        let href = attribute(link, "href").expect("a link");
        assert!(href.starts_with("https://github.com/"), "{link}");
        assert!(href.contains("/issues/"), "{link}");
        assert_eq!(attribute(link, "target"), Some("_blank"), "{link}");
        assert_eq!(attribute(link, "rel"), Some("noopener"), "{link}");
        assert!(attribute(link, "aria-label").is_some(), "{link}");
    }
    svg
}

fn fixture_page(case: &str) -> (Value, String) {
    let (parameters, outcome) = planned(case).expect("planned");
    let display = display_of(&python(case));
    let graph = artifacts::graph(&parameters, &outcome, Some(&display))
        .expect("rendered")
        .expect("an ok plan");
    let page = artifacts::html(&graph);
    (graph, page)
}

#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn the_fixture_page_loads_offline_without_a_request_or_console_message() {
    let (graph, page) = fixture_page("golden-plan-rich--every-status");
    let loaded = load(&page);
    assert_drawn(&loaded, graph["nodes"].as_array().expect("nodes").len());
}

#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn hostile_titles_stay_text_in_the_browser() {
    let (graph, page) = fixture_page("golden-plan-rich--every-status--titles");
    let loaded = load(&page);
    let svg = assert_drawn(&loaded, graph["nodes"].as_array().expect("nodes").len());
    for element in ["<script", "<img", "<iframe", "<foreignObject", "<b>"] {
        assert!(!svg.contains(element), "{element} in the diagram");
    }
    assert_eq!(
        loaded.dom.matches("<script").count(),
        3,
        "no script is added"
    );
}

/// A title holding `</script>` and a milestone with markup.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn a_script_end_tag_and_markup_stay_text_in_the_browser() {
    let graph = synthetic(
        4,
        |_| "</script><img src=x onerror=alert(1)>".to_owned(),
        |_| json!("<b>bold</b>"),
    );
    let loaded = load(&artifacts::html(&graph));
    let svg = assert_drawn(&loaded, 4);
    assert!(!svg.contains("<img") && !svg.contains("<b>"), "{svg}");
    assert!(
        svg.contains("flyingrobots/echo: (b)bold(/b)"),
        "the group's label"
    );
}

/// The centre of each node lies inside its milestone group's box.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn each_node_sits_inside_its_milestones_box() {
    let graph = synthetic(
        30,
        |i| format!("task {i}"),
        |i| match i % 3 {
            0 => json!("Alpha"),
            1 => json!("Beta"),
            _ => Value::Null,
        },
    );
    let page = artifacts::html(&graph);
    let loaded = load(&page);
    let svg = assert_drawn(&loaded, 30);
    let data: Value = {
        let start = page.find(r#"id="dag-data">"#).expect("data") + r#"id="dag-data">"#.len();
        let end = page[start..].find("</script>").expect("end") + start;
        serde_json::from_str(&page[start..end]).expect("JSON")
    };
    let number = |text: &str| text.trim().parse::<f64>().expect("a number");
    let mut boxes = BTreeMap::new();
    for (i, _) in svg.match_indices(r#"<g class="pele-cluster" data-id=""#) {
        let tag = &svg[i..i + svg[i..].find('>').expect("end")];
        let rect = opening(&svg[i..], "rect")[0];
        let field = |name| number(attribute(rect, name).expect("a rect field"));
        let (x, y, w, h) = (field("x"), field("y"), field("width"), field("height"));
        boxes.insert(
            attribute(tag, "data-id").expect("an id").to_owned(),
            (x, y, w, h),
        );
    }
    let mut checked = 0;
    for tag in opening(svg, "g") {
        if !attribute(tag, "class").is_some_and(|c| c.starts_with("pele-node ")) {
            continue;
        }
        let key = attribute(tag, "data-id").expect("a node key");
        let node = data["nodes"]
            .as_array()
            .expect("nodes")
            .iter()
            .find(|n| n["key"] == key)
            .expect("the node is in the data");
        let group = node["group"].as_str().expect("a group");
        let transform = attribute(tag, "transform").expect("a position");
        let (cx, cy) = transform
            .strip_prefix("translate(")
            .and_then(|t| t.strip_suffix(')'))
            .and_then(|t| t.split_once(','))
            .map(|(x, y)| (number(x), number(y)))
            .expect("translate(x,y)");
        let (x, y, w, h) = boxes[group];
        assert!(
            (x..=x + w).contains(&cx) && (y..=y + h).contains(&cy),
            "{key} at ({cx},{cy}) is outside {group} ({x},{y},{w},{h})"
        );
        checked += 1;
    }
    assert_eq!(checked, 30);
}

#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn five_hundred_nodes_render_none_dropped() {
    let graph = synthetic(
        500,
        |i| format!("task {i} with a title long enough to wrap in its box"),
        |i| json!(format!("M{}", i % 12)),
    );
    let loaded = load(&artifacts::html(&graph));
    assert_drawn(&loaded, 500);
}

#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn an_empty_graph_says_so_quietly() {
    let graph = synthetic(0, |_| String::new(), |_| Value::Null);
    let loaded = load(&artifacts::html(&graph));
    let complaints = complaints(&loaded.log);
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
    let html = opening(&loaded.dom, "html");
    let html = html.first().expect("the page marks its html element");
    assert_eq!(attribute(html, "data-viewer"), Some("empty"), "{html}");
}

/// The witness works: the same browser reports a console message, a script
/// the policy does not allow and a load it forbids, so a quiet log above
/// means the page made no request and logged nothing.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn the_log_shows_a_console_message_a_refused_script_and_a_refused_load() {
    let (_, page) = fixture_page("golden-plan-rich--every-status");
    let tampered = page.replacen(
        "<main>",
        r#"<main><img src="https://example.com/pixel.png"><script>console.log("planted")</script>"#,
        1,
    );
    assert_ne!(tampered, page, "the page has a main element");
    let loaded = load(&tampered);
    let refused = complaints(&loaded.log).join("\n");
    assert!(refused.contains("example.com/pixel.png"), "{}", loaded.log);
    assert!(
        refused.contains("Executing inline script violates"),
        "{}",
        loaded.log
    );
    // Without a policy, the planted script runs and its message is logged.
    let loaded = load("<!doctype html><script>console.log(\"planted\")</script>");
    assert!(
        complaints(&loaded.log)
            .iter()
            .any(|l| l.contains("planted")),
        "{}",
        loaded.log
    );
}
