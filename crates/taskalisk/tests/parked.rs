//! The `taskalisk parked` command against the fake `gh` (`tests/fake_gh.py`,
//! found as `gh` on `PATH`) and a temporary git repository
//! (flyingrobots/taskalisk#228). The command projects the live plan's
//! compile: it lists each open, trusted task held by `.status: parked`,
//! `.status: blocked` or a version-three `.deferred` reason, and it makes no
//! GitHub write.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

mod github_reads;
use github_reads::is_github_read;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The `.deferred` reason of `o/r#3`: a bidirectional override, markup and a
/// Markdown link, which the JSON result carries exactly and prose escapes.
const REASON: &str = "Waiting on \u{202e}review <b>x</b> [link](https://example.invalid)";
/// The title of the untrusted parked issue, which no output may show (C3).
const UNTRUSTED_TITLE: &str = "Stranger parked title";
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
/// - 8: `.status: parked`, written by an untrusted stranger.
/// - 9: `.status: parked`, closed.
fn backlog() -> Value {
    let parked = ".status: parked\n";
    let deferred = task("o/r#3", &[], "").replace(
        ".dag: issue-dag/2",
        &format!(".dag: issue-dag/3\n.deferred: {REASON}"),
    );
    let mut stranger = issue(8, &task("o/r#8", &[], parked));
    stranger["author"] = json!("stranger");
    stranger["association"] = json!("NONE");
    stranger["title"] = json!(UNTRUSTED_TITLE);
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
        fs::write(
            &gh,
            format!(
                "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
                root().join("tests/fake_gh.py").display()
            ),
        )
        .expect("the gh wrapper");
        fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).expect("an executable gh");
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
            .arg("parked")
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

/// Acceptance 3 (C5): the deferred reason is carried exactly as written in
/// JSON, and prose escapes its bidirectional override.
#[test]
fn a_deferred_reason_is_printed_exactly_as_written_and_escaped() {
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

/// Edge (C3): an untrusted parked issue is not listed, and its title appears
/// nowhere in the output.
#[test]
fn an_untrusted_parked_issue_is_not_listed() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.parked(&PROFILE_V3);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert!(!ids(&run.result()).contains(&"o/r#8".to_owned()));
    assert!(!run.text().contains(UNTRUSTED_TITLE), "{}", run.explain());
    let human = fixture.parked(&["--profile", "issue-dag-planning/3", "--human"]);
    assert!(
        !human.text().contains(UNTRUSTED_TITLE),
        "{}",
        human.explain()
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
