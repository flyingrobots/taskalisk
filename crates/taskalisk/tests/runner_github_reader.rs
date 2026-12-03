//! Scoped GitHub reader checks with a local gh executable fixture.

#![cfg(target_os = "macos")]

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use taskalisk::runner::ScopedGitHubIssueReader;

#[test]
fn scoped_reader_verifies_installation_repositories_and_issue_identity() {
    let fixture = tempfile::tempdir().expect("private test fixture");
    let executable = fixture.path().join("fixture-gh");
    let inventory = fixture.path().join("inventory");
    let issue_data = fixture.path().join("issue");
    let calls = fixture.path().join("calls");
    fs::write(
        &executable,
        r#"#!/bin/sh
test "$GH_TOKEN" = "ghs_fixture_credential" || exit 71
test -z "${GITHUB_TOKEN+x}" || exit 72
test "$1 $2 $3 $4 $5" = "api --hostname github.com --method GET" || exit 73
case "$6" in
installation/repositories'?per_page=100&page=1') /bin/cat "${0%/*}/inventory" ;;
repos/flyingrobots/taskalisk/issues/13)
  printf '%s\n' issue >> "${0%/*}/calls"
  /bin/cat "${0%/*}/issue"
  ;;
*) exit 74 ;;
esac
"#,
    )
    .expect("fake gh executable");
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700))
        .expect("fixture executable");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("in-scope issue");
    let outside = IssueRef::parse("another-owner/private#13").expect("out-of-scope issue");
    let approved = BTreeSet::from([Repo::of(&issue)]);
    let token = "ghs_fixture_credential";
    let expires_at = Instant::now() + Duration::from_secs(30);

    fs::write(
        &inventory,
        r#"{"total_count":2,"repositories":[{"full_name":"flyingrobots/taskalisk"},{"full_name":"another-owner/private"}]}"#,
    )
    .expect("overbroad installation inventory");
    let Err(error) = ScopedGitHubIssueReader::new(&executable, token, &approved, expires_at) else {
        panic!("accepted an overbroad installation credential");
    };
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);

    fs::write(
        &inventory,
        r#"{"total_count":1,"repositories":[{"full_name":"FlyingRobots/Taskalisk"}]}"#,
    )
    .expect("exact installation inventory");
    let reader = ScopedGitHubIssueReader::new(&executable, token, &approved, expires_at)
        .expect("authorized installation credential");
    assert_eq!(
        reader.read(&outside).expect_err("outside scope").kind(),
        ErrorKind::PermissionDenied
    );
    assert!(!calls.exists(), "the out-of-scope read did not call GitHub");

    fs::write(
        &issue_data,
        r#"{"number":13,"repository_url":"https://api.github.com/repos/FlyingRobots/Taskalisk","title":"Fixture","body":"Scope verified","state":"open"}"#,
    )
    .expect("exact issue response");
    let result = reader.read(&issue).expect("read authorized issue");
    assert_eq!(result["title"], "Fixture");
    assert_eq!(result["body"], "Scope verified");

    fs::write(
        &issue_data,
        r#"{"number":13,"repository_url":"https://api.github.com/repos/another-owner/private","title":"Wrong repository","body":null,"state":"open"}"#,
    )
    .expect("mismatched issue response");
    assert_eq!(
        reader.read(&issue).expect_err("wrong identity").kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        fs::read_to_string(calls).expect("fixture calls"),
        "issue\nissue\n"
    );
}
