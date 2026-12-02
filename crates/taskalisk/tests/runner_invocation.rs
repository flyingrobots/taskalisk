//! Runner sequencing with fixed local fixtures. No real agent is launched.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::ffi::OsString;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use issue_dag_core::IssueRef;
use taskalisk::runner::{
    AgentOutcome, AgentRun, AgentRunner, AgentSandbox, AgentSettings, OperatorSettings, RunError,
    SandboxCommand, SandboxOperation,
};

#[derive(Default)]
struct FixtureSandbox {
    deny_verification: bool,
    operations: Mutex<Vec<String>>,
    prompt_path: Mutex<Option<PathBuf>>,
}

impl AgentSandbox for FixtureSandbox {
    fn verify(&self, worktree: &Path, issue: &IssueRef) -> io::Result<()> {
        assert_eq!(worktree, worktree.canonicalize()?);
        assert_eq!(issue.to_string(), "flyingrobots/taskalisk#13");
        if self.deny_verification {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "fixture policy refused",
            ));
        }
        Ok(())
    }

    fn prepare(&self, operation: SandboxOperation<'_>) -> io::Result<SandboxCommand> {
        let command = match operation {
            SandboxOperation::Probe { executable, .. } => {
                self.operations
                    .lock()
                    .expect("fixture operations")
                    .push(format!("probe {}", executable.to_string_lossy()));
                if executable == "missing" {
                    "exit 127"
                } else {
                    "exit 0"
                }
            }
            SandboxOperation::Invoke {
                argv, prompt_file, ..
            } => {
                self.operations
                    .lock()
                    .expect("fixture operations")
                    .push(format!("invoke {}", argv[0].to_string_lossy()));
                assert_eq!(fs::read_to_string(prompt_file)?, "fixture prompt");
                assert_eq!(
                    argv.get(1).map(OsString::as_os_str),
                    Some(prompt_file.as_os_str())
                );
                *self.prompt_path.lock().expect("fixture prompt path") = Some(prompt_file.into());
                "test -z \"${HOME+x}\" || exit 22\ntest \"$TASKALISK_FIXTURE_VALUE\" = yes || exit 21\nexit 23"
            }
        };
        Ok(SandboxCommand {
            executable: "/bin/sh".into(),
            arguments: vec!["-c".into(), command.into()],
            environment: vec![("TASKALISK_FIXTURE_VALUE".into(), "yes".into())],
        })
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
        max_concurrent_agents: NonZeroUsize::MIN,
        ignored_repository_settings: false,
    }
}

#[test]
fn the_first_usable_agent_runs_once_even_if_its_invocation_fails() {
    let sandbox = FixtureSandbox::default();
    let runner = AgentRunner::new(settings(), Some(&sandbox));
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let outcome = runner.run(&AgentRun {
        issue: &issue,
        worktree: worktree.path(),
        prompt: "fixture prompt",
    });
    assert!(
        matches!(outcome, Ok(AgentOutcome::Exited(status)) if status.code() == Some(23)),
        "{outcome:?}"
    );
    assert_eq!(
        *sandbox.operations.lock().expect("fixture operations"),
        ["probe missing", "probe selected", "invoke selected"]
    );
    let prompt_path = sandbox
        .prompt_path
        .into_inner()
        .expect("fixture prompt path")
        .expect("a prompt file was created");
    assert!(!prompt_path.exists());
}

#[test]
fn a_request_without_a_trusted_sandbox_is_refused() {
    let mut operator = settings();
    operator.agents[0]
        .argv
        .push("--dangerously-skip-permissions".into());
    let runner = AgentRunner::new(operator, None);
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    assert!(matches!(
        runner.run(&AgentRun {
            issue: &issue,
            worktree: worktree.path(),
            prompt: "fixture prompt"
        }),
        Err(RunError::SandboxRequired)
    ));
}

#[test]
fn a_sandbox_verification_refusal_prevents_any_agent_probe() {
    let sandbox = FixtureSandbox {
        deny_verification: true,
        ..FixtureSandbox::default()
    };
    let runner = AgentRunner::new(settings(), Some(&sandbox));
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let result = runner.run(&AgentRun {
        issue: &issue,
        worktree: worktree.path(),
        prompt: "fixture prompt",
    });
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
    let runner = AgentRunner::new(settings(), Some(&sandbox));
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    assert!(runner.verify_sandbox(worktree.path(), &issue).is_ok());
    assert!(
        sandbox
            .operations
            .lock()
            .expect("fixture operations")
            .is_empty()
    );
}
