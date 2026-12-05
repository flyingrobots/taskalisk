//! Explicit opt-in verification of the existing-authority runner against GitHub.

#![cfg(target_os = "macos")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::time::Duration;

use issue_dag_core::{IssueRef, Repo};
use taskalisk::runner::{
    AgentOutcome, AgentRun, AgentRunner, AgentSettings, AgentTarget, ConfiguredGitHubBroker,
    GitHubScopeAuthority, SeatbeltSandbox, load_operator_settings,
};

const RUNNER_ISSUE: &str = "flyingrobots/taskalisk#13";
const TASKALISK_REPOSITORY_ID: u64 = 1_450_491_487;
const TIMEOUT: Duration = Duration::from_secs(30);

#[test]
#[ignore = "requires an operator-owned GitHub App installation and host ruleset reader"]
fn live_installation_authenticates_a_confined_github_read() {
    let config = PathBuf::from(
        std::env::var_os("TASKALISK_TEST_LIVE_CONFIG_DIR").expect("live test operator directory"),
    );
    let policy_reader =
        std::env::var("TASKALISK_TEST_LIVE_POLICY_TOKEN").expect("separate host ruleset reader");
    let worktree = tempfile::tempdir_in("/tmp").expect("isolated native checkout");
    fs::create_dir_all(worktree.path().join(".git/objects")).expect("local object store");

    let mut settings =
        load_operator_settings(&config, worktree.path()).expect("trusted operator settings");
    let github = settings
        .github_broker
        .take()
        .expect("host GitHub App settings");
    let seatbelt = settings.seatbelt.take().expect("native Seatbelt settings");
    let configured = ConfiguredGitHubBroker::new(&github, worktree.path())
        .expect("configured production broker");

    let issue = IssueRef::parse(RUNNER_ISSUE).expect("Taskalisk runner issue");
    let repository = Repo::of(&issue);
    let repositories = BTreeSet::from([repository.clone()]);
    let ids = BTreeMap::from([(
        repository,
        NonZeroU64::new(TASKALISK_REPOSITORY_ID).expect("public Taskalisk repository ID"),
    )]);
    let target = AgentTarget {
        issue: &issue,
        worktree: worktree.path(),
        repositories: &repositories,
    };

    settings.agents = vec![AgentSettings {
        name: "GitHub installation inventory".into(),
        argv: vec![
            github
                .gh
                .to_str()
                .expect("UTF-8 GitHub executable path")
                .into(),
            "api".into(),
            "--method".into(),
            "GET".into(),
            "installation/repositories?per_page=100".into(),
            "--jq".into(),
            format!(
                r#"if .total_count == 1 and (.repositories | length) == 1 and .repositories[0].id == {TASKALISK_REPOSITORY_ID} then empty else error("unexpected installation scope") end"#
            ),
        ],
        timeout: TIMEOUT,
    }];
    let runner = AgentRunner::new(settings);
    let authority = configured.for_scope(&ids, GitHubScopeAuthority::Existing);
    let request = AgentRun { target, prompt: "" };
    let outcome = authority
        .with_legacy_session(&request.target, TIMEOUT, &policy_reader, |access| {
            let sandbox = SeatbeltSandbox::from_settings(access, &seatbelt)
                .expect("native sandbox")
                .with_legacy_github_access(access);
            runner.run(Some(&sandbox), &request)
        })
        .expect("verified installation session and confirmed credential revocation")
        .expect("bounded native GitHub read");
    assert!(matches!(outcome, AgentOutcome::Exited(exit) if exit.success()));
}
