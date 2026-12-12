//! The `taskalisk admit OWNER/REPO#N --head SHA` command against the fake
//! `gh` (`tests/fake_gh.py`, found as `gh` on `PATH`)
//! (flyingrobots/taskalisk#313).
//!
//! Admission is the enforceable half of the merge gate: a trusted required
//! check runs it for the exact candidate head and fails unless the review
//! evidence covers the complete candidate. It reads the same inputs as
//! `taskalisk gate` (flyingrobots/taskalisk#256), binds them to the
//! expected head, the required-review roster and the receipt's declared
//! scope, and exits 1 with its refusals when any is short. It makes no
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

/// The pull request's current head: the candidate.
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

fn comment_body(object: &Value) -> String {
    format!("<!-- taskalisk.review_receipt -->\n```json\n{object}\n```\n\nBaker Street reviewed.")
}

/// A `taskalisk.review_receipt` 1.1.0 comment: `scope` is `full` or
/// `delta`, and `open_findings` counts the findings not yet adjudicated.
fn receipt(head: &str, decision: &str, scope: &str, open_findings: u64) -> String {
    comment_body(&json!({
        "_schema": {"id": "taskalisk.review_receipt", "version": "1.1.0"},
        "pull_request": PR,
        "head": head,
        "decision": decision,
        "scope": scope,
        "open_findings": open_findings,
    }))
}

/// A 1.0.0 receipt, which declares no scope.
fn receipt_without_scope(head: &str, decision: &str) -> String {
    comment_body(&json!({
        "_schema": {"id": "taskalisk.review_receipt", "version": "1.0.0"},
        "pull_request": PR,
        "head": head,
        "decision": decision,
    }))
}

fn comment(author: &str, body: &str) -> Value {
    json!({"author": author, "body": body})
}

fn check_run(name: &str, status: &str, conclusion: Option<&str>) -> Value {
    json!({"kind": "check_run", "name": name, "status": status, "conclusion": conclusion, "app": 15368})
}

/// A candidate that admission accepts: a full `READY` receipt for its head
/// with every finding adjudicated, by a reviewer with write permission,
/// the required check `test` passed, no thread, no review request.
fn admissible() -> Value {
    json!({
        "head": HEAD,
        "comments": [comment("reviewer", &receipt(HEAD, "READY", "full", 0))],
        "contexts": [check_run("test", "COMPLETED", Some("SUCCESS"))],
    })
}

/// The fake's state: `main` requires `test` and the admission check
/// `merge-admission`; `owner` is an admin and `reviewer` can write.
fn state(gate: &Value) -> Value {
    json!({
        "home": "o/r",
        "issues": {},
        "blocked_by": {},
        "collaborators": {"o/r": {"owner": "admin", "reviewer": "write"}},
        "pull_gate": {PR: gate},
        "pull_gate_rules": {"o/r": {"main": [{
            "type": "required_status_checks",
            "parameters": {"required_status_checks": [
                {"context": "test"}, {"context": "merge-admission"},
            ]},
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
            "taskalisk-admit-{}-{}",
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

    fn admit(&self, args: &[&str]) -> Run {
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
            .arg("admit")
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

    fn assert_only_github_reads(&self) {
        let calls = self.calls();
        assert!(!calls.is_empty(), "the run read GitHub");
        for invocation in calls {
            assert!(
                is_github_read(&invocation),
                "admit made a GitHub call outside the read allow list: {invocation:?}"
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

    fn explain(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.output.status.code(),
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }

    /// The one `taskalisk.merge_admission` result line, every line of the
    /// run validating; the exit status is 0 when admitted and 1 when not.
    fn result(&self) -> Value {
        assert_valid(&self.stdout());
        let results: Vec<Value> = self
            .stdout()
            .into_iter()
            .filter(|l| l["_schema"]["id"] == "taskalisk.merge_admission")
            .collect();
        assert_eq!(results.len(), 1, "{}", self.explain());
        let result = results.into_iter().next().expect("one result");
        let expected = i32::from(result["admitted"] != true);
        assert_eq!(self.status(), expected, "{}", self.explain());
        result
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

/// `admit o/r#5 --head HEAD --check merge-admission` plus `extra`, on
/// `gate`: its result, after checking that it made only GitHub reads.
fn admit(gate: &Value, extra: &[&str]) -> Value {
    let fixture = Fixture::new(&state(gate));
    let mut args = vec![PR, "--head", HEAD, "--check", "merge-admission"];
    args.extend_from_slice(extra);
    let result = fixture.admit(&args).result();
    fixture.assert_only_github_reads();
    result
}

fn refusals(result: &Value) -> Vec<&str> {
    result["refusals"]
        .as_array()
        .unwrap_or_else(|| panic!("refusals: {result}"))
        .iter()
        .map(|r| r.as_str().expect("a refusal code"))
        .collect()
}

/// Golden: a full READY for the exact head, every finding adjudicated and
/// the required checks passed, is admitted, and the result binds the
/// evidence to that head, the roster and the declared scope.
#[test]
fn a_complete_review_of_the_exact_head_is_admitted() {
    let result = admit(&admissible(), &["--require-reviewer", "reviewer"]);
    assert_eq!(result["admitted"], true, "{result}");
    assert!(refusals(&result).is_empty(), "{result}");
    assert_eq!(result["pull_request"], PR, "{result}");
    assert_eq!(result["expected_head"], HEAD, "{result}");
    assert_eq!(result["head"], HEAD, "{result}");
    assert_eq!(result["ci"], "passed", "{result}");
    assert_eq!(result["review"]["status"], "current", "{result}");
    assert_eq!(result["review"]["decision"], "READY", "{result}");
    assert_eq!(result["review"]["scope"], "full", "{result}");
    assert_eq!(result["review"]["open_findings"], 0, "{result}");
    assert_eq!(result["roster"][0]["reviewer"], "reviewer", "{result}");
    assert_eq!(result["roster"][0]["satisfied"], true, "{result}");
    assert_eq!(
        result["ignored_checks"],
        json!(["merge-admission"]),
        "{result}"
    );
}

/// Acceptance 1, PR #161's chronology: CI passed and no review request was
/// open, but the required reviewer's full-candidate review had not arrived
/// for the head (its last receipt was for an earlier head), while another
/// trusted account had said READY. Admission refuses.
#[test]
fn pr_161_chronology_green_ci_and_no_request_with_a_pending_required_review_is_refused() {
    let gate = with(admissible(), |g| {
        g["comments"] = json!([
            comment("reviewer", &receipt(OLD, "READY", "full", 0)),
            comment("owner", &receipt(HEAD, "READY", "full", 0)),
        ]);
        g["review_requests"] = json!(0);
    });
    let result = admit(&gate, &["--require-reviewer", "reviewer"]);
    assert_eq!(result["admitted"], false, "{result}");
    assert_eq!(result["ci"], "passed", "{result}");
    assert_eq!(result["open_review_requests"], 0, "{result}");
    assert_eq!(refusals(&result), ["required_review_pending"], "{result}");
    assert_eq!(result["roster"][0]["status"], "stale", "{result}");
    assert_eq!(result["roster"][0]["satisfied"], false, "{result}");
}

/// Acceptance 1, the same chronology with no receipt at all from the
/// required reviewer.
#[test]
fn a_required_reviewer_with_no_receipt_is_pending() {
    let gate = with(admissible(), |g| {
        g["comments"] = json!([comment("owner", &receipt(HEAD, "READY", "full", 0))]);
    });
    let result = admit(&gate, &["--require-reviewer", "reviewer"]);
    assert_eq!(refusals(&result), ["required_review_pending"], "{result}");
    assert_eq!(result["roster"][0]["status"], "missing", "{result}");
}

/// Acceptance 1: a delta-only READY at the same head refuses admission,
/// with or without a roster.
#[test]
fn a_delta_only_ready_at_the_same_head_is_refused() {
    let gate = with(admissible(), |g| {
        g["comments"] = json!([comment("reviewer", &receipt(HEAD, "READY", "delta", 0))]);
    });
    let result = admit(&gate, &[]);
    assert_eq!(result["admitted"], false, "{result}");
    assert_eq!(refusals(&result), ["review_delta_only"], "{result}");
    assert_eq!(result["review"]["scope"], "delta", "{result}");
    let result = admit(&gate, &["--require-reviewer", "reviewer"]);
    assert_eq!(
        refusals(&result),
        ["review_delta_only", "required_review_pending"],
        "{result}"
    );
}

/// Acceptance 1: a delta READY after a full READY for the same head is the
/// latest decision, so the candidate is not admitted on the older one.
#[test]
fn a_delta_ready_after_a_full_ready_is_refused() {
    let gate = with(admissible(), |g| {
        g["comments"] = json!([
            comment("reviewer", &receipt(HEAD, "READY", "full", 0)),
            comment("reviewer", &receipt(HEAD, "READY", "delta", 0)),
        ]);
    });
    assert_eq!(refusals(&admit(&gate, &[])), ["review_delta_only"]);
}

/// Acceptance 1: a full review with findings not yet adjudicated is
/// refused; the complete new-head review with every finding adjudicated
/// that follows it shows eligibility on readback.
#[test]
fn findings_must_be_adjudicated_before_readback_shows_eligibility() {
    let pending = with(admissible(), |g| {
        g["comments"] = json!([
            comment("reviewer", &receipt(OLD, "READY", "full", 0)),
            comment("reviewer", &receipt(HEAD, "READY", "full", 2)),
        ]);
    });
    let result = admit(&pending, &["--require-reviewer", "reviewer"]);
    assert_eq!(
        refusals(&result),
        ["review_findings_open", "required_review_pending"],
        "{result}"
    );
    assert_eq!(result["review"]["open_findings"], 2, "{result}");
    let adjudicated = with(pending, |g| {
        g["comments"]
            .as_array_mut()
            .expect("comments")
            .push(comment("reviewer", &receipt(HEAD, "READY", "full", 0)));
    });
    let result = admit(&adjudicated, &["--require-reviewer", "reviewer"]);
    assert_eq!(result["admitted"], true, "{result}");
}

/// Acceptance 1: a head that changes after the evidence was collected is
/// refused: the evidence then belongs to no candidate.
#[test]
fn a_head_that_changes_after_evidence_collection_is_refused() {
    let gate = with(admissible(), |g| g["moved_head"] = json!(OLD));
    let result = admit(&gate, &[]);
    assert_eq!(result["admitted"], false, "{result}");
    assert_eq!(refusals(&result), ["head_moved"], "{result}");
    assert_eq!(result["head_now"], OLD, "{result}");
}

/// The check is published on `--head`; a pull request whose head is
/// already another commit is refused, whatever its evidence.
#[test]
fn evidence_for_a_head_other_than_the_expected_one_is_refused() {
    let fixture = Fixture::new(&state(&admissible()));
    let run = fixture.admit(&[PR, "--head", OLD, "--check", "merge-admission"]);
    let result = run.result();
    assert_eq!(refusals(&result), ["head_mismatch"], "{result}");
    assert_eq!(result["expected_head"], OLD, "{result}");
    assert_eq!(result["head"], HEAD, "{result}");
    fixture.assert_only_github_reads();
}

/// A 1.0.0 receipt declares no scope, so it never admits a candidate.
#[test]
fn a_receipt_that_declares_no_scope_is_refused() {
    let gate = with(admissible(), |g| {
        g["comments"] = json!([comment("reviewer", &receipt_without_scope(HEAD, "READY"))]);
    });
    let result = admit(&gate, &[]);
    assert_eq!(refusals(&result), ["review_scope_undeclared"], "{result}");
    assert_eq!(result["review"]["scope"], Value::Null, "{result}");
}

/// A change to the fake pull request.
type Change = Box<dyn Fn(&mut Value)>;

/// Every other gate input that is short refuses, each with its own code.
#[test]
fn each_short_gate_input_has_its_refusal() {
    let cases: [(&str, Change); 8] = [
        (
            "review_not_current",
            Box::new(|g| {
                g["comments"] = json!([comment("reviewer", &receipt(OLD, "READY", "full", 0))]);
            }),
        ),
        (
            "review_not_ready",
            Box::new(|g| {
                g["comments"] = json!([comment(
                    "reviewer",
                    &receipt(HEAD, "CHANGES_REQUIRED", "full", 0)
                )]);
            }),
        ),
        (
            "ci_not_passed",
            Box::new(|g| {
                g["contexts"] = json!([check_run("test", "IN_PROGRESS", None)]);
            }),
        ),
        (
            "ci_untrusted",
            Box::new(|g| g["cross_repository"] = json!(true)),
        ),
        ("draft", Box::new(|g| g["draft"] = json!(true))),
        ("not_open", Box::new(|g| g["state"] = json!("CLOSED"))),
        (
            "unresolved_threads",
            Box::new(|g| g["threads"] = json!([false])),
        ),
        (
            "open_review_requests",
            Box::new(|g| g["review_requests"] = json!(1)),
        ),
    ];
    for (code, change) in cases {
        let gate = with(admissible(), |g| change(g));
        let result = admit(&gate, &[]);
        assert_eq!(result["admitted"], false, "{code}: {result}");
        assert!(refusals(&result).contains(&code), "{code}: {result}");
    }
}

/// The admission check is itself required and still running while it
/// reads: named with `--check`, its own runs do not count toward `ci`.
/// Without `--check` it would refuse itself as pending.
#[test]
fn the_admission_check_does_not_gate_itself() {
    let gate = with(admissible(), |g| {
        g["contexts"]
            .as_array_mut()
            .expect("contexts")
            .push(check_run("merge-admission", "IN_PROGRESS", None));
    });
    assert_eq!(admit(&gate, &[])["admitted"], true);
    let fixture = Fixture::new(&state(&gate));
    let result = fixture.admit(&[PR, "--head", HEAD]).result();
    assert_eq!(refusals(&result), ["ci_not_passed"], "{result}");
}

/// A required reviewer counts only with a receipt of their own: another
/// account's receipt never stands in, and an untrusted roster member's
/// receipt never counts.
#[test]
fn a_roster_member_without_write_permission_never_satisfies_the_roster() {
    let gate = with(admissible(), |g| {
        g["comments"] = json!([
            comment("outsider", &receipt(HEAD, "READY", "full", 0)),
            comment("reviewer", &receipt(HEAD, "READY", "full", 0)),
        ]);
    });
    let result = admit(&gate, &["--require-reviewer", "outsider"]);
    assert_eq!(refusals(&result), ["required_review_pending"], "{result}");
    assert_eq!(result["roster"][0]["status"], "missing", "{result}");
}

/// The expected head is required and must be a full lowercase SHA: an
/// abbreviated or uppercase one could name a commit the check is not on.
#[test]
fn a_missing_or_short_head_is_a_usage_error() {
    let fixture = Fixture::new(&state(&admissible()));
    for args in [
        vec![PR],
        vec![PR, "--head", "1111111"],
        vec![PR, "--head", &"A".repeat(40)],
    ] {
        let run = fixture.admit(&args);
        assert_eq!(run.status(), 3, "{args:?}: {}", run.explain());
        let failure = lines(&run.output.stderr)
            .into_iter()
            .find(|l| l["event"] == "startup.failed")
            .unwrap_or_else(|| panic!("a startup failure: {}", run.explain()));
        assert!(
            failure["problem"]
                .as_str()
                .is_some_and(|p| p.contains("--head")),
            "{failure}"
        );
    }
    assert!(fixture.calls().is_empty(), "{:?}", fixture.calls());
}

/// `--help` declares the admission result and both receipt versions.
#[test]
fn help_declares_the_admission_result_and_the_receipt_schemas() {
    let fixture = Fixture::new(&state(&admissible()));
    let run = fixture.admit(&["--help"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    assert_valid(&lines);
    let command = lines
        .iter()
        .find(|l| l["event"] == "command")
        .expect("a command line");
    assert_eq!(command["name"], "admit", "{command}");
    let described: Vec<(&Value, &Value)> = lines
        .iter()
        .filter(|l| l["event"] == "schema")
        .map(|l| (&l["id"], &l["version"]))
        .collect();
    for (id, version) in [
        ("taskalisk.merge_admission", "1.0.0"),
        ("taskalisk.review_receipt", "1.0.0"),
        ("taskalisk.review_receipt", "1.1.0"),
    ] {
        assert!(
            described.iter().any(|(i, v)| *i == id && *v == version),
            "{id} {version}: {described:?}"
        );
    }
    assert!(fixture.calls().is_empty(), "{:?}", fixture.calls());
}

/// With `--human` the result says whether the head was admitted and why not.
#[test]
fn the_human_rendering_names_the_refusals() {
    let gate = with(admissible(), |g| g["draft"] = json!(true));
    let fixture = Fixture::new(&state(&gate));
    let run = fixture.admit(&[PR, "--head", HEAD, "--check", "merge-admission", "--human"]);
    assert_eq!(run.status(), 1, "{}", run.explain());
    let text = String::from_utf8_lossy(&run.output.stdout).into_owned();
    assert!(
        text.contains(&format!("Merge admission of {PR} at {HEAD}: refused")),
        "{text}"
    );
    assert!(text.contains("draft"), "{text}");
}

/// The skill's result lines for `admit OWNER/REPO#N --head SHA`: one
/// `taskalisk.merge_admission`. It refuses, exit 1, with every reason in
/// `refusals`, unless the latest trusted receipt for the head is a 1.1.0
/// `READY` with scope `full` and `open_findings: 0`, each
/// `--require-reviewer` has such a receipt, `ci` passed (without the checks
/// named with `--check`) on a trusted head, no thread or review request is
/// open, and the head is `--head` and did not move; it writes nothing to
/// GitHub. (`admit` asserts the exit status from `admitted` and that every
/// call was a read.)
#[test]
fn skill_claim_admit_lines() {
    let fixture = Fixture::new(&state(&admissible()));
    let run = fixture.admit(&[PR, "--head", HEAD, "--check", "merge-admission"]);
    let result = run.result();
    let results: Vec<String> = run
        .stdout()
        .iter()
        .filter_map(|l| l["_schema"]["id"].as_str().map(str::to_owned))
        .filter(|id| id.starts_with("taskalisk."))
        .collect();
    assert_eq!(results, ["taskalisk.merge_admission"], "{}", run.explain());
    assert_eq!(result["admitted"], true, "{result}");
    fixture.assert_only_github_reads();

    for (gate, extra, expected) in short_admissions() {
        let result = admit(&gate, &extra);
        assert_eq!(result["admitted"], false, "{expected:?}: {result}");
        let refused = refusals(&result);
        for code in &expected {
            assert!(refused.contains(code), "{code}: {result}");
        }
    }

    // A check named with `--check` does not count toward `ci`.
    let gate = with(admissible(), |g| {
        g["contexts"]
            .as_array_mut()
            .expect("contexts")
            .push(check_run("merge-admission", "IN_PROGRESS", None));
    });
    assert_eq!(admit(&gate, &[])["admitted"], true);

    // The head must be `--head`.
    let fixture = Fixture::new(&state(&admissible()));
    let result = fixture
        .admit(&[PR, "--head", OLD, "--check", "merge-admission"])
        .result();
    assert_eq!(refusals(&result), ["head_mismatch"], "{result}");
    fixture.assert_only_github_reads();
}

/// Candidates admission refuses, each with the extra arguments and the
/// refusals it must list.
fn short_admissions() -> Vec<(Value, Vec<&'static str>, Vec<&'static str>)> {
    let full = |head, decision, findings| receipt(head, decision, "full", findings);
    vec![
        // Every reason at once, not only the first.
        (
            with(admissible(), |g| {
                g["comments"] = json!([comment("reviewer", &receipt(HEAD, "READY", "delta", 0))]);
                g["threads"] = json!([false]);
                g["review_requests"] = json!(1);
            }),
            vec!["--require-reviewer", "reviewer"],
            vec![
                "review_delta_only",
                "required_review_pending",
                "unresolved_threads",
                "open_review_requests",
            ],
        ),
        (
            with(admissible(), |g| {
                g["comments"] = json!([comment("reviewer", &receipt_without_scope(HEAD, "READY"))]);
            }),
            vec![],
            vec!["review_scope_undeclared"],
        ),
        (
            with(admissible(), |g| {
                g["comments"] = json!([comment("reviewer", &full(HEAD, "READY", 1))]);
            }),
            vec![],
            vec!["review_findings_open"],
        ),
        (
            with(admissible(), |g| {
                g["comments"] = json!([comment("reviewer", &full(HEAD, "CHANGES_REQUIRED", 0))]);
            }),
            vec![],
            vec!["review_not_ready"],
        ),
        // The latest receipt for the head decides.
        (
            with(admissible(), |g| {
                g["comments"] = json!([
                    comment("reviewer", &full(HEAD, "READY", 0)),
                    comment("reviewer", &full(HEAD, "BLOCKED", 0)),
                ]);
            }),
            vec![],
            vec!["review_not_ready"],
        ),
        // A stranger's receipt is not trusted.
        (
            with(admissible(), |g| {
                g["comments"] = json!([comment("stranger", &full(HEAD, "READY", 0))]);
            }),
            vec![],
            vec!["review_not_current"],
        ),
        (
            with(admissible(), |g| {
                g["contexts"] = json!([check_run("test", "IN_PROGRESS", None)]);
            }),
            vec![],
            vec!["ci_not_passed"],
        ),
        (
            with(admissible(), |g| g["cross_repository"] = json!(true)),
            vec![],
            vec!["ci_untrusted"],
        ),
        (
            with(admissible(), |g| g["moved_head"] = json!(OLD)),
            vec![],
            vec!["head_moved"],
        ),
    ]
}
