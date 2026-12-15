//! Opt-in Axio shadow observation export and non-blocking shadow evaluation
//! for `taskalisk admit` (flyingrobots/axio#49).
//!
//! Verifies that:
//! - Shadow export is strictly opt-in (`TASKALISK_AXIO_SHADOW_DIR` unset = zero
//!   extra I/O and zero subprocess calls).
//! - When opted in, `taskalisk admit` exports a deterministic `axio.merge.input/1`
//!   observation bundle (including `base_sha` and `potentialMergeCommit.oid`
//!   integration coordinates, `exception_allowed: false`, and
//!   `trusted_grant_issuers: []`) into isolated per-invocation artifact stems
//!   and writes a shadow audit record with `authorizes_merge: false` and
//!   `authoritative_eligible == legacy.eligible`.
//! - Legacy admission authority, exit codes, wall-clock bounds, and stdout/stderr
//!   contracts are preserved under every shadow outcome: missing `axio`,
//!   agreement, disagreement in either direction, structured `axio.merge.error/1`
//!   on `stderr` (exit `2`), CLI/I/O failures (exit `3`/`4`), malformed receipt,
//!   subject/policy/completeness mismatches, and descendant-pipe timeouts.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

mod fixture_executable;
mod github_reads;
use github_reads::is_github_read;

static NEXT: AtomicUsize = AtomicUsize::new(0);

const HEAD: &str = "1111111111111111111111111111111111111111";
const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INTEGRATION: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const INTEGRATION_ALT: &str = "cccccccccccccccccccccccccccccccccccccccc";
const PR: &str = "o/r#5";
const SHADOW_POLICY_ID: &str = "taskalisk.admit.shadow/1";

const POLICY_DIGEST: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const MANIFEST_DIGEST: &str = "2222222222222222222222222222222222222222222222222222222222222222";
const INPUT_DIGEST: &str = "3333333333333333333333333333333333333333333333333333333333333333";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn comment_body(object: &Value) -> String {
    format!("<!-- taskalisk.review_receipt -->\n```json\n{object}\n```\n\nBaker Street reviewed.")
}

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

fn valid_axio_receipt(
    subject_id: &str,
    policy_id: &str,
    ordinary_eligibility: bool,
    effective_eligibility: bool,
) -> String {
    json!({
        "schema": "axio.merge.receipt/1",
        "profile": "merge/1",
        "evaluator_semantics": "axio.merge.eval/1",
        "result_kind": "receipt",
        "subject_id": subject_id,
        "policy_id": policy_id,
        "policy_digest": POLICY_DIGEST,
        "evidence_manifest_digest": MANIFEST_DIGEST,
        "evaluation_input_digest": INPUT_DIGEST,
        "ordinary_eligibility": ordinary_eligibility,
        "effective_eligibility": effective_eligibility,
        "obligations": [],
        "exception": null,
    })
    .to_string()
}

fn expected_subject_id(integration: &str) -> String {
    format!("taskalisk:{PR}@{HEAD}:{integration}")
}

fn comment(author: &str, body: &str) -> Value {
    json!({"author": author, "body": body})
}

fn check_run(name: &str, status: &str, conclusion: Option<&str>) -> Value {
    json!({"kind": "check_run", "name": name, "status": status, "conclusion": conclusion, "app": 15368})
}

fn admissible_with_coords() -> Value {
    json!({
        "state": "OPEN",
        "head": HEAD,
        "base": "main",
        "base_sha": BASE,
        "potential_merge_sha": INTEGRATION,
        "merge_commit_sha": null,
        "comments": [comment("reviewer", &receipt(HEAD, "READY", "full", 0))],
        "contexts": [check_run("test", "COMPLETED", Some("SUCCESS"))],
    })
}

fn state(gate: &Value) -> Value {
    json!({
        "home": "o/r",
        "issues": {},
        "blocked_by": {},
        "collaborators": {
            "o/r": {
                "owner": "admin",
                "reviewer": "write",
                "second_reviewer": "write",
            }
        },
        "pull_gate": {PR: gate},
        "pull_gate_rules": {"o/r": {"main": [{
            "type": "required_status_checks",
            "parameters": {"required_status_checks": [
                {"context": "test"}, {"context": "merge-admission"},
            ]},
        }]}},
    })
}

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(state: &Value) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-axio-shadow-{}-{}",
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

    fn update_state(&self, state: &Value) {
        fs::write(self.dir.join("state.json"), state.to_string()).expect("updated state");
    }

    fn write_fake_axio(&self, name: &str, body: &str) -> PathBuf {
        let path = self.dir.join("bin").join(name);
        fixture_executable::write(&path, format!("#!/bin/sh\n{body}\n"), 0o755);
        path
    }

    fn admit(&self, args: &[&str], extra_env: &[(&str, &str)]) -> Output {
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
            .env_remove("TASKALISK_AXIO_SHADOW_DIR")
            .env_remove("TASKALISK_AXIO_BIN")
            .env_remove("TASKALISK_AXIO_TIMEOUT_MS")
            .stdin(Stdio::null());
        for name in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ] {
            command.env_remove(name);
        }
        for (key, value) in extra_env {
            command.env(key, value);
        }
        command
            .arg("admit")
            .args(args)
            .output()
            .expect("the binary runs")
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

fn result_line(output: &Output) -> Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["event"] == "merge_admission")
        .expect("a merge_admission result line")
}

fn read_matching_files(dir: &Path, suffix: &str) -> Vec<(PathBuf, String)> {
    let mut matches: Vec<PathBuf> = fs::read_dir(dir)
        .expect("shadow dir readable")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(suffix))
        })
        .collect();
    matches.sort();
    matches
        .into_iter()
        .map(|path| {
            let contents = fs::read_to_string(&path).expect("shadow file readable");
            (path, contents)
        })
        .collect()
}

fn read_single_file(dir: &Path, suffix: &str) -> (PathBuf, String) {
    let matches = read_matching_files(dir, suffix);
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one *{suffix} file in {}, found {:?}",
        dir.display(),
        matches.iter().map(|(p, _)| p).collect::<Vec<_>>()
    );
    matches.into_iter().next().expect("one match")
}

#[test]
fn shadow_off_by_default_performs_no_shadow_io() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let output = fixture.admit(&[PR, "--head", HEAD, "--check", "merge-admission"], &[]);
    assert_eq!(output.status.code(), Some(0));
    let line = result_line(&output);
    assert_eq!(line["admitted"], true);
    fixture.assert_only_github_reads();
    assert!(!fixture.dir.join("shadow").exists());
}

#[test]
fn shadow_export_writes_deterministic_axio_bundle_without_axio_installed() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow");
    let shadow_str = shadow_dir.to_string_lossy().into_owned();
    let missing_bin = fixture.dir.join("bin/does-not-exist-axio");
    let missing_str = missing_bin.to_string_lossy().into_owned();

    let first = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_str),
            ("TASKALISK_AXIO_BIN", &missing_str),
        ],
    );
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(result_line(&first)["admitted"], true);
    fixture.assert_only_github_reads();

    let (bundle_path_1, bundle_text_1) = read_single_file(&shadow_dir, ".axio-input.json");
    let bundle: Value = serde_json::from_str(&bundle_text_1).expect("valid bundle JSON");
    assert_eq!(bundle["schema"], "axio.merge.input/1");
    assert_eq!(bundle["subject"]["repository"], "o/r");
    assert_eq!(bundle["subject"]["pull_request"], 5);
    assert_eq!(bundle["subject"]["target"], "main");
    assert_eq!(bundle["subject"]["base"], BASE);
    assert_eq!(bundle["subject"]["head"], HEAD);
    assert_eq!(bundle["subject"]["integration"], INTEGRATION);
    assert_eq!(bundle["policy"]["exception_allowed"], false);
    assert_eq!(bundle["context"]["trusted_grant_issuers"], json!([]));
    assert!(bundle["grant"].is_null());

    let observations = bundle["observations"]
        .as_array()
        .expect("observations array");
    assert!(observations.iter().any(|o| o["obligation"] == "ci"));
    assert!(observations.iter().any(|o| o["obligation"] == "review"));
    assert!(
        observations
            .iter()
            .any(|o| o["obligation"] == "conversations_resolved")
    );

    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("valid audit JSON");
    assert_eq!(audit["authorizes_merge"], false);
    assert_eq!(audit["authoritative_eligible"], true);
    assert_eq!(audit["legacy"]["eligible"], true);
    assert_eq!(audit["legacy"]["refusals"], json!([]));
    assert_eq!(audit["base_sha"], BASE);
    assert_eq!(audit["integration_sha"], INTEGRATION);
    assert_eq!(audit["classification"], "axio_unavailable");
    assert_eq!(
        audit["axio_bundle_file"].as_str(),
        bundle_path_1.file_name().and_then(|n| n.to_str())
    );

    // Re-running into the same shadow dir preserves both runs' files with byte-identical bundle content.
    let second = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_str),
            ("TASKALISK_AXIO_BIN", &missing_str),
        ],
    );
    assert_eq!(second.status.code(), Some(0));
    let bundles = read_matching_files(&shadow_dir, ".axio-input.json");
    assert_eq!(
        bundles.len(),
        2,
        "both runs must retain separate bundle files"
    );
    assert_eq!(bundles[0].1, bundles[1].1);
}

#[test]
fn shadow_outcomes_never_alter_legacy_admission_authority() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let subject = expected_subject_id(INTEGRATION);

    // 1. Agreement (both eligible)
    let agree_dir = fixture.dir.join("shadow-agree");
    let agree_receipt = valid_axio_receipt(&subject, SHADOW_POLICY_ID, true, true);
    let agree_bin = fixture.write_fake_axio(
        "axio-agree",
        &format!("printf '%s\\n' '{agree_receipt}'\nexit 0"),
    );
    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &agree_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &agree_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&agree_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "agreement");
    assert_eq!(audit["authoritative_eligible"], true);
    assert_eq!(audit["axio_eligible"], true);
    assert_eq!(audit["authorizes_merge"], false);

    // 2. Disagreement (legacy eligible, axio ineligible)
    let disagree_dir = fixture.dir.join("shadow-disagree");
    let disagree_receipt = valid_axio_receipt(&subject, SHADOW_POLICY_ID, false, false);
    let disagree_bin = fixture.write_fake_axio(
        "axio-disagree",
        &format!("printf '%s\\n' '{disagree_receipt}'\nexit 1"),
    );
    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &disagree_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &disagree_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(result_line(&out)["admitted"], true);
    let (_, audit_text) = read_single_file(&disagree_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "disagreement");
    assert_eq!(audit["authoritative_eligible"], true);
    assert_eq!(audit["axio_eligible"], false);
    assert_eq!(audit["authorizes_merge"], false);

    // 3. Evaluation error emitted on stderr with exit 2 (ADR 0001 Decision 8)
    let error_dir = fixture.dir.join("shadow-error");
    let error_bin = fixture.write_fake_axio(
        "axio-error",
        r#"printf '%s\n' '{"schema":"axio.merge.error/1","evaluator_semantics":"axio.merge.eval/1","result_kind":"evaluation_error","subject_id":null,"policy_id":null,"error_category":"invalid-input","reason":"test.error"}' >&2
exit 2"#,
    );
    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &error_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &error_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty(), "shadow stderr must never leak");
    let (_, audit_text) = read_single_file(&error_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_evaluation_error");
    assert_eq!(audit["authoritative_eligible"], true);
    assert_eq!(audit["authorizes_merge"], false);

    // 4. Malformed receipt
    let malformed_dir = fixture.dir.join("shadow-malformed");
    let malformed_bin = fixture.write_fake_axio("axio-malformed", "echo 'not-json'\nexit 0");
    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            (
                "TASKALISK_AXIO_SHADOW_DIR",
                &malformed_dir.to_string_lossy(),
            ),
            ("TASKALISK_AXIO_BIN", &malformed_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&malformed_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_malformed_receipt");
    assert_eq!(audit["authoritative_eligible"], true);
    assert_eq!(audit["authorizes_merge"], false);

    // 5. Timeout
    let timeout_dir = fixture.dir.join("shadow-timeout");
    let timeout_bin = fixture.write_fake_axio("axio-timeout", "sleep 5");
    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &timeout_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &timeout_bin.to_string_lossy()),
            ("TASKALISK_AXIO_TIMEOUT_MS", "100"),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&timeout_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_unavailable");
    assert_eq!(audit["authoritative_eligible"], true);
    assert_eq!(audit["authorizes_merge"], false);
}

#[test]
fn shadow_reverse_disagreement_preserves_legacy_refusal() {
    let mut gate = admissible_with_coords();
    gate["threads"] = json!([false]); // unresolved thread -> legacy refuses
    let fixture = Fixture::new(&state(&gate));
    let shadow_dir = fixture.dir.join("shadow-refused");
    let agree_receipt = valid_axio_receipt(
        &expected_subject_id(INTEGRATION),
        SHADOW_POLICY_ID,
        true,
        true,
    );
    let agree_bin = fixture.write_fake_axio(
        "axio-yes",
        &format!("printf '%s\\n' '{agree_receipt}'\nexit 0"),
    );
    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &agree_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(result_line(&out)["admitted"], false);
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "disagreement");
    assert_eq!(audit["authoritative_eligible"], false);
    assert_eq!(audit["axio_eligible"], true);
    assert_eq!(audit["authorizes_merge"], false);
}

#[test]
fn shadow_missing_coordinates_marks_incomplete_and_cross_repo_namespaces_ci() {
    let gate = json!({
        "head": HEAD,
        "base": "main",
        "cross_repository": true,
        "comments": [comment("reviewer", &receipt(HEAD, "READY", "full", 0))],
        "contexts": [check_run("test", "COMPLETED", Some("SUCCESS"))],
    });
    let fixture = Fixture::new(&state(&gate));
    let shadow_dir = fixture.dir.join("shadow-incomplete");
    let missing_bin = fixture.dir.join("bin/does-not-exist-axio");

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &missing_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let (_, bundle_text) = read_single_file(&shadow_dir, ".axio-input.json");
    let bundle: Value = serde_json::from_str(&bundle_text).expect("bundle JSON");
    let observations = bundle["observations"]
        .as_array()
        .expect("observations array");
    for obs in observations {
        assert_eq!(
            obs["collection"], "incomplete",
            "missing base_sha/integration_sha must mark observations incomplete"
        );
    }
    let ci_obs = observations
        .iter()
        .find(|o| o["obligation"] == "ci")
        .expect("ci observation");
    assert!(
        ci_obs["producer"]
            .as_str()
            .is_some_and(|p| p.starts_with("untrusted-cross-repo:")),
        "cross-repo CI producer must be namespaced untrusted: {ci_obs}"
    );
}

#[test]
fn shadow_timeout_bounds_descendant_holding_stdout_and_stderr_pipes() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-descendant-timeout");
    let started_file = fixture.dir.join("descendant-started");
    // Spawn a background child that keeps both stdout and stderr open for 3s,
    // write a witness file proving the descendant launched, and sleep past the
    // 100ms timeout.
    let descendant_bin = fixture.write_fake_axio(
        "axio-descendant-timeout",
        &format!(
            "if [ \"${{1:-}}\" = \"--warmup\" ]; then exit 0; fi\n\
             /bin/sleep 3 &\n\
             : > '{}'\n\
             exec /bin/sleep 3",
            started_file.display()
        ),
    );
    assert!(
        Command::new(&descendant_bin)
            .arg("--warmup")
            .status()
            .expect("warmup runs")
            .success()
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &descendant_bin.to_string_lossy()),
            ("TASKALISK_AXIO_TIMEOUT_MS", "100"),
        ],
    );
    assert!(
        started_file.is_file(),
        "fake axio must have spawned its background descendant before timing out"
    );
    let post_spawn_elapsed = fs::metadata(&started_file)
        .expect("started metadata")
        .modified()
        .expect("started mtime")
        .elapsed()
        .unwrap_or_default();

    assert_eq!(out.status.code(), Some(0));
    assert!(
        post_spawn_elapsed < Duration::from_millis(750),
        "descendant holding stdout/stderr stalled admit for {post_spawn_elapsed:?} after spawn (expected < 750ms)"
    );
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_unavailable");
    assert!(
        audit["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("timed out")),
        "expected timed out detail, got {:?}",
        audit["detail"]
    );
}

#[test]
fn shadow_timeout_bounds_normal_exit_when_descendant_keeps_pipe_open() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-exit-open-pipe");
    let started_file = fixture.dir.join("open-pipe-started");
    // Direct child exits 0 immediately after spawning a background descendant
    // that keeps stdout and stderr open for 3s.
    let open_pipe_bin = fixture.write_fake_axio(
        "axio-exit-open-pipe",
        &format!(
            "if [ \"${{1:-}}\" = \"--warmup\" ]; then exit 0; fi\n\
             /bin/sleep 3 &\n\
             : > '{}'\n\
             exit 0",
            started_file.display(),
        ),
    );
    assert!(
        Command::new(&open_pipe_bin)
            .arg("--warmup")
            .status()
            .expect("warmup runs")
            .success()
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &open_pipe_bin.to_string_lossy()),
            ("TASKALISK_AXIO_TIMEOUT_MS", "100"),
        ],
    );
    assert!(
        started_file.is_file(),
        "detached grandchild must have started and held stdout/stderr before direct child exited"
    );
    let post_spawn_elapsed = fs::metadata(&started_file)
        .expect("started metadata")
        .modified()
        .expect("started mtime")
        .elapsed()
        .unwrap_or_default();

    assert_eq!(out.status.code(), Some(0));
    assert!(
        post_spawn_elapsed < Duration::from_millis(750),
        "open pipe after child exit stalled admit for {post_spawn_elapsed:?} after spawn (expected < 750ms)"
    );
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_unavailable");
    assert!(
        audit["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("timed out")),
        "expected timed out detail, got {:?}",
        audit["detail"]
    );
}

#[test]
fn repeated_shadow_runs_for_same_pr_and_head_isolate_artifacts_per_invocation() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-isolated");
    let missing_bin = fixture.dir.join("bin/does-not-exist-axio");

    let first = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &missing_bin.to_string_lossy()),
        ],
    );
    assert_eq!(first.status.code(), Some(0));

    let mut second_gate = admissible_with_coords();
    second_gate["potential_merge_sha"] = json!(INTEGRATION_ALT);
    second_gate["contexts"] = json!([check_run("test", "COMPLETED", Some("FAILURE"))]);
    fixture.update_state(&state(&second_gate));

    let second = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &missing_bin.to_string_lossy()),
        ],
    );
    assert_eq!(second.status.code(), Some(1));

    let bundles = read_matching_files(&shadow_dir, ".axio-input.json");
    let audits = read_matching_files(&shadow_dir, ".shadow-audit.json");
    assert_eq!(bundles.len(), 2, "expected 2 distinct bundle files");
    assert_eq!(audits.len(), 2, "expected 2 distinct audit files");

    let parsed_audits: Vec<Value> = audits
        .iter()
        .map(|(_, text)| serde_json::from_str(text).expect("audit JSON"))
        .collect();
    assert_ne!(
        parsed_audits[0]["axio_bundle_file"],
        parsed_audits[1]["axio_bundle_file"]
    );

    let mut seen_integrations = Vec::new();
    let mut seen_eligibilities = Vec::new();
    for audit in &parsed_audits {
        let bundle_file = audit["axio_bundle_file"]
            .as_str()
            .expect("axio_bundle_file string");
        let bundle_path = shadow_dir.join(bundle_file);
        assert!(
            bundle_path.is_file(),
            "referenced bundle {bundle_file} must exist"
        );
        let bundle: Value =
            serde_json::from_str(&fs::read_to_string(&bundle_path).expect("bundle readable"))
                .expect("bundle JSON");
        assert_eq!(bundle["subject"]["integration"], audit["integration_sha"]);
        seen_integrations.push(
            bundle["subject"]["integration"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        );
        seen_eligibilities.push(audit["authoritative_eligible"].as_bool().unwrap_or(false));
    }
    seen_integrations.sort();
    seen_eligibilities.sort_unstable();
    assert_eq!(
        seen_integrations,
        vec![INTEGRATION.to_owned(), INTEGRATION_ALT.to_owned()]
    );
    assert_eq!(seen_eligibilities, vec![false, true]);
}

#[test]
fn shadow_decodes_structured_evaluation_error_from_stderr_on_exit_2() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-stderr-eval-error");
    let error_bin = fixture.write_fake_axio(
        "axio-stderr-error",
        r#"printf '%s\n' '{"schema":"axio.merge.error/1","evaluator_semantics":"axio.merge.eval/1","result_kind":"evaluation_error","subject_id":null,"policy_id":null,"error_category":"unsupported-semantics","reason":"policy.unsupported_obligation"}' >&2
exit 2"#,
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &error_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stderr, b"");
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_evaluation_error");
    assert_eq!(
        audit["detail"],
        "unsupported-semantics: policy.unsupported_obligation"
    );
}

#[test]
fn shadow_rejects_exit_code_contradicting_effective_eligibility() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-exit-contradiction");
    // Exit 0 requires effective_eligibility == true; emitting false with exit 0 is malformed.
    let bad_receipt = valid_axio_receipt(
        &expected_subject_id(INTEGRATION),
        SHADOW_POLICY_ID,
        false,
        false,
    );
    let bad_bin = fixture.write_fake_axio(
        "axio-exit-contradiction",
        &format!("printf '%s\\n' '{bad_receipt}'\nexit 0"),
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &bad_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_malformed_receipt");
}

#[test]
fn shadow_classifies_cli_usage_and_io_exit_codes_as_unavailable() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-exit-usage");
    let usage_bin = fixture.write_fake_axio(
        "axio-exit-usage",
        "printf '%s\\n' '{\"code\":\"cli.usage\",\"message\":\"unknown flag\"}' >&2\nexit 3",
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &usage_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stderr, b"");
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_unavailable");
    assert!(
        audit["detail"]
            .as_str()
            .is_some_and(|d| d.contains('3') && d.contains("unknown flag")),
        "expected exit 3 summary in detail, got {:?}",
        audit["detail"]
    );
}

#[test]
fn shadow_classifies_non_taskalisk_receipt_subject_as_subject_mismatch() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-foreign-subject");
    let foreign_receipt = valid_axio_receipt(
        &format!("github:{PR}@{HEAD}:{INTEGRATION}"),
        SHADOW_POLICY_ID,
        true,
        true,
    );
    let foreign_bin = fixture.write_fake_axio(
        "axio-foreign-subject",
        &format!("printf '%s\\n' '{foreign_receipt}'\nexit 0"),
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &foreign_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "subject_mismatch");
}

#[test]
fn shadow_classifies_changed_integration_sha_on_same_head_as_subject_mismatch() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-integration-mismatch");
    let stale_integration_receipt = valid_axio_receipt(
        &expected_subject_id(INTEGRATION_ALT),
        SHADOW_POLICY_ID,
        true,
        true,
    );
    let stale_bin = fixture.write_fake_axio(
        "axio-stale-integration",
        &format!("printf '%s\\n' '{stale_integration_receipt}'\nexit 0"),
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &stale_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "subject_mismatch");
}

#[test]
fn shadow_classifies_mismatched_policy_id_as_policy_difference() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-policy-diff");
    let wrong_policy_receipt = valid_axio_receipt(
        &expected_subject_id(INTEGRATION),
        "other.policy/1",
        true,
        true,
    );
    let wrong_policy_bin = fixture.write_fake_axio(
        "axio-wrong-policy",
        &format!("printf '%s\\n' '{wrong_policy_receipt}'\nexit 0"),
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &wrong_policy_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "policy_difference");
}

#[test]
fn shadow_classifies_incomplete_collection_receipt_as_incomplete_or_incomparable() {
    // Missing base_sha and potential_merge_sha -> collection_complete == false.
    let gate = json!({
        "state": "OPEN",
        "head": HEAD,
        "base": "main",
        "comments": [comment("reviewer", &receipt(HEAD, "READY", "full", 0))],
        "contexts": [check_run("test", "COMPLETED", Some("SUCCESS"))],
    });
    let fixture = Fixture::new(&state(&gate));
    let shadow_dir = fixture.dir.join("shadow-incomplete-receipt");
    let incomplete_receipt = valid_axio_receipt(
        &expected_subject_id("unknown"),
        SHADOW_POLICY_ID,
        false,
        false,
    );
    let axio_bin = fixture.write_fake_axio(
        "axio-incomplete-receipt",
        &format!("printf '%s\\n' '{incomplete_receipt}'\nexit 1"),
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &axio_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["collection_complete"], false);
    assert_eq!(audit["classification"], "incomplete_or_incomparable");
}

#[test]
fn shadow_rejects_receipt_missing_v1_digests_or_exception_field() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));
    let shadow_dir = fixture.dir.join("shadow-missing-v1-fields");
    let legacy_shape = json!({
        "schema": "axio.merge.receipt/1",
        "profile": "merge/1",
        "evaluator_semantics": "axio.merge.eval/1",
        "result_kind": "receipt",
        "subject_id": expected_subject_id(INTEGRATION),
        "policy_id": SHADOW_POLICY_ID,
        "ordinary_eligibility": true,
        "effective_eligibility": true,
    })
    .to_string();
    let bad_bin = fixture.write_fake_axio(
        "axio-missing-v1-fields",
        &format!("printf '%s\\n' '{legacy_shape}'\nexit 0"),
    );

    let out = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &bad_bin.to_string_lossy()),
        ],
    );
    assert_eq!(out.status.code(), Some(0));
    let (_, audit_text) = read_single_file(&shadow_dir, ".shadow-audit.json");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit JSON");
    assert_eq!(audit["classification"], "axio_malformed_receipt");
}

#[test]
fn shadow_bundle_models_excluded_self_check_optional_checks_and_required_reviewers() {
    let mut gate = admissible_with_coords();
    // Add the in-progress self-check (`merge-admission`, excluded via `--check`)
    // and an optional non-required check (`optional-preview`, not in `pull_gate_rules`).
    gate["contexts"] = json!([
        check_run("test", "COMPLETED", Some("SUCCESS")),
        check_run("merge-admission", "IN_PROGRESS", None),
        check_run("optional-preview", "IN_PROGRESS", None),
    ]);
    let fixture = Fixture::new(&state(&gate));
    let shadow_dir = fixture.dir.join("shadow-roster-and-checks");
    let missing_bin = fixture.dir.join("bin/does-not-exist-axio");

    // Require both `reviewer` (who posted READY full 0 on HEAD) and `second_reviewer` (missing).
    let out = fixture.admit(
        &[
            PR,
            "--head",
            HEAD,
            "--check",
            "merge-admission",
            "--require-reviewer",
            "reviewer",
            "--require-reviewer",
            "second_reviewer",
        ],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_dir.to_string_lossy()),
            ("TASKALISK_AXIO_BIN", &missing_bin.to_string_lossy()),
        ],
    );
    // `second_reviewer` has not posted a receipt yet, so `admit` refuses with `required_review_pending`.
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(result_line(&out)["admitted"], false);

    let (_, bundle_text) = read_single_file(&shadow_dir, ".axio-input.json");
    let bundle: Value = serde_json::from_str(&bundle_text).expect("bundle JSON");

    let required = bundle["policy"]["required"]
        .as_array()
        .expect("policy.required array");
    assert!(required.contains(&json!("ci")));
    assert!(required.contains(&json!("review")));
    assert!(required.contains(&json!("conversations_resolved")));
    assert!(required.contains(&json!("review:reviewer")));
    assert!(required.contains(&json!("review:second_reviewer")));

    let specs = &bundle["policy"]["obligation_specs"];
    let expected_review_spec = json!({
        "positive_outcomes": ["approved"],
        "adverse_outcomes": ["changes_requested"],
    });
    assert_eq!(specs["review:reviewer"], expected_review_spec);
    assert_eq!(specs["review:second_reviewer"], expected_review_spec);

    let trusted = &bundle["context"]["trusted_producers"];
    assert_eq!(trusted["review:reviewer"], json!(["reviewer"]));
    assert_eq!(
        trusted["review:second_reviewer"],
        json!(["second_reviewer"])
    );

    let observations = bundle["observations"]
        .as_array()
        .expect("observations array");
    // Excluded `merge-admission` self-check must not appear at all, and non-required
    // `optional-preview` must not pollute gating `"ci"` obligations.
    let ci_obs: Vec<&Value> = observations
        .iter()
        .filter(|o| o["obligation"] == "ci")
        .collect();
    assert_eq!(
        ci_obs.len(),
        1,
        "only gating `test` check should emit obligation `ci`, got {ci_obs:?}"
    );
    assert!(
        ci_obs[0]["identity"]
            .as_str()
            .is_some_and(|id| id.contains(":test:")),
        "expected gating `test` check on `ci`, got {:?}",
        ci_obs[0]
    );

    assert!(
        observations
            .iter()
            .any(|o| o["obligation"] == "review:reviewer" && o["outcome"] == "approved")
    );
    assert!(
        !observations
            .iter()
            .any(|o| o["obligation"] == "review:second_reviewer"),
        "missing required reviewer must have no `review:second_reviewer` observation so Axio evaluates it unknown"
    );
}
