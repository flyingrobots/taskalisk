#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

const CAPTURE: &str = include_str!("../../../tests/fixtures/live/alias-replay.json");

fn before_rename(mut capture: Value) -> Value {
    let issues = capture["observations"]["issues"]
        .as_object_mut()
        .expect("issues");
    let mut task = issues.remove("moved/zeta#1").expect("moved task");
    task["value"]["address"] = json!("legacy/alpha#1");
    issues.insert("legacy/alpha#1".to_owned(), task);
    let evidence = &mut capture["alias_evidence"];
    evidence["home_inventory"]["repository"] = json!("legacy/alpha");
    evidence["approvals"] = json!([]);
    evidence["approved_destinations"] = json!([]);
    evidence["enrolled_repositories"]["legacy/alpha"] = json!(23);
    evidence["bindings"]["legacy/alpha"] = json!({"bound":{"canonical":"legacy/alpha","id":23}});
    evidence["bindings"]
        .as_object_mut()
        .expect("bindings")
        .remove("moved/zeta");
    capture
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "taskalisk-move-comparison-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("fixture directory");
        Self(path)
    }

    fn write(&self, path: &str, value: &Value) -> PathBuf {
        let path = self.0.join(path);
        fs::write(&path, value.to_string()).expect("write fixture");
        path
    }

    fn compare(&self, old: &Path, new: &Path, scope: Option<&Path>) -> Value {
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&self.0)
            .arg("compare-repo-moves")
            .arg("--baseline")
            .arg(old)
            .arg("--candidate")
            .arg(new);
        if let Some(scope) = scope {
            command.arg("--execution-scope").arg(scope);
        }
        let output = command.output().expect("Taskalisk runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let report = stdout
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|row| row["event"] == "repository_move_comparison")
            .unwrap_or_else(|| panic!("missing comparison receipt: {stderr}"));
        validate_output(&output.stdout);
        report
    }
}

fn validate_output(bytes: &[u8]) {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests");
    let mut checker = Command::new("python3")
        .current_dir(tests)
        .arg("validate_lines.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("vendored Parley validator");
    checker
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(bytes)
        .expect("receipt lines");
    let result = checker.wait_with_output().expect("validator completes");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn compares_a_rename_a_dependency_change_and_revoked_execution_scope() {
    let f = Fixture::new();
    let mut moved: Value = serde_json::from_str(CAPTURE).expect("capture fixture");
    let evidence = &mut moved["alias_evidence"];
    evidence["enrolled_repositories"]["middle/work"] = json!(123);
    evidence["historical_ids"]["middle/work"] = json!(123);
    evidence["ordering"]["123"] = json!("middle/work");
    evidence["bindings"]["middle/work"] = json!({"bound":{"canonical":"middle/work","id":123}});
    let old = f.write("old.json", &before_rename(moved.clone()));
    let renamed = f.write("renamed.json", &moved);
    let result = f.compare(&old, &renamed, None);
    assert_eq!(
        result["_schema"]["id"],
        "taskalisk.repository_move_comparison"
    );
    assert_eq!(result["graph"]["verdict"], "equivalent");
    assert_eq!(
        result["graph"]["baseline_sha256"],
        result["graph"]["candidate_sha256"]
    );
    assert_ne!(
        result["baseline"]["capture_sha256"],
        result["candidate"]["capture_sha256"]
    );

    let meters = |claims| {
        let mut capture = moved.clone();
        capture["parameters"]["capacities"] = json!({"runner":4,"test":4});
        let body = &mut capture["observations"]["issues"]["moved/zeta#1"]["value"]["body"]["value"]
            ["text"];
        *body = json!(body.as_str().expect("body").replace(
            ".holds: [shared]",
            &format!(".holds: [shared]\n.meters: {claims}")
        ));
        capture
    };
    let ordered = f.write("ordered-meters.json", &meters("[runner, test*2]"));
    let reversed = f.write("reversed-meters.json", &meters("[test*2, runner]"));
    assert_eq!(
        f.compare(&ordered, &reversed, None)["graph"]["verdict"],
        "equivalent"
    );

    let scope = f.write(
        "scope.json",
        &json!({"owners": [], "repositories": ["middle/work"]}),
    );
    let refused = f.compare(&old, &renamed, Some(&scope));
    assert_eq!(refused["graph"], result["graph"]);
    assert_eq!(refused["destination_preflight"]["verdict"], "refused");
    assert_eq!(
        refused["destination_preflight"]["reason"],
        "outside_execution_scope"
    );

    let malformed = f.write(
        "malformed-scope.json",
        &json!({"owners": false, "repositories": []}),
    );
    for (file, reason) in [
        (malformed, "execution_scope_invalid"),
        (f.0.join("missing.json"), "execution_scope_unreadable"),
    ] {
        let result_with_scope = f.compare(&old, &renamed, Some(&file));
        assert_eq!(result_with_scope["graph"], result["graph"]);
        assert_eq!(result_with_scope["destination_preflight"]["reason"], reason);
    }

    let body =
        &mut moved["observations"]["issues"]["moved/zeta#1"]["value"]["body"]["value"]["text"];
    *body = json!(
        body.as_str()
            .expect("body")
            .replace(".blocked_by: []", ".blocked_by: [middle/work#1]")
    );
    let changed = f.write("changed.json", &moved);
    let result = f.compare(&old, &changed, None);
    assert_eq!(result["graph"]["verdict"], "different");
    assert_ne!(
        result["graph"]["baseline_sha256"],
        result["graph"]["candidate_sha256"]
    );
    assert!(
        result["graph"]["changed_fields"]
            .as_array()
            .expect("changed fields")
            .contains(&json!("dependencies"))
    );

    let other =
        &mut moved["observations"]["issues"]["middle/work#1"]["value"]["body"]["value"]["text"];
    *other = json!(
        other
            .as_str()
            .expect("body")
            .replace(".blocked_by: []", ".blocked_by: [legacy/alpha#1]")
    );
    let cyclic = f.write("cycle.json", &moved);
    let result = f.compare(&old, &cyclic, None);
    assert_eq!(result["graph"]["verdict"], "unverifiable");
    assert_eq!(result["graph"]["baseline_cycle_findings"], json!([]));
    assert_eq!(
        result["graph"]["candidate_cycle_findings"],
        json!(["github:123#1", "github:23#1"])
    );
}

#[test]
fn partial_digests_distinguish_unresolved_prerequisites() {
    let f = Fixture::new();
    let partial = |issue| {
        let mut capture: Value = serde_json::from_str(CAPTURE).expect("capture");
        let evidence = &mut capture["alias_evidence"];
        evidence["enrolled_repositories"]["middle/work"] = json!(123);
        evidence["historical_ids"]["middle/work"] = json!(123);
        evidence["ordering"]["123"] = json!("middle/work");
        evidence["bindings"]["middle/work"] = json!({"bound":{"canonical":"middle/work","id":123}});
        let target = &mut capture["observations"]["issues"]["moved/zeta#1"]["value"]["body"]["value"]
            ["text"];
        *target = json!(target.as_str().expect("body").replace(
            ".blocked_by: []",
            &format!(".blocked_by: [outside/work#{issue}]")
        ));
        capture
    };
    let one = f.write("missing-one.json", &partial(7));
    let two = f.write("missing-two.json", &partial(8));
    let result = f.compare(&one, &two, None);
    let graph = &result["graph"];
    assert_eq!(graph["verdict"], "unverifiable");
    assert_eq!(
        graph["baseline_diagnostics"]["discovered_issues"],
        json!(["github:123#1", "github:23#1"])
    );
    assert_eq!(graph["baseline_projection"], "partial");
    assert_eq!(graph["candidate_projection"], "partial");
    assert_ne!(graph["baseline_sha256"], graph["candidate_sha256"]);
    assert_eq!(
        graph["baseline_diagnostics"]["unknown_prerequisites"][0],
        json!({"from":"unverified:outside/work#7","to":"github:23#1"})
    );
    assert_eq!(
        graph["candidate_diagnostics"]["unknown_prerequisites"][0],
        json!({"from":"unverified:outside/work#8","to":"github:23#1"})
    );

    let mut expanded = partial(7);
    let mut independent = expanded["observations"]["issues"]["moved/zeta#1"].clone();
    independent["value"]["address"] = json!("moved/zeta#3");
    independent["value"]["body"]["value"]["text"] = json!(
        "```yaml\n.dag: issue-dag/2\n.id: moved/zeta#3\n.kind: task\n.type: feature\n.blocked_by: []\n```\n"
    );
    expanded["observations"]["issues"]["moved/zeta#3"] = independent;
    expanded["parameters"]["roots"]
        .as_array_mut()
        .expect("root list")
        .push(json!("moved/zeta#3"));
    let expanded = f.write("missing-plus-independent.json", &expanded);
    let result = f.compare(&one, &expanded, None);
    let graph = &result["graph"];
    assert_eq!(graph["verdict"], "unverifiable");
    assert_ne!(graph["baseline_sha256"], graph["candidate_sha256"]);
    assert_eq!(
        graph["baseline_diagnostics"]["unknown_prerequisites"],
        graph["candidate_diagnostics"]["unknown_prerequisites"]
    );
    assert!(
        graph["candidate_diagnostics"]["discovered_issues"]
            .as_array()
            .expect("discovered issues")
            .contains(&json!("github:23#3"))
    );

    let mut wrong_kind = partial(7);
    let mut pr = wrong_kind["observations"]["issues"]["moved/zeta#1"].clone();
    pr["value"]["address"] = json!("moved/zeta#9");
    pr["value"]["pull_request"] = json!(true);
    pr["value"]
        .as_object_mut()
        .expect("pull request")
        .remove("body");
    wrong_kind["observations"]["issues"]["moved/zeta#9"] = pr;
    wrong_kind["parameters"]["roots"]
        .as_array_mut()
        .expect("roots")
        .push(json!("moved/zeta#9"));
    let candidate = f.write("pull-request.json", &wrong_kind);
    let report = f.compare(&one, &candidate, None);
    let diagnostics = &report["graph"]["candidate_diagnostics"];
    assert_eq!(
        diagnostics["discovered_issues"],
        json!(["github:123#1", "github:23#1"])
    );
    assert!(
        diagnostics["findings"]
            .as_array()
            .expect("findings")
            .contains(&json!({"code":"profile.D4","subject":"github:23#9","concerns":null}))
    );
}

#[test]
fn preserves_incomplete_evidence_and_scope_refusals_independently() {
    let f = Fixture::new();
    let capture: Value = serde_json::from_str(CAPTURE).expect("capture");
    let mut unavailable = capture.clone();
    unavailable["observations"]["issues"]["middle/work#1"] =
        json!({"unavailable":"issue transport offline"});
    let scope = f.write(
        "scope.json",
        &json!({"owners": [], "repositories": ["middle/work"]}),
    );
    let input = f.write("unavailable.json", &unavailable);
    let result = f.compare(&input, &input, Some(&scope));
    assert_eq!(result["graph"]["verdict"], "unverifiable");
    assert_eq!(result["graph"]["candidate_projection"], "partial");
    assert_eq!(
        result["graph"]["candidate_diagnostics"]["unavailable_observation"]["reason"],
        "issue transport offline"
    );
    assert_eq!(result["destination_preflight"]["verdict"], "refused");

    let mut invalid = capture;
    let mut pr = invalid["observations"]["issues"]["moved/zeta#1"].clone();
    pr["value"]["address"] = json!("moved/zeta#9");
    pr["value"]["pull_request"] = json!(true);
    pr["value"]
        .as_object_mut()
        .expect("pull request")
        .remove("body");
    invalid["observations"]["issues"]["moved/zeta#9"] = pr;
    invalid["parameters"]["roots"]
        .as_array_mut()
        .expect("roots")
        .push(json!("moved/zeta#9"));
    let input = f.write("invalid-with-unenrolled-node.json", &invalid);
    let result = f.compare(&input, &input, Some(&scope));
    assert_eq!(result["graph"]["verdict"], "unverifiable");
    assert_eq!(result["graph"]["candidate_projection"], "partial");
    assert_eq!(
        result["graph"]["candidate_diagnostics"]["discovered_issues"],
        json!(["github:23#1", "unverified:middle/work#1"])
    );
    assert_eq!(
        result["graph"]["candidate_diagnostics"]["findings"][0]["code"],
        "profile.D4"
    );
    assert_eq!(result["destination_preflight"]["verdict"], "refused");
}

#[test]
fn comparison_preserves_all_selected_inputs_during_receipt_retention() {
    let f = Fixture::new();
    let dir = f.0.join(".parley/receipts");
    fs::create_dir_all(&dir).expect("receipt directory");
    let complete = "{\"event\":\"receipt.head\",\"tool\":\"taskalisk\"}\n{\"event\":\"end\"}\n";
    let receipt_input = |id: &str, text: &str| {
        fs::write(dir.join(format!("{id}.jsonl")), complete).expect("receipt");
        let sidecars = dir.join(id);
        fs::create_dir_all(&sidecars).expect("sidecars");
        let path = sidecars.join("file.json");
        fs::write(&path, text).expect("input file");
        path
    };
    let mut capture: Value = serde_json::from_str(CAPTURE).expect("capture");
    let evidence = &mut capture["alias_evidence"];
    evidence["enrolled_repositories"]["middle/work"] = json!(123);
    evidence["historical_ids"]["middle/work"] = json!(123);
    evidence["ordering"]["123"] = json!("middle/work");
    evidence["bindings"]["middle/work"] = json!({"bound":{"canonical":"middle/work","id":123}});
    let baseline = receipt_input("AA00", &capture.to_string());
    let candidate = receipt_input("AA01", &capture.to_string());
    let scope = receipt_input("AA02", r#"{"owners": [], "repositories": []}"#);
    for n in 0..49 {
        fs::write(dir.join(format!("ZZ{n:02}.jsonl")), complete).expect("completed receipt");
    }
    let report = f.compare(&baseline, &candidate, Some(&scope));
    assert_eq!(report["graph"]["verdict"], "equivalent");
    assert_eq!(report["destination_preflight"]["verdict"], "refused");
    for path in [baseline, candidate, scope] {
        assert!(path.exists(), "selected input survives retention: {path:?}");
    }
    assert!(
        !dir.join("ZZ00.jsonl").exists(),
        "retention still removes non-input receipts"
    );
}

/// The skill's result lines for `compare-repo-moves`: one
/// `taskalisk.repository_move_comparison` with the `baseline`, the
/// `candidate`, the `graph` and the `destination_preflight`.
#[test]
fn skill_claim_compare_repo_moves_lines() {
    let f = Fixture::new();
    let mut moved: Value = serde_json::from_str(CAPTURE).expect("capture fixture");
    let evidence = &mut moved["alias_evidence"];
    evidence["enrolled_repositories"]["middle/work"] = json!(123);
    evidence["historical_ids"]["middle/work"] = json!(123);
    evidence["ordering"]["123"] = json!("middle/work");
    evidence["bindings"]["middle/work"] = json!({"bound":{"canonical":"middle/work","id":123}});
    let old = f.write("old.json", &before_rename(moved.clone()));
    let new = f.write("new.json", &moved);
    let output = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
        .current_dir(&f.0)
        .arg("compare-repo-moves")
        .arg("--baseline")
        .arg(&old)
        .arg("--candidate")
        .arg(&new)
        .stdin(Stdio::null())
        .output()
        .expect("Taskalisk runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines: Vec<Value> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    let results: Vec<&Value> = lines
        .iter()
        .filter(|l| {
            l["_schema"]["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("taskalisk."))
        })
        .collect();
    assert_eq!(results.len(), 1, "{lines:?}");
    let report = results[0];
    assert_eq!(
        report["_schema"]["id"],
        "taskalisk.repository_move_comparison"
    );
    for part in ["baseline", "candidate", "graph", "destination_preflight"] {
        assert!(report[part].is_object(), "no {part}: {report}");
    }
    assert!(report["graph"]["verdict"].is_string(), "{report}");
    assert!(
        report["destination_preflight"]["verdict"].is_string(),
        "{report}"
    );
}
