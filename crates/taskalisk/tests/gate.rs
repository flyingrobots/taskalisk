//! The `taskalisk gate OWNER/REPO#N` command against the fake `gh`
//! (`tests/fake_gh.py`, found as `gh` on `PATH`) (flyingrobots/taskalisk#256).
//!
//! The command reports each merge-gate input of one pull request, observed
//! at its exact head: the review decision from a review receipt pinned to a
//! head SHA, unresolved review threads, open review requests, each check's
//! state, mergeability, and whether CI ran at all. It reports and never
//! authorizes, and it makes no GitHub write.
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

/// The pull request's current head.
const HEAD: &str = "1111111111111111111111111111111111111111";
/// An earlier head of the same pull request.
const OLD: &str = "2222222222222222222222222222222222222222";
const PR: &str = "o/r#5";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

/// A review receipt comment: the marker line, then the receipt object in a
/// fenced JSON block, then free prose the command ignores.
fn receipt(pull_request: &str, head: &str, decision: &str) -> String {
    let object = json!({
        "_schema": {"id": "taskalisk.review_receipt", "version": "1.0.0"},
        "pull_request": pull_request,
        "head": head,
        "decision": decision,
    });
    format!(
        "<!-- taskalisk.review_receipt -->\n```json\n{object}\n```\n\nBaker Street reviewed this head."
    )
}

fn comment(author: &str, body: &str) -> Value {
    json!({"author": author, "body": body})
}

fn check_run(name: &str, status: &str, conclusion: Option<&str>) -> Value {
    json!({"kind": "check_run", "name": name, "status": status, "conclusion": conclusion, "app": 15368})
}

/// The pull request at the gate: a `READY` receipt for its head by a
/// reviewer with write permission, the required check `test` passed, no
/// thread, no review request, mergeable.
fn ready() -> Value {
    json!({
        "head": HEAD,
        "comments": [comment("reviewer", &receipt(PR, HEAD, "READY"))],
        "contexts": [check_run("test", "COMPLETED", Some("SUCCESS"))],
    })
}

/// The fake's state for `o/r` with `gate` as `o/r#5`: `main` requires the
/// check `test`; `owner` is an admin, `reviewer` can write, `triager` can
/// triage; anyone else is not a collaborator.
fn state(gate: &Value) -> Value {
    json!({
        "home": "o/r",
        "issues": {},
        "blocked_by": {},
        "collaborators": {"o/r": {"owner": "admin", "reviewer": "write", "triager": "triage"}},
        "pull_gate": {PR: gate},
        "pull_gate_rules": {"o/r": {"main": [{
            "type": "required_status_checks",
            "parameters": {"required_status_checks": [{"context": "test"}]},
        }]}},
    })
}

fn with(mut gate: Value, change: impl FnOnce(&mut Value)) -> Value {
    change(&mut gate);
    gate
}

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(state: &Value) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-gate-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).expect("a temporary directory");
        let dir = dir.canonicalize().expect("a canonical directory");
        fixture_executable::write(
            &dir.join("bin/gh"),
            format!(
                "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
                root().join("tests/fake_gh.py").display()
            ),
            0o755,
        );
        fs::write(dir.join("state.json"), state.to_string()).expect("the state");
        fs::write(dir.join("log"), "").expect("the log");
        Self { dir }
    }

    /// `taskalisk gate` with `args`.
    fn gate(&self, args: &[&str]) -> Run {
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
            .arg("gate")
            .args(args)
            .output()
            .expect("the binary runs");
        Run { output }
    }

    fn calls(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.dir.join("log"))
            .expect("the log")
            .lines()
            .map(|call| serde_json::from_str(call).expect("a logged call"))
            .collect()
    }

    /// Acceptance 3: every logged `gh` call is a read (the shared allow list).
    fn assert_only_github_reads(&self) {
        let calls = self.calls();
        assert!(!calls.is_empty(), "the run read GitHub");
        for invocation in calls {
            assert!(
                is_github_read(&invocation),
                "gate made a GitHub call outside the read allow list: {invocation:?}"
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

    fn results(&self) -> Vec<Value> {
        self.stdout()
            .into_iter()
            .filter(|l| l["_schema"]["id"] == "taskalisk.merge_gate")
            .collect()
    }

    /// The one `taskalisk.merge_gate` result line of a run that exited 0,
    /// every line of which validates.
    fn result(&self) -> Value {
        assert_eq!(self.status(), 0, "{}", self.explain());
        assert_valid(&self.stdout());
        let results = self.results();
        assert_eq!(results.len(), 1, "{}", self.explain());
        results.into_iter().next().expect("one result")
    }

    /// The error codes of a run that exited 2 with no result line.
    fn refused(&self) -> Vec<String> {
        assert_eq!(self.status(), 2, "{}", self.explain());
        assert!(self.results().is_empty(), "{}", self.explain());
        assert_valid(&self.stderr());
        self.stderr()
            .iter()
            .filter(|l| l["event"] == "error")
            .map(|l| l["code"].as_str().expect("a code").to_owned())
            .collect()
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

/// Run `gate o/r#5` on `gate` and return its result.
fn report(gate: &Value) -> Value {
    let fixture = Fixture::new(&state(gate));
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    result
}

fn check<'a>(result: &'a Value, name: &str) -> &'a Value {
    result["checks"]
        .as_array()
        .expect("checks")
        .iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("{name} is not listed: {result}"))
}

/// Golden: a pull request at the gate reports every input at its head, and
/// says it is evidence, not authorization.
#[test]
fn a_current_ready_receipt_and_green_required_checks_report_every_input() {
    let result = report(&ready());
    assert_eq!(result["pull_request"], PR, "{result}");
    assert_eq!(result["head"], HEAD, "{result}");
    assert_eq!(result["base"], "main", "{result}");
    assert_eq!(result["state"], "open", "{result}");
    assert_eq!(result["draft"], false, "{result}");
    assert_eq!(result["cross_repository"], false, "{result}");
    assert_eq!(result["authorizes_merge"], false, "{result}");
    assert_eq!(
        result["review"],
        json!({"status": "current", "decision": "READY", "receipt_head": HEAD,
               "reviewer": "reviewer", "untrusted_receipts": 0, "malformed_receipts": 0}),
        "{result}"
    );
    assert_eq!(result["unresolved_threads"], 0, "{result}");
    assert_eq!(result["open_review_requests"], 0, "{result}");
    assert_eq!(result["mergeable"], "mergeable", "{result}");
    assert_eq!(result["ci"], "passed", "{result}");
    assert_eq!(
        result["checks"],
        json!([{"name": "test", "kind": "check_run", "required": true, "state": "passed"}]),
        "{result}"
    );
    assert_eq!(result["required_missing"], json!([]), "{result}");
}

/// Acceptance 1, and the known failure mode "a review receipt for a
/// different head": a receipt for an older head is stale.
#[test]
fn a_review_receipt_for_an_older_head_reports_the_review_as_stale() {
    let gate = with(ready(), |g| {
        g["comments"] = json!([comment("reviewer", &receipt(PR, OLD, "READY"))]);
    });
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "stale", "{result}");
    assert_eq!(result["review"]["receipt_head"], OLD, "{result}");
    assert_eq!(result["review"]["decision"], "READY", "{result}");
    assert_eq!(result["head"], HEAD, "{result}");
}

/// A receipt for the current head counts even when a later one names an
/// older head; of two for the current head, the later one counts.
#[test]
fn the_latest_receipt_for_the_current_head_is_the_decision() {
    let gate = with(ready(), |g| {
        g["comments"] = json!([
            comment("reviewer", &receipt(PR, HEAD, "CHANGES_REQUIRED")),
            comment("owner", &receipt(PR, HEAD, "READY")),
            comment("reviewer", &receipt(PR, OLD, "BLOCKED")),
        ]);
    });
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "current", "{result}");
    assert_eq!(result["review"]["decision"], "READY", "{result}");
    assert_eq!(result["review"]["reviewer"], "owner", "{result}");
}

/// No receipt at all: the review is missing, never inferred from prose.
#[test]
fn a_pull_request_without_a_receipt_has_no_review_decision() {
    let gate = with(ready(), |g| {
        g["comments"] = json!([comment(
            "reviewer",
            "Baker Street says READY for this head."
        )]);
    });
    let result = report(&gate);
    assert_eq!(
        result["review"],
        json!({"status": "missing", "decision": null, "receipt_head": null,
               "reviewer": null, "untrusted_receipts": 0, "malformed_receipts": 0}),
        "{result}"
    );
}

/// Acceptance 2: GitHub starts no `pull_request` run on a conflicting pull
/// request, so no run for the head is `not_started`, not `pending`.
#[test]
fn a_conflicting_pull_request_with_no_run_reports_ci_not_started_not_pending() {
    let gate = with(ready(), |g| {
        g["mergeable"] = json!("CONFLICTING");
        g["contexts"] = Value::Null;
    });
    let result = report(&gate);
    assert_eq!(result["mergeable"], "conflicting", "{result}");
    assert_eq!(result["ci"], "not_started", "{result}");
    assert_eq!(result["checks"], json!([]), "{result}");
    assert_eq!(result["required_missing"], json!(["test"]), "{result}");
}

/// An empty rollup is no run either.
#[test]
fn an_empty_check_rollup_is_not_started() {
    let gate = with(ready(), |g| g["contexts"] = json!([]));
    assert_eq!(report(&gate)["ci"], "not_started");
}

#[test]
fn a_running_required_check_is_pending() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([check_run("test", "IN_PROGRESS", None)]);
    });
    let result = report(&gate);
    assert_eq!(result["ci"], "pending", "{result}");
    assert_eq!(check(&result, "test")["state"], "pending", "{result}");
}

#[test]
fn a_failed_required_check_fails_ci() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([
            check_run("test", "COMPLETED", Some("FAILURE")),
            check_run("lint", "IN_PROGRESS", None),
        ]);
    });
    let result = report(&gate);
    assert_eq!(result["ci"], "failed", "{result}");
    assert_eq!(check(&result, "test")["state"], "failed", "{result}");
    assert_eq!(check(&result, "lint")["required"], false, "{result}");
}

/// A run that started but has not reported the required check yet is
/// pending, and the check is named as missing.
#[test]
fn a_required_check_that_has_not_reported_is_missing_and_pending() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([
            check_run("lint", "COMPLETED", Some("SUCCESS")),
            {"kind": "status", "name": "coverage", "state": "SUCCESS"},
        ]);
    });
    let result = report(&gate);
    assert_eq!(result["ci"], "pending", "{result}");
    assert_eq!(result["required_missing"], json!(["test"]), "{result}");
    assert_eq!(check(&result, "coverage")["kind"], "status", "{result}");
    assert_eq!(check(&result, "coverage")["required"], false, "{result}");
}

/// A non-required check that fails does not fail CI when the required
/// checks pass: the gate is every required check.
#[test]
fn a_failed_optional_check_does_not_fail_ci() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([
            check_run("test", "COMPLETED", Some("SUCCESS")),
            check_run("lint", "COMPLETED", Some("FAILURE")),
        ]);
    });
    assert_eq!(report(&gate)["ci"], "passed");
}

#[test]
fn unresolved_threads_and_open_review_requests_are_counted() {
    let gate = with(ready(), |g| {
        g["threads"] = json!([true, false, false]);
        g["review_requests"] = json!(2);
        g["draft"] = json!(true);
    });
    let result = report(&gate);
    assert_eq!(result["unresolved_threads"], 2, "{result}");
    assert_eq!(result["open_review_requests"], 2, "{result}");
    assert_eq!(result["draft"], true, "{result}");
}

/// Anyone can comment on a pull request (threat model T03, C1): a receipt
/// counts only from an account with write permission or one named with
/// `--trust`. A bot counts only when named with `--trust NAME[bot]`.
#[test]
fn a_receipt_from_an_account_without_write_permission_is_not_a_decision() {
    let gate = with(ready(), |g| {
        g["comments"] = json!([
            comment("stranger", &receipt(PR, HEAD, "READY")),
            comment("triager", &receipt(PR, HEAD, "READY")),
            {"author": "helper", "type": "Bot", "body": receipt(PR, HEAD, "READY")},
            {"author": null, "body": receipt(PR, HEAD, "READY")},
        ]);
    });
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "missing", "{result}");
    assert_eq!(result["review"]["untrusted_receipts"], 4, "{result}");
}

#[test]
fn a_bot_receipt_counts_when_the_bot_is_named_with_trust() {
    let gate = with(ready(), |g| {
        g["comments"] = json!([
            {"author": "helper", "type": "Bot", "body": receipt(PR, HEAD, "READY")},
            comment("outsider", &receipt(PR, HEAD, "BLOCKED")),
        ]);
    });
    let fixture = Fixture::new(&state(&gate));
    let result = fixture
        .gate(&[PR, "--trust", "helper[bot]", "--trust", "Outsider"])
        .result();
    fixture.assert_only_github_reads();
    assert_eq!(result["review"]["decision"], "BLOCKED", "{result}");
    assert_eq!(result["review"]["reviewer"], "outsider", "{result}");
    // The allowlisted logins are never looked up.
    assert!(
        fixture
            .calls()
            .iter()
            .all(|call| !call.iter().any(|arg| arg.contains("/collaborators/"))),
        "{:?}",
        fixture.calls()
    );
}

/// A comment with the marker whose receipt does not parse, names another
/// pull request, or holds an unknown decision is counted and ignored.
#[test]
fn a_malformed_receipt_or_one_for_another_pull_request_is_ignored() {
    let gate = with(ready(), |g| {
        g["comments"] = json!([
            comment(
                "reviewer",
                "<!-- taskalisk.review_receipt -->\n```json\n{not json\n```"
            ),
            comment("reviewer", &receipt("o/r#6", HEAD, "READY")),
            comment("reviewer", &receipt(PR, HEAD, "LGTM")),
            comment("reviewer", &receipt(PR, "abc", "READY")),
            comment(
                "reviewer",
                &format!("Quoted: {}", receipt(PR, HEAD, "READY"))
            ),
        ]);
    });
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "missing", "{result}");
    assert_eq!(result["review"]["malformed_receipts"], 4, "{result}");
}

/// Edge: the head moves during the read. The inputs belong to no single
/// head, so there is no result.
#[test]
fn a_head_that_moves_during_the_read_reports_no_gate() {
    let gate = with(ready(), |g| g["moved_head"] = json!(OLD));
    let fixture = Fixture::new(&state(&gate));
    let run = fixture.gate(&[PR]);
    assert_eq!(run.refused(), vec!["gate.head_moved"], "{}", run.explain());
    fixture.assert_only_github_reads();
}

/// The rollup must belong to the head the pull request reports.
#[test]
fn checks_read_for_another_commit_are_refused() {
    let gate = with(ready(), |g| g["commit"] = json!(OLD));
    let fixture = Fixture::new(&state(&gate));
    let run = fixture.gate(&[PR]);
    assert_eq!(
        run.refused(),
        vec!["gh.response_invalid"],
        "{}",
        run.explain()
    );
}

/// A list that may be truncated fails closed (threat model C15).
#[test]
fn a_truncated_list_fails_closed() {
    for (field, count) in [
        ("threads_total", 101),
        ("comments_total", 101),
        ("contexts_total", 101),
    ] {
        let gate = with(ready(), |g| g[field] = json!(count));
        let fixture = Fixture::new(&state(&gate));
        let run = fixture.gate(&[PR]);
        assert_eq!(
            run.refused(),
            vec!["gh.response_invalid"],
            "{field}: {}",
            run.explain()
        );
    }
}

#[test]
fn a_pull_request_that_does_not_exist_is_an_error() {
    let fixture = Fixture::new(&state(&ready()));
    let run = fixture.gate(&["o/r#9"]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert!(run.results().is_empty(), "{}", run.explain());
    fixture.assert_only_github_reads();
}

#[test]
fn a_merged_pull_request_reports_its_state() {
    let gate = with(ready(), |g| g["state"] = json!("MERGED"));
    assert_eq!(report(&gate)["state"], "merged");
}

/// The prose names the head and says the report is evidence, not
/// authorization.
#[test]
fn the_human_rendering_says_the_report_is_evidence_not_authorization() {
    let fixture = Fixture::new(&state(&ready()));
    let run = fixture.gate(&[PR, "--human"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let text = run.text();
    assert!(text.contains(HEAD), "{text}");
    assert!(text.contains("not authorization"), "{text}");
    assert!(text.contains("ci passed"), "{text}");
}

#[test]
fn a_reference_that_is_not_a_pull_request_is_a_usage_error() {
    for args in [
        &[][..],
        &["o/r"],
        &["o/r#5", "o/r#6"],
        &["o/r#5", "--trust"],
    ] {
        let fixture = Fixture::new(&state(&ready()));
        let run = fixture.gate(args);
        // A run that cannot start exits 3 (skills/taskalisk/SKILL.md, `parley.startup.failed`).
        assert_eq!(run.status(), 3, "{args:?}: {}", run.explain());
        let stderr = run.stderr();
        assert_eq!(stderr.len(), 1, "{}", run.explain());
        assert_eq!(stderr[0]["event"], "startup.failed", "{}", run.explain());
        assert!(fixture.calls().is_empty(), "{:?}", fixture.calls());
    }
}

/// `gate --help` declares the result schema and describes the receipt
/// schema the command reads.
#[test]
fn help_declares_the_result_and_the_receipt_schema() {
    let fixture = Fixture::new(&state(&ready()));
    let run = fixture.gate(&["--help"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    assert_valid(&lines);
    let command = lines
        .iter()
        .find(|l| l["event"] == "command")
        .expect("a command line");
    assert_eq!(command["name"], "gate", "{command}");
    assert!(
        command["emits"]
            .as_array()
            .expect("emits")
            .iter()
            .any(|e| e["id"] == "taskalisk.merge_gate" && e["version"] == "1.0.0"),
        "{command}"
    );
    let described: Vec<&Value> = lines.iter().filter(|l| l["event"] == "schema").collect();
    for id in ["taskalisk.merge_gate", "taskalisk.review_receipt"] {
        assert!(
            described.iter().any(|l| l["id"] == id),
            "{id}: {described:?}"
        );
    }
    assert!(fixture.calls().is_empty(), "{:?}", fixture.calls());
}

/// The receipt in the docs parses as the command reads it: the schema file
/// accepts it and names the same marker.
#[test]
fn the_receipt_schema_names_the_marker_and_the_decisions() {
    let text = fs::read_to_string(
        root().join("skills/taskalisk/schemas/taskalisk.review_receipt.schema.json"),
    )
    .expect("the receipt schema");
    let schema: Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(
        schema["properties"]["decision"]["enum"],
        json!([
            "READY",
            "CHANGES_REQUIRED",
            "INVESTIGATION_REQUIRED",
            "BLOCKED",
            "REFERRAL"
        ]),
    );
    assert!(
        schema["description"]
            .as_str()
            .expect("a description")
            .contains("<!-- taskalisk.review_receipt -->"),
        "{schema}"
    );
}
