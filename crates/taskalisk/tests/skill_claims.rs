//! Each factual claim the Taskalisk skills make about the binary's output,
//! checked by running the binary (flyingrobots/taskalisk#261).
//!
//! A claim is marked in `skills/taskalisk/SKILL.md` or
//! `skills/taskalisk-execute/SKILL.md` with an HTML comment,
//! `<!-- claim: ID -->`, placed at the end of the sentence or table row that
//! makes it, so the rendered text reads the same. `ID` is lower-case letters,
//! digits and `-`, and one claim may be marked in both skills. The test for
//! `ID` is the `#[test]` function `skill_claim_ID`, with each `-` written as `_`,
//! in one test file of this crate (`crates/taskalisk/tests/*.rs`): a claim
//! about one command is tested beside that command's other tests, with
//! their fixtures. A marked claim without that test fails
//! `every_marked_claim_has_a_test`, which lists every such claim as
//! unverified; a claim test whose claim is not marked fails
//! `every_claim_test_names_a_marked_claim`, and a claim tested in two files
//! fails `each_claim_is_tested_once`.
//!
//! A claim that holds only on one platform keeps one test, which checks the
//! claim there and its converse elsewhere (see `skill_claim_progress_macos`).
//!
//! Plans replay a saved bundle with reads disabled where they can; `--explain`
//! needs a live plan, so those runs use the fake `gh` (`tests/fake_gh.py`)
//! and a temporary git repository, as `tests/cli.rs` does.
#![cfg(unix)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

mod fixture_executable;

const SKILLS: [&str; 2] = [
    "skills/taskalisk/SKILL.md",
    "skills/taskalisk-execute/SKILL.md",
];

/// This file, read for its `skill_claim_*` tests.
const SOURCE: &str = include_str!("skill_claims.rs");

/// Each test file of this crate, by name, with its text.
fn test_sources() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut sources: Vec<(String, String)> = fs::read_dir(&dir)
        .expect("the tests directory")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|x| x == "rs"))
        .map(|path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .expect("a UTF-8 name")
                .to_owned();
            (name, fs::read_to_string(&path).expect("a test file"))
        })
        .collect();
    sources.sort();
    sources
}

/// Every claim ID with a `#[test] fn skill_claim_*` in any test file.
fn tested_anywhere() -> BTreeSet<String> {
    test_sources()
        .iter()
        .flat_map(|(_, text)| tested(text))
        .collect()
}

const MARKER: &str = "<!-- claim: ";

const PLAN_STATE: &str = include_str!("../../../tests/fixtures/live/plan.json");
const RICH_STATE: &str = include_str!("../../../tests/fixtures/live/rich.json");

const TOKEN_NAMES: [&str; 4] = [
    "GH_TOKEN",
    "GITHUB_TOKEN",
    "GH_ENTERPRISE_TOKEN",
    "GITHUB_ENTERPRISE_TOKEN",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn skill(path: &str) -> String {
    fs::read_to_string(root().join(path)).expect("the skill")
}

// ---------------------------------------------------------------------------
// Markers and the tests that check them
// ---------------------------------------------------------------------------

/// The claim IDs marked in `text`, in order, or the first malformed marker.
fn markers(text: &str) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(MARKER) {
        let after = &rest[start + MARKER.len()..];
        let Some(end) = after.find(" -->") else {
            return Err(format!("an unterminated marker: {}", &rest[start..]));
        };
        let id = &after[..end];
        let well_formed = !id.is_empty()
            && !id.starts_with('-')
            && !id.ends_with('-')
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !well_formed {
            return Err(format!("a malformed claim id: {id:?}"));
        }
        ids.push(id.to_owned());
        rest = &after[end..];
    }
    Ok(ids)
}

/// The claim IDs with a `#[test] fn skill_claim_*` in `source`.
fn tested(source: &str) -> BTreeSet<String> {
    let lines: Vec<&str> = source.lines().collect();
    lines
        .windows(2)
        .filter(|pair| pair[0] == "#[test]")
        .filter_map(|pair| {
            let name = pair[1].strip_prefix("fn skill_claim_")?;
            let name = name.split_once('(')?.0;
            Some(name.replace('_', "-"))
        })
        .collect()
}

/// The marked claims that have no test, each once, in marking order.
fn unverified(marked: &[String], tested: &BTreeSet<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    marked
        .iter()
        .filter(|id| !tested.contains(*id) && seen.insert((*id).clone()))
        .cloned()
        .collect()
}

fn all_markers() -> Vec<String> {
    SKILLS
        .iter()
        .flat_map(|path| markers(&skill(path)).unwrap_or_else(|e| panic!("{path}: {e}")))
        .collect()
}

#[test]
fn every_marked_claim_has_a_test() {
    let marked = all_markers();
    let missing = unverified(&marked, &tested_anywhere());
    assert!(
        missing.is_empty(),
        "unverified skill claims (no `#[test] fn skill_claim_*` in crates/taskalisk/tests/):\n{}",
        missing
            .iter()
            .map(|id| format!("  - {id}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn every_claim_test_names_a_marked_claim() {
    let marked: BTreeSet<String> = all_markers().into_iter().collect();
    let stale: Vec<String> = tested_anywhere().difference(&marked).cloned().collect();
    assert!(
        stale.is_empty(),
        "claim tests whose claim no skill marks: {stale:?}"
    );
}

/// One claim, one test: the same `skill_claim_*` in two test files is refused.
#[test]
fn each_claim_is_tested_once() {
    let mut files: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for (name, text) in test_sources() {
        for id in tested(&text) {
            files.entry(id).or_default().push(name.clone());
        }
    }
    let twice: Vec<_> = files.iter().filter(|(_, names)| names.len() > 1).collect();
    assert!(
        twice.is_empty(),
        "claims tested in more than one file: {twice:?}"
    );
}

/// The known failure mode: a marker without a test is listed by ID, once,
/// however often it is marked, and a malformed marker is refused.
#[test]
fn the_suite_lists_a_marked_claim_without_a_test() {
    let text = "A. <!-- claim: run-end-last --> B. <!-- claim: no-such-claim --> \
                C. <!-- claim: no-such-claim -->";
    let marked = markers(text).expect("well-formed markers");
    assert_eq!(
        unverified(&marked, &tested(SOURCE)),
        vec!["no-such-claim".to_owned()]
    );
    for bad in [
        "<!-- claim: Upper -->",
        "<!-- claim:  -->",
        "<!-- claim: a b -->",
        "<!-- claim: -lead -->",
        "<!-- claim: open",
    ] {
        assert!(markers(bad).is_err(), "accepted {bad:?}");
    }
    let source = "#[test]\nfn skill_claim_some_claim() {}\nfn skill_claim_not_a_test() {}\n\
                  #[test]\nfn claim_a_task_lease() {}\n";
    assert_eq!(
        tested(source),
        BTreeSet::from(["some-claim".to_owned()]),
        "only a #[test] skill_claim_ function counts"
    );
}

/// The definition of done: every row of the run-line table in *The shape of
/// a run* carries a claim, so every one of them has a passing test.
#[test]
fn every_row_of_the_run_line_table_carries_a_claim() {
    let rows = shape_table("| Line (`_schema.id`) | Answers |");
    assert_eq!(rows.len(), 6, "the run-line table: {rows:#?}");
    for row in rows {
        let ids = markers(&row).expect("well-formed markers");
        assert_eq!(ids.len(), 1, "a row without exactly one claim: {row}");
    }
}

/// Every row of the result-lines table in *The shape of a run* carries a
/// claim for each statement it makes: one per row, and the `plan` row one
/// for `--explain` and one for the alias destination check.
#[test]
fn every_row_of_the_result_lines_table_carries_a_claim() {
    let rows = shape_table("| Command | Result lines |");
    assert_eq!(rows.len(), 15, "the result-lines table: {rows:#?}");
    let unmarked: Vec<&String> = rows
        .iter()
        .filter(|row| {
            let ids = markers(row).expect("well-formed markers");
            let wanted = if row.starts_with("| `plan` |") { 2 } else { 1 };
            ids.len() != wanted
        })
        .collect();
    assert!(
        unmarked.is_empty(),
        "result-lines rows without their claims:\n{}",
        unmarked
            .iter()
            .map(|row| format!("  - {}", row.split(" | ").next().unwrap_or(row)))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// The rows of the table in *The shape of a run* whose header is `header`.
fn shape_table(header: &str) -> Vec<String> {
    let text = skill(SKILLS[0]);
    let section = text
        .split_once("### The shape of a run\n")
        .expect("the section")
        .1;
    let table = section
        .split_once(&format!("{header}\n| --- | --- |\n"))
        .unwrap_or_else(|| panic!("the table {header}"))
        .1;
    table
        .lines()
        .take_while(|line| line.starts_with('|'))
        .map(str::to_owned)
        .collect()
}

// ---------------------------------------------------------------------------
// Running the binary
// ---------------------------------------------------------------------------

struct Run {
    output: Output,
    cwd: PathBuf,
}

impl Run {
    fn status(&self) -> i32 {
        self.output.status.code().expect("an exit status")
    }

    fn stdout(&self) -> Vec<Value> {
        lines(&self.output.stdout)
    }

    fn stderr(&self) -> Vec<Value> {
        lines(&self.output.stderr)
    }

    fn out_text(&self) -> String {
        String::from_utf8(self.output.stdout.clone()).expect("UTF-8")
    }

    fn err_text(&self) -> String {
        String::from_utf8(self.output.stderr.clone()).expect("UTF-8")
    }

    fn receipts(&self) -> Vec<PathBuf> {
        fs::read_dir(self.cwd.join(".parley/receipts")).map_or_else(
            |_| Vec::new(),
            |dir| {
                dir.map(|e| e.expect("an entry").path())
                    .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
                    .collect()
            },
        )
    }

    fn explain(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.output.status.code(),
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }
}

fn lines(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .expect("UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect()
}

fn schema(line: &Value) -> &str {
    line["_schema"]["id"].as_str().unwrap_or_default()
}

fn ids(lines: &[Value]) -> Vec<&str> {
    lines.iter().map(schema).collect()
}

fn of<'a>(lines: &'a [Value], id: &str) -> Vec<&'a Value> {
    lines.iter().filter(|l| schema(l) == id).collect()
}

fn bundle(path: &str) -> String {
    root().join(path).display().to_string()
}

/// The repository's own backlog: a plan that is `ok`.
fn backlog() -> String {
    bundle("tests/fixtures/bundles/flyingrobots-taskalisk.bundle.json")
}

/// The corpus case `graph-cycle`: a plan that is not `ok`, with a
/// `graph.cycle` error.
fn cyclic() -> String {
    bundle("tests/fixtures/issue-dag/corpus/cases/graph/graph-cycle/bundle.json")
}

/// A scratch working directory and, for live runs, a fake `gh` and a git
/// repository.
struct Fixture {
    dir: tempfile::TempDir,
}

impl Fixture {
    /// A working directory for runs that read nothing.
    fn offline() -> Self {
        Self {
            dir: tempfile::tempdir().expect("a scratch directory"),
        }
    }

    /// A fake GitHub answering from `state`, and a git repository.
    fn live(state: &str) -> Self {
        let fixture = Self::offline();
        let dir = fixture.path();
        fs::create_dir_all(dir.join("bin")).expect("the bin directory");
        fixture_executable::write(
            &dir.join("bin/gh"),
            format!(
                "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
                root().join("tests/fake_gh.py").display()
            ),
            0o755,
        );
        fs::write(dir.join("state.json"), state).expect("the state");
        fs::write(dir.join("log"), "").expect("the log");
        let repo = dir.join("repo");
        fs::create_dir_all(&repo).expect("the repository");
        for args in [
            &["init", "-q", "-b", "main"][..],
            &[
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "base",
            ],
        ] {
            let status = Command::new("git")
                .args(args)
                .current_dir(&repo)
                .env("GIT_AUTHOR_NAME", "Fixture")
                .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
                .env("GIT_COMMITTER_NAME", "Fixture")
                .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
                .status()
                .expect("git runs");
            assert!(status.success(), "git {args:?}");
        }
        fixture
    }

    fn path(&self) -> PathBuf {
        self.dir
            .path()
            .canonicalize()
            .expect("a canonical directory")
    }

    /// The binary with `args` and the extra `env`, from a fresh working
    /// directory `cwd` inside the fixture.
    fn run_with(&self, cwd: &str, args: &[&str], env: &[(&str, &str)]) -> Run {
        let dir = self.path();
        let cwd = dir.join(cwd);
        fs::create_dir_all(&cwd).expect("the working directory");
        let mut path = dir.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&cwd)
            .args(args)
            .env("PATH", path)
            .env("FAKE_GH_STATE", dir.join("state.json"))
            .env("FAKE_GH_LOG", dir.join("log"))
            .env("XDG_STATE_HOME", dir.join("state"))
            .env_remove("GIT_LOCKS_STORE")
            .env_remove("TASKALISK_BROKER_SOCKET")
            .env_remove("TASKALISK_RECEIPT_ARCHIVE")
            .stdin(Stdio::null());
        for name in TOKEN_NAMES {
            command.env_remove(name);
        }
        for (name, value) in env {
            command.env(name, value);
        }
        let output = command.output().expect("the binary runs");
        Run { output, cwd }
    }

    fn run(&self, cwd: &str, args: &[&str]) -> Run {
        self.run_with(cwd, args, &[])
    }

    /// A live `plan` of the fixture's repository with `args`.
    fn plan(&self, cwd: &str, args: &[&str]) -> Run {
        let repo = self.path().join("repo");
        let mut all = vec!["plan", "--repo", repo.to_str().expect("UTF-8")];
        all.extend_from_slice(args);
        self.run(cwd, &all)
    }
}

/// An offline replay of `bundle` with `args`, from a fresh directory.
fn replay(fixture: &Fixture, cwd: &str, bundle: &str, args: &[&str]) -> Run {
    let mut all = vec!["plan", "--offline", "--from-bundle", bundle];
    all.extend_from_slice(args);
    fixture.run(cwd, &all)
}

fn changed_state(state: &str, change: impl FnOnce(&mut Value)) -> String {
    let mut state = serde_json::from_str(state).expect("fixture JSON");
    change(&mut state);
    state.to_string()
}

/// The first line of a receipt file, its `parley.receipt.head`.
fn receipt_head(path: &str) -> Value {
    let text = fs::read_to_string(path).expect("the receipt");
    serde_json::from_str(text.lines().next().expect("a head line")).expect("JSON")
}

// ---------------------------------------------------------------------------
// The run-line table (skills/taskalisk/SKILL.md, *The shape of a run*)
// ---------------------------------------------------------------------------

/// `parley.run.bootstrap` is the first line of stdout, with `run` and
/// `paths.receipt`, on success and on failure.
#[test]
fn skill_claim_run_bootstrap_first() {
    let fixture = Fixture::offline();
    for (cwd, bundle, status) in [("ok", backlog(), 0), ("cyclic", cyclic(), 2)] {
        let run = replay(&fixture, cwd, &bundle, &[]);
        assert_eq!(run.status(), status, "{}", run.explain());
        let out = run.stdout();
        let boot = &out[0];
        assert_eq!(schema(boot), "parley.run.bootstrap", "{}", run.explain());
        assert!(boot["run"].as_str().is_some_and(|r| !r.is_empty()));
        let receipt = boot["paths"]["receipt"].as_str().expect("paths.receipt");
        assert!(Path::new(receipt).is_file(), "{receipt}");
        assert_eq!(of(&out, "parley.run.bootstrap").len(), 1);
    }
}

/// `parley.command` and `parley.schema` appear only under `--help`.
#[test]
fn skill_claim_run_help_schemas() {
    let fixture = Fixture::offline();
    let help = fixture.run("help", &["plan", "--help"]);
    assert_eq!(help.status(), 0, "{}", help.explain());
    let out = help.stdout();
    let command = of(&out, "parley.command");
    assert_eq!(command.len(), 1, "{}", help.explain());
    assert!(command[0]["emits"].is_array(), "{}", command[0]);
    assert!(!of(&out, "parley.schema").is_empty(), "{}", help.explain());

    for (cwd, bundle) in [("ok", backlog()), ("cyclic", cyclic())] {
        let run = replay(&fixture, cwd, &bundle, &[]);
        for line in run.stdout().iter().chain(run.stderr().iter()) {
            assert!(
                !["parley.command", "parley.schema"].contains(&schema(line)),
                "outside --help: {line}"
            );
        }
    }
}

/// The command's result lines come between the bootstrap and the end, on
/// stdout: for `plan`, `taskalisk.plan` once and right after the bootstrap.
#[test]
fn skill_claim_run_result_lines() {
    let fixture = Fixture::offline();
    let run = replay(&fixture, "ok", &backlog(), &[]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let out = run.stdout();
    let ids = ids(&out);
    assert_eq!(ids[1], "taskalisk.plan", "{ids:?}");
    assert_eq!(of(&out, "taskalisk.plan").len(), 1);
    assert_eq!(of(&out, "taskalisk.plan")[0]["ok"], true);
    assert_eq!(*ids.last().expect("a line"), "parley.end");
    assert!(run.stderr().is_empty(), "{}", run.explain());
}

/// An error is a `parley.error` line on stderr, with `code`, `problem`,
/// `remedy`, `retryable` and `detail`, and never on stdout.
#[test]
fn skill_claim_run_error_stderr() {
    let fixture = Fixture::offline();
    let run = replay(&fixture, "cyclic", &cyclic(), &[]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    let err = run.stderr();
    let errors = of(&err, "parley.error");
    assert!(!errors.is_empty(), "{}", run.explain());
    for error in errors {
        for field in ["code", "problem", "remedy", "retryable", "detail"] {
            assert!(error.get(field).is_some(), "no {field}: {error}");
        }
    }
    assert_eq!(of(&err, "parley.error")[0]["code"], "graph.cycle");
    assert!(
        of(&run.stdout(), "parley.error").is_empty(),
        "{}",
        run.explain()
    );
}

/// A run that cannot start exits `3` with one `parley.startup.failed` line on
/// stderr, nothing on stdout, and no receipt.
#[test]
fn skill_claim_run_startup_failed() {
    let fixture = Fixture::offline();
    let run = fixture.run("bad", &["plan", "--no-such-flag"]);
    assert_eq!(run.status(), 3, "{}", run.explain());
    assert!(run.output.stdout.is_empty(), "{}", run.explain());
    let err = run.stderr();
    assert_eq!(
        ids(&err),
        vec!["parley.startup.failed"],
        "{}",
        run.explain()
    );
    assert_eq!(err[0]["code"], "startup.arguments_invalid");
    assert!(run.receipts().is_empty(), "{:?}", run.receipts());
}

/// `parley.end` is the last line of stdout: its `status` is the exit status,
/// its `receipt` the bootstrap's `paths.receipt`, and `redacted` a boolean.
#[test]
fn skill_claim_run_end_last() {
    let fixture = Fixture::offline();
    for (cwd, bundle) in [("ok", backlog()), ("cyclic", cyclic())] {
        let run = replay(&fixture, cwd, &bundle, &[]);
        let out = run.stdout();
        let end = out.last().expect("a line");
        assert_eq!(schema(end), "parley.end", "{}", run.explain());
        assert_eq!(of(&out, "parley.end").len(), 1);
        assert_eq!(end["status"], json!(run.status()));
        assert_eq!(end["receipt"], out[0]["paths"]["receipt"]);
        assert!(end["redacted"].is_boolean(), "{end}");
    }
}

// ---------------------------------------------------------------------------
// Result lines by command
// ---------------------------------------------------------------------------

/// `plan --explain`: `taskalisk.explanation` alone in place of the plan lines;
/// with a blocking error finding, the full plan lines (`ok: false`) and no
/// explanation.
#[test]
fn skill_claim_plan_explain_lines() {
    let fixture = Fixture::live(RICH_STATE);
    let run = fixture.plan("explain", &["--explain", "flyingrobots/geordi#4"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_eq!(
        ids(&run.stdout()),
        vec![
            "parley.run.bootstrap",
            "taskalisk.explanation",
            "parley.end"
        ],
        "{}",
        run.explain()
    );

    let fixture = Fixture::live(&changed_state(PLAN_STATE, |state| {
        state["issues"]["flyingrobots/echo#5"]["body"] = json!(concat!(
            "```yaml\n.dag: issue-dag/2\n.id: flyingrobots/echo#5\n.kind: task\n.type: feature\n",
            ".blocked_by: [flyingrobots/geordi#2]\n```\n"
        ));
    }));
    let run = fixture.plan(
        "fallback",
        &[
            "--root",
            "flyingrobots/geordi#9",
            "--explain",
            "flyingrobots/echo#5",
        ],
    );
    let out = run.stdout();
    let plans = of(&out, "taskalisk.plan");
    assert_eq!(plans.len(), 1, "{}", run.explain());
    assert_eq!(plans[0]["ok"], false);
    assert!(
        of(&out, "taskalisk.explanation").is_empty(),
        "{}",
        run.explain()
    );
}

/// `progress` exists only on macOS, where its result is the receipt step
/// `parley.receipt.step`. Elsewhere the command does not start.
#[test]
fn skill_claim_progress_macos() {
    let fixture = Fixture::offline();
    let run = fixture.run("progress", &["progress", "--help"]);
    if cfg!(target_os = "macos") {
        assert_eq!(run.status(), 0, "{}", run.explain());
        let out = run.stdout();
        let command = of(&out, "parley.command");
        assert_eq!(command.len(), 1, "{}", run.explain());
        assert_eq!(command[0]["name"], "progress");
        let emits = command[0]["emits"].as_array().expect("emits");
        assert!(
            emits.iter().any(|e| e["id"] == "parley.receipt.step"),
            "{emits:?}"
        );
    } else {
        assert_eq!(run.status(), 3, "{}", run.explain());
        assert_eq!(ids(&run.stderr()), vec!["parley.startup.failed"]);
    }
}

// ---------------------------------------------------------------------------
// --human
// ---------------------------------------------------------------------------

/// A successful `--human` run prints neither the bootstrap nor `parley.end`
/// and ends with `run RUN; receipt at PATH`, PATH the run's absolute receipt;
/// a plan prints each artifact path before it.
#[test]
fn skill_claim_human_success_end() {
    let fixture = Fixture::offline();
    let run = replay(&fixture, "human", &backlog(), &["--human"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let text = run.out_text();
    for line in text.lines() {
        if let Ok(value) = serde_json::from_str::<Value>(line) {
            assert!(
                !["parley.run.bootstrap", "parley.end"].contains(&schema(&value)),
                "{line}"
            );
        }
    }
    let last = text.lines().last().expect("a line");
    let (id, path) = last
        .strip_prefix("run ")
        .and_then(|rest| rest.split_once("; receipt at "))
        .unwrap_or_else(|| panic!("the end line: {last:?}"));
    assert!(Path::new(path).is_absolute(), "{path}");
    assert_eq!(receipt_head(path)["run"], id, "{last}");
    assert_eq!(run.receipts(), vec![PathBuf::from(path)]);
    // It prints each build artifact's path before that line.
    for kind in ["graph", "mermaid", "dot", "html", "manifest"] {
        let prefix = format!("artifact {kind}: ");
        let artifact = text
            .lines()
            .find_map(|l| l.strip_prefix(prefix.as_str()))
            .unwrap_or_else(|| panic!("no {kind} artifact line: {text}"));
        assert!(Path::new(artifact).is_file(), "{artifact}");
    }
}

/// A failed `--human` run ends with `end: status N; receipt at PATH`.
#[test]
fn skill_claim_human_failure_end() {
    let fixture = Fixture::offline();
    let run = replay(&fixture, "human", &cyclic(), &["--human"]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    let text = run.out_text();
    let last = text.lines().last().expect("a line");
    let path = last
        .strip_prefix("end: status 2; receipt at ")
        .unwrap_or_else(|| panic!("the end line: {last:?}"));
    assert!(Path::new(path).is_absolute(), "{path}");
    assert_eq!(run.receipts(), vec![PathBuf::from(path)]);
}

/// A failed `--human` run whose receipt was redacted ends with
/// `end: status N, receipt redacted; receipt at PATH`.
#[test]
fn skill_claim_human_redacted_end() {
    let fixture = Fixture::live(&changed_state(PLAN_STATE, |state| {
        state["issues_list_fail_message"] = json!("bad credentials ${GH_TOKEN}");
    }));
    let repo = fixture.path().join("repo");
    let run = fixture.run_with(
        "redacted",
        &["plan", "--repo", repo.to_str().expect("UTF-8"), "--human"],
        &[("GH_TOKEN", "tok_claim_7d1e")],
    );
    assert_eq!(run.status(), 2, "{}", run.explain());
    let text = run.out_text();
    let last = text.lines().last().expect("a line");
    let path = last
        .strip_prefix("end: status 2, receipt redacted; receipt at ")
        .unwrap_or_else(|| panic!("the end line: {last:?}"));
    assert_eq!(run.receipts(), vec![PathBuf::from(path)]);
    assert!(!run.err_text().contains("tok_claim_7d1e"));
}

/// Under `--human` a startup failure prints `startup failed CODE: ...` on
/// stderr, and nothing on stdout.
#[test]
fn skill_claim_human_startup_failed() {
    let fixture = Fixture::offline();
    let run = fixture.run("bad", &["plan", "--no-such-flag", "--human"]);
    assert_eq!(run.status(), 3, "{}", run.explain());
    assert!(run.output.stdout.is_empty(), "{}", run.explain());
    let err = run.err_text();
    assert!(
        err.starts_with("startup failed startup.arguments_invalid: "),
        "{err:?}"
    );
    assert_eq!(err.lines().count(), 1, "{err:?}");
}

/// Under `--human` an error is a prose line `error CODE: ...` on stderr.
#[test]
fn skill_claim_human_error_line() {
    let fixture = Fixture::offline();
    let run = replay(&fixture, "human", &cyclic(), &["--human"]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    let err = run.err_text();
    assert!(
        err.lines().any(|l| l.starts_with("error graph.cycle: ")),
        "{err:?}"
    );
    assert!(!run.out_text().contains("error graph.cycle: "));
}

/// Under `--human` a plan that is not ok prints
/// `NOT OK (codes): do not dispatch from this plan`.
#[test]
fn skill_claim_human_not_ok() {
    let fixture = Fixture::offline();
    let run = replay(&fixture, "human", &cyclic(), &["--human"]);
    assert!(
        run.out_text()
            .lines()
            .any(|l| l == "NOT OK (graph.cycle): do not dispatch from this plan"),
        "{}",
        run.explain()
    );
    let ok = replay(&fixture, "ok", &backlog(), &["--human"]);
    assert!(!ok.out_text().contains("NOT OK"), "{}", ok.explain());
}

// ---------------------------------------------------------------------------
// --explain
// ---------------------------------------------------------------------------

/// `plan --explain` on an unknown issue reports `status: unknown` and exits
/// `1`.
#[test]
fn skill_claim_explain_unknown() {
    let fixture = Fixture::live(RICH_STATE);
    let run = fixture.plan("unknown", &["--explain", "flyingrobots/geordi#9999"]);
    assert_eq!(run.status(), 1, "{}", run.explain());
    let out = run.stdout();
    let explained = of(&out, "taskalisk.explanation");
    assert_eq!(explained.len(), 1, "{}", run.explain());
    assert_eq!(explained[0]["status"], "unknown");
    assert_eq!(out.last().expect("a line")["status"], 1);
}
