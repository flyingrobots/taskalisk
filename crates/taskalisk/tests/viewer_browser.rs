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

use std::collections::{BTreeMap, BTreeSet};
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
    load_timed(page, true)
}

/// Loads a page; with `virtual_time` false, Chrome dumps the DOM once the
/// page has loaded and the page's clock is the real one.
fn load_timed(page: &str, virtual_time: bool) -> Loaded {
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
        ])
        .args(virtual_time.then_some("--virtual-time-budget=10000"))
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

// Search (flyingrobots/taskalisk#237). `--dump-dom` cannot type, so each
// test adds a driver script after the viewer's own, allowed by its hash
// in an otherwise unchanged policy. The driver works the page through
// keyboard events on the search box alone, and writes what the page then
// shows, as JSON, into an element the test reads back from the DOM.

/// Helpers every driver may use: `type(text)` puts text in the search box
/// as typing does, `key(name)` presses a key in it, and `snap()` records
/// the page: the view box, each node's box, position and dimming (by
/// issue reference), the chosen node, the results and what the status
/// says.
const PRELUDE: &str = r##"
var T = (function () {
  var input = document.getElementById("search");
  var keys = {};
  var block = JSON.parse(document.getElementById("dag-data").textContent);
  block.nodes.forEach(function (n) { keys[n.key] = n.id; });
  var keyOf = {};
  block.nodes.forEach(function (n) { keyOf[n.id] = n.key; });
  var named = {};
  ["declared", "reduced", "completed"].forEach(function (kind) {
    block.graph.edges[kind].forEach(function (e) {
      named["L_" + keyOf[e.from] + "_" + keyOf[e.to]] = e.from + " -> " + e.to;
    });
  });
  function type(text) {
    input.focus();
    input.value = text;
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }
  function key(name) {
    input.dispatchEvent(new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true }));
  }
  function snap() {
    var svg = document.querySelector("#diagram svg");
    var vb = svg.viewBox.baseVal;
    var nodes = {};
    svg.querySelectorAll("g.pele-node[data-id]").forEach(function (g) {
      var m = g.transform.baseVal.consolidate().matrix;
      var r = g.querySelector("rect");
      nodes[keys[g.getAttribute("data-id")]] = {
        cx: m.e, cy: m.f,
        x: m.e + r.x.baseVal.value, y: m.f + r.y.baseVal.value,
        w: r.width.baseVal.value, h: r.height.baseVal.value,
        transform: g.getAttribute("transform"),
        dim: g.classList.contains("viewer-dim"),
      };
    });
    var arrows = {};
    svg.querySelectorAll("g.pele-edge[data-id]").forEach(function (g) {
      arrows[named[g.getAttribute("data-id").replace(/_[0-9]+$/, "")]] = g.classList.contains("viewer-dim");
    });
    var list = document.getElementById("search-results");
    return {
      arrows: arrows,
      view: { x: vb.x, y: vb.y, w: vb.width, h: vb.height },
      port: (function () { var r = document.getElementById("viewport").getBoundingClientRect(); var hd = document.querySelector("header").getBoundingClientRect(); return { w: r.width, h: r.height, header: hd.height }; })(),
      nodes: nodes,
      focus: document.documentElement.getAttribute("data-focus"),
      status: document.getElementById("search-status").textContent,
      live: document.getElementById("search-status").getAttribute("role"),
      expanded: input.getAttribute("aria-expanded"),
      active: input.getAttribute("aria-activedescendant"),
      hidden: list.hidden,
      options: [].map.call(list.querySelectorAll("[role=option]"), function (o) {
        return { id: o.id, node: o.getAttribute("data-node"), text: o.textContent,
                 selected: o.getAttribute("aria-selected") };
      }),
      filters: [].map.call(document.querySelectorAll("#filters button"), function (b) {
        return { id: b.id, text: b.textContent, pressed: b.getAttribute("aria-pressed"),
                 tag: b.tagName, type: b.getAttribute("type"), tabIndex: b.tabIndex,
                 disabled: b.disabled };
      }),
      filterGroup: (function () { var g = document.getElementById("filters");
        return g ? { role: g.getAttribute("role"), label: g.getAttribute("aria-label") } : null; })(),
      filterStatus: (function () { var s = document.getElementById("filter-status");
        return s ? { text: s.textContent, role: s.getAttribute("role") } : null; })(),
    };
  }
  // Presses a filter button as the keyboard does: it takes the focus, and
  // Enter or Space activates a button with a click.
  function press(id) {
    var button = document.getElementById(id);
    if (!button) throw new Error("no button " + id);
    button.focus();
    if (document.activeElement !== button) throw new Error(id + " cannot take the focus");
    button.click();
  }
  return { type: type, key: key, snap: snap, press: press };
})();
"##;

/// Runs `driver` after the viewer's script, with [`PRELUDE`]; the driver
/// sets `out` to what the test reads back.
fn drive_timed(page: &str, driver: &str, virtual_time: bool) -> Value {
    let script = format!(
        "{PRELUDE}\nvar out = null;\ntry {{\n{driver}\n}} catch (e) {{ out = {{ error: String(e && e.stack || e) }}; }}\ndocument.getElementById(\"test-out\").textContent = JSON.stringify(out);"
    );
    let policy = "script-src ";
    assert!(page.contains(policy), "the page has a script policy");
    let page = page
        .replacen(
            policy,
            &format!("{policy}{} ", common::script_hash(&script)),
            1,
        )
        .replacen(
            "</body>",
            &format!("<pre id=\"test-out\" hidden></pre>\n<script>{script}</script>\n</body>"),
            1,
        );
    let loaded = load_timed(&page, virtual_time);
    let complaints = complaints(&loaded.log);
    assert!(complaints.is_empty(), "{}", complaints.join("\n"));
    let start = loaded
        .dom
        .find(r#"<pre id="test-out" hidden="">"#)
        .expect("the output element")
        + r#"<pre id="test-out" hidden="">"#.len();
    let end = loaded.dom[start..].find("</pre>").expect("its end") + start;
    let text = loaded.dom[start..end]
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&");
    let out: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
    assert!(
        out.get("error").is_none(),
        "the driver failed: {}",
        out["error"]
    );
    out
}

fn drive(page: &str, driver: &str) -> Value {
    drive_timed(page, driver, true)
}

fn echo(n: u32) -> String {
    format!("flyingrobots/echo#{n}")
}

/// A graph with a known network around `flyingrobots/echo#10`, "Focus
/// target": two ancestors (#1, #2) and three descendants (#11, #12, #13).
/// Outside it: #20, a descendant of an ancestor; #21, an ancestor of a
/// descendant; #30, isolated; and `flyingrobots/bunny#5`, isolated in
/// another repository, whose title holds markup.
fn network_graph() -> Value {
    let bunny = "flyingrobots/bunny#5".to_owned();
    // (id, title, milestone, wave)
    let rows: Vec<(String, &str, Value, usize)> = vec![
        (echo(1), "Lay the foundation", json!("Alpha"), 0),
        (echo(21), "Order the bricks", Value::Null, 0),
        (echo(30), "Stand alone", Value::Null, 0),
        (bunny, "Paint the <b>bold</b> bunny", json!("Gamma"), 0),
        (echo(2), "Raise the frame", json!("Alpha"), 1),
        (echo(20), "Search widget sibling", Value::Null, 1),
        (echo(10), "Focus target", json!("Alpha"), 2),
        (echo(11), "Search widget input", json!("Beta"), 3),
        (echo(13), "Wire the roof", Value::Null, 3),
        (echo(12), "Search widget results", json!("Beta"), 4),
    ];
    let edges: Vec<Value> = [
        (1, 2),
        (2, 10),
        (10, 11),
        (11, 12),
        (10, 13),
        (1, 20),
        (21, 11),
    ]
    .iter()
    .map(|&(from, to)| json!({"from": echo(from), "to": echo(to)}))
    .collect();
    let nodes: Vec<Value> = rows
        .iter()
        .map(|(id, title, milestone, wave)| {
            let state = if *wave == 0 { "open" } else { "blocked" };
            json!({
                "id": id, "title": title, "url": null, "state": state, "status": state,
                "wave": wave, "rank": Value::Null, "milestone": milestone,
                "opaque": false, "untrusted": false,
            })
        })
        .collect();
    let waves: Vec<Value> = (0..5)
        .map(|k| {
            let ids: Vec<&String> = rows.iter().filter(|r| r.3 == k).map(|r| &r.0).collect();
            json!({"wave": k, "label": format!("Wave {k}"), "ids": ids})
        })
        .collect();
    json!({
        "_schema": {"id": "taskalisk.dag", "version": "1.0.0"},
        "artifact_hash": "0".repeat(64),
        "source": {"repository": "flyingrobots/echo", "roots": []},
        "nodes": nodes,
        "edges": {"declared": edges, "reduced": edges, "redundant": [], "completed": []},
        "waves": waves,
        "frontier": rows.iter().filter(|r| r.3 == 0).map(|r| &r.0).collect::<Vec<_>>(),
        "critical_path": [],
    })
}

fn network() -> BTreeSet<String> {
    [1, 2, 10, 11, 12, 13].into_iter().map(echo).collect()
}

/// The issue references of the dimmed nodes in a snapshot.
fn dimmed(snap: &Value) -> BTreeSet<String> {
    snap["nodes"]
        .as_object()
        .expect("nodes")
        .iter()
        .filter(|(_, n)| n["dim"] == true)
        .map(|(id, _)| id.clone())
        .collect()
}

fn all_nodes(snap: &Value) -> BTreeSet<String> {
    snap["nodes"]
        .as_object()
        .expect("nodes")
        .keys()
        .cloned()
        .collect()
}

fn float(value: &Value) -> f64 {
    value.as_f64().expect("a number")
}

/// Checks that the view is centred on `chosen`, holds every node of
/// `members`, and is zoomed to them: across or down, it is no more than a
/// margin wider than the smallest view centred on `chosen` that holds
/// them.
fn assert_focused_on(snap: &Value, chosen: &str, members: &BTreeSet<String>) {
    let view = &snap["view"];
    let (vx, vy, vw, vh) = (
        float(&view["x"]),
        float(&view["y"]),
        float(&view["w"]),
        float(&view["h"]),
    );
    let node = &snap["nodes"][chosen];
    let (cx, cy) = (float(&node["cx"]), float(&node["cy"]));
    let (mut across, mut down) = (0.0_f64, 0.0_f64);
    assert!((vx + vw / 2.0 - cx).abs() < 1.0, "centred across: {snap}");
    assert!((vy + vh / 2.0 - cy).abs() < 1.0, "centred down: {snap}");
    for id in members {
        let member = &snap["nodes"][id.as_str()];
        let (x, y, w, h) = (
            float(&member["x"]),
            float(&member["y"]),
            float(&member["w"]),
            float(&member["h"]),
        );
        assert!(
            x >= vx && y >= vy && x + w <= vx + vw && y + h <= vy + vh,
            "{id} ({x},{y},{w},{h}) is outside the view ({vx},{vy},{vw},{vh})"
        );
        across = across.max((x - cx).abs()).max((x + w - cx).abs());
        down = down.max((y - cy).abs()).max((y + h - cy).abs());
    }
    let margin = |needed: f64| needed.mul_add(1.25, 20.0);
    assert!(
        vw <= margin(2.0 * across) || vh <= margin(2.0 * down),
        "the view ({vw} by {vh}) is not zoomed to the network ({} by {})",
        2.0 * across,
        2.0 * down
    );
}

/// Golden: one node with two ancestors and three descendants. Choosing it
/// by keyboard centres it and fits its network in the viewport.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn choosing_a_node_centres_it_and_fits_its_network() {
    let page = artifacts::html(&network_graph());
    let out = drive(
        &page,
        r#"var before = T.snap(); T.type("focus target"); T.key("ArrowDown"); T.key("Enter");
           out = { before: before, after: T.snap() };"#,
    );
    let after = &out["after"];
    assert_eq!(after["focus"], echo(10), "{after}");
    assert_focused_on(after, &echo(10), &network());
}

/// Exactly the nodes outside the network are dimmed, and no node moves.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn exactly_the_nodes_outside_the_network_are_dimmed_and_none_moves() {
    let page = artifacts::html(&network_graph());
    let out = drive(
        &page,
        r#"var before = T.snap(); T.type("focus target"); T.key("Enter");
           out = { before: before, after: T.snap() };"#,
    );
    let (before, after) = (&out["before"], &out["after"]);
    assert!(dimmed(before).is_empty(), "{before}");
    let outside: BTreeSet<String> = all_nodes(after).difference(&network()).cloned().collect();
    assert_eq!(outside.len(), 4, "the fixture has four nodes outside");
    assert_eq!(dimmed(after), outside);
    for id in all_nodes(before) {
        assert_eq!(
            before["nodes"][id.as_str()]["transform"],
            after["nodes"][id.as_str()]["transform"],
            "{id} moved"
        );
    }
    assert_eq!(
        after["status"],
        "Showing flyingrobots/echo#10 with 2 prerequisites and 3 dependents; 4 other issues dimmed.",
        "the choice is announced"
    );
    // An arrow stays lit only between two nodes of the network.
    let arrows: BTreeMap<&str, bool> = after["arrows"]
        .as_object()
        .expect("arrows")
        .iter()
        .map(|(name, dim)| (name.as_str(), dim == true))
        .collect();
    let want: BTreeMap<&str, bool> = [
        ("flyingrobots/echo#1 -> flyingrobots/echo#2", false),
        ("flyingrobots/echo#2 -> flyingrobots/echo#10", false),
        ("flyingrobots/echo#10 -> flyingrobots/echo#11", false),
        ("flyingrobots/echo#11 -> flyingrobots/echo#12", false),
        ("flyingrobots/echo#10 -> flyingrobots/echo#13", false),
        ("flyingrobots/echo#1 -> flyingrobots/echo#20", true),
        ("flyingrobots/echo#21 -> flyingrobots/echo#11", true),
    ]
    .into_iter()
    .collect();
    assert_eq!(arrows, want);
}

/// The data block's value and the page with `data` in its place.
fn with_data(page: &str, edit: impl FnOnce(&mut Value)) -> String {
    let open = r#"<script type="application/json" id="dag-data">"#;
    let start = page.find(open).expect("a data block") + open.len();
    let end = page[start..].find("</script>").expect("its end") + start;
    let mut data: Value = serde_json::from_str(&page[start..end]).expect("JSON");
    edit(&mut data);
    let text = serde_json::to_string(&data)
        .expect("JSON")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026");
    format!("{}{text}{}", &page[..start], &page[end..])
}

/// The network comes from the edges of `dag.json`, not from the drawing:
/// with every arrow taken out of the diagram the network is the same, and
/// an edge in `dag.json` that is not drawn joins it.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn the_network_comes_from_dag_json_not_the_drawing() {
    let page = artifacts::html(&network_graph());
    let undrawn = with_data(&page, |data| {
        let diagram = data["diagram"].as_str().expect("a diagram");
        let kept: Vec<&str> = diagram
            .lines()
            .filter(|l| !l.contains("-->") && !l.contains("-.->"))
            .collect();
        assert!(
            kept.len() < diagram.lines().count(),
            "the diagram had arrows"
        );
        data["diagram"] = json!(kept.join("\n"));
        data["graph"]["edges"]["declared"]
            .as_array_mut()
            .expect("edges")
            .push(json!({"from": echo(30), "to": echo(1)}));
    });
    let out = drive(
        &undrawn,
        r#"T.type("focus target"); T.key("Enter"); out = T.snap();"#,
    );
    let mut members = network();
    members.insert(echo(30));
    let outside: BTreeSet<String> = all_nodes(&out).difference(&members).cloned().collect();
    assert_eq!(dimmed(&out), outside, "{out}");
    assert_focused_on(&out, &echo(10), &members);
}

/// Search by keyboard alone: typing lists and counts the matches for
/// assistive technology, the arrow keys move through them, Enter chooses
/// one, and Escape clears the search and restores the full view.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn search_works_by_keyboard_alone_and_announces_the_count() {
    let page = artifacts::html(&network_graph());
    let out = drive(
        &page,
        r#"var full = T.snap();
           T.type("WIDGET"); var typed = T.snap();
           T.key("ArrowDown"); T.key("ArrowDown"); var moved = T.snap();
           T.key("Enter"); var chosen = T.snap();
           T.key("Escape"); var cleared = T.snap();
           T.type("flyingrobots/bunny"); var repo = T.snap();
           T.type("beta"); var milestone = T.snap();
           T.type("echo#13"); var reference = T.snap();
           out = { full: full, typed: typed, moved: moved, chosen: chosen, cleared: cleared,
                   repo: repo, milestone: milestone, reference: reference };"#,
    );
    let full = &out["full"];
    assert_eq!(full["expanded"], "false", "{full}");
    assert_eq!(full["live"], "status", "the count is a live region");

    // Several matches: three titles hold "widget", in any case.
    let typed = &out["typed"];
    let matched: BTreeSet<&str> = typed["options"]
        .as_array()
        .expect("options")
        .iter()
        .map(|o| o["node"].as_str().expect("a node"))
        .collect();
    assert_eq!(
        matched,
        BTreeSet::from([
            "flyingrobots/echo#11",
            "flyingrobots/echo#12",
            "flyingrobots/echo#20"
        ])
    );
    assert_eq!(typed["status"], "3 issues match.", "{typed}");
    assert_eq!(typed["expanded"], "true");
    assert_eq!(typed["hidden"], false);
    assert!(dimmed(typed).is_empty(), "typing chooses nothing");

    // The arrow keys move the active option.
    let moved = &out["moved"];
    let second = &moved["options"][1];
    assert_eq!(moved["active"], second["id"], "{moved}");
    assert_eq!(second["selected"], "true");

    // Enter chooses it.
    let chosen = &out["chosen"];
    let node = second["node"].as_str().expect("a node");
    assert_eq!(chosen["focus"], node, "{chosen}");
    assert!(!dimmed(chosen).is_empty());
    assert!(!dimmed(chosen).contains(node));

    // Escape restores the full view.
    let cleared = &out["cleared"];
    assert!(dimmed(cleared).is_empty(), "{cleared}");
    assert!(cleared["focus"].is_null(), "{cleared}");
    assert_eq!(
        cleared["view"], full["view"],
        "the full view is back: {} {}",
        full["port"], cleared["port"]
    );
    assert_eq!(cleared["expanded"], "false");

    // Repository, milestone and issue reference are searched too.
    let found = |name: &str| -> Vec<String> {
        out[name]["options"]
            .as_array()
            .expect("options")
            .iter()
            .map(|o| o["node"].as_str().expect("a node").to_owned())
            .collect()
    };
    assert_eq!(found("repo"), ["flyingrobots/bunny#5"]);
    assert_eq!(out["repo"]["status"], "1 issue matches.");
    assert_eq!(found("milestone").len(), 2, "{}", out["milestone"]);
    assert_eq!(found("reference"), [echo(13)]);
}

/// Edges: an isolated node is its own network; a search with no match
/// says so and dims nothing.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn an_isolated_node_and_no_match() {
    let page = artifacts::html(&network_graph());
    let out = drive(
        &page,
        r#"T.type("stand alone"); T.key("Enter"); var alone = T.snap();
           T.type("no such issue"); var none = T.snap(); T.key("Enter"); var still = T.snap();
           out = { alone: alone, none: none, still: still };"#,
    );
    let alone = &out["alone"];
    let others: BTreeSet<String> = all_nodes(alone)
        .into_iter()
        .filter(|id| *id != echo(30))
        .collect();
    assert_eq!(dimmed(alone), others, "{alone}");
    assert_focused_on(alone, &echo(30), &BTreeSet::from([echo(30)]));

    let none = &out["none"];
    assert_eq!(none["status"], "No issue matches.", "{none}");
    assert_eq!(none["options"].as_array().expect("options").len(), 0);
    assert_eq!(none["expanded"], "false");
    // Enter with nothing to choose changes nothing; a new search has
    // already lifted the last choice.
    let still = &out["still"];
    assert!(still["focus"].is_null(), "{still}");
    assert!(dimmed(still).is_empty(), "{still}");
}

/// Known failure mode: a search string with markup, and a title with
/// markup, stay text.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn markup_in_a_search_or_a_title_stays_text() {
    let page = artifacts::html(&network_graph());
    let out = drive(
        &page,
        r#"T.type("<img src=x onerror=alert(1)>"); var hostile = T.snap();
           T.type("<b>"); var bold = T.snap();
           out = { hostile: hostile, bold: bold,
                   html: document.getElementById("search-results").innerHTML,
                   status: document.getElementById("search-status").innerHTML };"#,
    );
    assert_eq!(out["hostile"]["status"], "No issue matches.");
    let bold = &out["bold"];
    assert_eq!(bold["options"][0]["node"], "flyingrobots/bunny#5", "{bold}");
    assert!(
        bold["options"][0]["text"]
            .as_str()
            .is_some_and(|t| t.contains("<b>bold</b>")),
        "the title is shown as text: {bold}"
    );
    let html = out["html"].as_str().expect("markup");
    assert!(!html.contains("<b>") && !html.contains("<img"), "{html}");
    assert!(html.contains("&lt;b&gt;"), "{html}");
    assert!(!out["status"].as_str().expect("markup").contains('<'));
}

/// Stress: on 500 nodes, a search and a choice each answer within 100 ms,
/// on the page's real clock.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn five_hundred_nodes_respond_within_100_ms() {
    let graph = synthetic(
        500,
        |i| format!("task {i} with a title long enough to wrap in its box"),
        |i| json!(format!("M{}", i % 12)),
    );
    let out = drive_timed(
        &artifacts::html(&graph),
        r#"function time(f) { var t = performance.now(); f(); return performance.now() - t; }
           var spin = time(function () { var s = 0; for (var i = 0; i < 2e6; i++) s += i; out = s; });
           var typed = time(function () { T.type("task"); });
           var count = T.snap().status;
           var chose = time(function () { T.type("echo#250"); T.key("Enter"); });
           var snap = T.snap();
           var cleared = time(function () { T.key("Escape"); });
           out = { spin: spin, typed: typed, count: count, chose: chose, cleared: cleared,
                   focus: snap.focus, dimmed: Object.keys(snap.nodes).filter(function (k) { return snap.nodes[k].dim; }).length };"#,
        false,
    );
    assert!(float(&out["spin"]) > 0.0, "the clock is real: {out}");
    assert_eq!(out["count"], "500 issues match.", "{out}");
    assert_eq!(out["focus"], "flyingrobots/echo#250");
    // The synthetic graph joins #k to #k + 50, so #250's network is its
    // ancestors #50, #100, #150 and #200, itself, and its descendants
    // #300 to #500: ten nodes.
    assert_eq!(out["dimmed"], 490, "{out}");
    for step in ["typed", "chose", "cleared"] {
        assert!(float(&out[step]) < 100.0, "{step} took {} ms", out[step]);
    }
}

// Filters (flyingrobots/taskalisk#238). Four toggle buttons: All, Open
// Frontier, Closed Issues and Critical Path. Each lights exactly the set
// `dag.json` records for it (`frontier`, the nodes whose `state` is
// `done`, `critical_path`) and dims the rest; no node moves.

/// The filter buttons' ids, in the page's order, with what each lights.
const FILTERS: [&str; 4] = [
    "filter-all",
    "filter-frontier",
    "filter-closed",
    "filter-critical",
];

/// The issue references a filter should light, read from `dag.json`.
fn filter_set(graph: &Value, filter: &str) -> BTreeSet<String> {
    let ids = |value: &Value| -> BTreeSet<String> {
        value
            .as_array()
            .expect("a list")
            .iter()
            .map(|id| id.as_str().expect("an id").to_owned())
            .collect()
    };
    let nodes = graph["nodes"].as_array().expect("nodes");
    match filter {
        "filter-all" => nodes
            .iter()
            .map(|n| n["id"].as_str().expect("an id").to_owned())
            .collect(),
        "filter-frontier" => ids(&graph["frontier"]),
        "filter-closed" => nodes
            .iter()
            .filter(|n| n["state"] == "done")
            .map(|n| n["id"].as_str().expect("an id").to_owned())
            .collect(),
        "filter-critical" => ids(&graph["critical_path"]),
        other => panic!("no filter {other}"),
    }
}

fn lit(snap: &Value) -> BTreeSet<String> {
    all_nodes(snap).difference(&dimmed(snap)).cloned().collect()
}

/// The pressed filter buttons of a snapshot.
fn pressed(snap: &Value) -> Vec<String> {
    snap["filters"]
        .as_array()
        .expect("filters")
        .iter()
        .filter(|b| b["pressed"] == "true")
        .map(|b| b["id"].as_str().expect("an id").to_owned())
        .collect()
}

/// A driver that presses each filter in turn and snaps the page after
/// each, starting with the page as it loads.
const EACH_FILTER: &str = r#"var shots = { loaded: T.snap() };
    ["filter-frontier", "filter-closed", "filter-critical", "filter-all"].forEach(function (id) {
      T.press(id); shots[id] = T.snap();
    });
    out = shots;"#;

/// Golden: on the fixture plan, each button lights exactly its set from
/// `dag.json`, is the one pressed button, and moves no node.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn each_filter_lights_exactly_its_set_from_dag_json() {
    let (graph, page) = fixture_page("golden-plan-rich--every-status");
    for filter in &FILTERS[1..] {
        assert!(
            !filter_set(&graph, filter).is_empty(),
            "the fixture has a non-empty set for {filter}"
        );
    }
    let out = drive(&page, EACH_FILTER);
    let loaded = &out["loaded"];
    assert_eq!(pressed(loaded), ["filter-all"], "{loaded}");
    assert!(dimmed(loaded).is_empty(), "{loaded}");
    for filter in FILTERS {
        let snap = &out[filter];
        assert_eq!(lit(snap), filter_set(&graph, filter), "{filter}: {snap}");
        assert_eq!(pressed(snap), [filter], "{filter}");
        for id in all_nodes(loaded) {
            assert_eq!(
                loaded["nodes"][id.as_str()]["transform"],
                snap["nodes"][id.as_str()]["transform"],
                "{id} moved under {filter}"
            );
        }
    }
    assert_eq!(
        out["filter-frontier"]["filterStatus"]["text"],
        format!(
            "Open Frontier: {} shown, {} dimmed.",
            filter_set(&graph, "filter-frontier").len(),
            all_nodes(loaded).len() - filter_set(&graph, "filter-frontier").len()
        ),
        "the filter is announced"
    );
}

/// The sets are read from `dag.json`, never computed: a frontier and a
/// critical path written into the data block by hand are what the buttons
/// light, and a node whose state is `done` is what Closed Issues lights.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn the_sets_are_read_from_dag_json_not_computed() {
    let page = artifacts::html(&network_graph());
    let edited = with_data(&page, |data| {
        data["graph"]["frontier"] = json!([echo(12)]);
        data["graph"]["critical_path"] = json!([echo(30), echo(13)]);
        data["graph"]["nodes"][2]["state"] = json!("done");
        assert_eq!(data["graph"]["nodes"][2]["id"], echo(30));
    });
    let out = drive(&edited, EACH_FILTER);
    assert_eq!(lit(&out["filter-frontier"]), BTreeSet::from([echo(12)]));
    assert_eq!(
        lit(&out["filter-critical"]),
        BTreeSet::from([echo(30), echo(13)])
    );
    assert_eq!(lit(&out["filter-closed"]), BTreeSet::from([echo(30)]));
}

/// Edges: an empty frontier and a plan with no closed node light nothing,
/// say so, and leave the page working.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn an_empty_frontier_and_no_closed_node_light_nothing() {
    let mut graph = network_graph();
    graph["frontier"] = json!([]);
    assert!(
        graph["nodes"]
            .as_array()
            .expect("nodes")
            .iter()
            .all(|n| n["state"] != "done"),
        "the fixture has no closed node"
    );
    let out = drive(&artifacts::html(&graph), EACH_FILTER);
    for filter in ["filter-frontier", "filter-closed", "filter-critical"] {
        let snap = &out[filter];
        assert!(lit(snap).is_empty(), "{filter}: {snap}");
        assert_eq!(pressed(snap), [filter]);
    }
    assert_eq!(
        out["filter-frontier"]["filterStatus"]["text"],
        "Open Frontier: no issue in this plan; 10 dimmed."
    );
    assert_eq!(
        out["filter-closed"]["filterStatus"]["text"],
        "Closed Issues: no issue in this plan; 10 dimmed."
    );
    let all = &out["filter-all"];
    assert!(dimmed(all).is_empty(), "{all}");
    assert_eq!(all["filterStatus"]["text"], "All: 10 shown.");
}

/// Known failure mode: a filter combined with an active search. A node is
/// lit only when it is in both the filter's set and the chosen network;
/// clearing the search keeps the filter, and All keeps the search.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn a_filter_combines_with_an_active_search() {
    let graph = network_graph();
    let out = drive(
        &artifacts::html(&graph),
        r#"T.press("filter-frontier"); var filtered = T.snap();
           T.type("focus target"); var typing = T.snap();
           T.key("Enter"); var both = T.snap();
           T.key("Escape"); var cleared = T.snap();
           T.type("focus target"); T.key("Enter"); T.press("filter-all"); var all = T.snap();
           T.press("filter-critical"); T.press("filter-frontier"); var again = T.snap();
           out = { filtered: filtered, typing: typing, both: both, cleared: cleared,
                   all: all, again: again };"#,
    );
    let frontier = filter_set(&graph, "filter-frontier");
    let both: BTreeSet<String> = frontier.intersection(&network()).cloned().collect();
    assert_eq!(both, BTreeSet::from([echo(1)]), "the fixture's overlap");
    assert_eq!(lit(&out["filtered"]), frontier);
    assert_eq!(lit(&out["typing"]), frontier, "typing chooses nothing");
    assert_eq!(lit(&out["both"]), both, "{}", out["both"]);
    assert_eq!(out["both"]["focus"], echo(10));
    assert_eq!(pressed(&out["both"]), ["filter-frontier"]);
    assert_eq!(lit(&out["cleared"]), frontier, "Escape keeps the filter");
    assert!(out["cleared"]["focus"].is_null());
    assert_eq!(lit(&out["all"]), network(), "All keeps the search");
    assert_eq!(out["all"]["focus"], echo(10));
    assert_eq!(lit(&out["again"]), both);
    // An arrow is lit only when both its ends are.
    for (name, dim) in out["both"]["arrows"].as_object().expect("arrows") {
        assert_eq!(dim, true, "{name} is lit with one lit node");
    }
}

/// The buttons are toggle buttons in a labelled group: native buttons,
/// reachable by Tab, with `aria-pressed`, one pressed at a time; pressing
/// the pressed filter again returns to All, and the change is announced
/// in a live region.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn the_filters_are_toggle_buttons_that_work_by_keyboard() {
    let out = drive(
        &artifacts::html(&network_graph()),
        r#"var loaded = T.snap(); T.press("filter-frontier"); var on = T.snap();
           T.press("filter-frontier"); var off = T.snap();
           out = { loaded: loaded, on: on, off: off };"#,
    );
    let loaded = &out["loaded"];
    assert_eq!(
        loaded["filterGroup"],
        json!({"role": "group", "label": "Filter the diagram"}),
        "{loaded}"
    );
    let buttons = loaded["filters"].as_array().expect("filters");
    let ids: Vec<&str> = buttons
        .iter()
        .map(|b| b["id"].as_str().expect("an id"))
        .collect();
    assert_eq!(ids, FILTERS);
    let words: Vec<&str> = buttons
        .iter()
        .map(|b| b["text"].as_str().expect("text"))
        .collect();
    assert_eq!(
        words,
        ["All", "Open Frontier", "Closed Issues", "Critical Path"]
    );
    for button in buttons {
        assert_eq!(button["tag"], "BUTTON", "{button}");
        assert_eq!(button["type"], "button", "{button}");
        assert_eq!(button["tabIndex"], 0, "{button}");
        assert_eq!(button["disabled"], false, "{button}");
        assert!(
            button["pressed"] == "true" || button["pressed"] == "false",
            "{button}"
        );
    }
    assert_eq!(loaded["filterStatus"]["role"], "status");
    assert_eq!(pressed(&out["on"]), ["filter-frontier"]);
    assert_eq!(
        pressed(&out["off"]),
        ["filter-all"],
        "a second press toggles it off"
    );
    assert!(dimmed(&out["off"]).is_empty());
}

/// A screenshot of `page` after `driver` ran, as PNG bytes.
fn screenshot(page: &str, driver: &str) -> Vec<u8> {
    let script = format!("{PRELUDE}\n{driver}");
    let policy = "script-src ";
    let page = page
        .replacen(
            policy,
            &format!("{policy}{} ", common::script_hash(&script)),
            1,
        )
        .replacen("</body>", &format!("<script>{script}</script>\n</body>"), 1);
    let _one = BROWSER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let scratch = Scratch::new();
    let file = scratch.0.join("dag.html");
    fs::write(&file, page).expect("the page is written");
    let png = scratch.0.join("shot.png");
    let output = Command::new(chrome())
        .args([
            "--headless",
            "--disable-gpu",
            "--no-first-run",
            "--hide-scrollbars",
            "--host-resolver-rules=MAP * ~NOTFOUND",
            "--proxy-server=127.0.0.1:9",
            "--window-size=1280,900",
            "--virtual-time-budget=10000",
        ])
        .arg(format!(
            "--user-data-dir={}",
            scratch.0.join("profile").display()
        ))
        .arg(format!("--screenshot={}", png.display()))
        .arg(url(&file))
        .output()
        .expect("Chrome runs");
    assert!(
        output.status.success(),
        "Chrome failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::read(&png).expect("a screenshot")
}

/// Golden: one screenshot of the fixture plan per button. The four differ,
/// because each lights a different set. With
/// `TASKALISK_VIEWER_SCREENSHOTS` set to a directory, they are kept there
/// as `filter-*.png` for a reviewer to look at.
#[test]
#[ignore = "needs TASKALISK_TEST_CHROME"]
fn one_screenshot_per_filter() {
    let (_, page) = fixture_page("golden-plan-rich--every-status");
    let keep = std::env::var_os("TASKALISK_VIEWER_SCREENSHOTS").map(PathBuf::from);
    let mut shots = BTreeMap::new();
    for filter in FILTERS {
        let png = screenshot(&page, &format!("T.press({filter:?});"));
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{filter}: a PNG");
        if let Some(dir) = &keep {
            fs::create_dir_all(dir).expect("the screenshot directory");
            fs::write(dir.join(format!("{filter}.png")), &png).expect("kept");
        }
        shots.insert(filter, png);
    }
    let distinct: BTreeSet<&Vec<u8>> = shots.values().collect();
    assert_eq!(distinct.len(), FILTERS.len(), "each filter looks different");
}
