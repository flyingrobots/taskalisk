//! Verifies that `GhForge::pull_request_gate` captures `base_sha` (`baseRefOid`)
//! and `integration_sha` (`mergeCommit.oid`) while preserving backward
//! compatibility when either field is absent or null (flyingrobots/axio#49).
#![cfg(unix)]

mod fake;

use fake::Fake;
use serde_json::json;

const HEAD: &str = "1111111111111111111111111111111111111111";
const BASE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INTEGRATION: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn pull_request_gate_captures_base_sha_and_integration_sha() {
    let fake = Fake::new(&json!({
        "home": "o/r",
        "issues": {},
        "blocked_by": {},
        "pull_gate": {
            "o/r#5": {
                "head": HEAD,
                "base": "main",
                "base_sha": BASE,
                "integration_sha": INTEGRATION,
                "comments": [],
                "contexts": [],
            }
        },
        "pull_gate_rules": {"o/r": {"main": []}},
    }));
    let gate = fake
        .forge("o/r")
        .pull_request_gate(5)
        .expect("pull_request_gate succeeds");
    assert_eq!(gate.head, HEAD);
    assert_eq!(gate.base, "main");
    assert_eq!(gate.base_sha.as_deref(), Some(BASE));
    assert_eq!(gate.integration_sha.as_deref(), Some(INTEGRATION));
    assert!(
        fake.calls()
            .iter()
            .any(|call| call.iter().any(|arg| arg.contains("baseRefOid")))
    );
}

#[test]
fn pull_request_gate_defaults_missing_coordinates_to_none() {
    let fake = Fake::new(&json!({
        "home": "o/r",
        "issues": {},
        "blocked_by": {},
        "pull_gate": {
            "o/r#6": {
                "head": HEAD,
                "base": "main",
                "comments": [],
                "contexts": [],
            }
        },
        "pull_gate_rules": {"o/r": {"main": []}},
    }));
    let gate = fake
        .forge("o/r")
        .pull_request_gate(6)
        .expect("pull_request_gate succeeds without base_sha/integration_sha");
    assert_eq!(gate.head, HEAD);
    assert_eq!(gate.base, "main");
    assert_eq!(gate.base_sha, None);
    assert_eq!(gate.integration_sha, None);
}
