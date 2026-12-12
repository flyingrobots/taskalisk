//! Public lifecycle audit entry point and the contracts it advertises.

use serde_json::Value;
use std::{fs, process::Command};

#[test]
fn skill_claim_audit_lines() {
    help_declares_the_read_only_lifecycle_audit_and_finding_schema();
}

#[test]
fn help_declares_the_read_only_lifecycle_audit_and_finding_schema() {
    let dir = std::env::temp_dir().join(format!("taskalisk-audit-help-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
        .args(["audit", "--help"])
        .current_dir(&dir)
        .output()
        .unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let command = lines.iter().find(|r| r["name"] == "audit").unwrap();
    assert_eq!(command["effects"]["writes"], serde_json::json!([]));
    assert!(
        lines
            .iter()
            .any(|r| r["event"] == "schema" && r["id"] == "taskalisk.lifecycle_finding")
    );
}

#[test]
fn replay_withholds_committed_work_until_a_trusted_pull_is_visible() {
    let dir = std::env::temp_dir().join(format!("taskalisk-audit-replay-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut bundle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/issue-dag/corpus/cases/graph/s2-ready-pull-request/bundle.json"
    ))
    .unwrap();
    let o = &mut bundle["observations"];
    let body = &mut o["issues"]["o/r#1"]["value"]["body"]["value"]["text"];
    *body = serde_json::json!(body.as_str().unwrap().replace(".status: blocked\n", ""));
    let pulls = o["home_open_pull_requests"]["value"].clone();
    o["lifecycle_local"] = serde_json::json!({"value":{"default_branch":"main","base":"a".repeat(40),"branches":[{"name":"task/1-work","head":"b".repeat(40),"ahead":1,"behind":0}]}});
    o["repository_open_pull_requests"] = serde_json::json!({});
    bundle["format"] = serde_json::json!("issue-dag/4");
    bundle["profile"] = serde_json::json!("taskalisk/lifecycle-audit/1");
    bundle["bundle"] = serde_json::json!("taskalisk-lifecycle-observations/1");
    for (inventory, selected) in [
        (serde_json::json!({"value":[]}), false),
        (
            serde_json::json!({"unavailable":"inventory unreadable"}),
            false,
        ),
        (serde_json::json!({"value":pulls}), true),
    ] {
        bundle["observations"]["home_open_pull_requests"] = inventory;
        fs::write(dir.join("bundle.json"), bundle.to_string()).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
            .args(["plan", "--from-bundle", "bundle.json", "--offline"])
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<Value> = String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let plan = lines.iter().find(|r| r["event"] == "plan").unwrap();
        assert_eq!(plan["frontier"], serde_json::json!(["o/r#1"]));
        assert_eq!(
            plan["batch"].as_array().unwrap().len(),
            usize::from(selected)
        );
        assert_eq!(lines.iter().any(|row| row["rule"] == "L2"), !selected);
    }
    fs::remove_dir_all(&dir).unwrap();
}
