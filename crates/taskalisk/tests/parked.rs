//! The `taskalisk parked` command against the fake `gh` (`tests/fake_gh.py`,
//! found as `gh` on `PATH`) and a temporary git repository
//! (flyingrobots/taskalisk#228). The command projects the live plan's
//! compile: it lists each open, trusted task held by `.status: parked`,
//! `.status: blocked` or a version-three `.deferred` reason, and it makes no
//! GitHub write.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

mod fixture_executable;
mod github_reads;
use github_reads::is_github_read;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The `.deferred` reason of `o/r#3`: a bidirectional override, markup and a
/// Markdown link, which the JSON result carries exactly and prose escapes.
const REASON: &str = "Waiting on \u{202e}review <b>x</b> [link](https://example.invalid)";
/// The title of the untrusted parked issue, which no output may show (C3).
const UNTRUSTED_TITLE: &str = "Stranger parked title";
/// The `.deferred` reason in the untrusted stranger's body, never read (C3).
const UNTRUSTED_REASON: &str = "Stranger deferral text";
/// The title of the trusted issue a stranger edited, which no output may show.
const EDITED_TITLE: &str = "Edited parked title";
/// The `.deferred` reason a stranger wrote into a trusted issue (C3).
const EDITED_REASON: &str = "Edited deferral text";
const PROFILE_V3: [&str; 2] = ["--profile", "issue-dag-planning/3"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

/// A task document of `id` waiting on `blocked_by`, with `extra` keys.
fn task(id: &str, blocked_by: &[&str], extra: &str) -> String {
    format!(
        "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: task\n.type: feature\n.blocked_by: [{}]\n{extra}```\n\n## Outcome\n\nText.\n",
        blocked_by.join(", ")
    )
}

fn issue(id: u64, body: &str) -> Value {
    json!({"id": id, "title": format!("Issue {id}"), "state": "open", "labels": [], "body": body,
           "author": "owner", "association": "OWNER"})
}

/// The backlog of `o/r`:
///
/// - 1: `.status: parked`, with the local branch `task/1-resume`; it waits on
///   9, which is closed.
/// - 2: `.status: parked`, with no branch and no linked pull request.
/// - 3: an `issue-dag/3` task deferred for [`REASON`].
/// - 4: no declaration; it waits on 5, which is open.
/// - 5: an ordinary open task.
/// - 6: `.status: blocked`, also waiting on 5.
/// - 7: `.status: parked`, with a linked draft pull request and no branch.
/// - 8: `.status: parked` and deferred, written by an untrusted stranger.
/// - 9: `.status: parked`, closed.
/// - 12: no declaration; it waits on 8 and 13, so both are graph nodes.
/// - 13: `.status: parked` and deferred, written by the owner and edited by the
///   untrusted stranger.
/// - 14: `.status: active`, which holds nothing.
fn backlog() -> Value {
    let parked = ".status: parked\n";
    let deferred = task("o/r#3", &[], "").replace(
        ".dag: issue-dag/2",
        &format!(".dag: issue-dag/3\n.deferred: {REASON}"),
    );
    let stranger_deferred = |id: &str, reason: &str| {
        task(id, &[], parked).replace(
            ".dag: issue-dag/2",
            &format!(".dag: issue-dag/3\n.deferred: {reason}"),
        )
    };
    let mut stranger = issue(8, &stranger_deferred("o/r#8", UNTRUSTED_REASON));
    stranger["author"] = json!("stranger");
    stranger["association"] = json!("NONE");
    stranger["title"] = json!(UNTRUSTED_TITLE);
    let mut edited = issue(13, &stranger_deferred("o/r#13", EDITED_REASON));
    edited["editors"] = json!(["owner", "stranger"]);
    edited["title"] = json!(EDITED_TITLE);
    let mut closed = issue(9, &task("o/r#9", &[], parked));
    closed["state"] = json!("closed");
    closed["state_reason"] = json!("completed");
    json!({
        "home": "o/r",
        "blocked_by": {},
        "collaborators": {"o/r": ["owner"]},
        "prs": [{
            "number": 70,
            "isDraft": true,
            "url": "https://github.com/o/r/pull/70",
            "author": {"login": "owner"},
            "isCrossRepository": false,
            "closingIssuesReferences": [{"number": 7, "repository": {"name": "r", "owner": {"login": "o"}}}],
        }],
        "issues": {
            "o/r#1": issue(1, &task("o/r#1", &["o/r#9"], parked)),
            "o/r#2": issue(2, &task("o/r#2", &[], parked)),
            "o/r#3": issue(3, &deferred),
            "o/r#4": issue(4, &task("o/r#4", &["o/r#5"], "")),
            "o/r#5": issue(5, &task("o/r#5", &[], "")),
            "o/r#6": issue(6, &task("o/r#6", &["o/r#5"], ".status: blocked\n")),
            "o/r#7": issue(7, &task("o/r#7", &[], parked)),
            "o/r#8": stranger,
            "o/r#9": closed,
            "o/r#12": issue(12, &task("o/r#12", &["o/r#8", "o/r#13"], "")),
            "o/r#13": edited,
            "o/r#14": issue(14, &task("o/r#14", &[], ".status: active\n")),
        }
    })
}

/// A fake `gh` on `PATH`, its state and call log, and a git repository with
/// one commit and the branch `task/1-resume`.
struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(state: &Value) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-parked-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).expect("a temporary directory");
        let dir = dir.canonicalize().expect("a canonical directory");
        let gh = dir.join("bin/gh");
        fixture_executable::write(
            &gh,
            format!(
                "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
                root().join("tests/fake_gh.py").display()
            ),
            0o755,
        );
        fs::write(dir.join("state.json"), state.to_string()).expect("the state");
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
            &["branch", "task/1-resume"],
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
        Self { dir }
    }

    /// `taskalisk parked --repo <the fixture's repository>` with `args`.
    fn parked(&self, args: &[&str]) -> Run {
        self.command("parked", args)
    }

    /// `taskalisk <name> --repo <the fixture's repository>` with `args`.
    fn command(&self, name: &str, args: &[&str]) -> Run {
        let cwd = self.dir.join("cwd");
        fs::create_dir_all(&cwd).expect("the working directory");
        let mut path = self.dir.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&cwd)
            .env("PATH", path)
            .env("FAKE_GH_STATE", self.dir.join("state.json"))
            .env("FAKE_GH_LOG", self.dir.join("log"))
            .env("XDG_STATE_HOME", self.dir.join("state"))
            .stdin(Stdio::null());
        for name in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ] {
            command.env_remove(name);
        }
        let output = command
            .arg(name)
            .arg("--repo")
            .arg(self.dir.join("repo"))
            .args(args)
            .output()
            .expect("the binary runs");
        Run { output }
    }

    /// Fail unless every logged `gh` call is a read (the shared allow list).
    fn assert_only_github_reads(&self) {
        let log = fs::read_to_string(self.dir.join("log")).expect("the log");
        assert!(!log.is_empty(), "the run read GitHub");
        for call in log.lines() {
            let invocation: Vec<String> = serde_json::from_str(call).expect("a logged call");
            assert!(
                is_github_read(&invocation),
                "parked made a GitHub call outside the read allow list: {invocation:?}"
            );
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct Run {
    output: Output,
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

    fn text(&self) -> String {
        String::from_utf8(self.output.stdout.clone()).expect("UTF-8")
    }

    fn explain(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.output.status.code(),
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }

    /// The one `taskalisk.parked` result line.
    fn result(&self) -> Value {
        let results: Vec<Value> = self
            .stdout()
            .into_iter()
            .filter(|l| l["_schema"]["id"] == "taskalisk.parked")
            .collect();
        assert_eq!(results.len(), 1, "{}", self.explain());
        results.into_iter().next().expect("one result")
    }
}

fn lines(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .expect("UTF-8")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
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

fn ids(result: &Value) -> Vec<String> {
    result["tasks"]
        .as_array()
        .expect("tasks")
        .iter()
        .map(|t| t["id"].as_str().expect("an id").to_owned())
        .collect()
}

fn entry<'a>(result: &'a Value, id: &str) -> &'a Value {
    result["tasks"]
        .as_array()
        .expect("tasks")
        .iter()
        .find(|t| t["id"] == id)
        .unwrap_or_else(|| panic!("{id} is not listed: {result}"))
}

/// Acceptance 1 (golden): the parked task with a branch, the parked task
/// without one and the deferred task are listed; the dependency-blocked
/// task is not. Each entry says why it is held and what work exists.
#[test]
fn the_held_tasks_are_listed_and_a_dependency_blocked_task_is_not() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_valid(&run.stdout());
    let result = run.result();
    assert_eq!(result["_schema"]["version"], "1.0.0", "{result}");
    assert_eq!(
        result["planning_profile"], "issue-dag-planning/3",
        "{result}"
    );
    assert!(
        result["artifact_hash"]
            .as_str()
            .is_some_and(|h| h.len() == 64),
        "{result}"
    );
    assert_eq!(ids(&result), ["o/r#1", "o/r#2", "o/r#3", "o/r#6", "o/r#7"]);
    assert_eq!(
        entry(&result, "o/r#1"),
        &json!({
            "id": "o/r#1", "title": "Issue 1", "url": "https://github.com/o/r/issues/1",
            "declared_status": "parked", "reason": null, "held_by": "declaration",
            "open_prerequisites": [], "recoverable_branches": ["task/1-resume"],
            "linked_pull_requests": [],
        })
    );
    assert_eq!(
        entry(&result, "o/r#2"),
        &json!({
            "id": "o/r#2", "title": "Issue 2", "url": "https://github.com/o/r/issues/2",
            "declared_status": "parked", "reason": null, "held_by": "declaration",
            "open_prerequisites": [], "recoverable_branches": [],
            "linked_pull_requests": [],
        })
    );
    assert_eq!(entry(&result, "o/r#3")["declared_status"], Value::Null);
    assert_eq!(entry(&result, "o/r#3")["held_by"], "declaration");
    assert_eq!(
        entry(&result, "o/r#6"),
        &json!({
            "id": "o/r#6", "title": "Issue 6", "url": "https://github.com/o/r/issues/6",
            "declared_status": "blocked", "reason": null, "held_by": "prerequisites",
            "open_prerequisites": ["o/r#5"], "recoverable_branches": [],
            "linked_pull_requests": [],
        })
    );
    assert_eq!(
        entry(&result, "o/r#7")["linked_pull_requests"],
        json!([{"repository": "o/r", "number": 70, "draft": true}])
    );
}

/// Acceptance 2: a parked task with no recoverable branch and no linked pull
/// request draws `taskalisk.parked-without-work`; a parked task with either
/// one, a deferred task and a blocked task do not.
#[test]
fn a_parked_task_with_no_branch_and_no_pull_request_draws_the_warning() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let warnings = run.result()["warnings"].clone();
    let warnings = warnings.as_array().expect("warnings");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0]["code"], "taskalisk.parked-without-work");
    assert_eq!(warnings[0]["subject"], "o/r#2");
    assert_eq!(warnings[0]["severity"], "warning");
    assert!(
        warnings[0]["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty()),
        "{warnings:?}"
    );
    let human = fixture.parked(&["--profile", "issue-dag-planning/3", "--human"]);
    assert_eq!(human.status(), 0, "{}", human.explain());
    assert!(
        human
            .text()
            .lines()
            .any(|l| l.contains("taskalisk.parked-without-work") && l.contains("o/r#2")),
        "{}",
        human.explain()
    );
}

/// Acceptance 3 (C5): the deferred reason is carried exactly as decoded in
/// JSON, and prose escapes its bidirectional override.
#[test]
fn a_deferred_reason_is_printed_exactly_as_decoded_and_escaped() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_eq!(entry(&run.result(), "o/r#3")["reason"], REASON);
    let human = fixture.parked(&["--profile", "issue-dag-planning/3", "--human"]);
    assert_eq!(human.status(), 0, "{}", human.explain());
    let prose = human.text();
    assert!(
        prose.contains("Waiting on \\u202ereview <b>x</b> [link](https://example.invalid)"),
        "{prose}"
    );
    assert!(!prose.contains('\u{202e}'), "{prose}");
}

/// Acceptance 4: no run writes to GitHub: every call the fake `gh` logged is
/// on the read allow list, and the command declares no write.
#[test]
fn no_run_writes_to_github() {
    let fixture = Fixture::new(&backlog());
    for args in [&PROFILE_V3[..], &["--human"], &["--help"]] {
        let run = fixture.parked(args);
        assert!(
            [0, 2].contains(&run.status()),
            "{args:?}: {}",
            run.explain()
        );
    }
    fixture.assert_only_github_reads();
    let help = fixture.parked(&["--help"]);
    let command = help
        .stdout()
        .into_iter()
        .find(|l| l["_schema"]["id"] == "parley.command")
        .expect("a command line");
    assert_eq!(command["name"], "parked", "{command}");
    assert_eq!(command["effects"]["writes"], json!([]), "{command}");
}

/// `parked` writes no build artifacts: no `taskalisk.artifact` or manifest
/// line, no DAG file beside its receipt, and its receipt declares no write.
/// A `plan` of the same backlog writes them, so the check can see them.
#[test]
fn parked_writes_no_build_artifacts() {
    let fixture = Fixture::new(&backlog());
    let artifact_lines = |run: &Run| -> usize {
        run.stdout()
            .iter()
            .filter(|l| {
                l["_schema"]["id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("taskalisk.artifact"))
            })
            .count()
    };
    let plan = fixture.command("plan", &PROFILE_V3);
    assert_eq!(plan.status(), 0, "{}", plan.explain());
    assert!(artifact_lines(&plan) > 0, "{}", plan.explain());
    let receipts = fixture.dir.join("cwd/.parley/receipts");
    let before = run_directories(&receipts);
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_eq!(artifact_lines(&run), 0, "{}", run.explain());
    let receipt = run.stdout()[0]["paths"]["receipt"]
        .as_str()
        .expect("a receipt path")
        .to_owned();
    let head = lines(&fs::read(&receipt).expect("the receipt"))
        .into_iter()
        .find(|l| l["_schema"]["id"] == "parley.receipt.head")
        .expect("a receipt head");
    assert_eq!(head["effects"]["writes"], json!([]), "{head}");
    assert_eq!(run_directories(&receipts), before, "parked wrote run files");
}

/// The run directories beside the receipts, where artifacts are written.
fn run_directories(receipts: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(receipts).map_or_else(
        |_| Vec::new(),
        |dir| {
            dir.map(|e| e.expect("an entry").path())
                .filter(|p| p.is_dir())
                .collect()
        },
    );
    found.sort();
    found
}

/// Edge (C3): an untrusted parked issue is not listed, even as a node that a
/// trusted task waits on, and neither is a trusted issue a stranger edited.
/// Neither title nor `.deferred` reason appears in JSON or prose.
#[test]
fn an_untrusted_parked_issue_is_not_listed() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let result = run.result();
    for id in ["o/r#8", "o/r#13"] {
        assert!(!ids(&result).contains(&id.to_owned()), "{id}: {result}");
    }
    // Both are in the graph: the trusted task 12 waits on them.
    assert_eq!(
        entry_of_plan(&fixture, "o/r#12")["open_parents"],
        json!(["o/r#13", "o/r#8"])
    );
    let human = fixture.parked(&["--profile", "issue-dag-planning/3", "--human"]);
    assert_eq!(human.status(), 0, "{}", human.explain());
    for text in [run.text(), human.text()] {
        for secret in [
            UNTRUSTED_TITLE,
            UNTRUSTED_REASON,
            EDITED_TITLE,
            EDITED_REASON,
        ] {
            assert!(!text.contains(secret), "{secret} in:\n{text}");
        }
    }
}

/// The `node` line of `id` in a plan of the same backlog.
fn entry_of_plan(fixture: &Fixture, id: &str) -> Value {
    let run = fixture.command("plan", &PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    run.stdout()
        .into_iter()
        .find(|l| matches!(l["event"].as_str(), Some("node" | "frontier_node")) && l["id"] == id)
        .unwrap_or_else(|| panic!("{id} is not a node: {}", run.explain()))
}

/// A task that declares `.status: active` is in progress, not held: it is
/// not listed.
#[test]
fn an_active_task_is_not_listed() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert!(!ids(&run.result()).contains(&"o/r#14".to_owned()));
}

/// The home-repository rule: branches are read from the home checkout alone,
/// so a trusted parked task in another repository has no branch list and
/// draws no `taskalisk.parked-without-work` warning.
#[test]
fn a_parked_task_in_another_repository_has_no_branch_list_and_no_warning() {
    let mut state = backlog();
    state["issues"]["o/r#10"] = issue(10, &task("o/r#10", &["x/s#11"], ""));
    state["issues"]["x/s#11"] = issue(11, &task("x/s#11", &[], ".status: parked\n"));
    state["collaborators"]["x/s"] = json!(["owner"]);
    let fixture = Fixture::new(&state);
    let run = fixture.parked(&["--profile", "issue-dag-planning/3", "--trust-repo", "x/s"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let result = run.result();
    let remote = entry(&result, "x/s#11");
    assert_eq!(remote["declared_status"], "parked", "{remote}");
    assert_eq!(remote["recoverable_branches"], Value::Null, "{remote}");
    assert!(
        result["warnings"]
            .as_array()
            .expect("warnings")
            .iter()
            .all(|w| w["subject"] != "x/s#11"),
        "{result}"
    );
    let human = fixture.parked(&[
        "--profile",
        "issue-dag-planning/3",
        "--trust-repo",
        "x/s",
        "--human",
    ]);
    assert_eq!(human.status(), 0, "{}", human.explain());
    let prose = human.text();
    let lines: Vec<&str> = prose.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("x/s#11 "))
        .unwrap_or_else(|| panic!("x/s#11 in:\n{prose}"));
    assert_eq!(
        lines.get(at + 1),
        Some(&"  branches: not read outside the home repository"),
        "{prose}"
    );
}

/// Edge: a closed parked issue is complete, whatever its frontmatter says,
/// so it is not listed.
#[test]
fn a_closed_parked_issue_is_not_listed() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert!(!ids(&run.result()).contains(&"o/r#9".to_owned()));
}

/// `parked --help` describes the command, its result schema and its errors,
/// and every line validates.
#[test]
fn help_describes_the_parked_command_and_its_schema() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&["--help"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let out = run.stdout();
    assert_valid(&out);
    let schemas: Vec<(String, String)> = out
        .iter()
        .filter(|l| l["_schema"]["id"] == "parley.schema")
        .map(|l| {
            (
                l["id"].as_str().expect("an id").to_owned(),
                l["version"].as_str().expect("a version").to_owned(),
            )
        })
        .collect();
    for expected in [("taskalisk.parked", "1.0.0"), ("parley.error", "2.0.0")] {
        assert!(
            schemas.contains(&(expected.0.to_owned(), expected.1.to_owned())),
            "{expected:?} in {schemas:?}"
        );
    }
}

/// A plan that is not valid lists nothing: the command reports the plan's
/// errors and exits 2. Under the default profile the version-three task is
/// a format violation.
#[test]
fn an_invalid_plan_lists_nothing_and_reports_its_errors() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&[]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert!(
        run.stdout()
            .iter()
            .all(|l| l["_schema"]["id"] != "taskalisk.parked"),
        "{}",
        run.explain()
    );
    let errors = run.stderr();
    assert_valid(&errors);
    assert!(
        errors.iter().any(|e| e["code"] == "frontmatter.invalid"),
        "{}",
        run.explain()
    );
}

/// The diagnostic `taskalisk.finding` lines of a run's stdout (the lint
/// warnings are `plan`'s own), without the fields that name the run (its id,
/// sequence number and time).
fn findings(run: &Run) -> Vec<Value> {
    run.stdout()
        .into_iter()
        .filter(|l| l["_schema"]["id"] == "taskalisk.finding" && l["severity"] != "warning")
        .map(|mut l| {
            for key in ["run", "seq", "t"] {
                l.as_object_mut().expect("an object").remove(key);
            }
            l
        })
        .collect()
}

/// `backlog()` with `o/r#15`, which waits on `x/y#1`, a reference outside the
/// read scope: an unknown prerequisite.
fn unknown_prerequisite_backlog() -> Value {
    let mut state = backlog();
    state["issues"]["o/r#15"] = issue(15, &task("o/r#15", &["x/y#1"], ""));
    state
}

/// A plan that does not compile shows `parked` the findings `plan` shows
/// (flyingrobots/taskalisk#228, review of #249): the errors name finding
/// lines, so a backlog is repairable without a second command.
#[test]
fn an_invalid_plan_emits_the_findings_plan_emits() {
    for (state, args, code) in [
        (backlog(), &[][..], "frontmatter.violation"),
        (
            unknown_prerequisite_backlog(),
            &PROFILE_V3[..],
            "prerequisite.unknown",
        ),
    ] {
        let fixture = Fixture::new(&state);
        let plan = fixture.command("plan", args);
        assert_eq!(plan.status(), 2, "{}", plan.explain());
        let expected = findings(&plan);
        assert!(
            expected.iter().any(|f| f["code"] == code),
            "plan shows {code}: {}",
            plan.explain()
        );
        let run = fixture.parked(args);
        assert_eq!(run.status(), 2, "{}", run.explain());
        assert_eq!(findings(&run), expected, "{}", run.explain());
        assert_valid(&run.stdout());
        let human = fixture.parked(&[args, &["--human"]].concat());
        assert_eq!(human.status(), 2, "{}", human.explain());
        for finding in expected.iter().filter(|f| f["code"] == code) {
            let subject = finding["subject"].as_str().expect("a subject");
            assert!(
                human
                    .text()
                    .lines()
                    .any(|l| l.contains(code) && l.contains(subject)),
                "{}",
                human.explain()
            );
        }
    }
}

/// `parked` writes `taskalisk.finding` lines on a plan that does not compile,
/// so `parked --help` declares each finding version `plan --help` declares
/// and describes its schema (review of #271).
#[test]
fn help_declares_every_finding_version_plan_declares() {
    let fixture = Fixture::new(&backlog());
    let finding_versions = |name: &str| -> Vec<String> {
        let run = fixture.command(name, &["--help"]);
        assert_eq!(run.status(), 0, "{}", run.explain());
        let out = run.stdout();
        let command = out
            .iter()
            .find(|l| l["event"] == "command")
            .expect("a command line");
        let declared: Vec<String> = command["emits"]
            .as_array()
            .expect("emits")
            .iter()
            .filter(|e| e["id"] == "taskalisk.finding")
            .map(|e| e["version"].as_str().expect("a version").to_owned())
            .collect();
        let described: Vec<String> = out
            .iter()
            .filter(|l| l["_schema"]["id"] == "parley.schema" && l["id"] == "taskalisk.finding")
            .map(|l| l["version"].as_str().expect("a version").to_owned())
            .collect();
        assert_eq!(declared, described, "{name}: emits and schemas agree");
        declared
    };
    let plan = finding_versions("plan");
    assert!(!plan.is_empty(), "plan declares finding versions");
    assert_eq!(finding_versions("parked"), plan);
}

/// The flags that change what a plan writes, or where it reads from, belong
/// to `plan`: `parked` refuses them before any GitHub read.
#[test]
fn parked_refuses_the_flags_of_another_output() {
    let fixture = Fixture::new(&backlog());
    for flag in [
        &["--emit-mermaid"][..],
        &["--explain", "o/r#1"],
        &["--capture-bundle"],
        &["--from-bundle", "bundle.json"],
        &["--offline"],
        &["--add-edge", "o/r#1->o/r#2"],
    ] {
        let run = fixture.parked(flag);
        assert_eq!(run.status(), 3, "{flag:?}: {}", run.explain());
    }
    let log = fs::read_to_string(fixture.dir.join("log")).expect("the log");
    assert!(log.is_empty(), "a refused run read GitHub: {log}");
}

/// The skill's result lines for `parked`: one `taskalisk.parked` listing
/// each deliberately held task (`declared_status`, `reason`, `held_by`,
/// `open_prerequisites`, `recoverable_branches`, `linked_pull_requests`) and
/// the `warnings`; it writes nothing to GitHub.
#[test]
fn skill_claim_parked_lines() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let results: Vec<String> = run
        .stdout()
        .iter()
        .filter_map(|l| l["_schema"]["id"].as_str().map(str::to_owned))
        .filter(|id| id.starts_with("taskalisk."))
        .collect();
    assert_eq!(results, ["taskalisk.parked"], "{}", run.explain());
    let result = run.result();
    assert!(result["warnings"].is_array(), "{result}");
    assert!(!ids(&result).is_empty(), "{result}");
    for id in ids(&result) {
        let held = entry(&result, &id);
        for field in [
            "declared_status",
            "reason",
            "held_by",
            "open_prerequisites",
            "recoverable_branches",
            "linked_pull_requests",
        ] {
            assert!(held.get(field).is_some(), "no {field}: {held}");
        }
    }
    fixture.assert_only_github_reads();
}
