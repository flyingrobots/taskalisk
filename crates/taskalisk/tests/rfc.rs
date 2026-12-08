//! `taskalisk rfc` drafts one task issue for each row of an RFC's task table
//! (flyingrobots/taskalisk#142). The command reads one local file and writes
//! nothing to GitHub: a `gh` on `PATH` that logs every call must stay unused.
#![cfg(unix)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use issue_dag_core::{Parse, Repo, TaskDraft, Value as Entry, parse as parse_block};
use serde_json::Value;

mod fixture_executable;

static NEXT: AtomicUsize = AtomicUsize::new(0);

const THREE_ROWS: &str = include_str!("../../../tests/fixtures/rfc/three-rows.md");
const RFC_PATH: &str = "docs/rfc/0001-fixture.md";
const HOME: &str = "flyingrobots/school";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

/// A working directory holding one RFC, and a `gh` on `PATH` that appends
/// each call to `gh.log` and fails.
struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(rfc: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-rfc-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("bin")).expect("a temporary directory");
        fs::create_dir_all(dir.join("docs/rfc")).expect("the RFC directory");
        let dir = dir.canonicalize().expect("a canonical directory");
        fixture_executable::write(
            &dir.join("bin/gh"),
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexit 1\n",
                dir.join("gh.log").display()
            ),
            0o755,
        );
        fs::write(dir.join(RFC_PATH), rfc).expect("the RFC");
        Self { dir }
    }

    fn run(&self, args: &[&str]) -> Run {
        let mut path = self.dir.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let output = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
            .arg("rfc")
            .args(args)
            .current_dir(&self.dir)
            .env("PATH", path)
            .env("XDG_STATE_HOME", self.dir.join("state"))
            .stdin(Stdio::null())
            .output()
            .expect("the binary runs");
        Run(output)
    }

    fn draft(&self, extra: &[&str]) -> Run {
        let mut args = vec!["--rfc", RFC_PATH, "--repo", HOME];
        args.extend_from_slice(extra);
        self.run(&args)
    }

    fn gh_calls(&self) -> String {
        fs::read_to_string(self.dir.join("gh.log")).unwrap_or_default()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct Run(Output);

impl Run {
    fn status(&self) -> i32 {
        self.0.status.code().expect("an exit status")
    }

    fn lines(bytes: &[u8]) -> Vec<Value> {
        std::str::from_utf8(bytes)
            .expect("UTF-8")
            .lines()
            .map(|line| serde_json::from_str(line).expect("each line is JSON"))
            .collect()
    }

    fn stdout(&self) -> Vec<Value> {
        Self::lines(&self.0.stdout)
    }

    fn stderr(&self) -> Vec<Value> {
        Self::lines(&self.0.stderr)
    }

    fn drafts(&self) -> Vec<Value> {
        self.stdout()
            .into_iter()
            .filter(|line| line["_schema"]["id"] == "taskalisk.rfc_draft")
            .collect()
    }

    fn error(&self) -> Value {
        self.stderr()
            .into_iter()
            .find(|line| line["_schema"]["id"] == "parley.error")
            .unwrap_or_else(|| panic!("no error line: {}", self.explain()))
    }

    fn explain(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.0.status.code(),
            String::from_utf8_lossy(&self.0.stdout),
            String::from_utf8_lossy(&self.0.stderr)
        )
    }
}

/// Every line validates against the exact schema it names, by the vendored
/// writer's checker (`tests/validate_lines.py`).
fn assert_valid(lines: &[Value]) {
    let mut child = Command::new("python3")
        .current_dir(root().join("tests"))
        .arg("validate_lines.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 runs");
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    std::io::Write::write_all(child.stdin.as_mut().expect("stdin"), text.as_bytes())
        .expect("the lines are written");
    let out = child.wait_with_output().expect("the validator ends");
    assert!(
        out.status.success(),
        "lines do not validate:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("an array: {value}"))
        .iter()
        .map(|item| item.as_str().expect("a string").to_owned())
        .collect()
}

/// The `.blocked_by` the draft body's frontmatter declares.
fn body_blocked_by(body: &str) -> Vec<String> {
    let Parse::Block(block) = parse_block(body) else {
        panic!("the body has no frontmatter block:\n{body}");
    };
    match block.value(".blocked_by") {
        Some(Entry::List(items)) => items.clone(),
        other => panic!("no .blocked_by list: {other:?}"),
    }
}

fn note(body: &str, key: &str) -> Option<String> {
    let Parse::Block(block) = parse_block(body) else {
        return None;
    };
    match block.value(key) {
        Some(Entry::String(text)) => Some(text.clone()),
        _ => None,
    }
}

/// The row-to-row edges the drafts report: (prerequisite row, row).
fn row_edges(drafts: &[Value]) -> BTreeSet<(String, String)> {
    drafts
        .iter()
        .flat_map(|draft| {
            let row = draft["row"].as_str().expect("a row").to_owned();
            strings(&draft["waits_on_rows"])
                .into_iter()
                .map(move |from| (from, row.clone()))
        })
        .collect()
}

#[test]
fn a_three_row_table_drafts_three_issues_with_the_right_edges() {
    let fixture = Fixture::new(THREE_ROWS);
    let run = fixture.draft(&[]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let drafts = run.drafts();
    assert_eq!(drafts.len(), 3, "{}", run.explain());
    let rows: Vec<_> = drafts.iter().map(|d| d["row"].clone()).collect();
    assert_eq!(rows, ["1", "2", "3"]);
    let titles: Vec<_> = drafts.iter().map(|d| d["title"].clone()).collect();
    assert_eq!(
        titles,
        [
            "The store keeps a record",
            "The page shows the record",
            "The teacher reads the record"
        ]
    );
    let edges: BTreeSet<_> = [("1", "2"), ("1", "3"), ("2", "3")]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect();
    assert_eq!(row_edges(&drafts), edges);
    assert_eq!(strings(&drafts[0]["blocked_by"]), Vec::<String>::new());
    assert_eq!(strings(&drafts[1]["blocked_by"]), ["flyingrobots/other#5"]);
    assert_eq!(
        strings(&drafts[2]["blocked_by"]),
        ["flyingrobots/school#12"]
    );
    assert_eq!(drafts[0]["ready"], true);
    assert_eq!(drafts[1]["ready"], false);
    for draft in &drafts {
        let body = draft["body"].as_str().expect("a body");
        assert_eq!(
            body_blocked_by(body),
            strings(&draft["blocked_by"]),
            "{body}"
        );
        assert_eq!(draft["repository"], HOME);
        let repo = Repo::parse(HOME).expect("a repository");
        let title = draft["title"].as_str().expect("a title");
        if let Err(problem) = TaskDraft::new(&repo, title, body) {
            panic!("`taskalisk create` would refuse the draft: {problem}\n{body}");
        }
    }
    let third = drafts[2]["body"].as_str().expect("a body");
    assert!(
        third.contains("A test: the teacher reads the newest record"),
        "{third}"
    );
    assert!(third.contains("A read function for the teacher"), "{third}");
    assert_valid(&run.stdout());
}

#[test]
fn a_filed_row_resolves_to_its_issue_in_later_drafts() {
    let fixture = Fixture::new(THREE_ROWS);
    let run = fixture.draft(&["--filed", "1=flyingrobots/school#40"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let drafts = run.drafts();
    let rows: Vec<_> = drafts.iter().map(|d| d["row"].clone()).collect();
    assert_eq!(rows, ["2", "3"], "a filed row is not drafted again");
    assert_eq!(
        strings(&drafts[0]["blocked_by"]),
        ["flyingrobots/other#5", "flyingrobots/school#40"]
    );
    assert_eq!(drafts[0]["ready"], true);
    assert_eq!(strings(&drafts[1]["waits_on_rows"]), ["2"]);
    assert_eq!(
        body_blocked_by(drafts[1]["body"].as_str().expect("a body")),
        ["flyingrobots/school#12", "flyingrobots/school#40"]
    );
}

#[test]
fn a_depends_on_cell_naming_another_repository_resolves_to_its_reference() {
    let fixture = Fixture::new(
        "## 7. Order of work\n\n| # | Task | Depends on | Done when |\n| --- | --- | --- | --- |\n\
         | 1 | **Use the bridge.** | Flyingrobots/Bridge#390 | it works |\n",
    );
    let run = fixture.draft(&[]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let drafts = run.drafts();
    assert_eq!(drafts.len(), 1, "{}", run.explain());
    assert_eq!(
        strings(&drafts[0]["blocked_by"]),
        ["flyingrobots/bridge#390"]
    );
    assert_eq!(
        body_blocked_by(drafts[0]["body"].as_str().expect("a body")),
        ["flyingrobots/bridge#390"]
    );
    assert_eq!(drafts[0]["ready"], true);
}

#[test]
fn no_run_calls_github() {
    let fixture = Fixture::new(THREE_ROWS);
    for args in [
        &[][..],
        &["--filed", "1=flyingrobots/school#40"],
        &["--human"],
    ] {
        let run = fixture.draft(args);
        assert_eq!(run.status(), 0, "{}", run.explain());
    }
    assert_eq!(fixture.run(&["--help"]).status(), 0);
    let missing = fixture.run(&["--rfc", "absent.md", "--repo", HOME]);
    assert_eq!(missing.status(), 2, "{}", missing.explain());
    assert_eq!(fixture.gh_calls(), "", "the rfc command called gh");
    let run = fixture.draft(&[]);
    let boot = &run.stdout()[0];
    let receipt = boot["paths"]["receipt"].as_str().expect("a receipt path");
    let head: Value = serde_json::from_str(
        fs::read_to_string(receipt)
            .expect("the receipt")
            .lines()
            .next()
            .expect("a head"),
    )
    .expect("JSON");
    assert_eq!(head["effects"]["writes"], serde_json::json!([]), "{head}");
    assert_eq!(head["effects"]["network"], false, "{head}");
}

#[test]
fn a_row_split_in_two_drafts_two_issues_and_a_stale_reference_is_unresolved() {
    let fixture = Fixture::new(
        "## 7. Order of work\n\n| # | Task | Depends on | Done when |\n| --- | --- | --- | --- |\n\
         | 4 | **The base.** | none | done |\n\
         | 5a | **The first half.** | 4 | done |\n\
         | 5b | **The second half.** | 5a | done |\n\
         | 6 | **The user.** | 5, RFC 13 task 2 | done |\n",
    );
    let run = fixture.draft(&[]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let drafts = run.drafts();
    let rows: Vec<_> = drafts.iter().map(|d| d["row"].clone()).collect();
    assert_eq!(rows, ["4", "5a", "5b", "6"]);
    let markers: BTreeSet<_> = drafts.iter().map(|d| d["marker"].to_string()).collect();
    assert_eq!(markers.len(), 4, "each row has its own marker");
    assert_eq!(drafts[1]["marker"], format!("{RFC_PATH}#7/5a"));
    assert_eq!(strings(&drafts[2]["waits_on_rows"]), ["5a"]);
    assert_eq!(strings(&drafts[3]["unresolved"]), ["5", "RFC 13 task 2"]);
    assert_eq!(drafts[3]["ready"], false);
}

#[test]
fn a_reworded_row_keeps_its_marker_and_changes_its_hash() {
    let fixture = Fixture::new(THREE_ROWS);
    let before = fixture.draft(&[]).drafts();
    fs::write(
        fixture.dir.join(RFC_PATH),
        THREE_ROWS.replace("The page shows the record.", "The page shows each record."),
    )
    .expect("the reworded RFC");
    let after = fixture.draft(&[]).drafts();
    assert_eq!(before[1]["marker"], format!("{RFC_PATH}#7/2"));
    assert_eq!(before[1]["marker"], after[1]["marker"]);
    assert_ne!(before[1]["row_sha256"], after[1]["row_sha256"]);
    assert_eq!(before[0]["row_sha256"], after[0]["row_sha256"]);
    let body = after[1]["body"].as_str().expect("a body");
    assert_eq!(
        note(body, "rfc").as_deref(),
        Some(&*format!("{RFC_PATH}#7/2"))
    );
    assert_eq!(
        note(body, "rfc_row_sha256").as_deref(),
        after[1]["row_sha256"].as_str()
    );
}

#[test]
fn a_cycle_in_the_table_is_refused() {
    let fixture = Fixture::new(
        "## 7. Order of work\n\n| # | Task | Depends on | Done when |\n| --- | --- | --- | --- |\n\
         | 1 | **One.** | 2 | done |\n| 2 | **Two.** | 1 | done |\n| 3 | **Three.** | none | done |\n",
    );
    let run = fixture.draft(&[]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert!(run.drafts().is_empty(), "{}", run.explain());
    let error = run.error();
    assert_eq!(error["code"], "rfc.cycle");
    assert_eq!(error["detail"]["rows"], serde_json::json!(["1", "2"]));
}

#[test]
fn an_rfc_without_a_task_table_is_refused() {
    let fixture = Fixture::new("# RFC\n\n| Option | Why |\n| --- | --- |\n| A | B |\n");
    let run = fixture.draft(&[]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert_eq!(run.error()["code"], "rfc.no_task_table");
}

#[test]
fn a_filed_row_that_the_table_lacks_is_refused() {
    let fixture = Fixture::new(THREE_ROWS);
    let run = fixture.draft(&["--filed", "9=flyingrobots/school#40"]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert_eq!(run.error()["code"], "rfc.filed_unknown_row");
}

#[test]
fn help_declares_the_draft_schema() {
    let fixture = Fixture::new(THREE_ROWS);
    let run = fixture.run(&["--help"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let command = lines
        .iter()
        .find(|line| line["_schema"]["id"] == "parley.command")
        .expect("a command line");
    assert_eq!(command["name"], "rfc");
    assert!(
        command["emits"]
            .as_array()
            .expect("emits")
            .iter()
            .any(|e| e["id"] == "taskalisk.rfc_draft" && e["version"] == "1.0.0"),
        "{command}"
    );
    assert_valid(&lines);
}

#[test]
fn human_output_names_each_draft() {
    let fixture = Fixture::new(THREE_ROWS);
    let run = fixture.draft(&["--human"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let text = String::from_utf8_lossy(&run.0.stdout);
    assert!(
        text.contains("Draft row 1: \"The store keeps a record\""),
        "{text}"
    );
    assert!(text.contains("waits on rows 1, 2"), "{text}");
}
