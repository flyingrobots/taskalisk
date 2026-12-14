//! One-hop queries against the graph written by the real offline planner.
#![cfg(unix)]

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use issue_dag_core::{RecordedForge, plan};
use serde_json::{Value, json};
use taskalisk::artifacts;

mod fixture_executable;

const FOCUS: &str = "o/r#2";

// #1 is done. #3 would clear, #4 also needs #7 and #8, #5 is parked.
// #6 is two hops away. #9 declares #2 even though #3 implies it.
fn capture(roots: &[&str], extra: u32) -> Value {
    let mut bundle = json!({
        "bundle": "issue-dag-observations/1", "format": "issue-dag/2",
        "profile": "issue-dag-planning/2",
        "parameters": {
            "home": "o/r", "roots": roots, "capacities": {},
            "read_scope": {"owners": ["o"], "repositories": []},
            "trust": {"policy": "taskalisk/threat-model", "logins": [], "codeowners": false}
        },
        "observations": {
            "home_open_pull_requests": {"value": []},
            "issues": {}, "permissions": {"o/r": {"o": {"value": null}}}
        }
    });
    let observations = &mut bundle["observations"];
    let mut open = Vec::new();
    for number in 1..=9 + extra {
        let id = format!("o/r#{number}");
        let parents = match number {
            1 | 7 | 8 => "",
            2 => "o/r#1",
            3 => "o/r#1, o/r#2",
            4 => "o/r#2, o/r#7, o/r#8",
            6 => "o/r#3",
            9 => "o/r#2, o/r#3",
            _ => FOCUS,
        };
        let status = if number == 5 { ".status: parked\n" } else { "" };
        let body = format!(
            "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: task\n.type: feature\n.blocked_by: [{parents}]\n.size_hours: 1\n{status}```\n"
        );
        let mut issue = json!({
            "address": id, "pull_request": false, "state": "open", "state_reason": null,
            "author": {"login": "o", "type": "User"}, "author_association": "OWNER",
            "body": {"value": {"text": body, "editors": []}}
        });
        if number == 1 {
            issue["state"] = json!("closed");
            issue["state_reason"] = json!("completed");
        } else {
            open.push(id.clone());
        }
        observations["issues"][id] = json!({"value": issue});
    }
    if roots.is_empty() {
        observations["home_open_issues"] = json!({"value": open});
    }
    let bundle = issue_dag_bundle::load(&bundle.to_string()).expect("fixture observations");
    let outcome = plan(
        &bundle.parameters,
        &RecordedForge::new(&bundle.observations),
    )
    .expect("plan");
    artifacts::graph(&bundle.parameters, &outcome, None)
        .expect("graph")
        .expect("ok plan")
}

fn invoke(dag: &Value, args: &[&str]) -> Output {
    let dir = tempfile::tempdir().expect("scratch");
    for tool in ["git", "gh"] {
        fixture_executable::write(
            &dir.path().join(tool),
            "#!/bin/sh\necho called >> \"$LOG\"\nexit 1\n",
            0o755,
        );
    }
    let log = dir.path().join("calls");
    fs::write(&log, "").expect("read log");
    fs::write(dir.path().join("dag.json"), artifacts::json(dag)).expect("save graph");
    let out = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
        .current_dir(dir.path())
        .env_clear()
        .env("PATH", dir.path())
        .env("LOG", &log)
        .arg("neighborhood")
        .args(args)
        .output()
        .expect("query");
    assert_eq!(
        fs::read_to_string(log).expect("calls"),
        "",
        "offline query invoked gh or git"
    );
    out
}

fn lines(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .expect("UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("JSON line"))
        .collect()
}

fn validate(bytes: &[u8]) {
    let mut child = Command::new("python3")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests"))
        .args(["-B", "validate_lines.py"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("validator");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(bytes)
        .expect("lines");
    let out = child.wait_with_output().expect("validation");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

fn query(dag: &Value, focus: &str, extra: &[&str]) -> Value {
    let mut args = vec!["--from-dag", "dag.json", "--focus", focus];
    args.extend_from_slice(extra);
    let out = invoke(dag, &args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    validate(&out.stdout);
    let reports: Vec<_> = lines(&out.stdout)
        .into_iter()
        .filter(|line| line["_schema"]["id"] == "taskalisk.neighborhood")
        .collect();
    assert_eq!(reports.len(), 1);
    reports.into_iter().next().expect("report")
}

#[test]
fn skill_claim_neighborhood_lines() {
    let dag = capture(&[], 0);
    let result = query(&dag, "O/R#2", &[]);
    assert_eq!(result["artifact_hash"], dag["artifact_hash"]);
    assert_eq!(result["source"]["repository"], "o/r");
    assert_eq!(result["source"]["roots"], json!([]));
    assert_eq!(result["focus"]["id"], FOCUS);
    assert_eq!(
        result["predecessors"]["items"],
        json!([{"id":"o/r#1","completed":true}])
    );
    let successors = &result["successors"];
    assert_eq!(successors["coverage"], "complete");
    assert_eq!(successors["observed"], 4);
    let items = successors["items"].as_array().expect("successors");
    assert_eq!(
        items.iter().map(|n| &n["id"]).collect::<Vec<_>>(),
        ["o/r#3", "o/r#4", "o/r#5", "o/r#9"]
    );
    assert_eq!(items[0]["after_completion"], "unblocked");
    assert_eq!(items[0]["remaining_blockers"]["items"], json!([]));
    assert_eq!(items[1]["after_completion"], "blocked");
    assert_eq!(
        items[1]["remaining_blockers"]["items"],
        json!(["o/r#7", "o/r#8"])
    );
    assert_eq!(items[2]["after_completion"], "held");
    assert_eq!(items[2]["hold_reasons"], json!(["parked"]));
    assert_eq!(items[3]["remaining_blockers"]["items"], json!(["o/r#3"]));
    assert!(!result.to_string().contains("o/r#6"));
}

#[test]
fn empty_home_successor_set_is_complete() {
    let result = query(&capture(&[], 0), "o/r#6", &[]);
    assert_eq!(
        result["successors"],
        json!({"items":[],"coverage":"complete","observed":0,"truncated":false})
    );
}

#[test]
fn a_rooted_capture_does_not_rule_out_successors() {
    let result = query(&capture(&[FOCUS], 0), FOCUS, &[]);
    assert_eq!(result["source"]["roots"], json!([FOCUS]));
    assert_eq!(result["predecessors"]["coverage"], "complete");
    assert_eq!(
        result["successors"],
        json!({"items":[],"coverage":"unknown","observed":0,"truncated":false})
    );
}

#[test]
fn missing_scope_evidence_never_proves_completeness() {
    let mut dag = capture(&[], 0);
    dag["source"]
        .as_object_mut()
        .expect("source")
        .remove("roots");
    let result = query(&dag, "o/r#6", &[]);
    assert!(result["source"]["roots"].is_null());
    assert_eq!(result["successors"]["coverage"], "unknown");
}

#[test]
fn a_foreign_focus_is_not_covered_by_the_home_inventory() {
    let mut dag = capture(&[], 0);
    dag["source"]["repository"] = json!("o/elsewhere");
    let result = query(&dag, FOCUS, &[]);
    assert_eq!(result["successors"]["coverage"], "unknown");
    assert_eq!(result["successors"]["observed"], 4);
}

#[test]
fn an_existing_opaque_blocker_carries_no_predecessor_evidence() {
    let dag = serde_json::from_str(include_str!(
        "../../../tests/fixtures/render/artifacts/d7-no-frontmatter-is-opaque/dag.json"
    ))
    .expect("saved graph");
    let result = query(&dag, FOCUS, &[]);
    assert_eq!(result["predecessors"]["coverage"], "unknown");
    assert_eq!(result["focus"]["hold_reasons"], json!(["opaque"]));
}

#[test]
fn default_limit_caps_high_fan_out_in_issue_number_order() {
    let result = query(&capture(&[], 30), FOCUS, &[]);
    let successors = &result["successors"];
    assert_eq!(result["limit"], 20);
    assert_eq!(successors["observed"], 34);
    assert_eq!(successors["truncated"], true);
    assert_eq!(successors["items"].as_array().expect("items").len(), 20);
    assert_eq!(successors["items"][19]["id"], "o/r#25");
}

#[test]
fn rooted_and_truncated_are_independent_even_for_nested_lists() {
    let result = query(&capture(&["o/r#4", "o/r#5"], 0), FOCUS, &["--limit=1"]);
    assert_eq!(result["source"]["roots_truncated"], true);
    assert_eq!(result["source"]["roots"], json!(["o/r#4"]));
    let successors = &result["successors"];
    assert_eq!(successors["coverage"], "unknown");
    assert_eq!(successors["truncated"], true);
    assert_eq!(successors["items"][0]["after_completion"], "blocked");
    assert_eq!(
        successors["items"][0]["remaining_blockers"],
        json!({"observed":2,"truncated":true,"items":["o/r#7"]})
    );
}

#[test]
fn a_dangling_blocker_cannot_turn_into_an_unblocked_task() {
    let mut dag = capture(&[], 0);
    dag["nodes"]
        .as_array_mut()
        .expect("nodes")
        .retain(|node| node["id"] != "o/r#7");
    let out = invoke(&dag, &["--from-dag", "dag.json", "--focus", FOCUS]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        lines(&out.stderr)
            .iter()
            .any(|line| line["code"] == "dag.invalid")
    );
    validate(&out.stderr);
}

#[test]
fn a_missing_declaration_cannot_hide_an_open_blocker() {
    let mut dag = capture(&[], 0);
    dag["edges"]["declared"]
        .as_array_mut()
        .expect("edges")
        .retain(|edge| edge["from"] != "o/r#7");
    let out = invoke(&dag, &["--from-dag", "dag.json", "--focus", FOCUS]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        lines(&out.stderr)
            .iter()
            .any(|line| line["code"] == "dag.invalid")
    );
}

#[test]
fn a_done_node_cannot_silently_discharge_an_edge_recorded_as_open() {
    let mut dag = capture(&[], 0);
    for node in dag["nodes"].as_array_mut().expect("nodes") {
        if node["id"] == "o/r#7" || node["id"] == "o/r#8" {
            node["state"] = json!("done");
            for key in ["wave", "status", "opaque", "untrusted", "rank"] {
                node[key] = Value::Null;
            }
        }
    }
    let out = invoke(&dag, &["--from-dag", "dag.json", "--focus", FOCUS]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        lines(&out.stderr)
            .iter()
            .any(|line| line["code"] == "dag.invalid")
    );
}

#[test]
fn excessive_limits_are_refused_before_opening_the_dag() {
    let out = invoke(
        &Value::Null,
        &["--from-dag", "dag.json", "--focus", FOCUS, "--limit", "51"],
    );
    assert_eq!(out.status.code(), Some(3));
    assert!(
        lines(&out.stderr)[0]["problem"]
            .as_str()
            .expect("usage")
            .contains("--limit")
    );
    validate(&out.stderr);
}

#[test]
fn absent_focus_is_an_error_instead_of_an_empty_neighborhood() {
    let out = invoke(
        &capture(&[FOCUS], 0),
        &["--from-dag", "dag.json", "--focus", "o/r#6"],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(
        lines(&out.stderr)
            .iter()
            .any(|line| line["code"] == "neighborhood.focus_missing")
    );
}

#[test]
fn help_declares_offline_effects_and_the_result_schema() {
    let out = invoke(&Value::Null, &["--help"]);
    assert!(out.status.success());
    let help = lines(&out.stdout);
    assert!(
        help.iter()
            .any(|line| line["name"] == "neighborhood" && line["effects"]["network"] == false)
    );
    assert!(
        help.iter()
            .any(|line| line["id"] == "taskalisk.neighborhood" && line["version"] == "1.0.0")
    );
    validate(&out.stdout);
}

#[test]
fn consistent_edge_lists_cannot_hide_a_contradictory_wave() {
    let mut dag = capture(&[], 0);
    for list in ["declared", "reduced"] {
        dag["edges"][list]
            .as_array_mut()
            .expect("edges")
            .retain(|edge| !(edge["from"] == "o/r#3" && edge["to"] == "o/r#9"));
    }
    let out = invoke(&dag, &["--from-dag", "dag.json", "--focus", FOCUS]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        lines(&out.stderr)
            .iter()
            .any(|line| line["code"] == "dag.invalid")
    );
}

#[test]
fn human_neighborhood_names_successors_and_coverage() {
    let out = invoke(
        &capture(&[], 0),
        &["--from-dag", "dag.json", "--focus", FOCUS, "--human"],
    );
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).expect("prose");
    assert!(
        text.contains("successors (complete)") && text.contains("o/r#9  blocked"),
        "{text}"
    );
}
