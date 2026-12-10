//! Public lifecycle audit entry point and the contracts it advertises.

use serde_json::Value;
use std::{fs, process::Command};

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
