//! Connects the operator-side signer, issuer, reader, and scoped socket.

#![cfg(target_os = "macos")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroU64;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use issue_dag_core::{IssueRef, Repo};
use taskalisk::runner::{
    AgentTarget, GitHubAppSigner, GitHubIssueCredentialIssuer, HostGitHubIssueBroker,
    read_broker_issue,
};

#[test]
fn configured_broker_serves_only_the_approved_run_and_removes_its_socket() {
    let host = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .expect("private host configuration");
    let worktree = tempfile::tempdir().expect("task worktree");
    let key = host.path().join("fixture.pem");
    let output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&key)
        .expect("fixture key file");
    fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).expect("private RSA key");
    assert!(
        Command::new("/usr/bin/openssl")
            .args(["genrsa", "2048"])
            .stdout(output)
            .stderr(Stdio::null())
            .status()
            .expect("generate ephemeral RSA key")
            .success()
    );

    let http_client = executable(
        host.path(),
        "fixture-curl",
        r#"#!/bin/sh
/bin/cat > "${0%/*}/mint-request"
expires=$(/bin/date -u -v+30M '+%Y-%m-%dT%H:%M:%SZ') || exit 71
printf '{"token":"ghs_fixture_credential","expires_at":"%s","permissions":{"issues":"read"}}\n201' "$expires"
"#,
    );
    let reader = executable(
        host.path(),
        "fixture-gh",
        r#"#!/bin/sh
test "$GH_TOKEN" = "ghs_fixture_credential" || exit 72
case "$6" in
installation/repositories'?per_page=100&page=1')
    printf '%s\n' '{"total_count":1,"repositories":[{"full_name":"flyingrobots/taskalisk"}]}' ;;
repos/flyingrobots/taskalisk/issues/13)
    printf '%s\n' '{"number":13,"repository_url":"https://api.github.com/repos/flyingrobots/taskalisk","title":"Broker integration","state":"open"}' ;;
*) exit 73 ;;
esac
"#,
    );
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("approved issue");
    let outside = IssueRef::parse("other/private#1").expect("unapproved issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let mappings = BTreeMap::from([(
        Repo::of(&issue),
        NonZeroU64::new(89).expect("repository id"),
    )]);
    let target = AgentTarget {
        issue: &issue,
        worktree: worktree.path(),
        repositories: &repositories,
    };
    let signer =
        GitHubAppSigner::new("Iv1.fixture", &key, worktree.path()).expect("operator signer");
    let issuer = GitHubIssueCredentialIssuer::new(
        &http_client,
        NonZeroU64::new(42).expect("numeric installation id"),
    )
    .expect("host issuer");
    let authority = HostGitHubIssueBroker::new(&signer, &issuer, &reader, &mappings);
    let timeout = Duration::from_secs(30);

    let other_scope = BTreeSet::from([Repo::of(&issue), Repo::of(&outside)]);
    let wider = AgentTarget {
        repositories: &other_scope,
        ..target
    };
    assert_eq!(
        authority
            .with_session(&wider, timeout, |_| panic!(
                "unapproved scope reached callback"
            ))
            .expect_err("reject unapproved repository")
            .kind(),
        ErrorKind::PermissionDenied
    );
    assert!(!host.path().join("mint-request").exists());

    let endpoint = authority
        .with_session(&target, timeout, |broker| {
            broker.verify(&target).expect("ready scoped broker");
            let wrong = AgentTarget {
                issue: &IssueRef::parse("flyingrobots/taskalisk#14").expect("different issue"),
                ..target
            };
            assert!(broker.verify(&wrong).is_err());
            assert!(
                broker
                    .grant(&target, timeout + Duration::from_secs(1))
                    .is_err()
            );
            let grant = broker.grant(&target, timeout).expect("admitted grant");
            for _ in 0..2 {
                assert_eq!(
                    read_broker_issue(&grant.socket, &issue).expect("broker issue result")["title"],
                    "Broker integration"
                );
                assert_eq!(
                    read_broker_issue(&grant.socket, &outside)
                        .expect_err("outside grant")
                        .kind(),
                    ErrorKind::PermissionDenied
                );
            }
            grant.socket
        })
        .expect("broker session");
    assert!(!endpoint.exists(), "closed session owns no socket");
    let mint = fs::read_to_string(host.path().join("mint-request")).expect("signed request");
    let header = mint
        .lines()
        .find_map(|line| line.strip_prefix("header = \"Authorization: Bearer "))
        .expect("private assertion");
    assert_eq!(header.trim_end_matches('"').split('.').count(), 3);
}

fn executable(directory: &Path, name: &str, contents: &str) -> PathBuf {
    let path = directory.join(name);
    fs::write(&path, contents).expect("write executable fixture");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).expect("fixture executable");
    path
}
