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
    let (ok, problems) = validate(lines);
    assert!(ok, "lines do not validate:\n{problems}");
}

/// Whether every line validates, by the vendored checker, and what it said.
fn validate(lines: &[Value]) -> (bool, String) {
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
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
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
    assert_eq!(result["ci_trusted"], true, "{result}");
    assert_eq!(result["pull_request_author"], "author", "{result}");
    assert_eq!(result["authorizes_merge"], false, "{result}");
    assert_eq!(
        result["review"],
        json!({"status": "current", "decision": "READY", "receipt_head": HEAD,
               "reviewer": "reviewer", "self_receipt": false, "untrusted_receipts": 0,
               "malformed_receipts": 0, "hidden_receipts": 0, "edited_receipts": 0}),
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
               "reviewer": null, "self_receipt": false, "untrusted_receipts": 0,
               "malformed_receipts": 0, "hidden_receipts": 0, "edited_receipts": 0}),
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

/// One required check passed and another has not reported yet: CI is
/// pending, and the silent check is named as missing.
#[test]
fn a_required_check_that_has_not_reported_is_missing_and_pending() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([
            check_run("test", "COMPLETED", Some("SUCCESS")),
            check_run("lint", "COMPLETED", Some("SUCCESS")),
            {"kind": "status", "name": "coverage", "state": "SUCCESS"},
        ]);
    });
    let fixture = Fixture::new(&requiring(&gate, &["test", "build"]));
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["ci"], "pending", "{result}");
    assert_eq!(result["required_missing"], json!(["build"]), "{result}");
    assert_eq!(check(&result, "coverage")["kind"], "status", "{result}");
    assert_eq!(check(&result, "coverage")["required"], false, "{result}");
}

/// Review finding 3: `not_started` means no gating check reported for the
/// head. A conflicting pull request with only a third-party status and no
/// required check reported is `not_started`, not `pending`.
#[test]
fn no_required_check_reported_is_not_started_despite_another_status() {
    let gate = with(ready(), |g| {
        g["mergeable"] = json!("CONFLICTING");
        g["contexts"] = json!([{"kind": "status", "name": "third-party", "state": "PENDING"}]);
    });
    let result = report(&gate);
    assert_eq!(result["ci"], "not_started", "{result}");
    assert_eq!(result["required_missing"], json!(["test"]), "{result}");
    assert_eq!(check(&result, "third-party")["required"], false, "{result}");
}

/// The state for `gate` whose `main` requires each of `checks`.
fn requiring(gate: &Value, checks: &[&str]) -> Value {
    let mut state = state(gate);
    let required: Vec<Value> = checks.iter().map(|c| json!({"context": c})).collect();
    state["pull_gate_rules"]["o/r"]["main"][0]["parameters"]["required_status_checks"] =
        json!(required);
    state
}

fn timed(mut check: Value, started: &str) -> Value {
    check["started"] = json!(started);
    check
}

/// Review finding 1: GitHub lists every run of a check for a commit. Only
/// the latest run of each check counts, whatever order GitHub lists them in.
#[test]
fn a_failed_run_superseded_by_a_passing_run_passes() {
    for (first, then) in [
        ("FAILURE", "SUCCESS"),
        ("CANCELLED", "SUCCESS"),
        ("SUCCESS", "FAILURE"),
    ] {
        let earlier = timed(
            check_run("test", "COMPLETED", Some(first)),
            "2026-12-07T10:00:00Z",
        );
        let later = timed(
            check_run("test", "COMPLETED", Some(then)),
            "2026-12-07T11:00:00Z",
        );
        for contexts in [
            json!([earlier.clone(), later.clone()]),
            json!([later, earlier]),
        ] {
            let gate = with(ready(), |g| g["contexts"] = contexts.clone());
            let result = report(&gate);
            let expected = if then == "SUCCESS" {
                "passed"
            } else {
                "failed"
            };
            assert_eq!(result["ci"], expected, "{first} then {then}: {result}");
            assert_eq!(
                result["checks"],
                json!([{"name": "test", "kind": "check_run", "required": true, "state": expected}]),
                "{first} then {then}: {result}"
            );
        }
    }
}

/// A rerun that is queued has not started: it is the latest run.
#[test]
fn a_queued_rerun_after_a_failure_is_pending() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([
            timed(
                check_run("test", "COMPLETED", Some("FAILURE")),
                "2026-12-07T10:00:00Z"
            ),
            check_run("test", "QUEUED", None),
        ]);
    });
    assert_eq!(report(&gate)["ci"], "pending");
}

/// flyingrobots/taskalisk#454: a completed run with no start time cannot be
/// ordered against the other runs of its check. It is never chosen over a
/// run that has a start time, so a passing one cannot hide a failure, and
/// it is never dropped, so a failing one still fails the check.
#[test]
fn a_completed_run_without_a_start_time_is_neither_chosen_nor_dropped() {
    for (timed_conclusion, untimed_conclusion) in [("FAILURE", "SUCCESS"), ("SUCCESS", "FAILURE")] {
        let with_start = timed(
            check_run("test", "COMPLETED", Some(timed_conclusion)),
            "2026-12-07T10:00:00Z",
        );
        let without_start = check_run("test", "COMPLETED", Some(untimed_conclusion));
        for contexts in [
            json!([with_start.clone(), without_start.clone()]),
            json!([without_start, with_start]),
        ] {
            let gate = with(ready(), |g| g["contexts"] = contexts.clone());
            let result = report(&gate);
            let case = format!("{timed_conclusion} timed, {untimed_conclusion} untimed");
            assert_eq!(result["ci"], "failed", "{case}: {result}");
            assert_eq!(
                result["checks"],
                json!([{"name": "test", "kind": "check_run", "required": true, "state": "failed"}]),
                "{case}: {result}"
            );
        }
    }
}

/// flyingrobots/taskalisk#454: two runs of one check that started at the
/// same time are equally late, so the worse of them is the check's state,
/// whatever order GitHub lists them in.
#[test]
fn runs_tied_on_start_time_report_the_worse_state() {
    let at = "2026-12-07T10:00:00Z";
    let failed = timed(check_run("test", "COMPLETED", Some("FAILURE")), at);
    let passed = timed(check_run("test", "COMPLETED", Some("SUCCESS")), at);
    let running = timed(check_run("test", "IN_PROGRESS", None), at);
    for (contexts, expected) in [
        (json!([failed.clone(), passed.clone()]), "failed"),
        (json!([passed.clone(), failed]), "failed"),
        (json!([running.clone(), passed.clone()]), "pending"),
        (json!([passed, running]), "pending"),
    ] {
        let gate = with(ready(), |g| g["contexts"] = contexts.clone());
        let result = report(&gate);
        assert_eq!(result["ci"], expected, "{contexts}: {result}");
        assert_eq!(
            check(&result, "test")["state"],
            expected,
            "{contexts}: {result}"
        );
    }
}

/// `ACTION_REQUIRED` waits for someone to act: pending, not failed.
#[test]
fn an_action_required_check_is_pending() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([check_run("test", "COMPLETED", Some("ACTION_REQUIRED"))]);
    });
    let result = report(&gate);
    assert_eq!(result["ci"], "pending", "{result}");
    assert_eq!(check(&result, "test")["state"], "pending", "{result}");
}

/// Review finding 2: an app or person with write access could edit a
/// trusted reviewer's receipt, so an edited receipt is never a decision.
#[test]
fn an_edited_receipt_is_not_a_decision() {
    let gate = with(ready(), |g| {
        g["comments"][0]["edited_at"] = json!("2026-12-07T12:00:00Z");
    });
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "missing", "{result}");
    assert_eq!(result["review"]["edited_receipts"], 1, "{result}");
}

/// Review finding 6: a hidden (minimized) receipt is ignored.
#[test]
fn a_hidden_receipt_is_not_a_decision() {
    let gate = with(ready(), |g| g["comments"][0]["hidden"] = json!(true));
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "missing", "{result}");
    assert_eq!(result["review"]["hidden_receipts"], 1, "{result}");
}

/// Review finding 4: CI of a head in another repository runs that
/// repository's workflow files, so it is not trusted (threat model C13).
#[test]
fn ci_of_a_fork_head_is_not_trusted() {
    let gate = with(ready(), |g| g["cross_repository"] = json!(true));
    let result = report(&gate);
    assert_eq!(result["cross_repository"], true, "{result}");
    assert_eq!(result["ci_trusted"], false, "{result}");
}

/// Review finding 5: a receipt from the pull request's own author is
/// flagged beside the reviewer.
#[test]
fn a_receipt_from_the_pull_request_author_is_flagged() {
    let gate = with(ready(), |g| g["author"] = json!("Reviewer"));
    let result = report(&gate);
    assert_eq!(result["pull_request_author"], "Reviewer", "{result}");
    assert_eq!(result["review"]["status"], "current", "{result}");
    assert_eq!(result["review"]["self_receipt"], true, "{result}");
}

/// Review finding 7: `--trust app/NAME` names the same bot as `NAME[bot]`.
#[test]
fn trust_app_name_names_the_bot() {
    let gate = with(ready(), |g| {
        g["comments"] =
            json!([{"author": "helper", "type": "Bot", "body": receipt(PR, HEAD, "READY")}]);
    });
    let fixture = Fixture::new(&state(&gate));
    let result = fixture.gate(&[PR, "--trust", "app/Helper"]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["review"]["status"], "current", "{result}");
    assert_eq!(result["review"]["reviewer"], "helper[bot]", "{result}");
    // The bot identity does not trust a person whose login is the bare name.
    let person = with(ready(), |g| {
        g["comments"] = json!([comment("helper", &receipt(PR, HEAD, "READY"))]);
    });
    let fixture = Fixture::new(&state(&person));
    let result = fixture.gate(&[PR, "--trust", "app/helper"]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["review"]["status"], "missing", "{result}");
    assert_eq!(result["review"]["untrusted_receipts"], 1, "{result}");
}

/// Review finding 8: anyone can comment, so comments are read page by page
/// up to 1000; a receipt after the first hundred still counts.
#[test]
fn comments_are_read_past_the_first_page() {
    let gate = with(ready(), |g| {
        let mut comments: Vec<Value> = (0..149)
            .map(|i| comment("someone", &format!("comment {i}")))
            .collect();
        comments.insert(0, comment("reviewer", &receipt(PR, OLD, "BLOCKED")));
        comments.push(comment("reviewer", &receipt(PR, HEAD, "READY")));
        g["comments"] = json!(comments);
    });
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "current", "{result}");
    assert_eq!(result["review"]["decision"], "READY", "{result}");
}

/// Past the cap, the read fails closed (threat model C15).
#[test]
fn more_comments_than_the_cap_fail_closed() {
    let gate = with(ready(), |g| g["comments_total"] = json!(1001));
    let fixture = Fixture::new(&state(&gate));
    let run = fixture.gate(&[PR]);
    assert_eq!(
        run.refused(),
        vec!["gh.list_limit_reached"],
        "{}",
        run.explain()
    );
    fixture.assert_only_github_reads();
}

/// The comment reads of a fixture's run: `gh api graphql` calls of the
/// comments query.
fn comment_reads(fixture: &Fixture) -> usize {
    fixture
        .calls()
        .iter()
        .filter(|call| {
            call.iter()
                .any(|arg| arg.contains("query TaskaliskMergeGateComments("))
        })
        .count()
}

/// flyingrobots/taskalisk#453: the total cap is checked on the page that
/// reports the total. The page holds one comment and no next page, so only
/// the cap can refuse it as `gh.list_limit_reached`; without the cap the
/// read ends as an incomplete list (`gh.response_invalid`).
#[test]
fn a_comment_total_over_the_cap_is_refused_on_the_page_that_reports_it() {
    let gate = with(ready(), |g| g["comments_page_totals"] = json!([1001]));
    let fixture = Fixture::new(&state(&gate));
    let run = fixture.gate(&[PR]);
    assert_eq!(
        run.refused(),
        vec!["gh.list_limit_reached"],
        "{}",
        run.explain()
    );
    assert_eq!(comment_reads(&fixture), 1, "{}", run.explain());
    fixture.assert_only_github_reads();
}

/// flyingrobots/taskalisk#453: a comment page whose `endCursor` is the
/// cursor it was sent would be read again and again; the read refuses it at
/// once, on the page that repeats, whether that is the second page (the
/// first page's cursor repeats) or a later one. Without the guard the loop
/// rereads the page until the comment cap stops it (`gh.list_limit_reached`).
#[test]
fn a_repeated_comment_cursor_is_refused_where_it_repeats() {
    for repeat_from in [1_usize, 2] {
        let gate = with(ready(), |g| {
            g["comments_total"] = json!(350);
            g["comments_repeat_cursor_from"] = json!(repeat_from);
        });
        let fixture = Fixture::new(&state(&gate));
        let run = fixture.gate(&[PR]);
        assert_eq!(
            run.refused(),
            vec!["gh.response_invalid"],
            "page {repeat_from}: {}",
            run.explain()
        );
        assert!(
            run.explain().contains("the comments have no next cursor"),
            "page {repeat_from}: {}",
            run.explain()
        );
        assert_eq!(
            comment_reads(&fixture),
            repeat_from + 1,
            "page {repeat_from}: {}",
            run.explain()
        );
        fixture.assert_only_github_reads();
    }
}

/// Review finding 9: `commits(last:1)` lists at most the 250th commit of a
/// long pull request, so the checks are read for the head commit by its
/// SHA, never from the commit list.
#[test]
fn checks_are_read_for_the_head_by_its_sha() {
    let gate = with(ready(), |g| g["listed_commit"] = json!(OLD));
    let result = report(&gate);
    assert_eq!(result["ci"], "passed", "{result}");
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
/// pull request, or holds an unknown decision is counted and ignored. So is
/// one that holds the marker anywhere but on its first line (round 3 F5):
/// it may be a receipt that cannot be read.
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
    assert_eq!(result["review"]["malformed_receipts"], 5, "{result}");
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
    fixture.assert_only_github_reads();
}

/// A list that may be truncated fails closed (threat model C15).
#[test]
fn a_truncated_list_fails_closed() {
    for (field, count) in [("threads_total", 101), ("contexts_total", 101)] {
        let gate = with(ready(), |g| g[field] = json!(count));
        let fixture = Fixture::new(&state(&gate));
        let run = fixture.gate(&[PR]);
        assert_eq!(
            run.refused(),
            vec!["gh.list_limit_reached"],
            "{field}: {}",
            run.explain()
        );
        fixture.assert_only_github_reads();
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
    fixture.assert_only_github_reads();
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

/// The receipt schema lists the decisions the parser accepts and names the
/// marker line in its description.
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

/// A comment that starts with the receipt marker but holds no receipt.
fn broken_marker() -> String {
    "<!-- taskalisk.review_receipt -->\n```json\n{not json\n```".to_owned()
}

/// Re-review F-1: a trusted reviewer's later marker comment that the
/// command cannot read as a decision (edited, hidden or malformed) leaves
/// the review unsettled, never the older decision.
#[test]
fn a_later_unreadable_receipt_from_a_trusted_reviewer_unsettles_the_review() {
    let edited = json!({"author": "owner", "body": receipt(PR, HEAD, "CHANGES_REQUIRED"),
                        "edited_at": "2026-12-07T12:00:00Z"});
    let hidden = json!({"author": "owner", "body": receipt(PR, HEAD, "BLOCKED"), "hidden": true});
    let malformed = comment("owner", &broken_marker());
    for (trigger, later) in [
        ("edited", edited),
        ("hidden", hidden),
        ("malformed", malformed),
    ] {
        let gate = with(ready(), |g| {
            g["comments"] = json!([comment("reviewer", &receipt(PR, HEAD, "READY")), later]);
        });
        let result = report(&gate);
        assert_eq!(
            result["review"]["status"], "unsettled",
            "{trigger}: {result}"
        );
        for key in ["decision", "receipt_head", "reviewer"] {
            assert_eq!(
                result["review"][key],
                Value::Null,
                "{trigger} {key}: {result}"
            );
        }
    }
}

/// Controls for F-1: a stranger's later unreadable marker, a trusted
/// reviewer's earlier one, and a fresh receipt after an edited one leave the
/// decision as it was.
#[test]
fn an_unreadable_receipt_unsettles_only_when_trusted_and_later() {
    let edited = |author: &str| {
        json!({"author": author, "body": receipt(PR, HEAD, "BLOCKED"),
               "edited_at": "2026-12-07T12:00:00Z"})
    };
    let ready_comment = comment("reviewer", &receipt(PR, HEAD, "READY"));
    for (case, comments) in [
        (
            "a stranger's later edited marker",
            json!([ready_comment, edited("stranger")]),
        ),
        (
            "a stranger's later broken marker",
            json!([ready_comment, comment("stranger", &broken_marker())]),
        ),
        (
            "an earlier edited marker",
            json!([edited("owner"), ready_comment]),
        ),
        (
            "a fresh receipt after an edited one",
            json!([edited("reviewer"), ready_comment]),
        ),
    ] {
        let gate = with(ready(), |g| g["comments"] = comments.clone());
        let result = report(&gate);
        assert_eq!(result["review"]["status"], "current", "{case}: {result}");
        assert_eq!(result["review"]["decision"], "READY", "{case}: {result}");
    }
}

/// Re-review F-3, and the F-1 control: a permission that cannot be read
/// fails the run (exit 2, no result); it is never read as untrusted.
#[test]
fn a_permission_that_cannot_be_read_fails_the_run() {
    for comments in [
        json!([comment("stranger", &receipt(PR, HEAD, "READY"))]),
        json!([
            comment("reviewer", &receipt(PR, HEAD, "READY")),
            comment("stranger", &broken_marker())
        ]),
    ] {
        let gate = with(ready(), |g| g["comments"] = comments.clone());
        let mut state = state(&gate);
        state["collaborators_forbidden"] = json!(true);
        let fixture = Fixture::new(&state);
        let run = fixture.gate(&[PR]);
        assert_eq!(
            run.refused(),
            vec!["gh.command_failed"],
            "{}",
            run.explain()
        );
        fixture.assert_only_github_reads();
    }
}

/// The state for `gate` whose `main` requires `test` from app 15368.
fn requiring_app(gate: &Value) -> Value {
    let mut state = state(gate);
    state["pull_gate_rules"]["o/r"]["main"][0]["parameters"]["required_status_checks"] =
        json!([{"context": "test", "integration_id": 15368}]);
    state
}

/// Re-review F-4: a required check pinned to an app is met only by that
/// app's check run, never by another app's run or a status of that name.
#[test]
fn a_required_check_pinned_to_an_app_needs_that_app() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([
            {"kind": "check_run", "name": "test", "status": "COMPLETED", "conclusion": "SUCCESS", "app": 999},
            {"kind": "status", "name": "test", "state": "SUCCESS"},
        ]);
    });
    let fixture = Fixture::new(&requiring_app(&gate));
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["required_missing"], json!(["test"]), "{result}");
    assert_eq!(result["ci"], "not_started", "{result}");
    for check in result["checks"].as_array().expect("checks") {
        assert_eq!(check["required"], false, "{result}");
    }
    let fixture = Fixture::new(&requiring_app(&ready()));
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["required_missing"], json!([]), "{result}");
    assert_eq!(result["ci"], "passed", "{result}");
    assert_eq!(check(&result, "test")["required"], true, "{result}");
}

/// Re-review F-5: the required checks are the base branch's, from its
/// rulesets and its classic protection, never `main`'s.
#[test]
fn the_required_checks_are_the_base_branchs() {
    let gate = with(ready(), |g| {
        g["base"] = json!("release/1");
        g["contexts"] = json!([
            check_run("test", "COMPLETED", Some("SUCCESS")),
            check_run("build", "COMPLETED", Some("SUCCESS")),
        ]);
    });
    let mut state = state(&gate);
    state["pull_gate_rules"]["o/r"]["release/1"] = json!([{
        "type": "required_status_checks",
        "parameters": {"required_status_checks": [{"context": "build"}]},
    }]);
    state["classic_protection"] = json!({
        "refs/heads/release/1": {
            "requiresStatusChecks": true,
            "requiredStatusCheckContexts": ["lint"],
            "requiredStatusChecks": [{"context": "lint", "app": null}],
        },
        "refs/heads/main": {
            "requiresStatusChecks": true,
            "requiredStatusCheckContexts": ["docs"],
            "requiredStatusChecks": [{"context": "docs", "app": null}],
        },
    });
    let fixture = Fixture::new(&state);
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["base"], "release/1", "{result}");
    assert_eq!(check(&result, "build")["required"], true, "{result}");
    assert_eq!(check(&result, "test")["required"], false, "{result}");
    assert_eq!(result["required_missing"], json!(["lint"]), "{result}");
    assert_eq!(result["ci"], "pending", "{result}");
}

/// A base branch name that cannot go in a request path unescaped is
/// refused before any rules are read.
#[test]
fn a_base_branch_that_cannot_be_put_in_a_path_is_refused() {
    let gate = with(ready(), |g| g["base"] = json!("release/../main"));
    let fixture = Fixture::new(&state(&gate));
    let run = fixture.gate(&[PR]);
    assert_eq!(
        run.refused(),
        vec!["gh.response_invalid"],
        "{}",
        run.explain()
    );
    fixture.assert_only_github_reads();
    assert!(
        fixture
            .calls()
            .iter()
            .all(|call| !call.iter().any(|arg| arg.contains("/branches/"))),
        "{:?}",
        fixture.calls()
    );
}

/// Decision F-2 (fail closed): when the base branch requires no checks,
/// commit statuses alone never make CI pass. A conflicting pull request
/// with one third-party `SUCCESS` status and no check run is `not_started`.
#[test]
fn with_nothing_required_statuses_alone_are_not_started() {
    let gate = with(ready(), |g| {
        g["mergeable"] = json!("CONFLICTING");
        g["contexts"] = json!([{"kind": "status", "name": "third-party", "state": "SUCCESS"}]);
    });
    let fixture = Fixture::new(&requiring(&gate, &[]));
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["ci"], "not_started", "{result}");
    assert_eq!(result["required_missing"], json!([]), "{result}");
    assert_eq!(check(&result, "third-party")["state"], "passed", "{result}");
}

/// With nothing required, the check runs gate CI, and a status does not
/// change their verdict either way.
#[test]
fn with_nothing_required_the_check_runs_gate_ci() {
    for (status, run, expected) in [
        ("FAILURE", "SUCCESS", "passed"),
        ("SUCCESS", "FAILURE", "failed"),
    ] {
        let gate = with(ready(), |g| {
            g["contexts"] = json!([
                {"kind": "status", "name": "third-party", "state": status},
                check_run("lint", "COMPLETED", Some(run)),
            ]);
        });
        let fixture = Fixture::new(&requiring(&gate, &[]));
        let result = fixture.gate(&[PR]).result();
        fixture.assert_only_github_reads();
        assert_eq!(result["ci"], expected, "{status} {run}: {result}");
    }
}

/// The REST shape of a branch whose classic protection is `enabled`, with
/// `required` checks (none pinned to an app).
fn rest_branch(protected: bool, enabled: bool, required: &[&str]) -> Value {
    let checks: Vec<Value> = required
        .iter()
        .map(|c| json!({"context": c, "app_id": null}))
        .collect();
    json!({
        "name": "main",
        "commit": {"sha": HEAD},
        "protected": protected,
        "protection": {
            "enabled": enabled,
            "required_status_checks": {
                "enforcement_level": if enabled { "non_admins" } else { "off" },
                "contexts": required,
                "checks": checks,
            },
        },
    })
}

/// Round 3 F1: GraphQL answers `branchProtectionRule: null` when the token
/// cannot administer the repository, though classic protection requires
/// checks. The REST branch read shows them, so a required check that never
/// reported keeps CI from passing: with no required check reported, CI has
/// not started.
#[test]
fn classic_checks_hidden_from_graphql_are_read_from_the_branch() {
    let mut state = requiring(&ready(), &[]);
    state["branches"] = json!({"o/r": {"main": rest_branch(true, true, &["lint"])}});
    let fixture = Fixture::new(&state);
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["required_missing"], json!(["lint"]), "{result}");
    assert_eq!(check(&result, "test")["required"], false, "{result}");
    assert_eq!(result["ci"], "not_started", "{result}");
    assert!(
        fixture
            .calls()
            .iter()
            .any(|call| call == &["api", "repos/o/r/branches/main"]),
        "{:?}",
        fixture.calls()
    );
}

/// Round 3 F1: this repository's shape. `main` is `protected` by a ruleset
/// while its classic protection is not enabled, and GraphQL answers null:
/// the ruleset's checks are the required ones, and the gate reports.
#[test]
fn a_branch_protected_only_by_a_ruleset_still_reports() {
    let mut state = state(&ready());
    state["branches"] = json!({"o/r": {"main": rest_branch(true, false, &[])}});
    let fixture = Fixture::new(&state);
    let result = fixture.gate(&[PR]).result();
    fixture.assert_only_github_reads();
    assert_eq!(result["required_missing"], json!([]), "{result}");
    assert_eq!(check(&result, "test")["required"], true, "{result}");
    assert_eq!(result["ci"], "passed", "{result}");
}

/// Round 3 F1: when neither GraphQL nor REST can say what the branch
/// requires, the gate fails closed; the required set is never read as empty.
#[test]
fn a_branch_whose_protection_cannot_be_read_fails_closed() {
    let mut state = requiring(&ready(), &[]);
    state["fail_paths"] = json!({"repos/o/r/branches/main": "gh: Not Found (HTTP 404)"});
    let fixture = Fixture::new(&state);
    let run = fixture.gate(&[PR]);
    assert_eq!(
        run.refused(),
        vec!["gh.command_failed"],
        "{}",
        run.explain()
    );
    fixture.assert_only_github_reads();
    let mut state = requiring(&ready(), &[]);
    state["branches"] = json!({"o/r": {"main": {"name": "main", "protected": true}}});
    let fixture = Fixture::new(&state);
    let run = fixture.gate(&[PR]);
    assert_eq!(
        run.refused(),
        vec!["gh.response_invalid"],
        "{}",
        run.explain()
    );
    fixture.assert_only_github_reads();
}

/// Round 3 F2: GraphQL `errors` beside `data` may mean partial data; the
/// gate refuses rather than report from it.
#[test]
fn graphql_errors_beside_data_are_refused() {
    let gate = with(ready(), |g| g["graphql_errors"] = json!(true));
    let fixture = Fixture::new(&state(&gate));
    let run = fixture.gate(&[PR]);
    assert_eq!(
        run.refused(),
        vec!["gh.response_invalid"],
        "{}",
        run.explain()
    );
    fixture.assert_only_github_reads();
}

/// Round 3 F2: comments that change while they are paged belong to no one
/// read; a count that does not match the comments listed is refused too.
#[test]
fn a_comment_count_that_changes_or_does_not_match_is_refused() {
    for (totals, reason) in [
        (
            json!([151, 150]),
            "the comment count changed during the read",
        ),
        (json!([151, 151]), "incomplete comment list"),
    ] {
        let gate = with(ready(), |g| {
            g["comments_total"] = json!(150);
            g["comments_page_totals"] = totals.clone();
        });
        let fixture = Fixture::new(&state(&gate));
        let run = fixture.gate(&[PR]);
        assert_eq!(
            run.refused(),
            vec!["gh.response_invalid"],
            "{totals}: {}",
            run.explain()
        );
        assert!(
            String::from_utf8_lossy(&run.output.stderr).contains(reason),
            "{totals}: {}",
            run.explain()
        );
        fixture.assert_only_github_reads();
    }
}

/// Round 3 F2: a `STALE` conclusion is not a pass (GitHub marks a check run
/// stale when it was not completed in time).
#[test]
fn a_stale_check_run_fails_ci() {
    let gate = with(ready(), |g| {
        g["contexts"] = json!([check_run("test", "COMPLETED", Some("STALE"))]);
    });
    let result = report(&gate);
    assert_eq!(result["ci"], "failed", "{result}");
    assert_eq!(check(&result, "test")["state"], "failed", "{result}");
}

/// Round 3 F5: a trusted reviewer's later comment that holds the receipt
/// marker anywhere, but not as a receipt can be read, may be a decision the
/// command cannot read: the review is unsettled, never the older `READY`.
#[test]
fn a_near_miss_marker_from_a_trusted_reviewer_unsettles_the_review() {
    let blocked = receipt(PR, HEAD, "BLOCKED");
    let unmarked = blocked
        .strip_prefix("<!-- taskalisk.review_receipt -->")
        .expect("the marker")
        .to_owned();
    for (variant, body) in [
        ("leading blank line", format!("\n{blocked}")),
        ("leading space", format!(" {blocked}")),
        ("byte order mark", format!("\u{feff}{blocked}")),
        ("heading above", format!("## Review\n{blocked}")),
        (
            "no spaces",
            format!("<!--taskalisk.review_receipt-->{unmarked}"),
        ),
    ] {
        let gate = with(ready(), |g| {
            g["comments"] = json!([
                comment("reviewer", &receipt(PR, HEAD, "READY")),
                comment("owner", &body),
            ]);
        });
        let result = report(&gate);
        assert_eq!(
            result["review"]["status"], "unsettled",
            "{variant}: {result}"
        );
        assert_eq!(
            result["review"]["malformed_receipts"], 1,
            "{variant}: {result}"
        );
        assert_eq!(
            result["review"]["decision"],
            Value::Null,
            "{variant}: {result}"
        );
    }
}

/// Round 3 F7 (golden): GitHub has not computed mergeability yet.
#[test]
fn mergeability_not_yet_computed_is_unknown() {
    let gate = with(ready(), |g| g["mergeable"] = json!("UNKNOWN"));
    let result = report(&gate);
    assert_eq!(result["mergeable"], "unknown", "{result}");
}

/// Round 3 F7 (golden): a closed pull request reports its state.
#[test]
fn a_closed_pull_request_reports_its_state() {
    let gate = with(ready(), |g| g["state"] = json!("CLOSED"));
    assert_eq!(report(&gate)["state"], "closed");
}

/// The text of the section of `markdown` under the heading line `heading`,
/// up to the next heading of that level, with whitespace runs collapsed.
fn section(markdown: &str, heading: &str) -> String {
    let start = markdown
        .find(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("no section {heading}"))
        + heading.len()
        + 2;
    let level = heading.split(' ').next().unwrap_or_default();
    let rest = &markdown[start..];
    let end = rest.find(&format!("\n{level} ")).unwrap_or(rest.len());
    rest[..end].split_whitespace().collect::<Vec<_>>().join(" ")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Moved from `tests/test_taskalisk_execute_skill.py` (this PR's cases):
/// the execute skill's merge gate cites the gate's result line, says it is
/// evidence, names the one passing review, and says when to run it.
#[test]
fn the_execute_skill_merge_gate_cites_the_result_line() {
    let s = section(
        &read("skills/taskalisk-execute/SKILL.md"),
        "## Review and merge gate",
    );
    for phrase in [
        "taskalisk gate OWNER/REPO#N",
        "`taskalisk.merge_gate`",
        "review receipt",
        "exact head",
        "`ci: not_started`",
        "evidence, never authorization",
        "Only `review.status: current` with `review.decision: READY` meets the Baker Street condition",
        "`stale`",
        "`unsettled`",
        "once, right before you merge",
        "`mergeable: unknown`",
    ] {
        assert!(s.contains(phrase), "{phrase:?} is not in the section");
    }
}

/// Decision F-10a (policy B): the coordinator posts the fresh-context
/// reviewer's decision word for word as the review receipt; a prose-only
/// verdict no longer satisfies the gate; `self_receipt: true` is expected
/// and is not by itself a refusal; reviewer-bound identity is C12, owed by
/// #14. The execute skill and AGENTS.md say so, and CONTRIBUTING.md no
/// longer accepts a prose verdict.
#[test]
fn the_merge_gate_docs_state_who_posts_the_review_receipt() {
    let skill = section(
        &read("skills/taskalisk-execute/SKILL.md"),
        "## Review and merge gate",
    );
    let agents = section(&read("AGENTS.md"), "## Merge gate");
    for (name, text) in [("execute skill", &skill), ("AGENTS.md", &agents)] {
        for phrase in [
            "The coordinator posts the review receipt",
            "word for word",
            "never its own judgment",
            "A prose-only verdict no longer satisfies `taskalisk gate`",
            "`self_receipt: true` is expected",
            "does not by itself refuse a merge",
            "C12",
            "flyingrobots/taskalisk#14",
        ] {
            assert!(text.contains(phrase), "{name}: {phrase:?} is missing");
        }
    }
    let contributing = section(&read("CONTRIBUTING.md"), "## The merge gate");
    assert!(
        contributing.contains("review receipt"),
        "CONTRIBUTING.md: {contributing}"
    );
    assert!(
        !contributing.contains("post its findings"),
        "CONTRIBUTING.md still accepts a prose verdict: {contributing}"
    );
    // Round 3 F6 (flyingrobots/taskalisk#452): the receipt format's own
    // pages say the same, so a reviewer that follows the format link does
    // not post a receipt itself.
    let receipts = section(
        &read("docs/topics/output/README.md"),
        "#### Review receipts",
    );
    let mut texts = vec![("output reference".to_owned(), receipts)];
    for path in [
        "skills/taskalisk/schemas/taskalisk.review_receipt.schema.json",
        "skills/taskalisk/schemas/taskalisk.review_receipt.v1.1.0.schema.json",
    ] {
        let schema: Value = serde_json::from_str(&read(path)).expect("the receipt schema");
        let description = schema["description"].as_str().expect("a description");
        texts.push((path.to_owned(), description.to_owned()));
    }
    for (name, text) in &texts {
        for phrase in [
            "The coordinator or a maintainer posts",
            "word for word",
            "never its own judgment",
        ] {
            assert!(text.contains(phrase), "{name}: {phrase:?} is missing");
        }
        for stale in ["A reviewer records its decision", "The reviewer posts it"] {
            assert!(!text.contains(stale), "{name} still says {stale:?}");
        }
    }
}

/// Round 3 F9 to F11 (flyingrobots/taskalisk#452): the merge-gate docs name
/// the base branch, say what gates CI when nothing is required, and give a
/// next step for each state that stops a merge.
#[test]
fn the_merge_gate_docs_give_a_next_step_for_each_stop() {
    let skill = section(
        &read("skills/taskalisk-execute/SKILL.md"),
        "## Review and merge gate",
    );
    for phrase in [
        "merge the base branch into the pull request first",
        "re-run the workflow",
        "`ci_trusted: false`",
        "do not merge the fork's pull request",
        "after reading every change at that head, workflow files included",
        "a human maintainer pushes the fork's head to a branch of this repository",
        "the coordinator or a maintainer posts a fresh receipt",
        "`self_receipt: true`",
    ] {
        assert!(
            skill.contains(phrase),
            "execute skill: {phrase:?} is missing"
        );
    }
    assert!(!skill.contains("merge `main` into the branch"), "{skill}");
    let agents = section(&read("AGENTS.md"), "## Merge gate");
    assert!(
        agents.contains("When the base branch requires no check, every check run gates CI"),
        "AGENTS.md: {agents}"
    );
    let reference = read("docs/topics/output/README.md");
    let receipts = section(&reference, "#### Review receipts");
    for phrase in [
        "the coordinator or a maintainer posts a fresh receipt",
        "check that the receipt quotes a fresh-context reviewer",
    ] {
        assert!(
            receipts.contains(phrase),
            "output reference: {phrase:?} is missing"
        );
    }
    assert!(
        !receipts.contains("so the operator checks it"),
        "{receipts}"
    );
}

/// A `taskalisk.merge_gate` line whose review is `review`.
fn merge_gate_line(review: &Value) -> Value {
    json!({
        "event": "merge_gate", "t": 0, "seq": 1, "run": "r", "pull_request": PR,
        "pull_request_author": "a", "head": HEAD, "base": "main", "state": "open",
        "draft": false, "cross_repository": false, "ci_trusted": true,
        "authorizes_merge": false, "review": review, "unresolved_threads": 0,
        "open_review_requests": 0, "mergeable": "mergeable", "ci": "passed",
        "checks": [], "required_missing": [],
        "_schema": {"id": "taskalisk.merge_gate", "version": "1.0.0"},
    })
}

fn review_of(status: &str, named: bool) -> Value {
    let named = |value: Value| if named { value } else { Value::Null };
    json!({
        "status": status, "decision": named(json!("READY")), "receipt_head": named(json!(HEAD)),
        "reviewer": named(json!("r")), "self_receipt": false, "untrusted_receipts": 0,
        "malformed_receipts": 0, "hidden_receipts": 0, "edited_receipts": 0,
    })
}

/// Moved from `tests/test_binary_schemas.py` (this PR's cases): the review
/// names a receipt exactly when its status is `current` or `stale`.
#[test]
fn the_review_names_a_receipt_exactly_when_current_or_stale() {
    for status in ["current", "stale"] {
        assert_valid(&[merge_gate_line(&review_of(status, true))]);
        for key in ["decision", "receipt_head", "reviewer"] {
            let mut review = review_of(status, true);
            review[key] = Value::Null;
            assert!(
                !validate(&[merge_gate_line(&review)]).0,
                "{status} without {key}"
            );
        }
    }
    for status in ["missing", "unsettled"] {
        assert_valid(&[merge_gate_line(&review_of(status, false))]);
        for key in ["decision", "receipt_head", "reviewer"] {
            let mut review = review_of(status, false);
            review[key] = review_of("current", true)[key].clone();
            assert!(
                !validate(&[merge_gate_line(&review)]).0,
                "{status} with {key}"
            );
        }
    }
}

/// flyingrobots/taskalisk#313: a `taskalisk.review_receipt` 1.1.0, which
/// also declares the review's scope and open findings, is a decision for
/// the gate like a 1.0.0, and `--help` declares both versions.
#[test]
fn a_1_1_0_receipt_is_a_decision_and_help_declares_both_versions() {
    let object = json!({
        "_schema": {"id": "taskalisk.review_receipt", "version": "1.1.0"},
        "pull_request": PR, "head": HEAD, "decision": "READY",
        "scope": "full", "open_findings": 0,
    });
    let body = format!("<!-- taskalisk.review_receipt -->\n```json\n{object}\n```\n");
    let gate = with(ready(), |g| {
        g["comments"] = json!([comment("reviewer", &body)]);
    });
    let result = report(&gate);
    assert_eq!(result["review"]["status"], "current", "{result}");
    assert_eq!(result["review"]["decision"], "READY", "{result}");
    let fixture = Fixture::new(&state(&ready()));
    let run = fixture.gate(&["--help"]);
    let versions: Vec<Value> = run
        .stdout()
        .into_iter()
        .filter(|l| l["event"] == "schema" && l["id"] == "taskalisk.review_receipt")
        .map(|l| l["version"].clone())
        .collect();
    assert_eq!(
        versions,
        [json!("1.0.0"), json!("1.1.0")],
        "{}",
        run.explain()
    );
}

/// The skill's result lines for `gate OWNER/REPO#N`: one
/// `taskalisk.merge_gate` with the merge-gate inputs at the exact `head`:
/// `review` from an unedited, shown receipt comment for that head by a
/// trusted author, with `self_receipt` (`current` only for that head,
/// `unsettled` when a later receipt cannot be read), `unresolved_threads`,
/// `open_review_requests`, `checks`, `required_missing`, `mergeable`, `ci`,
/// and `ci_trusted`, false for a fork head; `authorizes_merge` always
/// `false`; no GitHub write; a head that moved is `gate.head_moved`.
#[test]
fn skill_claim_gate_lines() {
    let fixture = Fixture::new(&state(&ready()));
    let run = fixture.gate(&[PR]);
    let result = run.result();
    let results: Vec<String> = run
        .stdout()
        .iter()
        .filter_map(|l| l["_schema"]["id"].as_str().map(str::to_owned))
        .filter(|id| id.starts_with("taskalisk."))
        .collect();
    assert_eq!(results, ["taskalisk.merge_gate"], "{}", run.explain());
    fixture.assert_only_github_reads();
    assert_eq!(result["head"], HEAD, "{result}");
    for field in [
        "review",
        "unresolved_threads",
        "open_review_requests",
        "checks",
        "required_missing",
        "mergeable",
        "ci",
        "ci_trusted",
    ] {
        assert!(result.get(field).is_some(), "no {field}: {result}");
    }
    assert_eq!(result["review"]["status"], "current", "{result}");
    assert_eq!(result["review"]["decision"], "READY", "{result}");
    assert_eq!(result["review"]["self_receipt"], false, "{result}");
    assert_eq!(result["ci_trusted"], true, "{result}");
    assert_eq!(result["authorizes_merge"], false, "{result}");

    let reviews = [
        // A receipt for another head is not current.
        (
            with(ready(), |g| {
                g["comments"] = json!([comment("reviewer", &receipt(PR, OLD, "READY"))]);
            }),
            "stale",
        ),
        // An edited or a hidden receipt is not a decision.
        (
            with(ready(), |g| {
                g["comments"][0]["edited_at"] = json!("2026-12-07T12:00:00Z");
            }),
            "missing",
        ),
        (
            with(ready(), |g| g["comments"][0]["hidden"] = json!(true)),
            "missing",
        ),
        // An untrusted author's receipt is not a decision.
        (
            with(ready(), |g| {
                g["comments"] = json!([comment("stranger", &receipt(PR, HEAD, "READY"))]);
            }),
            "missing",
        ),
        // A later receipt that cannot be read unsettles the review.
        (
            with(ready(), |g| {
                g["comments"] = json!([
                    comment("reviewer", &receipt(PR, HEAD, "READY")),
                    {"author": "owner", "body": receipt(PR, HEAD, "BLOCKED"), "hidden": true},
                ]);
            }),
            "unsettled",
        ),
    ];
    for (gate, status) in reviews {
        let result = report(&gate);
        assert_eq!(result["review"]["status"], status, "{result}");
        assert_eq!(result["authorizes_merge"], false, "{result}");
    }

    let result = report(&with(ready(), |g| g["author"] = json!("reviewer")));
    assert_eq!(result["review"]["self_receipt"], true, "{result}");
    let result = report(&with(ready(), |g| g["cross_repository"] = json!(true)));
    assert_eq!(result["ci_trusted"], false, "{result}");
    assert_eq!(result["authorizes_merge"], false, "{result}");

    let fixture = Fixture::new(&state(&with(ready(), |g| g["moved_head"] = json!(OLD))));
    let run = fixture.gate(&[PR]);
    assert_eq!(run.refused(), vec!["gate.head_moved"], "{}", run.explain());
    fixture.assert_only_github_reads();
}
