//! The `taskalisk` binary's `edit` against the fake `gh` (`tests/fake_gh.py`,
//! found as `gh` on `PATH`): the edge edit of flyingrobots/taskalisk#1. It
//! checks the edit before any write, rereads the child immediately before
//! the one `PATCH`, never restores a body and never retries. No test here
//! writes to GitHub.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

mod fixture_executable;
#[path = "../src/sha256.rs"]
mod sha256;

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

/// A task document of `id` waiting on `blocked_by`.
fn task(id: &str, blocked_by: &[&str]) -> String {
    format!(
        "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: task\n.type: feature\n.blocked_by: [{}]\n```\n\n## Outcome\n\nText.\n",
        blocked_by.join(", ")
    )
}

fn issue(id: u64, body: &str) -> Value {
    json!({"id": id, "title": format!("Issue {id}"), "state": "open", "labels": [], "body": body,
           "author": "owner", "association": "OWNER"})
}

/// `o/r`: 1 <- 2 <- 3 (2 waits on 1, 3 on 2), and 5 alone. The owner and
/// `dev` can write.
fn chain() -> Value {
    json!({
        "home": "o/r",
        "blocked_by": {},
        "collaborators": {"o/r": ["owner", "dev"]},
        "issues": {
            "o/r#1": issue(1, &task("o/r#1", &[])),
            "o/r#2": issue(2, &task("o/r#2", &["o/r#1"])),
            "o/r#3": issue(3, &task("o/r#3", &["o/r#2"])),
            "o/r#5": issue(5, &task("o/r#5", &[])),
        }
    })
}

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(state: &Value) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-edit-{}-{}",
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

    /// The binary with `args` after `--repo <the fixture's repository>`.
    fn run(&self, args: &[&str]) -> Run {
        let output = self.command(args).output().expect("the binary runs");
        Run { output }
    }

    fn command(&self, args: &[&str]) -> Command {
        self.command_for("edit", args)
    }

    fn command_for(&self, subcommand: &str, args: &[&str]) -> Command {
        self.command_with_prefix(&[], subcommand, args)
    }

    fn command_with_prefix(&self, prefix: &[&str], subcommand: &str, args: &[&str]) -> Command {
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
            .stdin(Stdio::null());
        for name in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ] {
            command.env_remove(name);
        }
        let repo = self.dir.join("repo");
        command
            .args(prefix)
            .arg(subcommand)
            .arg("--repo")
            .arg(&repo)
            .args(args);
        command
    }

    fn calls(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.dir.join("log"))
            .expect("the log")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a logged argument vector"))
            .collect()
    }

    fn patches(&self) -> usize {
        self.calls()
            .iter()
            .filter(|argv| argv.iter().any(|a| a == "PATCH"))
            .count()
    }

    fn asked_for_the_writer(&self) -> bool {
        self.calls().iter().any(|argv| argv == &["api", "user"])
    }

    fn state(&self) -> Value {
        serde_json::from_str(&fs::read_to_string(self.dir.join("state.json")).expect("the state"))
            .expect("a JSON state")
    }

    fn body(&self, id: &str) -> String {
        self.state()["issues"][id]["body"]
            .as_str()
            .expect("a body")
            .to_owned()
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

fn lines(bytes: &[u8]) -> Vec<Value> {
    String::from_utf8(bytes.to_vec())
        .expect("UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

impl Run {
    fn status(&self) -> i32 {
        self.output.status.code().expect("an exit status")
    }

    fn stdout(&self) -> Vec<Value> {
        lines(&self.output.stdout)
    }

    fn errors(&self) -> Vec<Value> {
        lines(&self.output.stderr)
            .into_iter()
            .filter(|l| l["event"] == "error")
            .collect()
    }

    fn codes(&self) -> Vec<String> {
        self.errors()
            .iter()
            .map(|e| e["code"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    fn edge_edit(&self) -> Option<Value> {
        self.stdout()
            .into_iter()
            .find(|l| l["event"] == "edge_edit")
    }

    fn describe(&self) -> String {
        format!(
            "status {}\nstdout:\n{}\nstderr:\n{}",
            self.status(),
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }
}

/// A refused edit: exit 2, the one error `code`, no write and no `edge_edit`.
fn assert_refused(fixture: &Fixture, run: &Run, code: &str) {
    assert_eq!(run.status(), 2, "{}", run.describe());
    assert_eq!(run.codes(), vec![code.to_owned()], "{}", run.describe());
    assert_eq!(fixture.patches(), 0, "nothing was written");
    assert!(run.edge_edit().is_none(), "{}", run.describe());
}

// Acceptance 1: a cycle-creating add-edge performs no PATCH, including when
// the changed child is outside explicit roots.

#[test]
fn an_added_edge_that_closes_a_cycle_is_refused_without_a_patch() {
    let fixture = Fixture::new(&chain());
    let before = fixture.body("o/r#1");
    let run = fixture.run(&["--add-edge", "o/r#3->o/r#1"]);
    assert_refused(&fixture, &run, "edge.cycle");
    let error = &run.errors()[0];
    assert_eq!(error["detail"]["child"], "o/r#1");
    assert!(
        error["detail"]["cyclic_nodes"]
            .as_array()
            .is_some_and(|n| n.contains(&json!("o/r#1"))),
        "{error}"
    );
    assert!(!fixture.asked_for_the_writer(), "checked before the writer");
    assert_eq!(fixture.body("o/r#1"), before);
}

#[test]
fn a_cycle_is_refused_when_the_roots_do_not_reach_the_child() {
    let fixture = Fixture::new(&chain());
    let run = fixture.run(&["--root", "o/r#5", "--add-edge", "o/r#3->o/r#1"]);
    assert_refused(&fixture, &run, "edge.cycle");
}

#[test]
fn a_cycle_in_a_trusted_other_repository_is_refused_without_roots() {
    // The home listing never reaches p/q; the child must be seeded (M-F-1).
    let mut state = chain();
    state["collaborators"]["p/q"] = json!(["owner"]);
    state["issues"]["p/q#1"] = issue(91, &task("p/q#1", &[]));
    state["issues"]["p/q#2"] = issue(92, &task("p/q#2", &["p/q#1"]));
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--trust-repo", "p/q", "--add-edge", "p/q#2->p/q#1"]);
    assert_refused(&fixture, &run, "edge.cycle");
}

#[test]
fn a_cycle_the_edit_brings_into_the_plan_is_refused_as_a_cycle() {
    // 8 and 9 wait on each other, outside the plan of root 5 until 5 names
    // 8; 8 is not reachable from 5, so the new G4 findings name it (M-F-2).
    let mut state = chain();
    state["issues"]["o/r#8"] = issue(8, &task("o/r#8", &["o/r#9"]));
    state["issues"]["o/r#9"] = issue(9, &task("o/r#9", &["o/r#8"]));
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--root", "o/r#5", "--add-edge", "o/r#8->o/r#5"]);
    assert_refused(&fixture, &run, "edge.cycle");
}

// Acceptance 2: an observed body change or newly untrusted editor before the
// write is refused without PATCH. The fake applies another person's edit just
// before the child's second edit-history read, the final reread.

#[test]
fn a_body_changed_before_the_final_reread_is_refused() {
    let mut state = chain();
    let theirs = task("o/r#5", &["o/r#2"]);
    state["edit_on_read"] = json!({"issue": "o/r#5", "read": 2, "body": theirs});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.conflict");
    let error = &run.errors()[0];
    assert_eq!(error["detail"]["child"], "o/r#5");
    assert_eq!(error["detail"]["conflict"], "body");
    assert!(
        error["problem"]
            .as_str()
            .unwrap_or_default()
            .contains("o/r#5")
    );
    assert_eq!(fixture.body("o/r#5"), theirs, "their edit is kept");
}

#[test]
fn a_newly_untrusted_editor_before_the_final_reread_is_refused() {
    let mut state = chain();
    state["edit_on_read"] = json!({"issue": "o/r#5", "read": 2,
                                   "editors": ["owner", "mallory"]});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.conflict");
    assert_eq!(run.errors()[0]["detail"]["conflict"], "trust");
}

#[test]
fn a_child_that_became_a_pull_request_before_the_final_reread_is_refused() {
    // The child's second REST read, the final reread, answers a pull request.
    let mut state = chain();
    state["edit_on_get"] = json!({"issue": "o/r#5", "read": 2, "set": {"is_pr": true}});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.conflict");
    assert_eq!(run.errors()[0]["detail"]["conflict"], "address");
    assert_eq!(run.errors()[0]["detail"]["child"], "o/r#5");
}

#[test]
fn a_child_that_answers_404_on_the_final_reread_is_refused_as_a_conflict() {
    // Oracle: E7 (a child whose address changed after the check is a
    // conflict) and docs/topics/output/README.md, "The edge edit": the
    // final reread is "refused on a changed address". The child's second
    // REST read, the final reread, answers 404; its owner and repository
    // are still found, so the cause is the number.
    let mut state = chain();
    state["edit_on_get"] = json!({"issue": "o/r#5", "read": 2, "remove": true});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.conflict");
    assert_eq!(run.errors()[0]["detail"]["conflict"], "address");
    assert_eq!(run.errors()[0]["detail"]["child"], "o/r#5");
}

#[test]
fn a_failed_read_on_the_final_reread_reports_the_gh_failure() {
    // The child's second edit-history read, the final reread, fails (M-F-3).
    let mut state = chain();
    state["edit_on_read"] = json!({"issue": "o/r#5", "read": 2, "fail": true});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "gh.command_failed");
    let error = &run.errors()[0];
    assert_eq!(error["detail"]["phase"], "edge_edit");
    assert!(
        error["detail"]["error"]
            .as_str()
            .unwrap_or_default()
            .contains("on read 2"),
        "{error}"
    );
}

// Acceptance 3: an unknown or untrusted writer is refused before PATCH;
// successful fake writes record their editor identity.

#[test]
fn an_untrusted_writer_is_refused_before_the_patch() {
    let mut state = chain();
    state["writer"] = json!({"login": "mallory", "type": "User"});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.writer_untrusted");
    assert_eq!(run.errors()[0]["detail"]["writer"], "mallory");
}

#[test]
fn a_writer_that_cannot_be_identified_is_refused_before_the_patch() {
    let mut state = chain();
    state["writer_fail"] = json!(true);
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "gh.command_failed");
    assert_eq!(run.errors()[0]["detail"]["phase"], "edge_edit");
}

#[test]
fn a_bot_writer_needs_an_explicit_allowlist_entry() {
    let mut state = chain();
    state["writer"] = json!({"login": "helper", "type": "Bot"});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.writer_untrusted");
    let run = fixture.run(&["--trust", "helper[bot]", "--add-edge", "o/r#1->o/r#5"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    assert_eq!(fixture.patches(), 1);
}

#[test]
fn a_version_three_edit_requires_a_compatible_profile_before_the_write() {
    let mut state = chain();
    let body =
        task("o/r#5", &[]).replace(".dag: issue-dag/2", ".dag: issue-dag/3\n.deferred: Waiting");
    state["issues"]["o/r#5"]["body"] = json!(body);
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.child_frontmatter_invalid");
    assert!(
        run.errors()[0]["remedy"]
            .as_str()
            .unwrap()
            .contains("--profile issue-dag-planning/3")
    );
    assert_eq!(fixture.body("o/r#5"), body);
}

#[test]
fn a_version_three_edit_applies_once_and_returns_a_valid_plan() {
    let mut state = chain();
    let body =
        task("o/r#5", &[]).replace(".dag: issue-dag/2", ".dag: issue-dag/3\n.deferred: Waiting");
    state["issues"]["o/r#5"]["body"] = json!(body);
    let fixture = Fixture::new(&state);
    let run = fixture.run(&[
        "--add-edge",
        "o/r#1->o/r#5",
        "--profile",
        "issue-dag-planning/3",
    ]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    assert_eq!(fixture.patches(), 1);
    assert_eq!(
        fixture.body("o/r#5"),
        body.replace(".blocked_by: []", ".blocked_by: [o/r#1]")
    );
    let lines = run.stdout();
    let plan = lines
        .iter()
        .find(|row| row["event"] == "plan")
        .expect("a post-edit plan");
    assert_eq!(plan["ok"], true);
    assert_eq!(plan["planning_profile"], "issue-dag-planning/3");
    assert_eq!(
        plan["source"]["formats"],
        json!(["issue-dag/2", "issue-dag/3"])
    );
    assert!(
        !plan["frontier"]
            .as_array()
            .expect("frontier")
            .contains(&json!("o/r#5"))
    );
}

#[test]
fn a_version_four_edit_refuses_an_invalid_hold_before_the_write() {
    let mut state = chain();
    let body = task("o/r#5", &[]).replace(
        ".dag: issue-dag/2",
        ".dag: issue-dag/4\n.holds: [worktree/`task]",
    );
    state["issues"]["o/r#5"]["body"] = json!(body);
    let fixture = Fixture::new(&state);
    let run = fixture.run(&[
        "--add-edge",
        "o/r#1->o/r#5",
        "--profile",
        "issue-dag-planning/4",
    ]);
    assert_refused(&fixture, &run, "edge.child_frontmatter_invalid");
    assert_eq!(run.errors()[0]["detail"]["rules"], json!(["L5"]));
    assert_eq!(fixture.body("o/r#5"), body);
}

#[test]
fn a_successful_write_patches_once_and_records_its_editor() {
    let mut state = chain();
    state["writer"] = json!({"login": "dev", "type": "User"});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    assert_eq!(fixture.patches(), 1);
    assert_eq!(fixture.body("o/r#5"), task("o/r#5", &["o/r#1"]));
    let editors = fixture.state()["issues"]["o/r#5"]["editors"].clone();
    assert_eq!(
        editors.as_array().and_then(|e| e.last()),
        Some(&json!({"login": "dev", "type": "User"}))
    );
    let stdout = run.stdout();
    assert_eq!(
        stdout[1]["event"], "edge_edit",
        "first result after bootstrap"
    );
    let edit = &stdout[1];
    assert_eq!(edit["type"], "add_blocked_by");
    assert_eq!(edit["parent"], "o/r#1");
    assert_eq!(edit["child"], "o/r#5");
    assert_eq!(edit["changed"], true);
    assert!(edit.get("reason").is_none(), "the removed field is absent");
    assert_eq!(
        edit["_schema"],
        json!({"id": "taskalisk.edge_edit", "version": "2.0.0"})
    );
    assert!(edit.get("rolled_back").is_none());
    // The plan follows, over the validated proposal: 5 now waits on 1.
    let plan = stdout
        .iter()
        .find(|l| l["event"] == "plan")
        .expect("a plan");
    assert_eq!(plan["ok"], true, "{plan}");
    assert!(
        !plan["frontier"]
            .as_array()
            .expect("a frontier")
            .contains(&json!("o/r#5"))
    );
    // The writer is read after the checks and before the reread and the write.
    let calls = fixture.calls();
    let at = |pred: &dyn Fn(&Vec<String>) -> bool| calls.iter().position(pred).expect("a call");
    let user = at(&|a| a == &["api", "user"]);
    let patch = at(&|a| a.iter().any(|x| x == "PATCH"));
    let last_read = calls
        .iter()
        .rposition(|a| {
            a.first().is_some_and(|x| x == "api") && a.get(1).is_some_and(|x| x == "graphql")
        })
        .expect("an edit-history read");
    assert!(user < last_read && last_read < patch, "{calls:?}");
}

// Acceptance 4: required lookup failures occur before writes; no rollback
// overwrites newer content.

#[test]
fn a_required_lookup_failure_is_reported_before_any_write() {
    let mut state = chain();
    state["fail_graphql_for"] = json!(["o/r#2"]);
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#3->o/r#5"]);
    assert_refused(&fixture, &run, "gh.command_failed");
    assert_eq!(run.errors()[0]["detail"]["phase"], "edge_edit");
}

#[test]
fn a_parent_that_resolves_to_nothing_is_reported_before_any_write() {
    let fixture = Fixture::new(&chain());
    let run = fixture.run(&["--add-edge", "o/r#99->o/r#5"]);
    // The incomplete outcome is reported as a plan reports it.
    assert_eq!(run.status(), 2, "{}", run.describe());
    assert_eq!(fixture.patches(), 0);
    assert!(run.edge_edit().is_none());
    let errors = run.errors();
    assert_eq!(errors.len(), 1, "{}", run.describe());
    assert!(
        errors[0]["problem"]
            .as_str()
            .unwrap_or_default()
            .contains("o/r#99"),
        "{}",
        run.describe()
    );
    assert_eq!(errors[0]["detail"]["phase"], "edge_edit");
}

/// `chain`, with a repository `o/secret` that exists and that the token
/// cannot see: every lookup in it answers 404, as GitHub answers.
fn with_a_private_repository() -> Value {
    let mut state = chain();
    state["private_repositories"] = json!(["o/secret"]);
    state
}

/// What a refusal over a repository that was not found must say.
/// Oracle: issue flyingrobots/taskalisk#51, Scope items 2 and 3, and
/// docs/topics/output/README.md, "A reference that resolves to nothing".
const PRIVATE_CAVEAT: &str = "a private repository the token cannot see looks the same";

#[test]
fn an_add_whose_parents_repository_the_token_cannot_see_says_a_private_one_looks_the_same() {
    let fixture = Fixture::new(&with_a_private_repository());
    let run = fixture.run(&["--add-edge", "o/secret#1->o/r#5"]);
    assert_refused(&fixture, &run, "issue.not_found");
    let error = &run.errors()[0];
    assert_eq!(error["detail"]["rule"], "D12", "{}", run.describe());
    assert_eq!(
        error["detail"]["not_found"],
        "repository",
        "{}",
        run.describe()
    );
    assert_eq!(
        error["detail"]["reference"],
        "o/secret#1",
        "{}",
        run.describe()
    );
    let problem = error["problem"].as_str().unwrap_or_default();
    assert!(
        problem.contains(PRIVATE_CAVEAT),
        "the problem does not say {PRIVATE_CAVEAT:?}: {problem:?}"
    );
}

#[test]
fn human_output_of_that_refusal_says_a_private_repository_looks_the_same() {
    let fixture = Fixture::new(&with_a_private_repository());
    let run = fixture.run(&["--add-edge", "o/secret#1->o/r#5", "--human"]);
    assert_eq!(run.status(), 2, "{}", run.describe());
    assert_eq!(fixture.patches(), 0, "nothing was written");
    let prose = String::from_utf8_lossy(&run.output.stderr);
    assert!(
        prose.contains(PRIVATE_CAVEAT),
        "the prose does not say {PRIVATE_CAVEAT:?}: {prose:?}"
    );
}

#[test]
fn a_failed_patch_is_reported_once_and_never_restored() {
    let mut state = chain();
    state["patch_fail"] = json!(true);
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_eq!(run.status(), 2, "{}", run.describe());
    assert_eq!(run.codes(), vec!["gh.mutation_failed".to_owned()]);
    let error = &run.errors()[0];
    assert_eq!(error["retryable"], false, "never retried blindly");
    assert_eq!(error["detail"]["write_outcome"], "unknown");
    assert_eq!(fixture.patches(), 1, "one PATCH, no retry");
}

#[test]
fn a_patch_whose_answer_is_lost_is_not_followed_by_a_restore() {
    let mut state = chain();
    state["patch_lost"] = json!(true);
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_eq!(run.status(), 2, "{}", run.describe());
    assert_eq!(run.codes(), vec!["gh.mutation_failed".to_owned()]);
    assert_eq!(fixture.patches(), 1, "no restoring PATCH");
    assert_eq!(fixture.body("o/r#5"), task("o/r#5", &["o/r#1"]));
}

#[test]
fn an_edit_refused_by_a_rule_names_the_issue_and_writes_nothing() {
    let mut state = chain();
    state["issues"]["o/r#5"]["author"] = json!("mallory");
    state["issues"]["o/r#5"]["association"] = json!("NONE");
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.child_untrusted");
    let fixture = Fixture::new(&chain());
    let run = fixture.run(&["--add-edge", "x/y#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.out_of_scope");
    let mut state = chain();
    state["issues"]["o/r#5"]["body"] = json!("No frontmatter.");
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_refused(&fixture, &run, "edge.child_frontmatter_missing");
}

// Acceptance 5: no-op edits do not PATCH; remove-edge can repair an
// out-of-scope reference.

#[test]
fn a_no_op_edit_does_not_patch_or_ask_for_the_writer() {
    let fixture = Fixture::new(&chain());
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#2"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    assert_eq!(fixture.patches(), 0);
    assert!(!fixture.asked_for_the_writer());
    let edit = run.edge_edit().expect("an edge_edit line");
    assert_eq!(edit["changed"], false);
    let run = fixture.run(&["--remove-edge", "o/r#3->o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    assert_eq!(fixture.patches(), 0);
}

#[test]
fn remove_edge_repairs_a_reference_outside_the_scope() {
    let mut state = chain();
    state["issues"]["o/r#5"]["body"] = json!(task("o/r#5", &["x/y#7", "o/r#1"]));
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--remove-edge", "x/y#7->o/r#5"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    assert_eq!(fixture.patches(), 1);
    assert_eq!(fixture.body("o/r#5"), task("o/r#5", &["o/r#1"]));
    let edit = run.edge_edit().expect("an edge_edit line");
    assert_eq!(edit["type"], "remove_blocked_by");
    assert_eq!(edit["changed"], true);
    // The out-of-scope parent is never read.
    assert!(
        !fixture
            .calls()
            .iter()
            .any(|a| a.iter().any(|x| x.contains("x/y") || x == "owner=x")),
        "{:?}",
        fixture.calls()
    );
}

#[test]
fn remove_edge_repairs_a_reference_to_an_issue_that_does_not_exist() {
    // Oracle: edge-edit contract E6. 99 does not exist (HTTP 404) in a
    // repository of the scope, so the plan without the edit is incomplete;
    // the plan with the edit is complete, and the edit is applied.
    let mut state = chain();
    state["issues"]["o/r#5"]["body"] = json!(task("o/r#5", &["o/r#99", "o/r#1"]));
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--remove-edge", "o/r#99->o/r#5"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    assert_eq!(run.codes(), Vec::<String>::new(), "{}", run.describe());
    assert_eq!(fixture.patches(), 1, "one PATCH");
    assert_eq!(fixture.body("o/r#5"), task("o/r#5", &["o/r#1"]));
    let edit = run.edge_edit().expect("an edge_edit line");
    assert_eq!(edit["type"], "remove_blocked_by");
    assert_eq!(edit["changed"], true);
}

// E6 when the plan without the edit is incomplete: a problem that is already
// there does not refuse the removal that repairs another one (E6, E6a).

/// `chain`, with 5 waiting on 99, which does not exist, and then on `rest`.
fn dangling(rest: &[&str]) -> Value {
    let mut blocked_by = vec!["o/r#99"];
    blocked_by.extend(rest);
    let mut state = chain();
    state["issues"]["o/r#5"]["body"] = json!(task("o/r#5", &blocked_by));
    state
}

/// The removal of 99 from 5 was written once and left 5 waiting on `rest`;
/// the plan that follows the write reports `codes`, which were there before.
fn assert_99_removed(state: &Value, rest: &[&str], codes: &[&str]) {
    let fixture = Fixture::new(state);
    let run = fixture.run(&["--remove-edge", "o/r#99->o/r#5"]);
    assert_eq!(fixture.patches(), 1, "one PATCH: {}", run.describe());
    assert_eq!(fixture.body("o/r#5"), task("o/r#5", rest));
    let edit = run.edge_edit().expect("an edge_edit line");
    assert_eq!(edit["changed"], true, "{}", run.describe());
    assert_eq!(run.codes(), codes, "{}", run.describe());
    assert_eq!(run.status(), 2, "{}", run.describe());
}

#[test]
fn a_missing_reference_is_removed_beside_a_cycle_elsewhere() {
    let mut state = dangling(&["o/r#1"]);
    state["issues"]["o/r#8"] = issue(8, &task("o/r#8", &["o/r#9"]));
    state["issues"]["o/r#9"] = issue(9, &task("o/r#9", &["o/r#8"]));
    assert_99_removed(&state, &["o/r#1"], &["graph.cycle"]);
}

#[test]
fn a_missing_reference_is_removed_beside_invalid_frontmatter_elsewhere() {
    let mut state = dangling(&["o/r#1"]);
    let no_type = "```yaml\n.dag: issue-dag/2\n.id: o/r#7\n.kind: task\n```\n";
    state["issues"]["o/r#7"] = issue(7, no_type);
    assert_99_removed(&state, &["o/r#1"], &["frontmatter.invalid"]);
}

#[test]
fn a_missing_reference_is_removed_beside_a_reference_outside_the_scope_elsewhere() {
    let mut state = dangling(&["o/r#1"]);
    state["issues"]["o/r#7"] = issue(7, &task("o/r#7", &["x/y#1"]));
    assert_99_removed(
        &state,
        &["o/r#1"],
        &["graph.unresolved_prerequisites", "frontmatter.invalid"],
    );
}

#[test]
fn a_missing_reference_is_removed_beside_another_problem_of_the_same_child() {
    let state = dangling(&["x/y#1", "o/r#1"]);
    assert_99_removed(
        &state,
        &["x/y#1", "o/r#1"],
        &["graph.unresolved_prerequisites", "frontmatter.invalid"],
    );
}

#[test]
fn an_add_beside_a_missing_reference_is_refused_without_a_patch() {
    // Oracle: E6 and E10. The plan with the edit still reads 99.
    let mut state = dangling(&["o/r#1"]);
    state["issues"]["o/r#8"] = issue(8, &task("o/r#8", &["o/r#9"]));
    state["issues"]["o/r#9"] = issue(9, &task("o/r#9", &["o/r#8"]));
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#2->o/r#5"]);
    // The gh adapter records which part of 99 was not found (#51), so the
    // refusal is the plan's `issue.not_found`, with the cause's reference.
    assert_refused(&fixture, &run, "issue.not_found");
    let detail = &run.errors()[0]["detail"];
    assert_eq!(detail["rule"], "D13", "{}", run.describe());
    assert_eq!(detail["not_found"], "number", "{}", run.describe());
    assert_eq!(detail["reference"], "o/r#99", "{}", run.describe());
}

#[test]
fn a_removal_that_cannot_be_compared_says_so_and_writes_nothing() {
    // The limit: 20 is a root, transferred, that no issue names. With the
    // plan without the edit incomplete, nothing shows that its finding is
    // already there, and the refusal does not say that the edit brings it.
    let mut state = dangling(&["o/r#1"]);
    state["issues"]["o/s#20"] = issue(20, &task("o/s#20", &[]));
    state["moved"] = json!({"o/r#20": "o/s#20"});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&[
        "--root",
        "o/r#5",
        "--root",
        "o/r#20",
        "--remove-edge",
        "o/r#99->o/r#5",
    ]);
    assert_refused(&fixture, &run, "edge.graph_invalid");
    let error = &run.errors()[0];
    assert_eq!(
        error["problem"],
        "the plan without the edit is incomplete, so 1 error finding(s) of the plan with the edit o/r#99->o/r#5 cannot be shown to be there already"
    );
    assert_eq!(error["detail"]["compared"], false);
    assert_eq!(
        error["detail"]["findings"],
        json!([{"subject": "o/r#20", "code": "profile.D5", "concerns": "o/r#20"}])
    );
}

// An applied write is told from a refusal by the edge_edit line, not by the
// exit status (docs/topics/output/README.md, "Exit status of an edit").

#[test]
fn an_applied_edit_exits_2_when_the_plan_already_had_an_error() {
    // 8 and 9 wait on each other before and after the edit, so E6 allows
    // the edit and the plan that follows the write reports the cycle.
    let mut state = chain();
    state["issues"]["o/r#8"] = issue(8, &task("o/r#8", &["o/r#9"]));
    state["issues"]["o/r#9"] = issue(9, &task("o/r#9", &["o/r#8"]));
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_eq!(run.status(), 2, "{}", run.describe());
    assert_eq!(fixture.patches(), 1, "the edit was written");
    assert_eq!(fixture.body("o/r#5"), task("o/r#5", &["o/r#1"]));
    let edit = run.edge_edit().expect("an edge_edit line");
    assert_eq!(edit["changed"], true, "{}", run.describe());
    assert_eq!(
        run.codes(),
        vec!["graph.cycle".to_owned()],
        "{}",
        run.describe()
    );
}

#[test]
fn an_applied_edit_whose_output_is_lost_exits_4_with_no_line() {
    // The one case besides gh.mutation_failed where no edge_edit line does
    // not mean that nothing was written: nobody reads the standard output.
    let fixture = Fixture::new(&chain());
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let output = fixture
        .command(&["--add-edge", "o/r#1->o/r#5"])
        .stdout(writer)
        .stderr(Stdio::piped())
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(4), "{output:?}");
    assert_eq!(fixture.patches(), 1, "the edit was written");
    assert_eq!(fixture.body("o/r#5"), task("o/r#5", &["o/r#1"]));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

// The command line.

#[test]
fn edit_arguments_are_checked_before_the_run_starts() {
    let fixture = Fixture::new(&chain());
    for args in [
        &["--add-edge", "o/r#1->o/r#1"][..],
        &["--add-edge", "1->2"],
        &[
            "--add-edge",
            "o/r#1->o/r#5",
            "--remove-edge",
            "o/r#1->o/r#5",
        ],
        &[],
        &["--add-edge", "o/r#1->o/r#5", "--offline"],
        &["--add-edge", "o/r#1->o/r#5", "--capture-bundle"],
        &["--add-edge", "o/r#1->o/r#5", "--from-bundle", "b.json"],
        // A view belongs to plan (flyingrobots/taskalisk#68).
        &["--add-edge", "o/r#1->o/r#5", "--emit-roadmap"],
        &["--add-edge", "o/r#1->o/r#5", "--emit-mermaid"],
    ] {
        let run = fixture.run(args);
        assert_eq!(run.status(), 3, "{args:?}: {}", run.describe());
        assert_eq!(run.stdout(), Vec::<Value>::new());
    }
    assert_eq!(fixture.calls(), Vec::<Vec<String>>::new());
}

#[test]
fn repeated_edge_flags_are_named_and_do_not_read_or_write_github() {
    let fixture = Fixture::new(&chain());
    for (flag, first, second) in [
        ("--add-edge", "o/r#1->o/r#5", "o/r#2->o/r#5"),
        ("--remove-edge", "o/r#1->o/r#2", "o/r#2->o/r#3"),
    ] {
        let inline = format!("{flag}={second}");
        let run = fixture.run(&[flag, first, &inline]);
        assert_eq!(run.status(), 3, "{}", run.describe());
        assert_eq!(run.stdout(), Vec::<Value>::new());
        assert_eq!(fixture.calls(), Vec::<Vec<String>>::new());
        assert_eq!(fixture.state(), chain());
        let errors = lines(&run.output.stderr);
        assert_eq!(errors.len(), 1, "{}", run.describe());
        assert_eq!(errors[0]["event"], "startup.failed");
        assert_eq!(errors[0]["code"], "startup.arguments_invalid");
        assert_eq!(
            errors[0]["problem"],
            format!("{flag} was given more than once. Edit accepts exactly one edge.")
        );
        assert_eq!(errors[0]["remedy"], "see taskalisk edit --help");
    }
}

#[test]
fn the_removed_reason_option_is_refused_before_reading_github() {
    let fixture = Fixture::new(&chain());
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5", "--reason", "old option"]);
    assert_eq!(run.status(), 3, "{}", run.describe());
    assert!(
        fixture.calls().is_empty(),
        "the removed option never reaches GitHub"
    );
    assert!(run.edge_edit().is_none());
}

#[test]
fn edit_help_describes_the_edge_edit_result() {
    let fixture = Fixture::new(&chain());
    let run = fixture.run(&["--help"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    let stdout = run.stdout();
    let command = stdout
        .iter()
        .find(|l| l["event"] == "command")
        .expect("a command line");
    assert_eq!(command["name"], "edit");
    assert!(
        command["intent"].as_str().is_some_and(
            |intent| intent.contains("Choose --add-edge or --remove-edge exactly once.")
        )
    );
    assert!(
        command["effects"]["writes"]
            .as_array()
            .is_some_and(|w| !w.is_empty())
    );
    assert!(stdout.iter().any(|l| {
        l["event"] == "schema"
            && l["id"] == "taskalisk.edge_edit"
            && l["version"] == "2.0.0"
            && ["reason", "dry_run", "rolled_back", "rollback_errors"]
                .into_iter()
                .all(|field| l["schema"]["properties"].get(field).is_none())
    }));
    let plan_versions: Vec<_> = stdout
        .iter()
        .filter(|row| row["event"] == "schema" && row["id"] == "taskalisk.plan")
        .filter_map(|row| row["version"].as_str())
        .collect();
    assert_eq!(plan_versions, ["1.0.0", "1.2.0", "1.3.0"]);
    // `edit` refuses both view flags, so it never writes a rendering.
    let named: Vec<&Value> = stdout
        .iter()
        .filter(|l| l["event"] == "schema")
        .map(|l| &l["id"])
        .chain(
            command["emits"]
                .as_array()
                .expect("emits")
                .iter()
                .map(|e| &e["id"]),
        )
        .collect();
    assert!(named.contains(&&json!("taskalisk.plan")), "{named:?}");
    assert!(!named.contains(&&json!("taskalisk.rendering")), "{named:?}");
    for metadata in stdout
        .iter()
        .filter(|l| l["event"] == "schema")
        .chain(command["emits"].as_array().expect("emits"))
    {
        if metadata["id"] == "taskalisk.finding" {
            assert_eq!(metadata["version"], "1.0.0", "{metadata}");
        }
    }
}

fn alias_cli_state(parent: &str, target: &Value) -> Value {
    json!({
        "home": "old/r",
        "writer": {"login": "owner", "type": "User", "id": 65},
        "collaborators": {"new/r": {"owner":"write"}},
        "repository_identities": {
            "old/r":{"full_name":"new/r","id":17},
            "new/r":{"full_name":"new/r","id":17,"default_branch":"main"},
        },
        "main_revision": {"new/r":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
        "contents_main": {"new/r":[{"name":"README.md","type":"file"}]},
        "branch_rules": {"new/r":[]},
        "issues": {
            "new/r#1": issue(101, parent),
            "new/r#2": target
        }
    })
}

fn alias_cli_settings() -> Value {
    json!({
        "settings": issue_dag_bundle::ALIAS_SETTINGS_VERSION,
        "profile": issue_dag_core::VERIFIED_REPOSITORY_ALIASES_PROFILE,
        "parameters": {
            "home": "old/r",
            "roots": [],
            "read_scope": {"owners": [], "repositories": ["new/r"]},
            "trust": {"policy": issue_dag_core::TRUST_POLICY, "logins": [], "codeowners":false},
            "capacities": {}
        },
        "metadata_scope": {"owners":[], "repositories":["old/r","new/r"]},
        "effect_scope": {"owners":[], "repositories":[]},
        "alias_evidence": {
            "approvals": [{"historical":"old/r","canonical":"new/r","id":17}],
            "historical_ids": {"old/r":17},
            "approved_destinations": ["new/r"],
            "enrolled_repositories": {},
            "ordering": {"17":"old/r"}
        }
    })
}

#[test]
fn live_alias_cli_plans_and_applies_one_edit_using_separate_operator_scope() {
    let parent = task("old/r#1", &[]);
    let child = task("old/r#2", &[]);
    let mut target = issue(102, &child);
    target["node_id"] = json!("I_bound_child");
    let state = alias_cli_state(&parent, &target);
    let fixture = Fixture::new(&state);
    let mut settings = alias_cli_settings();
    let path = fixture.dir.join("operator.json");
    let path_arg = path.to_str().expect("settings path");
    fs::write(&path, settings.to_string()).expect("operator settings");
    let first_inputs = assert_live_alias_capture(&fixture, path_arg);
    fs::write(&path, format!("{settings}\n")).expect("settings with different bytes");
    let second_inputs = assert_live_alias_capture(&fixture, path_arg);
    assert_eq!(first_inputs["inputs"][0], second_inputs["inputs"][0]);
    assert_ne!(
        first_inputs["inputs"][1]["sha256"],
        second_inputs["inputs"][1]["sha256"]
    );
    assert_ne!(first_inputs["inv"], second_inputs["inv"]);

    let calls = fixture.calls();
    let unsupported = fixture
        .command_for("execute", &["--alias-settings", path_arg])
        .output()
        .expect("unsupported alias execution");
    assert_eq!(unsupported.status.code(), Some(3));
    assert_eq!(fixture.calls(), calls);

    let args = [
        "--alias-settings",
        path_arg,
        "--add-edge",
        "old/r#1->old/r#2",
    ];
    let refused = fixture.run(&args);
    assert_eq!(refused.status(), 2);
    assert!(
        refused
            .errors()
            .iter()
            .any(|line| line["code"] == "repository_alias.effect_refused")
    );
    assert_eq!(fixture.body("new/r#2"), child);
    assert!(fixture.calls().iter().flatten().all(|arg| arg != "--input"));

    settings["effect_scope"]["repositories"] = json!(["new/r"]);
    fs::write(&path, settings.to_string()).expect("operator effect scope");
    let changed = fixture.run(&args);
    assert_eq!(changed.status(), 0, "{:?}", changed.errors());
    assert_eq!(
        fixture.body("new/r#2"),
        child.replace(".blocked_by: []", ".blocked_by: [new/r#1]")
    );
    assert_eq!(
        fixture
            .calls()
            .iter()
            .flatten()
            .filter(|arg| *arg == "--input")
            .count(),
        1
    );
    assert_eq!(fixture.patches(), 0);
}

#[test]
fn alias_cli_refuses_late_scope_revocation_and_reports_confirmed_edit_even_if_refresh_fails() {
    let parent = task("old/r#1", &[]);
    let child = task("old/r#2", &[]);
    let mut target = issue(102, &child);
    target["node_id"] = json!("I_bound_child");
    let mut state = alias_cli_state(&parent, &target);
    let bootstrap = Fixture::new(&state);
    let path = bootstrap.dir.join("operator.json");
    let path_arg = path.to_str().expect("settings path");
    let mut settings = alias_cli_settings();
    settings["effect_scope"]["repositories"] = json!(["new/r"]);
    fs::write(&path, settings.to_string()).expect("operator effect scope");
    state["edit_on_get"] = json!({
        "issue":"new/r#2", "read":3, "revoke_alias_effect_scope": path_arg,
    });
    let revoked = Fixture::new(&state);
    let args = [
        "--alias-settings",
        path_arg,
        "--add-edge",
        "old/r#1->old/r#2",
    ];
    let refused = revoked.run(&args);
    assert_eq!(refused.status(), 2, "{:?}", refused.errors());
    assert!(
        refused
            .errors()
            .iter()
            .any(|line| line["code"] == "repository_alias.effect_refused"
                && line["detail"]["reason"]
                    .as_str()
                    .is_some_and(|text| text.contains("OperatorSettingsChanged"))),
        "{:?}",
        refused.errors()
    );
    assert_eq!(revoked.body("new/r#2"), child);
    assert!(revoked.calls().iter().flatten().all(|arg| arg != "--input"));

    fs::write(&path, settings.to_string()).expect("operator effect scope restored");
    state
        .as_object_mut()
        .expect("fixture")
        .remove("edit_on_get");
    state["fail_alias_refresh"] = json!(true);
    let fake = Fixture::new(&state);
    let edited = fake.run(&args);
    assert_eq!(edited.status(), 2);
    assert_eq!(
        edited.edge_edit().expect("confirmed edge edit")["changed"],
        true
    );
    let errors = edited.errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0]["code"], "repository_alias.refresh_failed");
    assert_eq!(errors[0]["retryable"], false);
    let stdout = edited.stdout();
    let path = stdout[0]["paths"]["receipt"]
        .as_str()
        .expect("edit receipt");
    let rows = lines(&fs::read(path).expect("read edit receipt"));
    assert!(
        rows.iter()
            .any(|row| row["decision"] == "retained the pre-write issue observations")
    );
    let inputs = rows
        .iter()
        .find(|row| row["event"] == "receipt.inputs")
        .expect("receipt inputs");
    assert_eq!(inputs["inv"].as_str().expect("invocation digest").len(), 64);
    let issues = rows
        .iter()
        .find_map(|row| row["detail"].get("issues"))
        .expect("recorded observations");
    let prewrite_child = issues
        .as_array()
        .expect("issue list")
        .iter()
        .find(|issue| issue["id"] == "new/r#2")
        .expect("canonical child");
    assert_eq!(prewrite_child["body_sha256"], sha256::hex(child.as_bytes()));
    let projection = taskalisk::parley::canonical(issues);
    assert_eq!(
        inputs["inputs"][0]["sha256"],
        sha256::hex(projection.as_bytes())
    );
    for input in inputs["inputs"].as_array().expect("input list") {
        assert_eq!(input["sha256"].as_str().expect("input digest").len(), 64);
    }

    assert_eq!(
        fake.body("new/r#2"),
        child.replace(".blocked_by: []", ".blocked_by: [new/r#1]")
    );
    assert_eq!(
        fake.calls()
            .iter()
            .flatten()
            .filter(|arg| *arg == "--input")
            .count(),
        1
    );
}

fn assert_live_alias_capture(fixture: &Fixture, path_arg: &str) -> Value {
    let output = fixture
        .command_for("plan", &["--alias-settings", path_arg, "--capture-bundle"])
        .output()
        .expect("alias CLI plan");
    assert!(output.status.success(), "{:?}", lines(&output.stderr));
    let stdout = lines(&output.stdout);
    assert!(
        stdout
            .iter()
            .any(|line| line["event"] == "plan" && line["_schema"]["version"] == "1.4.0")
    );
    assert!(
        stdout
            .iter()
            .any(|line| line.to_string().contains("new/r#2"))
    );
    let run_id = stdout[0]["run"].as_str().expect("run ID");
    let bundle = fixture
        .dir
        .join("cwd/.parley/receipts")
        .join(run_id)
        .join("bundle.json");
    let capture =
        issue_dag_bundle::AliasCapture::read(&fs::read_to_string(&bundle).expect("alias bundle"))
            .expect("replayable alias capture");
    assert!(capture.plan().is_ok());
    let receipt = bundle
        .parent()
        .expect("run directory")
        .with_extension("jsonl");
    let receipt = lines(&fs::read(receipt).expect("plan receipt"));
    let inputs = receipt
        .into_iter()
        .find(|row| row["event"] == "receipt.inputs")
        .expect("inputs");
    assert_ne!(inputs["inputs"][0]["sha256"], inputs["inputs"][1]["sha256"]);
    inputs
}

fn alias_destination_state() -> Value {
    let mut target = issue(102, &task("old/r#2", &[]));
    target["node_id"] = json!("I_bound_child");
    let mut state = alias_cli_state(&task("old/r#1", &["old/r#2"]), &target);
    state["branch_rules"]["new/r"] = json!([
        {"type":"required_signatures", "ruleset_id":8},
        {"type":"pull_request", "ruleset_id":8, "parameters":{"require_code_owner_review":true}},
    ]);
    state["ruleset_details"]["new/r"]["8"] = json!({
        "id":8, "target":"branch", "enforcement":"active", "bypass_actors":[],
        "rules":[
            {"type":"required_signatures"},
            {"type":"pull_request","parameters":{"require_code_owner_review":true}}
        ]
    });
    state
}

fn destination_result(run: &Run) -> Value {
    let mut results = run
        .stdout()
        .into_iter()
        .filter(|line| line["event"] == "repository_alias_destination");
    let row = results
        .next()
        .unwrap_or_else(|| panic!("missing destination check result: {:?}", run.errors()));
    assert_eq!(results.next(), None, "one destination result per run");
    row
}

fn refuses_destination(run: &Run, target: &str, reason: &str) {
    assert_eq!(run.status(), 2, "{:?}", run.errors());
    let result = destination_result(run);
    assert_eq!(result["verdict"], "refused");
    assert_eq!(result["target"], target);
    assert_eq!(result["reason"], reason);
    assert_eq!(result["launch_authorized"], false);
    let errors = run.errors();
    assert_eq!(errors[0]["code"], "repository_alias.destination_refused");
    assert_eq!(errors[0]["detail"]["reason"], reason);
}

fn is_rest_read(args: &[&str]) -> bool {
    let endpoint =
        |value: &str| value == "user" || value.starts_with("repos/") || value.starts_with("users/");
    match args {
        [path]
        | ["--paginate", path]
        | ["--paginate", "--slurp", path]
        | [path, "--jq", _]
        | [path, "-H", "Accept: application/vnd.github.raw+json"] => endpoint(path),
        _ => false,
    }
}

fn is_single_query(document: &str) -> bool {
    if document.contains(['#', '"']) {
        return false;
    }
    let Some((prefix, selection)) = document.trim_start().split_once('{') else {
        return false;
    };
    if !prefix.is_empty() && !prefix.starts_with("query ") && !prefix.starts_with("query(") {
        return false;
    }
    let mut depth = 1;
    for (i, ch) in selection.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return selection[i + 1..].trim().is_empty();
                }
            }
            _ => {}
        }
    }
    false
}

fn is_read_variable(key: &str) -> bool {
    ["owner", "name", "number", "after"].iter().any(|prefix| {
        key.strip_prefix(prefix)
            .is_some_and(|suffix| suffix.bytes().all(|byte| byte.is_ascii_digit()))
    })
}

fn assert_github_reads_only(fixture: &Fixture) {
    for call in fixture.calls() {
        let args: Vec<&str> = call.iter().map(String::as_str).collect();
        match args.as_slice() {
            ["api", "graphql", options @ ..] => {
                let (fields, remainder) = options.as_chunks::<2>();
                assert_eq!(
                    remainder.len(),
                    0,
                    "unexpected GraphQL argument: {remainder:?}"
                );
                let mut queries = 0;
                for pair in fields {
                    assert!(matches!(pair[0], "-f" | "-F"));
                    let (key, value) = pair[1].split_once('=').expect("a GraphQL request field");
                    if key == "query" {
                        queries += 1;
                        assert!(is_single_query(value), "unsafe GraphQL operation");
                    } else {
                        assert!(
                            is_read_variable(key),
                            "unexpected GraphQL request field: {key}"
                        );
                    }
                }
                assert_eq!(queries, 1);
            }
            ["api", options @ ..] => assert!(
                is_rest_read(options),
                "REST request was not a permitted read: {options:?}"
            ),
            ["pr", "list", ..] => {}
            other => panic!("unexpected command: {other:?}"),
        }
    }
}

fn validate_destination_row(result: &Value, schema: &Value) {
    let file: Value = serde_json::from_str(include_str!(
        "../../../skills/taskalisk/schemas/taskalisk.repository_alias_destination.schema.json"
    ))
    .expect("checked-in destination schema");
    assert_eq!(
        schema["schema"], file,
        "help advertises the schema the validator reads"
    );
    assert_eq!(schema["version"], result["_schema"]["version"]);
    let mut validator = Command::new("python3")
        .current_dir(root().join("tests"))
        .arg("validate_lines.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("vendored schema validator");
    std::io::Write::write_all(
        validator.stdin.as_mut().expect("validator stdin"),
        format!("{result}\n").as_bytes(),
    )
    .expect("send destination result");
    let output = validator.wait_with_output().expect("validation finishes");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn live_alias_destination_check_is_read_only_and_refuses_ineligible_targets() {
    let mut state = alias_destination_state();
    let fixture = Fixture::new(&state);
    let path = fixture.dir.join("operator.json");
    let path_arg = path.to_str().expect("settings path");
    let mut settings = alias_cli_settings();
    settings["effect_scope"]["repositories"] = json!(["new/r"]);
    fs::write(&path, settings.to_string()).expect("operator settings");
    let check = |fixture: &Fixture, issue| Run {
        output: fixture
            .command_with_prefix(
                &["--check-alias-destination", issue],
                "plan",
                &["--alias-settings", path_arg],
            )
            .output()
            .expect("read-only destination check"),
    };
    let allowed = check(&fixture, "new/r#2");
    assert_eq!(allowed.status(), 0, "{:?}", allowed.errors());
    let result = destination_result(&allowed);
    assert_eq!(result["verdict"], "verified");
    assert_eq!(result["launch_authorized"], false);
    assert_eq!(result["target"], "new/r#2");
    assert_eq!(result["repository_id"], 17);
    let help = fixture
        .command_for("plan", &["--help"])
        .output()
        .expect("help");
    let schema = lines(&help.stdout)
        .into_iter()
        .find(|row| row["event"] == "schema" && row["id"] == result["_schema"]["id"])
        .expect("documented result schema");
    validate_destination_row(&result, &schema);
    assert!(!is_rest_read(&["repos/new/r", "-XPOST"]));
    assert!(!is_rest_read(&["repos/new/r", "-Fbody=changed"]));
    assert!(!is_single_query(
        "query Read { viewer { login } } mutation Update { updateIssue }"
    ));
    assert!(!is_read_variable("operationName"));

    let off_batch = check(&fixture, "new/r#1");
    refuses_destination(&off_batch, "new/r#1", "ineligible_target");
    validate_destination_row(&destination_result(&off_batch), &schema);
    let historical = check(&fixture, "old/r#2");
    refuses_destination(&historical, "old/r#2", "outside_effect_scope");
    validate_destination_row(&destination_result(&historical), &schema);
    state["advance_rules_after_read"]["new/r"] = json!([]);
    let weakened = Fixture::new(&state);
    let refusal = check(&weakened, "new/r#2");
    refuses_destination(&refusal, "new/r#2", "branch_policy_insufficient");
    validate_destination_row(&destination_result(&refusal), &schema);
    assert_eq!(
        weakened
            .calls()
            .iter()
            .filter(|args| args
                .iter()
                .any(|arg| arg == "repos/new/r/rules/branches/main"))
            .count(),
        2
    );

    state
        .as_object_mut()
        .expect("fields")
        .remove("advance_rules_after_read");
    state["edit_on_get"] = json!({
        "issue":"new/r#2", "read":1, "revoke_alias_effect_scope": path_arg,
    });
    let revoked = Fixture::new(&state);
    let refusal = check(&revoked, "new/r#2");
    refuses_destination(&refusal, "new/r#2", "operator_settings_changed");
    validate_destination_row(&destination_result(&refusal), &schema);
    for fixture in [&fixture, &weakened, &revoked] {
        assert_github_reads_only(fixture);
    }
}

/// The destination repository is replaced by another repository under the
/// same name after the plan verified it (here, at the first read of the
/// task). The destination check must not report the planned identity as
/// current.
#[test]
fn a_destination_identity_change_after_planning_refuses_the_destination_check() {
    let mut state = alias_destination_state();
    state["edit_on_get"] = json!({
        "issue": "new/r#2", "read": 1,
        "repository_identities": {"new/r": {"full_name":"new/r","id":18,"default_branch":"main"}},
    });
    let fixture = Fixture::new(&state);
    let path = fixture.dir.join("operator.json");
    let path_arg = path.to_str().expect("settings path");
    let mut settings = alias_cli_settings();
    settings["effect_scope"]["repositories"] = json!(["new/r"]);
    fs::write(&path, settings.to_string()).expect("operator settings");
    let run = Run {
        output: fixture
            .command_with_prefix(
                &["--check-alias-destination", "new/r#2"],
                "plan",
                &["--alias-settings", path_arg],
            )
            .output()
            .expect("read-only destination check"),
    };
    refuses_destination(&run, "new/r#2", "repository_identity_unverified");
    assert_github_reads_only(&fixture);
}

/// The same identity change during an approved alias edit stops it before
/// its one mutation, and the child keeps its body.
#[test]
fn a_destination_identity_change_after_planning_refuses_the_alias_edit_without_a_write() {
    let parent = task("old/r#1", &[]);
    let child = task("old/r#2", &[]);
    let mut target = issue(102, &child);
    target["node_id"] = json!("I_bound_child");
    let mut state = alias_cli_state(&parent, &target);
    state["edit_on_get"] = json!({
        "issue": "new/r#2", "read": 1,
        "repository_identities": {"new/r": {"full_name":"new/r","id":18,"default_branch":"main"}},
    });
    let fixture = Fixture::new(&state);
    let path = fixture.dir.join("operator.json");
    let path_arg = path.to_str().expect("settings path");
    let mut settings = alias_cli_settings();
    settings["effect_scope"]["repositories"] = json!(["new/r"]);
    fs::write(&path, settings.to_string()).expect("operator settings");
    let refused = fixture.run(&[
        "--alias-settings",
        path_arg,
        "--add-edge",
        "old/r#1->old/r#2",
    ]);
    assert_eq!(refused.status(), 2, "{:?}", refused.errors());
    assert!(
        refused
            .errors()
            .iter()
            .any(|line| line["code"] == "repository_alias.effect_refused"
                && line["detail"]["reason"]
                    .as_str()
                    .is_some_and(|text| text.contains("DestinationUnverified"))),
        "{:?}",
        refused.errors()
    );
    assert_eq!(fixture.body("new/r#2"), child);
    assert!(fixture.calls().iter().flatten().all(|arg| arg != "--input"));
    assert_eq!(fixture.patches(), 0);
}

/// The alias lets a historical issue address resolve for planning, but the
/// destination check accepts only the verified canonical task, even with
/// both repository names in effect scope.
#[test]
fn a_historical_issue_address_is_refused_by_the_destination_check() {
    let fixture = Fixture::new(&alias_destination_state());
    let path = fixture.dir.join("operator.json");
    let path_arg = path.to_str().expect("settings path");
    let mut settings = alias_cli_settings();
    settings["effect_scope"]["repositories"] = json!(["old/r", "new/r"]);
    fs::write(&path, settings.to_string()).expect("operator settings");
    let run = Run {
        output: fixture
            .command_with_prefix(
                &["--check-alias-destination", "old/r#2"],
                "plan",
                &["--alias-settings", path_arg],
            )
            .output()
            .expect("read-only destination check"),
    };
    refuses_destination(&run, "old/r#2", "ineligible_target");
    assert_github_reads_only(&fixture);
}

#[test]
fn live_alias_settings_survive_receipt_retention() {
    let fixture = Fixture::new(&alias_destination_state());
    let receipts = fixture.dir.join("cwd/.parley/receipts");
    let sidecars = receipts.join("AA00");
    fs::create_dir_all(&sidecars).expect("retained inputs");
    let settings = sidecars.join("operator.json");
    fs::write(&settings, alias_cli_settings().to_string()).expect("operator settings");
    let complete = "{\"event\":\"receipt.head\",\"tool\":\"taskalisk\"}\n{\"event\":\"end\"}\n";
    fs::write(receipts.join("AA00.jsonl"), complete).expect("settings receipt");
    for n in 0..49 {
        fs::write(receipts.join(format!("ZZ{n:02}.jsonl")), complete).expect("completed receipt");
    }

    let output = fixture
        .command_for(
            "plan",
            &["--alias-settings", settings.to_str().expect("path")],
        )
        .output()
        .expect("plan runs");
    assert!(output.status.success(), "{:?}", lines(&output.stderr));
    assert!(settings.is_file(), "operator input survives retention");
    assert!(
        !receipts.join("ZZ00.jsonl").exists(),
        "unselected receipts can be pruned"
    );
}

// flyingrobots/taskalisk#282: an approved alias whose destination is outside
// the read scope still refuses (trust is never inherited, ADR 0016), and the
// refusal names the alias and the exact settings option that admits it.

const GENERIC_ALIAS_REMEDY: &str =
    "inspect the configured metadata scope, approvals and live GitHub identity";

/// A live alias plan with `settings`, and the plan's run.
fn alias_plan(fixture: &Fixture, settings: &Value) -> Run {
    let path = fixture.dir.join("operator.json");
    fs::write(&path, settings.to_string()).expect("operator settings");
    let output = fixture
        .command_for(
            "plan",
            &["--alias-settings", path.to_str().expect("settings path")],
        )
        .output()
        .expect("alias CLI plan");
    Run { output }
}

/// The one `repository_alias.refused` error of a refused alias plan.
fn alias_refusal(run: &Run) -> Value {
    assert_eq!(run.status(), 2, "{}", run.describe());
    assert_eq!(
        run.codes(),
        vec!["repository_alias.refused".to_owned()],
        "{}",
        run.describe()
    );
    run.errors().remove(0)
}

fn alias_fixture() -> Fixture {
    Fixture::new(&alias_cli_state(
        &task("old/r#1", &[]),
        &issue(102, &task("old/r#2", &[])),
    ))
}

/// The settings with no grant of the destination `new/r` or its owner.
fn untrusted_destination_settings() -> Value {
    let mut settings = alias_cli_settings();
    settings["parameters"]["read_scope"] = json!({"owners": [], "repositories": []});
    settings
}

#[test]
fn an_alias_to_an_untrusted_destination_refuses_and_names_the_alias_and_the_option() {
    let fixture = alias_fixture();
    let error = alias_refusal(&alias_plan(&fixture, &untrusted_destination_settings()));
    assert_eq!(
        error["detail"],
        json!({"code": "destination_outside_scope", "repository": "new/r"})
    );
    assert_eq!(
        error["remedy"],
        "the approved alias old/r -> new/r points outside the read scope, and an alias never \
         extends trust: in the alias settings file, add \"new/r\" to \
         parameters.read_scope.repositories (as --trust-repo new/r does for a plain plan) or \
         \"new\" to parameters.read_scope.owners (as --trust-owner new does)"
    );
}

#[test]
fn two_aliases_to_one_untrusted_destination_are_both_named() {
    let fixture = alias_fixture();
    let mut settings = untrusted_destination_settings();
    settings["metadata_scope"]["repositories"] = json!(["old/r", "new/r", "older/q"]);
    let evidence = &mut settings["alias_evidence"];
    evidence["approvals"]
        .as_array_mut()
        .expect("approvals")
        .push(json!({"historical": "older/q", "canonical": "new/r", "id": 17}));
    evidence["historical_ids"]["older/q"] = json!(17);
    let error = alias_refusal(&alias_plan(&fixture, &settings));
    assert_eq!(
        error["detail"],
        json!({"code": "destination_outside_scope", "repository": "new/r"})
    );
    let remedy = error["remedy"].as_str().expect("a remedy");
    assert!(
        remedy.starts_with(
            "the approved aliases old/r -> new/r and older/q -> new/r point outside the read scope"
        ),
        "{remedy}"
    );
    assert!(
        remedy.contains("add \"new/r\" to parameters.read_scope.repositories"),
        "{remedy}"
    );
}

#[test]
fn granting_the_named_repository_or_owner_compiles_the_alias_plan() {
    let fixture = alias_fixture();
    for scope in [
        json!({"owners": [], "repositories": ["new/r"]}),
        json!({"owners": ["new"], "repositories": []}),
    ] {
        let mut settings = untrusted_destination_settings();
        settings["parameters"]["read_scope"] = scope.clone();
        let run = alias_plan(&fixture, &settings);
        assert_eq!(run.status(), 0, "{scope}: {}", run.describe());
        assert!(
            run.stdout()
                .iter()
                .any(|line| line["event"] == "plan" && line["status"] != "rejected"),
            "{scope}: {}",
            run.describe()
        );
    }
}

#[test]
fn a_refusal_without_an_alias_outside_the_scope_keeps_its_remedy() {
    let fixture = alias_fixture();
    // An in-scope destination the operator did not approve: the alias is
    // refused for its approval, not its scope.
    let mut unapproved = alias_cli_settings();
    unapproved["alias_evidence"]["approved_destinations"] = json!([]);
    let error = alias_refusal(&alias_plan(&fixture, &unapproved));
    assert_eq!(error["detail"]["code"], "destination_outside_scope");
    assert_eq!(error["remedy"], GENERIC_ALIAS_REMEDY);
    // No alias at all: the home is outside the scope.
    let mut no_alias = untrusted_destination_settings();
    no_alias["alias_evidence"] = json!({
        "approvals": [], "historical_ids": {}, "approved_destinations": [],
        "enrolled_repositories": {}, "ordering": {}
    });
    let error = alias_refusal(&alias_plan(&fixture, &no_alias));
    assert_eq!(error["detail"]["code"], "home_outside_scope");
    assert_eq!(error["remedy"], GENERIC_ALIAS_REMEDY);
}

/// The skill's result lines for `edit`: `taskalisk.edge_edit` (`type`,
/// `parent`, `child`, `changed`, `recorded_in`), then the plan lines.
#[test]
fn skill_claim_edit_lines() {
    let mut state = chain();
    state["writer"] = json!({"login": "dev", "type": "User"});
    let fixture = Fixture::new(&state);
    let run = fixture.run(&["--add-edge", "o/r#1->o/r#5"]);
    assert_eq!(run.status(), 0, "{}", run.describe());
    let stdout = run.stdout();
    let ids: Vec<&str> = stdout
        .iter()
        .map(|l| l["_schema"]["id"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(ids[0], "parley.run.bootstrap", "{ids:?}");
    assert_eq!(ids[1], "taskalisk.edge_edit", "{ids:?}");
    assert_eq!(ids[2], "taskalisk.plan", "the plan lines follow: {ids:?}");
    assert_eq!(*ids.last().expect("a line"), "parley.end", "{ids:?}");
    let edit = &stdout[1];
    for field in ["type", "parent", "child", "changed", "recorded_in"] {
        assert!(edit.get(field).is_some(), "no {field}: {edit}");
    }
    assert_eq!(edit["parent"], "o/r#1");
    assert_eq!(edit["child"], "o/r#5");
    assert_eq!(edit["changed"], true);
}

/// The skill's `plan` row: with `--alias-settings FILE
/// --check-alias-destination ISSUE`, one
/// `taskalisk.repository_alias_destination` after the plan's results, whose
/// `launch_authorized` is always `false`, verified or refused.
#[test]
fn skill_claim_plan_alias_destination() {
    let fixture = Fixture::new(&alias_destination_state());
    let path = fixture.dir.join("operator.json");
    let path_arg = path.to_str().expect("settings path");
    let mut settings = alias_cli_settings();
    settings["effect_scope"]["repositories"] = json!(["new/r"]);
    fs::write(&path, settings.to_string()).expect("operator settings");
    for (issue, verdict) in [("new/r#2", "verified"), ("new/r#1", "refused")] {
        let run = Run {
            output: fixture
                .command_with_prefix(
                    &["--check-alias-destination", issue],
                    "plan",
                    &["--alias-settings", path_arg],
                )
                .output()
                .expect("a destination check"),
        };
        let stdout = run.stdout();
        let ids: Vec<&str> = stdout
            .iter()
            .map(|l| l["_schema"]["id"].as_str().unwrap_or_default())
            .collect();
        let at = |id: &str| ids.iter().position(|x| *x == id);
        let destination = at("taskalisk.repository_alias_destination")
            .unwrap_or_else(|| panic!("{issue}: {}", run.describe()));
        assert_eq!(
            ids.iter()
                .filter(|x| **x == "taskalisk.repository_alias_destination")
                .count(),
            1,
            "{ids:?}"
        );
        let last_result = ids
            .iter()
            .rposition(|x| {
                x.starts_with("taskalisk.") && *x != "taskalisk.repository_alias_destination"
            })
            .expect("the plan's results");
        assert!(at("taskalisk.plan").is_some(), "{ids:?}");
        assert!(destination > last_result, "{ids:?}");
        assert_eq!(destination, ids.len() - 2, "{ids:?}");
        let result = &stdout[destination];
        assert_eq!(result["verdict"], verdict, "{issue}: {result}");
        assert_eq!(result["launch_authorized"], false, "{result}");
    }
}
