//! The views of a plan (flyingrobots/taskalisk#68).
//!
//! The ROADMAP block and the Mermaid flowchart against the Python's
//! `--emit-roadmap` and `--emit-mermaid`, on every fixture of the parity
//! test: `tests/fixtures/render/views/python/<case>.roadmap.md` and
//! `<case>.mermaid.mmd` hold the `text` of the Python's `taskalisk.rendering`
//! line. The Rust view,
//! given the display input read from the Python's lines, equals it but for:
//!
//! - the artifact hash the block names, which is the Rust one where the
//!   result document holds an intended difference ([`hash_differs`]);
//! - [`INTENDED_DIFFERENCE`]: a Mermaid label also drops control and
//!   bidirectional characters and turns `{` and `}` into `(` and `)`.
//! - [`ESCAPED_BACKTICK`]: a title's backtick in the ROADMAP block is
//!   escaped, so it cannot pair with the fence of a resource key's code
//!   span.
//!
//! A view exists exactly when the Python renders one: only for a plan that
//! is `ok`.
//!
//! The status-coloured flowchart is Rust's alone, so it is held by golden
//! files, `tests/fixtures/render/views/rust/<case>.status.mmd`
//! (`TASKALISK_BLESS=1` rewrites them), and by the assertions below on the
//! fixture with a node in each state and on the one with hostile titles.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use common::{bundle_text, cases, display_of, fixtures, hash_differs, planned, python};
use issue_dag_bundle::load;
use issue_dag_core::{IssueRef, RecordedForge, plan};
use taskalisk::render::{Display, lines};
use taskalisk::views::{LEGEND, View, view};

fn rendered(case: &str, display: Option<&Display>, which: View) -> Option<String> {
    let (parameters, outcome) = planned(case).unwrap_or_else(|e| panic!("{case}: {e}"));
    view(&parameters, &outcome, display, which).unwrap_or_else(|e| panic!("{case}: {e:?}"))
}

/// The Rust plan line's `artifact_hash`.
fn rust_hash(case: &str, display: &Display) -> String {
    let (parameters, outcome) = planned(case).expect("planned");
    let lines = lines(&parameters, &outcome, Some(display)).expect("rendered");
    lines[0]["artifact_hash"]
        .as_str()
        .expect("a hash")
        .to_owned()
}

/// What a Mermaid label also drops: the C0 and C1 controls and the
/// bidirectional controls, as a Markdown cell does (threat model C5).
const fn dropped(c: char) -> bool {
    matches!(c, '\0'..='\x1f' | '\x7f'..='\u{9f}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// The intended difference, applied to a line of the Python's flowchart:
/// a label drops what [`dropped`] names and turns braces into parentheses,
/// so that no title can open a Mermaid directive (`%%{init: ...}%%`), which
/// Mermaid reads anywhere in the text, inside a quoted label too.
const INTENDED_DIFFERENCE: &str = "Mermaid labels drop controls and turn braces into parentheses";

fn intended(line: &str) -> String {
    line.chars()
        .filter(|&c| !dropped(c))
        .map(|c| match c {
            '{' => '(',
            '}' => ')',
            c => c,
        })
        .collect()
}

/// The second intended difference, applied to a line of the Python's
/// ROADMAP block outside its flowchart: a backtick of a title has a
/// backslash before it. A title is the fourth cell of a frontier row, the
/// text of a checklist line, and the text before the resources of a batch
/// line. The backticks the renderer writes itself (the resource keys' code
/// spans, the provenance line, a heading) stay.
const ESCAPED_BACKTICK: &str = "a title's backtick is escaped in the ROADMAP block";

fn escaped_backtick(line: &str) -> String {
    let escape = |text: &str| text.replace('`', "\\`");
    if line.starts_with("- [ ] ") {
        return escape(line);
    }
    if line.starts_with("- ")
        && let Some((title, resources)) = line.rsplit_once(" \u{2014} ")
    {
        return format!("{} \u{2014} {resources}", escape(title));
    }
    // A frontier row: nine cells, the title the fourth. A pipe inside a
    // cell is `\|`, so ` | ` only separates cells.
    let mut cells: Vec<String> = line.split(" | ").map(str::to_owned).collect();
    if line.starts_with("| ") && cells.len() == 9 {
        cells[3] = escape(&cells[3]);
        return cells.join(" | ");
    }
    line.to_owned()
}

/// The Python's view as Rust writes it: the first intended difference on
/// every line of a flowchart (the whole Mermaid view, or the ROADMAP
/// block's `mermaid` fence), the second on every other line of the block,
/// and the Rust hash where the two differ.
fn expected(python: &str, mermaid: bool, hash: Option<(&str, &str)>) -> String {
    let mut fenced = mermaid;
    let mut out: Vec<String> = Vec::new();
    for line in python.split('\n') {
        if !mermaid && line == "```" {
            fenced = false;
        }
        out.push(if fenced {
            intended(line)
        } else {
            escaped_backtick(line)
        });
        if !mermaid && line == "```mermaid" {
            fenced = true;
        }
    }
    let text = out.join("\n");
    match hash {
        Some((theirs, ours)) => text.replace(
            &format!("Artifact hash `{theirs}`"),
            &format!("Artifact hash `{ours}`"),
        ),
        None => text,
    }
}

/// The 16 hexadecimal digits the Python's ROADMAP block names.
fn named_hash(block: &str) -> String {
    let start = block.find("Artifact hash `").expect("a hash") + "Artifact hash `".len();
    block[start..start + 16].to_owned()
}

#[test]
fn every_view_renders_as_the_python_does() {
    let mut failures = Vec::new();
    let mut compared = 0;
    let mut differed: BTreeSet<String> = BTreeSet::new();
    for case in cases() {
        let python = python(&case);
        let display = display_of(&python);
        let hash = rust_hash(&case, &display);
        for (which, suffix, mermaid) in [
            (View::Roadmap, ".roadmap.md", false),
            (View::Mermaid, ".mermaid.mmd", true),
        ] {
            let name = format!("{case}{suffix}");
            let want = fs::read_to_string(fixtures().join("views/python").join(&name)).ok();
            let got = rendered(&case, Some(&display), which);
            if rendered(&case, Some(&display), which) != got {
                failures.push(format!("{name}: two renderings differ"));
            }
            match (want, got) {
                (None, None) => {}
                (Some(want), Some(got)) => {
                    compared += 1;
                    let theirs = (!mermaid).then(|| named_hash(&want));
                    if let Some(theirs) = &theirs
                        && !hash_differs(&python)
                        && theirs != &hash[..16]
                    {
                        failures.push(format!("{name}: the Python's hash {theirs}, Rust's {hash}"));
                    }
                    let swap = theirs
                        .as_deref()
                        .filter(|_| hash_differs(&python))
                        .map(|t| (t, &hash[..16]));
                    let unchanged = expected(&want, mermaid, None);
                    if unchanged != want {
                        differed.insert(name.clone());
                    }
                    let want = expected(&want, mermaid, swap).replace(
                        "Regenerate with `taskalisk.py --from-github [--root <ref>] --emit-roadmap`.",
                        "Regenerate with `taskalisk plan [--root <ref>] --emit-roadmap`.",
                    );
                    if want != got {
                        failures.push(format!("{name}:\n--- python\n{want}\n--- rust\n{got}"));
                    }
                }
                (want, got) => failures.push(format!(
                    "{name}: the Python renders {}, Rust {}",
                    if want.is_some() { "it" } else { "nothing" },
                    if got.is_some() { "it" } else { "nothing" },
                )),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(compared > 250, "too few views: {compared}");
    // The intended difference shows only where a title holds what it drops
    // or turns: the two fixtures with hostile titles.
    let titled: BTreeSet<String> = [
        "discovery-unmodeled-home-issue--titles",
        "golden-plan-rich--every-status--titles",
    ]
    .iter()
    .flat_map(|c| [format!("{c}.roadmap.md"), format!("{c}.mermaid.mmd")])
    .collect();
    assert_eq!(
        differed, titled,
        "{INTENDED_DIFFERENCE}; {ESCAPED_BACKTICK}"
    );
}

#[test]
fn a_view_without_display_metadata_has_no_titles_and_only_canonical_diagram_links() {
    let case = "golden-plan-rich--every-status";
    let block = rendered(case, None, View::Roadmap).expect("a block");
    assert!(!block.contains("](http"), "{block}");
    assert!(!block.contains("(title not recorded)"), "{block}");
    let diagram = rendered(case, None, View::StatusMermaid).expect("a diagram");
    assert!(
        diagram.contains(r#"["flyingrobots/geordi#1:"]:::review"#)
            && diagram.contains(r#" "https://github.com/flyingrobots/geordi/issues/1""#),
        "{diagram}"
    );
}

/// Every status-coloured diagram, held byte for byte.
#[test]
fn every_status_diagram_is_its_golden_file() {
    let bless = std::env::var_os("TASKALISK_BLESS").is_some();
    let dir = fixtures().join("views/rust");
    let mut failures = Vec::new();
    let mut want_files = BTreeSet::new();
    for case in cases() {
        let display = display_of(&python(&case));
        let Some(got) = rendered(&case, Some(&display), View::StatusMermaid) else {
            continue;
        };
        let name = format!("{case}.status.mmd");
        let path = dir.join(&name);
        want_files.insert(name.clone());
        if bless {
            fs::create_dir_all(&dir).expect("mkdir");
            fs::write(&path, &got).expect("write the golden file");
        } else if fs::read_to_string(&path).ok().as_deref() != Some(got.as_str()) {
            failures.push(format!(
                "{name} differs (TASKALISK_BLESS=1 rewrites it):\n{got}"
            ));
        }
    }
    let on_disk: BTreeSet<String> = fs::read_dir(&dir).map_or_else(
        |_| BTreeSet::new(),
        |entries| {
            entries
                .map(|e| e.expect("entry").file_name().into_string().expect("UTF-8"))
                .collect()
        },
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(
        on_disk, want_files,
        "a golden file without a diagram, or none"
    );
    assert!(
        want_files.len() > 100,
        "too few diagrams: {}",
        want_files.len()
    );
}

/// The node lines of a diagram: `key["label"]:::class`, by the label's id.
fn classes(diagram: &str) -> BTreeMap<String, String> {
    diagram
        .lines()
        .filter_map(|l| {
            let (node, class) = l.trim().rsplit_once("\"]:::")?;
            let label = node.split_once("[\"")?.1;
            let id = label.split(':').next()?.to_owned();
            Some((id, class.to_owned()))
        })
        .collect()
}

#[test]
fn each_state_gets_its_class() {
    let case = "golden-plan-rich--every-status";
    let display = display_of(&python(case));
    let diagram = rendered(case, Some(&display), View::StatusMermaid).expect("a diagram");
    let want: BTreeMap<String, String> = [
        // A ready pull request: in review, though it waits on echo#5.
        ("flyingrobots/geordi#1", "review"),
        // A draft pull request has its own class.
        ("flyingrobots/geordi#3", "wip"),
        // Wave 0, open, nothing claims it.
        ("flyingrobots/echo#5", "open"),
        // `.status: blocked` in Wave 0, and the open nodes that wait.
        ("flyingrobots/bunny#110", "blocked"),
        ("flyingrobots/echo#6", "blocked"),
        ("flyingrobots/geordi#110", "blocked"),
        ("flyingrobots/geordi#2", "blocked"),
        // Parked remains visible even with a prerequisite.
        ("flyingrobots/geordi#4", "parked"),
        // The completed prerequisites.
        ("flyingrobots/bunny#7", "done"),
        ("flyingrobots/echo#99", "done"),
    ]
    .iter()
    .map(|&(id, class)| (id.to_owned(), class.to_owned()))
    .collect();
    assert_eq!(classes(&diagram), want, "{diagram}");

    // Declared active work and parking each retain their class in Wave 0.
    let case = "s2-status-values";
    let display = display_of(&python(case));
    let diagram = rendered(case, Some(&display), View::StatusMermaid).expect("a diagram");
    let got = classes(&diagram);
    assert_eq!(got["o/r#1"], "active", "{diagram}");
    assert_eq!(got["o/r#2"], "parked", "{diagram}");
    assert_eq!(got["o/r#3"], "blocked", "{diagram}");
    assert_eq!(got["o/r#4"], "open", "{diagram}");
}

#[test]
fn status_diagram_keeps_complete_words_and_uses_canonical_links() {
    let case = "golden-plan-rich--every-status";
    let selected = IssueRef::parse("flyingrobots/geordi#1").expect("issue reference");
    let long = "The bridge keeps every completed turn in the decision ledger before publishing a review of the original request";
    let mut display = display_of(&python(case));
    display
        .titles
        .insert(selected.clone(), format!("{long} [details] \"quoted\""));
    display
        .urls
        .insert(selected, "https://invalid.example/not-an-issue".to_owned());
    let diagram = rendered(case, Some(&display), View::StatusMermaid).expect("a diagram");
    let label = diagram
        .lines()
        .find_map(|line| line.split_once("[\"flyingrobots/geordi#1: "))
        .and_then(|(_, label)| label.split_once("\"]"))
        .map(|(label, _)| label)
        .expect("long label");
    let clipped = label.strip_suffix("...").expect("long title clipped");
    assert!((70..=96).contains(&clipped.chars().count()), "{label:?}");
    assert!(long.starts_with(&format!("{clipped} ")), "{label:?}");
    let nodes = classes(&diagram);
    for id in nodes.keys() {
        let (repository, number) = id.rsplit_once('#').expect("issue ID");
        let url = format!("\"https://github.com/{repository}/issues/{number}\"");
        let node = diagram
            .lines()
            .find(|line| line.contains(&format!("[\"{id}:")))
            .expect("diagram node");
        let (key, _) = node.trim().split_once("[\"").expect("node key");
        assert!(
            diagram
                .lines()
                .any(|line| line.trim() == format!("click {key} {url}")),
            "missing link for {id}: {diagram}"
        );
    }
    assert!(!diagram.contains("invalid.example"), "{diagram}");
}

#[test]
fn status_labels_protect_literal_mermaid_and_html_entity_syntax() {
    let case = "golden-plan-rich--every-status";
    let selected = IssueRef::parse("flyingrobots/geordi#1").expect("issue reference");
    let mut display = display_of(&python(case));
    display.titles.insert(
        selected,
        "Keep #quot; and &amp; in style color:#fff;".to_owned(),
    );
    let diagram = rendered(case, Some(&display), View::StatusMermaid).expect("a diagram");
    assert!(
        diagram.contains("Keep #35;quot; and #38;amp; in style color#58;#35;fff;"),
        "{diagram}"
    );
}

#[test]
fn done_prerequisites_are_dashed_nodes_with_dotted_edges() {
    let case = "golden-plan-rich--every-status";
    let display = display_of(&python(case));
    let diagram = rendered(case, Some(&display), View::StatusMermaid).expect("a diagram");
    let key = |id: &str| {
        diagram
            .lines()
            .find(|l| l.contains(&format!("[\"{id}:")))
            .and_then(|l| l.trim().split_once("[\""))
            .map_or_else(|| panic!("no node {id}:\n{diagram}"), |(k, _)| k.to_owned())
    };
    for (done, open) in [
        ("flyingrobots/bunny#7", "flyingrobots/echo#5"),
        ("flyingrobots/echo#99", "flyingrobots/geordi#1"),
    ] {
        let edge = format!("  {} -.-> {}", key(done), key(open));
        assert!(diagram.lines().any(|l| l == edge), "no {edge}:\n{diagram}");
    }
    // Every edge from a done node is dotted, and every other edge solid.
    let dotted = diagram.lines().filter(|l| l.contains(" -.-> ")).count();
    assert_eq!(dotted, 2, "{diagram}");
    let done_def = diagram
        .lines()
        .find(|l| l.trim_start().starts_with("classDef done "))
        .expect("classDef done");
    assert!(done_def.contains("stroke-dasharray"), "{done_def}");
    let defs: Vec<&str> = diagram
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("classDef "))
        .filter_map(|l| l.split(' ').next())
        .collect();
    assert_eq!(
        defs,
        [
            "done", "blocked", "open", "wip", "active", "review", "parked"
        ]
    );
}

#[test]
fn the_legend_names_each_state_and_its_colour() {
    assert!(!LEGEND.contains('\n'), "one line: {LEGEND}");
    for words in [
        "light dashed = done",
        "grey = blocked",
        "green = open and unclaimed",
        "blue = draft pull request",
        "teal = active",
        "yellow = parked",
        "purple = in review",
    ] {
        assert!(LEGEND.contains(words), "{words}: {LEGEND}");
    }
}

/// Characters no label may hold: they could end the label, start a tag,
/// open a directive or hide text (threat model T08, C5).
const fn unsafe_in_label(c: char) -> bool {
    matches!(c, '"' | '<' | '>' | '[' | ']' | '{' | '}')
        || dropped(c)
        || c.is_whitespace() && c != ' '
}

#[test]
fn hostile_titles_stay_inside_their_labels() {
    let case = "golden-plan-rich--every-status--titles";
    let display = display_of(&python(case));
    assert!(
        display.titles.values().any(|t| t.contains("<script>")),
        "the fixture holds its hostile titles"
    );
    for which in [View::Mermaid, View::StatusMermaid] {
        let diagram = rendered(case, Some(&display), which).expect("a diagram");
        let bare = rendered(case, None, which).expect("a diagram");
        // The same shape as without titles: no line added or removed.
        assert_eq!(diagram.lines().count(), bare.lines().count(), "{diagram}");
        for (line, shape) in diagram.lines().zip(bare.lines()) {
            let Some((key, rest)) = line.split_once("[\"") else {
                assert_eq!(line, shape);
                continue;
            };
            assert_eq!(Some(key), shape.split_once("[\"").map(|(k, _)| k), "{line}");
            let (label, tail) = rest.rsplit_once("\"]").expect("a closed label");
            assert_eq!(
                Some(tail),
                shape.rsplit_once("\"]").map(|(_, t)| t),
                "{line}"
            );
            assert!(
                !label.chars().any(unsafe_in_label),
                "{which:?}: an unsafe character in {label:?}"
            );
            if which == View::Mermaid {
                let title = label.split_once(": ").map_or("", |(_, t)| t);
                assert!(title.chars().count() <= 48, "{label}");
            }
        }
        // The plain view keeps its historical output. The hosted status
        // view encodes a literal hash to prevent entity interpretation.
        let entity_text = if which == View::Mermaid {
            ": T4 #quot; "
        } else {
            ": T4 #35;quot; "
        };
        assert!(diagram.contains(entity_text), "{diagram}");
        for directive in ["%%{", "<script", "-->  N_evil", ":::open --> N_evil"] {
            assert!(!diagram.contains(directive), "{directive} in:\n{diagram}");
        }
    }
}

/// No view shows the title of an untrusted issue, whatever the display
/// input holds (threat model C3). In this fixture strangers edited the body
/// of flyingrobots/geordi#1; here every issue's title is hostile.
#[test]
fn no_untrusted_title_reaches_a_view() {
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
    assert!(
        display.titles.keys().any(|id| id.to_string() == UNTRUSTED),
        "the display input holds a title for the untrusted issue"
    );
    for which in [View::Roadmap, View::Mermaid, View::StatusMermaid] {
        let text = rendered(CASE, Some(&display), which).expect("a view");
        assert!(
            !text.contains("HOSTILE geordi issue 1 title"),
            "{which:?}: an untrusted title was rendered:\n{text}"
        );
        assert!(
            text.contains(&format!("{UNTRUSTED}: (untrusted issue)")),
            "{which:?}: the untrusted issue is a node:\n{text}"
        );
        // Trusted titles are rendered, so the check above is not vacuous.
        assert!(
            text.contains("HOSTILE echo issue 5 title"),
            "{which:?}: no trusted title:\n{text}"
        );
        // Nothing of a body either: the fixture's holds hostile text.
        assert!(!text.contains("rm -rf"), "{which:?}:\n{text}");
    }
}

/// The code spans of one line of Markdown, as the `CommonMark`
/// specification 0.31.2 reads them: a backslash before ASCII punctuation
/// makes it literal (section 2.4), a string of backticks opens a span that
/// the next string of the same length closes (section 6.1), and one
/// without such a string is literal. One space is stripped from each end
/// of a span that has both.
fn code_spans(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let run = |from: usize| chars[from..].iter().take_while(|&&c| c == '`').count();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && chars.get(i + 1).is_some_and(char::is_ascii_punctuation) {
            i += 2;
        } else if chars[i] == '`' {
            let n = run(i);
            let mut j = i + n;
            while j < chars.len() && !(chars[j] == '`' && run(j) == n) {
                j += run(j).max(1);
            }
            if j < chars.len() {
                let inner: String = chars[i + n..j].iter().collect();
                let padded = inner.starts_with(' ') && inner.ends_with(' ') && inner.trim() != "";
                let inner = if padded {
                    &inner[1..inner.len() - 1]
                } else {
                    &inner
                };
                spans.push(inner.to_owned());
                i = j;
            }
            i += n;
        } else {
            i += 1;
        }
    }
    spans
}

/// The ROADMAP block of the fixture with a node in each state, with
/// flyingrobots/geordi#3 (in the batch, with the meter `gpu`) given this
/// title and holding this resource key.
fn block_with(title: &str, key: &str) -> String {
    const CASE: &str = "golden-plan-rich--every-status";
    let holds = format!(
        ".holds: [\"{}\"]",
        key.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let holds = serde_json::to_string(&holds).expect("a JSON string");
    let text = bundle_text(CASE);
    assert!(text.contains(".holds: [docs/plans/]"), "the fixture's key");
    let text = text.replace(".holds: [docs/plans/]", &holds[1..holds.len() - 1]);
    let bundle = load(&text).expect("bundle");
    let outcome = plan(
        &bundle.parameters,
        &RecordedForge::new(&bundle.observations),
    )
    .expect("a plan");
    let mut display = display_of(&python(CASE));
    let node = IssueRef::parse("flyingrobots/geordi#3").expect("a reference");
    display.titles.insert(node, title.to_owned());
    view(&bundle.parameters, &outcome, Some(&display), View::Roadmap)
        .expect("rendered")
        .expect("a block")
}

/// A resource key is a code span, shown as written, whatever the title
/// beside it holds (threat model C5): no title opens, closes or unbalances
/// a code span, and a key that holds backticks is still one span. The
/// oracle is [`code_spans`], the specification's rule. It cannot see one
/// limit of a real renderer: cmark-gfm does not take a run of 80 or more
/// backticks as a delimiter, so a key with such a run is not a code span
/// there. flyingrobots/taskalisk#151 makes a backtick in a key invalid.
#[test]
fn no_title_takes_a_resource_key_out_of_its_code_span() {
    let titles = [
        "lone ` tick",
        "two `` ticks",
        "a `pair` of ticks",
        "ends in a tick `",
        "``` three and one `",
        "ends in a backslash \\",
        "a tick after a backslash \\`",
    ];
    let keys = [
        "<img src=x onerror=alert(1)>",
        "a`b``c",
        "`starts and ends with a tick`",
    ];
    let mut checked = 0;
    for title in titles {
        for key in keys {
            let block = block_with(title, key);
            let lines: Vec<&str> = block
                .lines()
                .filter(|l| l.contains("[flyingrobots/geordi#3]("))
                .collect();
            // The frontier row, the batch line and the two checklists. The
            // row is read as one line, which is stricter than GFM (it
            // splits the cells first).
            assert_eq!(lines.len(), 4, "{title:?} {key:?}:\n{block}");
            for line in lines {
                let want: &[&str] = if line.starts_with("- [ ] ") {
                    &[]
                } else {
                    &[key, "gpu*1"]
                };
                assert_eq!(code_spans(line), want, "{title:?} {key:?}: {line}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 84);
}
