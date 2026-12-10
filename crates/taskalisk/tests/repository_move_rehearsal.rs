//! The retained evidence of the nonproduction repository move rehearsal
//! (flyingrobots/taskalisk#213) still verifies offline: each capture replays,
//! the move preserves the graph, and the rollback restores the baseline.
//! `docs/topics/output/repository-move-rehearsal.md` is the operator's record.

#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

const HISTORICAL: &str = "flyingrobots/taskalisk-move-rehearsal";
const CANONICAL: &str = "taskalisk/taskalisk-move-rehearsal";
const PEER: &str = "flyingrobots/taskalisk-move-rehearsal-peer";
const REPOSITORY_ID: u64 = 1_490_877_466;
const PEER_ID: u64 = 1_490_877_545;
const ALIAS_PROFILE: &str = "taskalisk/verified-repository-aliases-preview/1";

fn evidence(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/live/move-rehearsal")
        .join(name)
}

fn retained(name: &str) -> Value {
    let text = fs::read_to_string(evidence(name)).expect("retained evidence");
    serde_json::from_str(&text).expect("retained evidence is JSON")
}

/// A scratch working directory, so a run's receipts never land in the checkout.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "taskalisk-move-rehearsal-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("scratch directory");
        Self(path)
    }

    /// Runs the binary, requires exit 0 and returns the one result of `event`.
    fn result(&self, event: &str, arguments: &[&str]) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
            .current_dir(&self.0)
            .args(arguments)
            .output()
            .expect("Taskalisk runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{arguments:?}: {stderr}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut rows = stdout
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|row| row["event"] == event);
        let row = rows
            .next()
            .unwrap_or_else(|| panic!("{arguments:?}: no {event} result: {stderr}"));
        assert!(rows.next().is_none(), "{arguments:?}: two {event} results");
        row
    }

    fn replay(&self, flag: &str, name: &str) -> Value {
        let file = evidence(name);
        self.result(
            "plan",
            &[
                "plan",
                "--offline",
                flag,
                file.to_str().expect("UTF-8 path"),
            ],
        )
    }

    fn compare(&self, candidate: &str, scope: Option<&Path>) -> Value {
        let baseline = evidence("baseline.json");
        let candidate = evidence(candidate);
        let mut arguments = vec![
            "compare-repo-moves",
            "--baseline",
            baseline.to_str().expect("UTF-8 path"),
            "--candidate",
            candidate.to_str().expect("UTF-8 path"),
        ];
        if let Some(scope) = scope {
            arguments.extend(["--execution-scope", scope.to_str().expect("UTF-8 path")]);
        }
        self.result("repository_move_comparison", &arguments)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A result without the fields that name one run.
fn without_run(mut row: Value) -> Value {
    let fields = row.as_object_mut().expect("a result object");
    for field in ["run", "seq", "t"] {
        fields.remove(field);
    }
    row
}

fn batch(repository: &str) -> Value {
    json!([format!("{repository}#3"), format!("{repository}#5")])
}

#[test]
fn each_rehearsal_capture_replays_its_recorded_batch_offline() {
    let scratch = Scratch::new();
    for (flag, name, repository) in [
        ("--from-bundle", "baseline.json", HISTORICAL),
        ("--from-record", "baseline-evaluation.json", HISTORICAL),
        ("--from-bundle", "candidate.json", CANONICAL),
        ("--from-record", "candidate-evaluation.json", CANONICAL),
        ("--from-bundle", "rollback.json", HISTORICAL),
    ] {
        let plan = scratch.replay(flag, name);
        assert_eq!(plan["ok"], true, "{name}");
        assert_eq!(plan["outcome"], "compiled", "{name}");
        assert_eq!(plan["planning_profile"], ALIAS_PROFILE, "{name}");
        assert_eq!(plan["source"]["repository"], repository, "{name}");
        assert_eq!(plan["frontier"], batch(repository), "{name}");
        assert_eq!(plan["batch"], batch(repository), "{name}");
    }
}

#[test]
fn the_move_preserves_the_graph_and_leaves_the_destination_unverified() {
    let scratch = Scratch::new();
    let scope = evidence("execution-scope.json");
    let comparison = scratch.compare("candidate.json", Some(&scope));

    assert_eq!(comparison["graph"]["verdict"], "equivalent");
    assert_eq!(comparison["graph"]["baseline_projection"], "complete");
    assert_eq!(comparison["graph"]["candidate_projection"], "complete");
    assert_eq!(comparison["graph"]["changed_fields"], json!([]));
    assert_eq!(comparison["baseline"]["canonical_home"], HISTORICAL);
    assert_eq!(comparison["baseline"]["alias_approvals"], json!([]));
    assert_eq!(comparison["candidate"]["canonical_home"], CANONICAL);
    assert_eq!(
        comparison["candidate"]["alias_approvals"],
        json!([{"historical": HISTORICAL, "canonical": CANONICAL, "id": REPOSITORY_ID}])
    );
    // The comparison never stands in for the live destination check.
    assert_eq!(comparison["destination_preflight"]["verdict"], "unverified");
    assert_eq!(
        without_run(comparison),
        without_run(retained("comparison.json")),
        "the retained receipt is what the comparison still produces"
    );
}

#[test]
fn an_execution_scope_without_the_destination_refuses_and_the_graph_stays_equivalent() {
    let scratch = Scratch::new();
    let scope = scratch.0.join("scope.json");
    fs::write(
        &scope,
        json!({"owners": [], "repositories": [PEER]}).to_string(),
    )
    .expect("write scope");
    let comparison = scratch.compare("candidate.json", Some(&scope));

    assert_eq!(comparison["graph"]["verdict"], "equivalent");
    assert_eq!(comparison["destination_preflight"]["verdict"], "refused");
    let refusal = comparison["destination_preflight"].to_string();
    assert!(refusal.contains(CANONICAL), "{refusal}");
}

#[test]
fn the_rollback_restores_the_baseline_capture() {
    let scratch = Scratch::new();
    let comparison = scratch.compare("rollback.json", None);

    assert_eq!(comparison["graph"]["verdict"], "equivalent");
    assert_eq!(comparison["graph"]["baseline_projection"], "complete");
    assert_eq!(comparison["graph"]["candidate_projection"], "complete");
    assert_eq!(comparison["candidate"]["canonical_home"], HISTORICAL);
    assert_eq!(comparison["candidate"]["alias_approvals"], json!([]));
    assert_eq!(
        comparison["candidate"]["capture_sha256"], comparison["baseline"]["capture_sha256"],
        "the rollback observed exactly what the baseline observed"
    );
    assert_eq!(
        without_run(comparison),
        without_run(retained("rollback-comparison.json"))
    );
}

#[test]
fn the_retained_identity_reports_follow_one_repository_id_through_the_move() {
    let status = |name: &str, requested: &str| {
        let report = retained(name);
        let row = report["repositories"]
            .as_array()
            .expect("repositories")
            .iter()
            .find(|row| row["requested"] == requested)
            .unwrap_or_else(|| panic!("{name}: no row for {requested}"))
            .clone();
        (
            row["status"].clone(),
            row["canonical"].clone(),
            row["observed_id"].clone(),
        )
    };
    assert_eq!(
        status("repositories-before.json", HISTORICAL),
        (json!("unchanged"), json!(HISTORICAL), json!(REPOSITORY_ID))
    );
    assert_eq!(
        status("repositories-after-move.json", HISTORICAL),
        (
            json!("verified_move"),
            json!(CANONICAL),
            json!(REPOSITORY_ID)
        )
    );
    assert_eq!(
        status("repositories-after-rollback.json", HISTORICAL),
        (json!("unchanged"), json!(HISTORICAL), json!(REPOSITORY_ID))
    );
    for name in [
        "repositories-before.json",
        "repositories-after-move.json",
        "repositories-after-rollback.json",
    ] {
        assert_eq!(status(name, PEER).0, "unchanged", "{name}");
    }
    let destination = retained("destination.json");
    assert_eq!(destination["verdict"], "verified");
    assert_eq!(destination["target"], format!("{CANONICAL}#3"));
    assert_eq!(destination["repository_id"], REPOSITORY_ID);
    assert_eq!(destination["launch_authorized"], false);
}

/// The operator settings of a live run, as its capture retained them.
fn settings_of(capture: &Value) -> Value {
    let mut evidence = capture["alias_evidence"].clone();
    let observed = evidence.as_object_mut().expect("alias evidence");
    // The run observed these; the operator did not supply them.
    for field in ["bindings", "home_inventory"] {
        assert!(observed.remove(field).is_some(), "capture lacks {field}");
    }
    json!({
        "profile": capture["profile"],
        "parameters": capture["parameters"],
        "alias_evidence": evidence,
    })
}

/// A capture keeps the read scope sorted; an operator may write it in any order.
fn read_scope_as_a_set(mut settings: Value) -> Value {
    for member in ["owners", "repositories"] {
        settings["parameters"]["read_scope"][member]
            .as_array_mut()
            .expect("a read scope list")
            .sort_by_key(Value::to_string);
    }
    settings
}

#[test]
fn each_retained_settings_file_is_what_its_capture_ran_with() {
    for (settings, capture) in [
        ("settings-baseline.json", "baseline.json"),
        ("settings-candidate.json", "candidate.json"),
        ("settings-baseline.json", "rollback.json"),
    ] {
        let file = retained(settings);
        assert_eq!(
            file["settings"], "taskalisk-repository-alias-settings/1",
            "{settings}"
        );
        assert_eq!(
            read_scope_as_a_set(json!({
                "profile": file["profile"],
                "parameters": file["parameters"],
                "alias_evidence": file["alias_evidence"],
            })),
            read_scope_as_a_set(settings_of(&retained(capture))),
            "{settings} against {capture}"
        );
    }
    let candidate = retained("settings-candidate.json");
    assert_eq!(
        candidate["effect_scope"],
        json!({"owners": [], "repositories": [CANONICAL]}),
        "the destination check ran inside this effect scope"
    );
    assert_eq!(
        retained("settings-baseline.json")["effect_scope"],
        json!({"owners": [], "repositories": []})
    );
}

fn refusal_rows() -> Vec<Value> {
    let text = fs::read_to_string(evidence("refusals.jsonl")).expect("retained refusals");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("a refusal row is JSON"))
        .collect()
}

#[test]
fn the_retained_refusals_are_the_eight_recorded_results() {
    let rows = refusal_rows();
    let seen: Vec<(String, String, String, String)> = rows
        .iter()
        .map(|row| {
            let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
            let reason = [
                &row["detail"]["code"],
                &row["detail"]["reason"],
                &row["reason"],
            ]
            .into_iter()
            .find_map(Value::as_str)
            .unwrap_or_default()
            .to_owned();
            (
                text(&row["step"]),
                text(&row["_schema"]["id"]),
                text(&row["code"]),
                reason,
            )
        })
        .collect();
    let expected = [
        ("legacy plan after the move", "taskalisk.plan", "", ""),
        (
            "legacy plan after the move",
            "parley.error",
            "graph.unresolved_prerequisites",
            "",
        ),
        (
            "legacy plan after the move",
            "parley.error",
            "frontmatter.invalid",
            "",
        ),
        (
            "baseline settings after the move",
            "parley.error",
            "repository_alias.refused",
            "ordering_unverified",
        ),
        (
            "alias approved, destination outside the read scope",
            "parley.error",
            "repository_alias.refused",
            "destination_outside_scope",
        ),
        (
            "destination check outside the effect scope",
            "taskalisk.repository_alias_destination",
            "",
            "outside_effect_scope",
        ),
        (
            "destination check outside the effect scope",
            "parley.error",
            "repository_alias.destination_refused",
            "outside_effect_scope",
        ),
        (
            "alias settings after the rollback",
            "parley.error",
            "repository_alias.refused",
            "destination_unverified",
        ),
    ]
    .map(|(step, schema, code, reason)| {
        (
            step.to_owned(),
            schema.to_owned(),
            code.to_owned(),
            reason.to_owned(),
        )
    });
    assert_eq!(seen, expected);
}

#[test]
fn each_retained_refusal_names_what_it_refused() {
    let rows = refusal_rows();
    assert_eq!(rows.len(), 8);
    // The refused legacy plan names both error codes and the four documents
    // whose `.id` stopped matching.
    assert_eq!(rows[0]["ok"], false);
    assert_eq!(
        rows[0]["error_codes"],
        json!(["graph.unresolved_prerequisites", "frontmatter.invalid"])
    );
    assert_eq!(
        rows[2]["detail"]["violating_issues"],
        json!([
            format!("{CANONICAL}#1"),
            format!("{CANONICAL}#3"),
            format!("{CANONICAL}#4"),
            format!("{CANONICAL}#5")
        ])
    );
    // Each alias refusal names the repository it could not verify.
    assert_eq!(rows[3]["detail"]["repository"], HISTORICAL);
    assert_eq!(rows[4]["detail"]["repository"], CANONICAL);
    assert_eq!(rows[7]["detail"]["repository"], CANONICAL);
    // The refused destination check authorizes nothing and names its target.
    assert_eq!(rows[5]["verdict"], "refused");
    assert_eq!(rows[5]["launch_authorized"], false);
    assert_eq!(rows[5]["target"], format!("{CANONICAL}#3"));
    assert_eq!(rows[6]["detail"]["target"], format!("{CANONICAL}#3"));
}

#[test]
fn the_retained_identity_reports_are_complete_and_name_both_repository_ids() {
    for (name, expected) in [
        ("repositories-before.json", Value::Null),
        ("repositories-after-move.json", json!(REPOSITORY_ID)),
        ("repositories-after-rollback.json", json!(REPOSITORY_ID)),
    ] {
        let report = retained(name);
        assert_eq!(report["discovery"], "captured", "{name}");
        assert_eq!(report["discovery_complete"], true, "{name}");
        assert_eq!(report["home"], HISTORICAL, "{name}");
        let rows = report["repositories"].as_array().expect("repositories");
        assert_eq!(rows.len(), 2, "{name}");
        let row = |requested: &str| {
            rows.iter()
                .find(|row| row["requested"] == requested)
                .unwrap_or_else(|| panic!("{name}: no row for {requested}"))
        };
        assert_eq!(row(HISTORICAL)["expected_id"], expected, "{name}");
        assert_eq!(row(PEER)["observed_id"], PEER_ID, "{name}");
        assert_eq!(row(PEER)["canonical"], PEER, "{name}");
        let peer_expected = if expected.is_null() {
            Value::Null
        } else {
            json!(PEER_ID)
        };
        assert_eq!(row(PEER)["expected_id"], peer_expected, "{name}");
    }
    assert_eq!(retained("destination.json")["reason"], Value::Null);
}
