//! Runner sequencing with fixed local fixtures. No real agent is launched.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use taskalisk::runner::{
    AgentOutcome, AgentRun, AgentRunner, AgentSandbox, AgentSettings, AgentTarget,
    OperatorSettings, RunError, SandboxCommand, SandboxOperation,
};

#[derive(Default)]
struct FixtureSandbox {
    deny_verification: bool,
    credential: FixtureCredential,
    operations: Mutex<Vec<String>>,
    scopes: Mutex<Vec<BTreeSet<Repo>>>,
    prompt_path: Mutex<Option<PathBuf>>,
    pause_probe: Mutex<Option<ProbePause>>,
    /// Moves the private runtime owner during invocation, so its cleanup fails.
    displace_runtime: bool,
    displaced: Mutex<Option<PathBuf>>,
}

struct ProbePause {
    started: mpsc::SyncSender<()>,
    resume: mpsc::Receiver<()>,
}

#[derive(Default)]
enum FixtureCredential {
    #[default]
    Valid,
    Missing,
    TooShort,
}

impl AgentSandbox for FixtureSandbox {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        assert_eq!(target.worktree, target.worktree.canonicalize()?);
        assert!(matches!(
            target.issue.to_string().as_str(),
            "flyingrobots/taskalisk#13" | "another-owner/other-repo#13"
        ));
        self.scopes
            .lock()
            .expect("fixture scopes")
            .push(target.repositories.clone());
        if self.deny_verification {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "fixture policy refused",
            ));
        }
        Ok(())
    }

    fn prepare(
        &self,
        target: &AgentTarget<'_>,
        operation: SandboxOperation<'_>,
    ) -> io::Result<SandboxCommand> {
        let credential_valid_until = match (&operation, &self.credential) {
            (SandboxOperation::Probe { .. }, _) | (_, FixtureCredential::Missing) => None,
            (_, FixtureCredential::Valid) => Instant::now().checked_add(Duration::from_secs(60)),
            (_, FixtureCredential::TooShort) => {
                Instant::now().checked_add(Duration::from_millis(100))
            }
        };
        let issue = target.issue;
        self.scopes
            .lock()
            .expect("fixture scopes")
            .push(target.repositories.clone());
        let command = match operation {
            SandboxOperation::Probe { executable, .. } => {
                let pause = self.pause_probe.lock().expect("fixture probe pause").take();
                if let Some(ProbePause { started, resume }) = pause {
                    started.send(()).map_err(io::Error::other)?;
                    resume
                        .recv_timeout(Duration::from_secs(10))
                        .map_err(io::Error::other)?;
                }
                self.operations
                    .lock()
                    .expect("fixture operations")
                    .push(format!("{issue} probe {}", executable.to_string_lossy()));
                if executable == "missing" {
                    "exit 127"
                } else {
                    "exit 0"
                }
            }
            SandboxOperation::Invoke {
                argv,
                prompt_file,
                timeout,
            } => {
                assert_eq!(timeout, Duration::from_secs(2));
                self.operations
                    .lock()
                    .expect("fixture operations")
                    .push(format!("{issue} invoke {}", argv[0].to_string_lossy()));
                assert_eq!(fs::read_to_string(prompt_file)?, "fixture prompt");
                assert_eq!(
                    argv.get(1).map(OsString::as_os_str),
                    Some(prompt_file.as_os_str())
                );
                *self.prompt_path.lock().expect("fixture prompt path") = Some(prompt_file.into());
                if self.displace_runtime {
                    displace_owner(prompt_file, &self.displaced)?;
                }
                "test -z \"${HOME+x}\" || exit 22\ntest \"$TASKALISK_FIXTURE_VALUE\" = yes || exit 21\nexit 23"
            }
        };
        Ok(SandboxCommand {
            executable: "/bin/sh".into(),
            arguments: vec!["-c".into(), command.into()],
            environment: vec![("TASKALISK_FIXTURE_VALUE".into(), "yes".into())],
            credential_valid_until,
        })
    }
}

#[test]
fn a_launch_refuses_missing_or_insufficient_credential_lifetime() {
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);

    for credential in [FixtureCredential::Missing, FixtureCredential::TooShort] {
        let sandbox = FixtureSandbox {
            credential,
            ..FixtureSandbox::default()
        };
        let runner = AgentRunner::new(settings());
        let outcome = runner.run(
            Some(&sandbox),
            &AgentRun {
                target: AgentTarget {
                    issue: &issue,
                    worktree: worktree.path(),
                    repositories: &repositories,
                },
                prompt: "fixture prompt",
            },
        );
        assert!(
            matches!(outcome, Err(RunError::Io(ref error)) if error.kind() == io::ErrorKind::PermissionDenied),
            "{outcome:?}"
        );
        let path = sandbox
            .prompt_path
            .into_inner()
            .expect("fixture prompt path");
        assert!(!path.expect("prepared prompt file").exists());
    }
}

fn settings() -> OperatorSettings {
    OperatorSettings {
        agents: ["missing", "selected", "unused"]
            .map(|name| AgentSettings {
                name: name.into(),
                argv: vec![name.into(), "{prompt_file}".into()],
                timeout: Duration::from_secs(2),
            })
            .to_vec(),
        trust: Vec::new(),
        max_concurrent_agents: NonZeroUsize::MIN,
        seatbelt: None,
        github_broker: None,
        disk: None,
        ignored_repository_settings: false,
    }
}

#[test]
fn the_first_usable_agent_runs_once_even_if_its_invocation_fails() {
    let sandbox = FixtureSandbox::default();
    let runner = AgentRunner::new(settings());
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let outcome = runner.run(
        Some(&sandbox),
        &AgentRun {
            target: AgentTarget {
                issue: &issue,
                worktree: worktree.path(),
                repositories: &repositories,
            },
            prompt: "fixture prompt",
        },
    );
    assert!(
        matches!(outcome, Ok(AgentOutcome::Exited(status)) if status.code() == Some(23)),
        "{outcome:?}"
    );
    assert_eq!(
        *sandbox.operations.lock().expect("fixture operations"),
        [
            "flyingrobots/taskalisk#13 probe missing",
            "flyingrobots/taskalisk#13 probe selected",
            "flyingrobots/taskalisk#13 invoke selected",
        ]
    );
    let prompt_path = sandbox
        .prompt_path
        .into_inner()
        .expect("fixture prompt path")
        .expect("a prompt file was created");
    assert!(!prompt_path.exists());
}

#[test]
fn sandbox_preparation_receives_each_requests_repository_and_issue() {
    let sandbox = FixtureSandbox::default();
    let runner = AgentRunner::new(settings());
    let worktree = tempfile::tempdir().expect("fixture worktree");

    let mut expected_scopes = Vec::new();
    for reference in ["flyingrobots/taskalisk#13", "another-owner/other-repo#13"] {
        let issue = IssueRef::parse(reference).expect("issue reference");
        let repositories = BTreeSet::from([
            Repo::of(&issue),
            Repo::parse("shared-owner/dependency").expect("dependency repository"),
        ]);
        assert!(matches!(
            runner.run(Some(&sandbox), &AgentRun {
                target: AgentTarget { issue: &issue, worktree: worktree.path(), repositories: &repositories },
                prompt: "fixture prompt",
            }),
            Ok(AgentOutcome::Exited(status)) if status.code() == Some(23)
        ));
        expected_scopes.extend(std::iter::repeat_n(repositories, 4));
    }

    let operations = sandbox.operations.lock().expect("fixture operations");
    assert_eq!(
        *operations,
        [
            "flyingrobots/taskalisk#13 probe missing",
            "flyingrobots/taskalisk#13 probe selected",
            "flyingrobots/taskalisk#13 invoke selected",
            "another-owner/other-repo#13 probe missing",
            "another-owner/other-repo#13 probe selected",
            "another-owner/other-repo#13 invoke selected",
        ]
    );
    assert_eq!(
        *sandbox.scopes.lock().expect("fixture scopes"),
        expected_scopes
    );
}

#[test]
fn a_request_without_a_trusted_sandbox_is_refused() {
    let mut operator = settings();
    operator.agents[0]
        .argv
        .push("--dangerously-skip-permissions".into());
    let runner = AgentRunner::new(operator);
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    assert!(matches!(
        runner.run(
            None,
            &AgentRun {
                target: AgentTarget {
                    issue: &issue,
                    worktree: worktree.path(),
                    repositories: &repositories
                },
                prompt: "fixture prompt"
            }
        ),
        Err(RunError::SandboxRequired)
    ));
}

#[test]
fn a_sandbox_verification_refusal_prevents_any_agent_probe() {
    let sandbox = FixtureSandbox {
        deny_verification: true,
        ..FixtureSandbox::default()
    };
    let runner = AgentRunner::new(settings());
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let result = runner.run(
        Some(&sandbox),
        &AgentRun {
            target: AgentTarget {
                issue: &issue,
                worktree: worktree.path(),
                repositories: &repositories,
            },
            prompt: "fixture prompt",
        },
    );
    assert!(
        matches!(result, Err(RunError::Io(ref error)) if error.kind() == io::ErrorKind::PermissionDenied),
        "{result:?}"
    );
    assert!(
        sandbox
            .operations
            .lock()
            .expect("fixture operations")
            .is_empty()
    );
}

#[test]
fn sandbox_verification_alone_never_prepares_an_agent_process() {
    let sandbox = FixtureSandbox::default();
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    assert!(
        AgentRunner::verify_sandbox(
            Some(&sandbox),
            &AgentTarget {
                issue: &issue,
                worktree: worktree.path(),
                repositories: &repositories
            }
        )
        .is_ok()
    );
    assert!(
        sandbox
            .operations
            .lock()
            .expect("fixture operations")
            .is_empty()
    );
}

#[test]
fn sandbox_requests_without_authority_for_the_task_repository_are_refused() {
    let sandbox = FixtureSandbox::default();
    let runner = AgentRunner::new(settings());
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let other = Repo::parse("another-owner/other-repo").expect("repository");

    for repositories in [BTreeSet::new(), BTreeSet::from([other])] {
        let target = AgentTarget {
            issue: &issue,
            worktree: worktree.path(),
            repositories: &repositories,
        };
        assert!(matches!(
            AgentRunner::verify_sandbox(Some(&sandbox), &target),
            Err(RunError::IssueOutsideScope)
        ));
        assert!(matches!(
            runner.run(
                Some(&sandbox),
                &AgentRun {
                    target,
                    prompt: "fixture prompt"
                }
            ),
            Err(RunError::IssueOutsideScope)
        ));
    }
    assert!(sandbox.scopes.lock().expect("fixture scopes").is_empty());
    assert!(
        sandbox
            .operations
            .lock()
            .expect("fixture operations")
            .is_empty()
    );
}

#[test]
fn distinct_target_sessions_share_the_executor_concurrency_limit() {
    let worktree = tempfile::tempdir().expect("first worktree");
    let other_worktree = tempfile::tempdir().expect("second worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("first issue");
    let other_issue = IssueRef::parse("another-owner/other-repo#13").expect("second issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let other_repositories = BTreeSet::from([Repo::of(&other_issue)]);
    let first = AgentRun {
        target: AgentTarget {
            issue: &issue,
            worktree: worktree.path(),
            repositories: &repositories,
        },
        prompt: "fixture prompt",
    };
    let second = AgentRun {
        target: AgentTarget {
            issue: &other_issue,
            worktree: other_worktree.path(),
            repositories: &other_repositories,
        },
        prompt: "fixture prompt",
    };
    let (started, first_started) = mpsc::sync_channel(0);
    let (resume_first, resume) = mpsc::sync_channel(0);
    let first_sandbox = FixtureSandbox {
        pause_probe: Mutex::new(Some(ProbePause { started, resume })),
        ..FixtureSandbox::default()
    };
    let second_sandbox = FixtureSandbox::default();
    let runner = AgentRunner::new(settings());

    let during_first = std::thread::scope(|scope| {
        let invocation = scope.spawn(|| runner.run(Some(&first_sandbox), &first));
        first_started
            .recv_timeout(Duration::from_secs(10))
            .expect("first session entered its probe while holding a slot");
        let result = runner.run(Some(&second_sandbox), &second);
        resume_first.send(()).expect("resume first session");
        assert!(matches!(
            invocation.join().expect("first session joined"),
            Ok(AgentOutcome::Exited(status)) if status.code() == Some(23)
        ));
        result
    });
    assert!(
        matches!(during_first, Err(RunError::AtCapacity)),
        "{during_first:?}"
    );
    assert!(
        second_sandbox
            .operations
            .lock()
            .expect("fixture operations")
            .is_empty()
    );
    assert!(matches!(
        runner.run(Some(&second_sandbox), &second),
        Ok(AgentOutcome::Exited(status)) if status.code() == Some(23)
    ));
}

#[test]
fn a_cancelled_run_prepares_no_sandbox_command() {
    // Preparing a command issues the run's scoped credential, so a stopped
    // run must not reach the adapter at all.
    let sandbox = FixtureSandbox::default();
    let runner = AgentRunner::new(settings());
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let outcome = runner.run_until(
        Some(&sandbox),
        &AgentRun {
            target: AgentTarget {
                issue: &issue,
                worktree: worktree.path(),
                repositories: &repositories,
            },
            prompt: "fixture prompt",
        },
        &|| true,
    );
    assert!(
        matches!(outcome, Err(RunError::Io(ref error)) if error.kind() == io::ErrorKind::Interrupted),
        "{outcome:?}"
    );
    assert_eq!(
        *sandbox.operations.lock().expect("fixture operations"),
        Vec::<String>::new(),
        "no probe or invocation was prepared"
    );
}

/// Renames the prompt's owner directory. The cleanup process checks that its
/// working directory is still the owner it was given, so it then fails.
fn displace_owner(prompt_file: &Path, displaced: &Mutex<Option<PathBuf>>) -> io::Result<()> {
    let owner = prompt_file
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| io::Error::other("prompt file has no owner directory"))?;
    let mut moved = owner.as_os_str().to_owned();
    moved.push("-displaced");
    let moved = PathBuf::from(moved);
    fs::rename(owner, &moved)?;
    *displaced.lock().expect("fixture displaced owner") = Some(moved);
    Ok(())
}

fn run_with_displaced_runtime(credential: FixtureCredential) -> Result<AgentOutcome, RunError> {
    let sandbox = FixtureSandbox {
        credential,
        displace_runtime: true,
        ..FixtureSandbox::default()
    };
    let runner = AgentRunner::new(settings());
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let outcome = runner.run(
        Some(&sandbox),
        &AgentRun {
            target: AgentTarget {
                issue: &issue,
                worktree: worktree.path(),
                repositories: &repositories,
            },
            prompt: "fixture prompt",
        },
    );
    let displaced = sandbox
        .displaced
        .into_inner()
        .expect("fixture displaced owner")
        .expect("the invocation displaced the runtime owner");
    // The cleanup emptied the displaced owner before it refused to remove it.
    fs::remove_dir(&displaced).expect("remove the emptied displaced owner");
    outcome
}

#[test]
fn simultaneous_invocation_and_cleanup_failures_are_both_reported() {
    let outcome = run_with_displaced_runtime(FixtureCredential::Missing);
    match outcome {
        Err(RunError::CleanupFailed { run, cleanup }) => {
            assert!(
                matches!(*run, RunError::Io(ref error) if error.kind() == io::ErrorKind::PermissionDenied),
                "{run:?}"
            );
            assert_eq!(cleanup.to_string(), "private runtime could not be removed");
        }
        other => panic!("expected both the invocation and cleanup errors, got {other:?}"),
    }
}

#[test]
fn a_cleanup_failure_after_a_completed_invocation_is_reported() {
    let outcome = run_with_displaced_runtime(FixtureCredential::Valid);
    assert!(
        matches!(outcome, Err(RunError::Io(ref error)) if error.to_string() == "private runtime could not be removed"),
        "{outcome:?}"
    );
}
