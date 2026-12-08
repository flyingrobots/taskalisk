//! GitHub App token exchange over a local HTTP client double.

#![cfg(target_os = "macos")]

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::num::{NonZeroU32, NonZeroU64};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde_json::{Value, json};
use taskalisk::runner::{
    GitHubIssueCredentialIssuer, GitHubWriteCredential, IssuanceOutcome, ScopedGitHubDraftWriter,
    issuance_outcome,
};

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
    /bin/cat "${0%/*}/read-inventory" ;;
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
    check_read_inventory(&credential, &gh, fixture.path());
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

fn check_read_inventory(
    credential: &taskalisk::runner::GitHubIssueCredential,
    gh: &Path,
    directory: &Path,
) {
    let inventory = directory.join("read-inventory");
    for entry in [
        json!({"full_name":"flyingrobots/taskalisk"}),
        json!({"id":99,"full_name":"flyingrobots/taskalisk"}),
    ] {
        fs::write(
            &inventory,
            json!({"total_count":1,"repositories":[entry]}).to_string(),
        )
        .expect("unverified installation inventory");
        let Err(error) = credential.reader(gh) else {
            panic!("admitted a read credential without the approved repository ID");
        };
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    }
    fs::write(
        &inventory,
        r#"{"total_count":1,"repositories":[{"id":89,"full_name":"flyingrobots/taskalisk"}]}"#,
    )
    .expect("approved installation inventory");
}

#[test]
fn the_host_writer_mints_exact_permissions_and_creates_only_a_scoped_draft() {
    let fixture = tempfile::tempdir().expect("temporary fixture");
    let (curl, gh) = writer_fixture_executables(fixture.path());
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
    let Err(error) = credential.writer(&gh, "fixture_policy_token") else {
        panic!("a different repository ID passed writer verification");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    fs::write(
        &inventory,
        r#"{"total_count":1,"repositories":[{"id":89,"full_name":"flyingrobots/taskalisk"}]}"#,
    )
    .expect("exact repository identity");
    let ruleset = fixture.path().join("ruleset");
    let approved = r#"{"id":7,"target":"branch","enforcement":"active","bypass_actors":[]}"#;
    fs::write(&ruleset, approved).expect("branch ruleset fixture");
    check_writer_protection(&credential, &gh, fixture.path());
    fs::write(
        fixture.path().join("leading-rules"),
        json!(vec![json!({"type":"non_fast_forward"}); 100]).to_string(),
    )
    .expect("fill the first effective-rules page");
    for denied in [
        r#"{"id":7,"target":"branch","enforcement":"active"}"#,
        r#"{"id":7,"target":"branch","enforcement":"active","bypass_actors":[{"actor_type":"Integration","actor_id":123,"bypass_mode":"always"}]}"#,
    ] {
        fs::write(&ruleset, denied).expect("unacceptable ruleset fixture");
        let Err(error) = credential.writer(&gh, "fixture_policy_token") else {
            panic!("writer admitted an unavailable or bypassable ruleset");
        };
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    }
    fs::write(&ruleset, approved).expect("verifiable branch ruleset");
    let writer = credential
        .writer(&gh, "fixture_policy_token")
        .expect("independently scoped writer");
    assert_scoped_draft(&writer, &issue, fixture.path());
    assert_scoped_progress(&writer, &issue, fixture.path());

    response["permissions"]["administration"] = json!("write");
    fs::write(&response_path, response.to_string()).expect("overprivileged credential");
    let Err(error) = issuer.issue_writer(assertion, &scope, Duration::from_secs(60)) else {
        panic!("accepted administrative permissions");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

fn assert_scoped_draft(writer: &ScopedGitHubDraftWriter<'_>, issue: &IssueRef, directory: &Path) {
    let outside = IssueRef::parse("other/private#13").expect("unapproved repo");
    let draft = directory.join("draft");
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
                issue,
                "fork:topic",
                "Runner",
                "Closes flyingrobots/taskalisk#13"
            )
            .is_err()
    );
    let rules = directory.join("rules");
    let approved_rules = fs::read(&rules).expect("read verified branch rules");
    fs::write(&rules, r#"[{"ruleset_id":7,"type":"pull_request"}]"#)
        .expect("remove signature requirement");
    assert!(
        writer
            .create_draft(
                issue,
                "task/13-runner",
                "Runner",
                "Closes flyingrobots/taskalisk#13"
            )
            .is_err()
    );
    assert!(!draft.exists(), "refused writes never reach the provider");
    fs::write(&rules, approved_rules).expect("restore verified branch rules");
    assert_eq!(
        writer
            .create_draft(
                issue,
                "task/13-runner",
                "Runner",
                "Closes flyingrobots/taskalisk#13"
            )
            .expect("same-repo draft"),
        161
    );
    assert_eq!(
        fs::read_to_string(directory.join("activity")).expect("draft activity"),
        "draft\n"
    );
    let draft = fs::read_to_string(draft).expect("captured draft");
    assert!(draft.contains("Authorization: Bearer ghs_fixture_writer"));
    assert_eq!(
        curl_payload(&draft),
        json!({"base":"main","head":"task/13-runner",
                "draft":true,"title":"Runner","body":"Closes flyingrobots/taskalisk#13"})
    );
}

fn assert_scoped_progress(
    writer: &ScopedGitHubDraftWriter<'_>,
    issue: &IssueRef,
    directory: &Path,
) {
    let number = NonZeroU32::new(161).expect("draft number");
    let outside = IssueRef::parse("other/private#13").expect("unapproved repo");
    let commit = "abcdef0123456789abcdef0123456789abcdef01";
    let branch = "task/13-runner";
    assert!(
        writer
            .post_progress(&outside, number, branch, commit)
            .is_err()
    );
    assert!(
        writer
            .post_progress(issue, number, "some-other-branch", commit)
            .is_err()
    );
    assert!(
        writer
            .post_progress(issue, number, branch, &"0".repeat(40))
            .is_err()
    );
    assert!(
        writer
            .post_progress(issue, number, branch, "user-controlled comment")
            .is_err()
    );
    let draft_file = directory.join("progress-draft");
    let expected = json!({
        "number":161,
        "state":"open",
        "draft":true,
        "head":{"sha":commit,"ref":branch,"repo":{"id":89,"full_name":"flyingrobots/taskalisk"}},
        "base":{"ref":"main","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}}
    });
    let mut replaced = expected.clone();
    replaced["head"]["repo"]["id"] = json!(90);
    let mut other_number = expected.clone();
    other_number["number"] = json!(162);
    let mut wrong_base = expected.clone();
    wrong_base["base"]["ref"] = json!("other");
    let mut wrong_base_repository = expected.clone();
    wrong_base_repository["base"]["repo"]["id"] = json!(90);
    let mut ready = expected.clone();
    ready["draft"] = json!(false);
    let mut closed = expected.clone();
    closed["state"] = json!("closed");
    for refused in [
        replaced,
        other_number,
        wrong_base,
        wrong_base_repository,
        ready,
        closed,
    ] {
        fs::write(&draft_file, refused.to_string()).expect("unapproved draft fixture");
        assert!(writer.post_progress(issue, number, branch, commit).is_err());
    }
    fs::write(draft_file, expected.to_string()).expect("approved draft fixture");
    assert!(!directory.join("progress-comment").exists());

    let status = directory.join("progress-failure");
    fs::write(&status, "upstream failure").expect("unconfirmed POST fixture");
    assert!(writer.post_progress(issue, number, branch, commit).is_err());
    assert_eq!(
        fs::read_to_string(directory.join("activity")).expect("write log"),
        "draft\nprogress\n",
        "an unconfirmed POST is attempted once",
    );
    fs::remove_file(status).expect("restore the successful provider response");
    writer
        .post_progress(issue, number, branch, commit)
        .expect("publish the verified task head as a progress comment");
    let capture =
        fs::read_to_string(directory.join("progress-comment")).expect("captured progress POST");
    assert!(capture.contains("Authorization: Bearer ghs_fixture_writer"));
    assert_eq!(curl_payload(&capture), json!({"body": commit}));
    assert_eq!(
        fs::read_to_string(directory.join("activity")).expect("write log"),
        "draft\nprogress\nprogress\n"
    );
}

fn check_writer_protection(credential: &GitHubWriteCredential, gh: &Path, directory: &Path) {
    let rules = directory.join("rules");
    fs::write(&rules, r#"[{"ruleset_id":7,"type":"pull_request"}]"#)
        .expect("missing signature rule");
    let Err(error) = credential.writer(gh, "fixture_policy_token") else {
        panic!("writer admitted a repository without required signatures");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    fs::write(
        &rules,
        r#"[{"ruleset_id":7,"type":"pull_request"},{"ruleset_id":7,"type":"required_signatures"}]"#,
    )
    .expect("main rules without owners");
    let codeowners = directory.join("codeowners");
    fs::write(&codeowners, "").expect("provider reports CODEOWNERS");
    let Err(error) = credential.writer(gh, "fixture_policy_token") else {
        panic!("writer admitted a repository without required code-owner review");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    fs::remove_file(&codeowners).expect("provider reports no CODEOWNERS");
    // A repository with no CODEOWNERS needs only the other two protections.
    credential
        .writer(gh, "fixture_policy_token")
        .expect("no code-owner review needed");
    fs::write(&codeowners, "").expect("provider reports CODEOWNERS again");
    fs::write(&rules, r#"[{"ruleset_id":7,"type":"pull_request","parameters":{"require_code_owner_review":true}},{"ruleset_id":7,"type":"required_signatures"}]"#)
        .expect("main rules with code-owner review");
}

fn writer_fixture_executables(directory: &Path) -> (PathBuf, PathBuf) {
    let curl = directory.join("fixture-curl");
    let gh = directory.join("fixture-gh");
    for (path, script) in [
        (
            &curl,
            r#"#!/bin/sh
root=${0%/*}
request=$(/bin/cat)
case "$request" in
*'url = "https://api.github.com/app"'*)
    printf '%s\n200' '{"id":123}' ;;
*'/access_tokens'*)
    printf '%s' "$request" > "$root/issued"
    /bin/cat "$root/response"
    printf '\n201' ;;
*'/repos/flyingrobots/taskalisk/rules/branches/main'*)
    case "$request" in
        *'per_page=100&page=2'*) /bin/cat "$root/rules" ;;
        *) if test -f "$root/leading-rules"; then
               /bin/cat "$root/leading-rules"
           else
               /bin/cat "$root/rules"
           fi ;;
    esac
    printf '\n200' ;;
*'/repos/flyingrobots/taskalisk/rulesets/7?'*)
    case "$request" in *'Bearer fixture_policy_token"'*) ;; *) exit 77 ;; esac
    details=$(/bin/cat "$root/ruleset")
    printf '%s,"rules":%s}\n200' "${details%?}" "$(/bin/cat "$root/rules")" ;;
*'/repos/flyingrobots/taskalisk/contents/'*'CODEOWNERS?ref=main'*)
    if test -f "$root/codeowners"; then
        printf '%s\n200' '{"type":"file"}'
    else
        printf '\n404'
    fi ;;
*'/repos/flyingrobots/taskalisk/pulls/161"'*)
    if test -f "$root/progress-draft"; then
        /bin/cat "$root/progress-draft"
        printf '\n200'
    else
        printf '%s\n200' '{"number":161,"state":"open","draft":true,"head":{"sha":"abcdef0123456789abcdef0123456789abcdef01","ref":"task/13-runner","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}},"base":{"ref":"main","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}}}'
    fi ;;
*'/repos/flyingrobots/taskalisk/issues/161/comments"'*)
    printf '%s' "$request" > "$root/progress-comment"
    printf 'progress\n' >> "$root/activity"
    if test -f "$root/progress-failure"; then
        printf '%s\n502' '{"message":"upstream failure"}'
    else
        printf '%s\n201' '{"id":1000,"body":"abcdef0123456789abcdef0123456789abcdef01"}'
    fi ;;
*'/repos/flyingrobots/taskalisk/pulls'*)
    printf '%s' "$request" > "$root/draft"
    printf 'draft\n' >> "$root/activity"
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
    (curl, gh)
}

fn curl_payload(config: &str) -> Value {
    let quoted = config
        .lines()
        .find_map(|line| line.strip_prefix("data-binary = "))
        .expect("curl payload");
    let data: String = serde_json::from_str(quoted).expect("quoted JSON payload");
    serde_json::from_str(&data).expect("JSON API request")
}

/// A mint request that never launched is distinct from one whose outcome is
/// unknown, and an unknown outcome is reported once and never retried.
#[test]
fn an_unconfirmed_mint_is_distinct_from_an_unstarted_one_and_is_never_retried() {
    let fixture = tempfile::tempdir().expect("temporary fixture");
    let curl = issuance_fixture(fixture.path());
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("task");
    let scope = BTreeMap::from([(Repo::of(&issue), NonZeroU64::new(89).expect("repo id"))]);
    let issuer =
        GitHubIssueCredentialIssuer::new(&curl, NonZeroU64::new(42).expect("installation id"))
            .expect("host issuer");
    let assertion = "fixture-header.fixture-claims.fixture-signature";
    let log = fixture.path().join("requests");
    let mode = fixture.path().join("mode");
    let attempt = |reader: bool| {
        let _ = fs::remove_file(&log);
        let result = if reader {
            issuer
                .issue(assertion, &scope, Duration::from_secs(60))
                .map(|_| ())
        } else {
            issuer
                .issue_writer(assertion, &scope, Duration::from_secs(60))
                .map(|_| ())
        };
        let Err(error) = result else {
            panic!("an unconfirmed or refused mint admitted a credential");
        };
        let requests = fs::read_to_string(&log).unwrap_or_default();
        (issuance_outcome(&error), error, requests)
    };

    for (case, expected, requests) in [
        ("exit", IssuanceOutcome::Unconfirmed, "mint\n"),
        ("truncated", IssuanceOutcome::Unconfirmed, "mint\n"),
        ("no-status", IssuanceOutcome::Unconfirmed, "mint\n"),
        ("bad-gateway", IssuanceOutcome::Unconfirmed, "mint\n"),
        ("accepted", IssuanceOutcome::Unconfirmed, "mint\n"),
        ("foreign-token", IssuanceOutcome::Unconfirmed, "mint\n"),
        ("unprocessable", IssuanceOutcome::Refused, "mint\n"),
        ("overprivileged", IssuanceOutcome::Refused, "mint\nrevoke\n"),
        (
            "overprivileged-revoke-fails",
            IssuanceOutcome::Unconfirmed,
            "mint\nrevoke\n",
        ),
    ] {
        fs::write(&mode, case).expect("select the provider outcome");
        for reader in [true, false] {
            let (outcome, error, seen) = attempt(reader);
            assert_eq!(
                outcome,
                Some(expected),
                "{case} (reader: {reader}): {error}"
            );
            assert_eq!(
                seen, requests,
                "{case} (reader: {reader}) retried or skipped cleanup"
            );
            if expected == IssuanceOutcome::Unconfirmed {
                assert!(
                    error.to_string().contains("unconfirmed"),
                    "{case} does not tell the operator cleanup is unconfirmed: {error}"
                );
            }
        }
    }

    let Err(error) = issuer.issue("not-an-assertion", &scope, Duration::from_secs(60)) else {
        panic!("a malformed assertion was exchanged");
    };
    assert_eq!(issuance_outcome(&error), Some(IssuanceOutcome::NotStarted));

    fs::write(&mode, "exit").expect("an outcome the client would never report");
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o600)).expect("unlaunchable client");
    for reader in [true, false] {
        let (outcome, error, seen) = attempt(reader);
        assert_eq!(
            outcome,
            Some(IssuanceOutcome::NotStarted),
            "an unlaunched client (reader: {reader}): {error}"
        );
        assert_eq!(seen, "", "an unlaunched client made a request");
    }
}

fn issuance_fixture(directory: &Path) -> PathBuf {
    let expiry = Command::new("/bin/date")
        .args(["-u", "-v+30M", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .expect("fixture expiry");
    assert!(expiry.status.success());
    let expiry = String::from_utf8(expiry.stdout).expect("UTC expiry");
    let reader = json!({"token":"ghs_fixture_issued","expires_at":expiry.trim(),
                        "permissions":{"issues":"read","administration":"write"}});
    let writer = json!({"token":"ghs_fixture_issued","expires_at":expiry.trim(),
                        "permissions":{"contents":"write","issues":"write",
                                       "pull_requests":"write","administration":"write"}});
    fs::write(directory.join("overprivileged-read"), reader.to_string())
        .expect("overprivileged reader response");
    fs::write(directory.join("overprivileged-write"), writer.to_string())
        .expect("overprivileged writer response");
    let curl = directory.join("fixture-curl");
    fs::write(
        &curl,
        r#"#!/bin/sh
root=${0%/*}
request=$(/bin/cat)
mode=$(/bin/cat "$root/mode")
case "$request" in
*'/access_tokens'*)
    printf 'mint\n' >> "$root/requests"
    case "$request" in
        *contents*) issued="$root/overprivileged-write" ;;
        *) issued="$root/overprivileged-read" ;;
    esac
    case "$mode" in
    exit) exit 28 ;;
    truncated) printf '%s\n201' '{"token":"ghs_fixture_iss' ;;
    no-status) printf '%s' '{"token":"ghs_fixture_issued"}' ;;
    bad-gateway) printf '%s\n502' '{"message":"Bad Gateway"}' ;;
    accepted) printf '%s\n200' '{"message":"accepted"}' ;;
    foreign-token) printf '%s\n201' '{"token":"gho_fixture_other","expires_at":"2099-01-01T00:00:00Z","permissions":{}}' ;;
    unprocessable) printf '%s\n422' '{"message":"Validation Failed"}' ;;
    overprivileged*) /bin/cat "$issued"; printf '\n201' ;;
    *) exit 76 ;;
    esac ;;
*'url = "https://api.github.com/installation/token"'*)
    printf 'revoke\n' >> "$root/requests"
    case "$mode" in
    *revoke-fails) printf '%s\n500' '{"message":"Server Error"}' ;;
    *) printf '\n204' ;;
    esac ;;
*'url = "https://api.github.com/app"'*)
    printf 'app\n' >> "$root/requests"
    printf '%s\n200' '{"id":123}' ;;
*) exit 77 ;;
esac
"#,
    )
    .expect("write issuance fixture");
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).expect("owned executable");
    curl
}
