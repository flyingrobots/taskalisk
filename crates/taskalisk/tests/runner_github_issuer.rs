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

#[test]
fn the_host_writer_mints_exact_permissions_and_creates_only_a_scoped_draft() {
    let fixture = tempfile::tempdir().expect("temporary fixture");
    let curl = fixture.path().join("fixture-curl");
    let gh = fixture.path().join("fixture-gh");
    for (path, script) in [
        (
            &curl,
            r#"#!/bin/sh
root=${0%/*}
request=$(/bin/cat)
case "$request" in
*'/access_tokens'*)
    printf '%s' "$request" > "$root/issued"
    /bin/cat "$root/response"
    printf '\n201' ;;
*'/repos/flyingrobots/taskalisk/pulls'*)
    printf '%s' "$request" > "$root/draft"
    printf '%s\n201' '{"number":161,"draft":true,"head":{"ref":"task/13-runner","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}},"base":{"ref":"main","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}}}' ;;
*) exit 76 ;;
esac
"#,
        ),
        (
            &gh,
            r#"#!/bin/sh
test "$GH_TOKEN" = ghs_fixture_writer || exit 71
test -z "${GITHUB_TOKEN+x}" || exit 72
test "$6" = 'installation/repositories?per_page=100&page=1' || exit 73
/bin/cat "${0%/*}/inventory"
"#,
        ),
    ] {
        fs::write(path, script).expect("write executable fixture");
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).expect("owned executable");
    }
    let expiry = Command::new("/bin/date")
        .args(["-u", "-v+30M", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .expect("fixture expiry");
    assert!(expiry.status.success());
    let expiry = String::from_utf8(expiry.stdout).expect("UTC expiry");
    let permissions = json!({"contents":"write","issues":"write","pull_requests":"write"});
    let mut response = json!({"token":"ghs_fixture_writer","expires_at":expiry.trim(),
                              "permissions":{"contents":"write","issues":"write","pull_requests":"write",
                              "metadata":"read"}});
    let response_path = fixture.path().join("response");
    fs::write(&response_path, response.to_string()).expect("issuer response");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("task");
    let outside = IssueRef::parse("other/private#13").expect("unapproved repo");
    let scope = BTreeMap::from([(Repo::of(&issue), NonZeroU64::new(89).expect("repo id"))]);
    let issuer =
        GitHubIssueCredentialIssuer::new(&curl, NonZeroU64::new(42).expect("installation id"))
            .expect("host issuer");
    let assertion = "fixture-header.fixture-claims.fixture-signature";

    let credential = issuer
        .issue_writer(assertion, &scope, Duration::from_secs(60))
        .expect("scoped write credential");
    let mint = fs::read_to_string(fixture.path().join("issued")).expect("captured mint request");
    assert_eq!(
        curl_payload(&mint),
        json!({"repository_ids":[89],"permissions":permissions})
    );
    let inventory = fixture.path().join("inventory");
    fs::write(
        &inventory,
        r#"{"total_count":1,"repositories":[{"id":99,"full_name":"flyingrobots/taskalisk"}]}"#,
    )
    .expect("different repository identity");
    let Err(error) = credential.writer(&gh) else {
        panic!("a different repository ID passed writer verification");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    fs::write(
        &inventory,
        r#"{"total_count":1,"repositories":[{"id":89,"full_name":"flyingrobots/taskalisk"}]}"#,
    )
    .expect("exact repository identity");
    let writer = credential.writer(&gh).expect("independently scoped writer");
    let draft = fixture.path().join("draft");
    assert!(
        writer
            .create_draft(
                &outside,
                "task/13-runner",
                "Runner",
                "Closes other/private#13"
            )
            .is_err()
    );
    assert!(
        writer
            .create_draft(
                &issue,
                "fork:topic",
                "Runner",
                "Closes flyingrobots/taskalisk#13"
            )
            .is_err()
    );
    assert!(!draft.exists(), "refused writes never reach the provider");
    assert_eq!(
        writer
            .create_draft(
                &issue,
                "task/13-runner",
                "Runner",
                "Closes flyingrobots/taskalisk#13"
            )
            .expect("same-repo draft"),
        161
    );
    let draft = fs::read_to_string(draft).expect("captured draft");
    assert!(draft.contains("Authorization: Bearer ghs_fixture_writer"));
    assert_eq!(
        curl_payload(&draft),
        json!({"base":"main","head":"task/13-runner",
                "draft":true,"title":"Runner","body":"Closes flyingrobots/taskalisk#13"})
    );

    response["permissions"]["administration"] = json!("write");
    fs::write(&response_path, response.to_string()).expect("overprivileged credential");
    let Err(error) = issuer.issue_writer(assertion, &scope, Duration::from_secs(60)) else {
        panic!("accepted administrative permissions");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

fn curl_payload(config: &str) -> Value {
    let quoted = config
        .lines()
        .find_map(|line| line.strip_prefix("data-binary = "))
        .expect("curl payload");
    let data: String = serde_json::from_str(quoted).expect("quoted JSON payload");
    serde_json::from_str(&data).expect("JSON API request")
}
