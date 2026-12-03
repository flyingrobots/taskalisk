//! GitHub App token exchange over a local HTTP client double.

#![cfg(target_os = "macos")]

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroU64;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde_json::{Value, json};
use taskalisk::runner::GitHubIssueCredentialIssuer;

#[test]
fn exchanges_an_app_assertion_for_a_verified_issue_reader() {
    let fixture = tempfile::tempdir().expect("temporary fixture");
    let client = fixture.path().join("curl-fixture");
    fs::write(
        &client,
        r#"#!/bin/sh
test "$1" = "--disable" || exit 71
test -z "${GH_TOKEN+x}" || exit 72
test -z "${GITHUB_TOKEN+x}" || exit 73
test -z "${HTTPS_PROXY+x}" || exit 74
/bin/cat > "${0%/*}/request"
/bin/cat "${0%/*}/response"
printf '\n201'
"#,
    )
    .expect("write HTTP fixture");
    fs::set_permissions(&client, fs::Permissions::from_mode(0o700)).expect("executable fixture");
    let gh = fixture.path().join("gh-fixture");
    fs::write(
        &gh,
        r#"#!/bin/sh
test "$GH_TOKEN" = "ghs_fixture_credential" || exit 75
case "$6" in
installation/repositories'?per_page=100&page=1')
    printf '%s\n' '{"total_count":1,"repositories":[{"full_name":"flyingrobots/taskalisk"}]}' ;;
repos/flyingrobots/taskalisk/issues/13)
    printf '%s\n' '{"number":13,"repository_url":"https://api.github.com/repos/flyingrobots/taskalisk","title":"Authorized issue","state":"open"}' ;;
*) exit 76 ;;
esac
"#,
    )
    .expect("write reader fixture");
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o700)).expect("executable fixture");

    let expiry = Command::new("/bin/date")
        .args(["-u", "-v+30M", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .expect("get fixture expiry");
    assert!(expiry.status.success());
    let expires_at = String::from_utf8(expiry.stdout).expect("UTC timestamp");
    let mut response = json!({
        "token": "ghs_fixture_credential",
        "expires_at": expires_at.trim(),
        "permissions": {"issues": "read", "metadata": "read"}
    });
    let response_path = fixture.path().join("response");
    fs::write(&response_path, response.to_string()).expect("installation token fixture");

    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("approved issue");
    let approved = BTreeMap::from([(
        Repo::of(&issue),
        NonZeroU64::new(89).expect("repository id"),
    )]);
    let issuer =
        GitHubIssueCredentialIssuer::new(&client, NonZeroU64::new(42).expect("installation id"))
            .expect("host issuer");
    let assertion = "fixture-header.fixture-claims.fixture-signature";
    let credential = issuer
        .issue(assertion, &approved, Duration::from_secs(60))
        .expect("GitHub-issued scoped credential");
    assert!(credential.valid_until() > Instant::now() + Duration::from_secs(60));
    let request = fs::read_to_string(fixture.path().join("request")).expect("captured request");
    assert!(request.contains("https://api.github.com/app/installations/42/access_tokens"));
    assert!(request.contains(&format!("Authorization: Bearer {assertion}")));
    let quoted_data = request
        .lines()
        .find_map(|line| line.strip_prefix("data-binary = "))
        .expect("curl request data");
    let json_body: String = serde_json::from_str(quoted_data).expect("quoted curl data");
    let payload: Value = serde_json::from_str(&json_body).expect("JSON request");
    assert_eq!(
        payload,
        json!({"repository_ids":[89],"permissions":{"issues":"read"}})
    );
    let reader = credential
        .reader(&gh)
        .expect("independently verified inventory");
    assert_eq!(
        reader.read(&issue).expect("issued credential")["title"],
        "Authorized issue"
    );

    let Err(error) = issuer.issue(assertion, &approved, Duration::from_mins(45)) else {
        panic!("accepted a token whose expiry cannot cover the run");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);

    response["permissions"]["contents"] = json!("write");
    fs::write(&response_path, response.to_string()).expect("overprivileged token fixture");
    let Err(error) = issuer.issue(assertion, &approved, Duration::from_secs(60)) else {
        panic!("accepted a response with write permission");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}
