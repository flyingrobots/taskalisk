//! Opt-in Axio shadow observation export and non-blocking shadow evaluation
//! for `taskalisk admit` (flyingrobots/axio#49).
//!
//! Verifies that:
//! - Shadow export is strictly opt-in (`TASKALISK_AXIO_SHADOW_DIR` unset = zero
//!   extra I/O and zero subprocess calls).
//! - When opted in, `taskalisk admit` exports a deterministic `axio.merge.input/1`
//!   observation bundle (including `base_sha` and `integration_sha` subject
//!   coordinates, `exception_allowed: false`, and `trusted_grant_issuers: []`)
//!   and writes a shadow audit record with `authorizes_merge: false` and
//!   `authoritative_eligible == legacy.eligible`.
//! - Legacy admission authority, exit codes, and stdout/stderr contracts are
//!   preserved under every shadow outcome: missing `axio`, agreement,
//!   disagreement in either direction, evaluation error, malformed receipt,
//!   and timeout.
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

const HEAD: &str = "1111111111111111111111111111111111111111";
const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INTEGRATION: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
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

fn comment(author: &str, body: &str) -> Value {
    json!({"author": author, "body": body})
}

fn check_run(name: &str, status: &str, conclusion: Option<&str>) -> Value {
    json!({"kind": "check_run", "name": name, "status": status, "conclusion": conclusion, "app": 15368})
}

fn admissible_with_coords() -> Value {
    json!({
        "head": HEAD,
        "base": "main",
        "base_sha": BASE,
        "integration_sha": INTEGRATION,
        "comments": [comment("reviewer", &receipt(HEAD, "READY", "full", 0))],
        "contexts": [check_run("test", "COMPLETED", Some("SUCCESS"))],
    })
}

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

fn read_single_file(dir: &Path, suffix: &str) -> (PathBuf, String) {
    let matches: Vec<PathBuf> = fs::read_dir(dir)
        .expect("shadow dir readable")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(suffix))
        })
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one *{suffix} file in {}, found {matches:?}",
        dir.display()
    );
    let path = matches.into_iter().next().expect("one match");
    let contents = fs::read_to_string(&path).expect("shadow file readable");
    (path, contents)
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

    let (_, bundle_text_1) = read_single_file(&shadow_dir, ".axio-input.json");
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

    // Re-running produces byte-identical bundle output.
    let second = fixture.admit(
        &[PR, "--head", HEAD, "--check", "merge-admission"],
        &[
            ("TASKALISK_AXIO_SHADOW_DIR", &shadow_str),
            ("TASKALISK_AXIO_BIN", &missing_str),
        ],
    );
    assert_eq!(second.status.code(), Some(0));
    let (_, bundle_text_2) = read_single_file(&shadow_dir, ".axio-input.json");
    assert_eq!(bundle_text_1, bundle_text_2);
}

#[test]
fn shadow_outcomes_never_alter_legacy_admission_authority() {
    let fixture = Fixture::new(&state(&admissible_with_coords()));

    // 1. Agreement (both eligible)
    let agree_dir = fixture.dir.join("shadow-agree");
    let agree_bin = fixture.write_fake_axio(
        "axio-agree",
        &format!(
            r#"printf '%s\n' '{{"schema":"axio.merge.receipt/1","profile":"merge/1","evaluator_semantics":"axio.merge.eval/1","result_kind":"receipt","subject_id":"taskalisk:{PR}@{HEAD}:{INTEGRATION}","policy_id":"taskalisk.admit.shadow/1","ordinary_eligibility":true,"effective_eligibility":true}}'
exit 0"#
        ),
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
    let disagree_bin = fixture.write_fake_axio(
        "axio-disagree",
        &format!(
            r#"printf '%s\n' '{{"schema":"axio.merge.receipt/1","profile":"merge/1","evaluator_semantics":"axio.merge.eval/1","result_kind":"receipt","subject_id":"taskalisk:{PR}@{HEAD}:{INTEGRATION}","policy_id":"taskalisk.admit.shadow/1","ordinary_eligibility":false,"effective_eligibility":false}}'
exit 1"#
        ),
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

    // 3. Evaluation error
    let error_dir = fixture.dir.join("shadow-error");
    let error_bin = fixture.write_fake_axio(
        "axio-error",
        r#"printf '%s\n' '{"schema":"axio.merge.error/1","evaluator_semantics":"axio.merge.eval/1","result_kind":"evaluation_error","error_category":"invalid-input","reason":"test.error"}'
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
    let agree_bin = fixture.write_fake_axio(
        "axio-yes",
        &format!(
            r#"printf '%s\n' '{{"schema":"axio.merge.receipt/1","profile":"merge/1","evaluator_semantics":"axio.merge.eval/1","result_kind":"receipt","subject_id":"taskalisk:{PR}@{HEAD}:{INTEGRATION}","policy_id":"taskalisk.admit.shadow/1","ordinary_eligibility":true,"effective_eligibility":true}}'
exit 0"#
        ),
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
