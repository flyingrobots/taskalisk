use issue_dag_bundle::{AliasCapture, EvaluationError, Evaluator, Replay, evaluate, replay};
use serde_json::{Value, json};

const CAPTURE: &str = include_str!("../../../tests/fixtures/live/alias-replay.json");

fn fixture() -> Value {
    serde_json::from_str(CAPTURE).expect("fixture JSON")
}

fn evaluator() -> Evaluator {
    Evaluator {
        name: "taskalisk".to_owned(),
        version: "test".to_owned(),
    }
}

fn baseline(mut moved: Value) -> Value {
    let issues = moved["observations"]["issues"]
        .as_object_mut()
        .expect("issue observations");
    let mut old = issues.remove("moved/zeta#1").expect("moved issue");
    old["value"]["address"] = json!("legacy/alpha#1");
    issues.insert("legacy/alpha#1".to_owned(), old);
    let evidence = &mut moved["alias_evidence"];
    evidence["home_inventory"]["repository"] = json!("legacy/alpha");
    evidence["approvals"] = json!([]);
    evidence["approved_destinations"] = json!([]);
    evidence["enrolled_repositories"] = json!({"legacy/alpha": 23});
    evidence["bindings"] = json!({"legacy/alpha":{"bound":{"canonical":"legacy/alpha","id":23}}});
    moved
}

#[test]
fn reproduces_both_sides_of_an_ordering_tie_with_authored_provenance() {
    for (capture, home) in [
        (baseline(fixture()), "legacy/alpha"),
        (fixture(), "moved/zeta"),
    ] {
        let record = evaluate(&capture.to_string(), &evaluator()).expect("alias capture evaluates");
        let result = record.result();
        let winner = format!("{home}#1");
        assert_eq!(result["outcome"], "planned");
        assert_eq!(result["rank"], json!([winner, "middle/work#1"]));
        assert_eq!(result["ready"], result["rank"]);
        assert_eq!(result["batch"], json!([winner]));
        assert_eq!(result["canonical_home"], home);
        assert_eq!(result["references"][0]["authored"], "Legacy/Alpha#1");
        assert_eq!(result["references"][0]["canonical"], winner);
        assert_eq!(result["references"][0]["field"], ".id");
        assert!(result["references"][0]["line"]["end"].as_u64().is_some());
        assert!(matches!(
            replay(&record.to_json(), &evaluator()).expect("record replays"),
            Replay::Reproduced { .. },
        ));
    }
}

#[test]
fn reproduces_refusals_without_inventing_missing_observations() {
    let mut capture = fixture();
    capture["alias_evidence"]["bindings"]["legacy/alpha"] =
        json!({"bound":{"canonical":"legacy/alpha","id":24}});
    capture["observations"] = json!({});
    let record = evaluate(&capture.to_string(), &evaluator()).expect("recorded reuse refusal");
    assert_eq!(record.result()["outcome"], "alias_refused");
    assert_eq!(record.result()["refusal"]["code"], "historical_name_reused");
    assert_eq!(record.result()["refusal"]["repository"], "legacy/alpha");
    assert!(matches!(
        replay(&record.to_json(), &evaluator()),
        Ok(Replay::Reproduced { .. })
    ));

    let mut missing = fixture();
    missing["observations"] = json!({});
    assert!(matches!(
        evaluate(&missing.to_string(), &evaluator()),
        Err(EvaluationError::Missing(_))
    ));
}

#[test]
fn alias_records_distinguish_evidence_drift_from_unsupported_profiles() {
    let record = evaluate(CAPTURE, &evaluator()).expect("alias capture evaluates");
    let mut changed: Value = serde_json::from_str(&record.to_json()).expect("record JSON");
    changed["observations"]["value"]["observations"]["issues"]["moved/zeta#1"]["value"]["body"]["value"]
        ["text"] = json!(
        "```yaml\n.dag: issue-dag/2\n.id: moved/zeta#1\n.kind: task\n.type: feature\n.blocked_by: []\n.holds: [shared]\n```\n"
    );
    assert!(matches!(
        replay(&changed.to_string(), &evaluator()),
        Ok(Replay::Differs { .. })
    ));

    let unknown = json!("taskalisk/verified-repository-aliases-preview/99");
    changed["profile"] = unknown.clone();
    changed["observations"]["value"]["profile"] = unknown;
    assert!(matches!(
        replay(&changed.to_string(), &evaluator()),
        Ok(Replay::Unavailable(_))
    ));
}

#[test]
fn the_capture_writer_round_trips_typed_evidence() {
    let captured = AliasCapture::read(CAPTURE).expect("typed capture");
    let encoded = captured.envelope().expect("normalized envelope");
    assert_eq!(
        AliasCapture::read(&encoded.to_string()).expect("reloaded capture"),
        captured
    );
    assert_eq!(
        evaluate(&encoded.to_string(), &evaluator())
            .expect("written capture evaluates")
            .result(),
        evaluate(CAPTURE, &evaluator())
            .expect("read capture evaluates")
            .result(),
    );
}

#[test]
fn invalid_evidence_shapes_cannot_fall_back_to_the_legacy_planner() {
    let mut capture = fixture();
    capture["alias_evidence"]["ordering"] = json!({"023":"legacy/alpha"});
    let error = AliasCapture::read(&capture.to_string()).expect_err("noncanonical key");
    assert!(error.at.starts_with("alias_evidence.ordering"));
    let mut capture = fixture();
    capture["alias_evidence"]["home_inventory"] = json!({"repository":"moved/zeta"});
    assert!(matches!(
        evaluate(&capture.to_string(), &evaluator()),
        Err(EvaluationError::Bundle(_))
    ));
}

#[test]
fn a_verified_move_replays_with_only_the_current_home_in_read_scope() {
    let mut input = fixture();
    input["parameters"]["read_scope"]["owners"] = json!([]);
    let capture = AliasCapture::read(&input.to_string()).expect("the canonical home is in scope");
    let envelope = capture.envelope().expect("typed round trip");
    let record = evaluate(&envelope.to_string(), &evaluator()).expect("verified alias evaluates");
    assert_eq!(record.result()["canonical_home"], "moved/zeta");
    assert_eq!(record.result()["batch"], json!(["moved/zeta#1"]));
    assert!(matches!(
        replay(&record.to_json(), &evaluator()),
        Ok(Replay::Reproduced { .. })
    ));
}
