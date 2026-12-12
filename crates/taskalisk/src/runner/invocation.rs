//! Selection and invocation using a trusted sandbox adapter.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};

use super::containment::is_teardown_unconfirmed;
use super::{
    AgentSettings, AgentSlots, OperatorSettings, PromptFile, SettingsError,
    process::supervise_agent,
};

const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// The issue, worktree, and repository authority for a sandbox request.
pub struct AgentTarget<'a> {
    /// Canonical issue identity.
    pub issue: &'a IssueRef,
    /// Worktree prepared for this task.
    pub worktree: &'a Path,
    /// Repositories in the verified planning closure authorized for this run.
    pub repositories: &'a BTreeSet<Repo>,
}

/// A lifecycle request for a sandboxed agent. The lifecycle supplies its prompt.
pub struct AgentRun<'a> {
    /// Target admitted by the lifecycle.
    pub target: AgentTarget<'a>,
    /// Prompt built by the lifecycle.
    pub prompt: &'a str,
}

/// A requested operation inside a sandbox. The implementation is a trusted
/// part of the executor and establishes the actual isolation for both phases.
pub enum SandboxOperation<'a> {
    /// Probe one installed executable from the operator's preference list.
    Probe {
        /// Executable from the operator settings.
        executable: &'a OsStr,
    },
    /// Launch the selected agent. A final exit means its sandbox was cleaned up.
    Invoke {
        /// Literal argument vector, including the executable.
        argv: &'a [OsString],
        /// The private prompt file for the adapter to make available.
        prompt_file: &'a Path,
        /// Maximum time the launched agent may run.
        timeout: Duration,
    },
}

/// A sandbox supervisor command.
///
/// The supervisor starts the requested agent inside its isolation boundary. The adapter must clean up that boundary
/// before normal exit and arrange its teardown if the supervisor is killed.
pub struct SandboxCommand {
    /// Absolute path to the trusted sandbox supervisor.
    pub executable: PathBuf,
    /// Supervisor arguments.
    pub arguments: Vec<OsString>,
    /// Exact supervisor environment, supplied by the adapter.
    pub environment: Vec<(OsString, OsString)>,
    /// Deadline of the verified scoped credential access for this launch.
    /// This is required for an invocation. A probe may omit it.
    pub credential_valid_until: Option<Instant>,
}

/// Trusted implementation of the filesystem, egress, tool, and credential
/// limits in the Taskalisk threat model. Configuration and issue data cannot
/// provide an implementation of this trait.
pub trait AgentSandbox: Sync {
    /// Check the effective runtime and credential policy for the target.
    /// This check is read-only and launches neither an agent nor its probe.
    ///
    /// # Errors
    /// Refuses missing, unavailable, or insufficient isolation evidence.
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()>;

    /// Prepares a supervision command for this operation and verified issue.
    /// An error refuses the run. The prepared command must enforce the target's
    /// worktree, tool, network, and repository credential limits when it runs.
    /// A successful probe exits zero exactly when it finds a usable
    /// executable inside that boundary.
    ///
    /// # Errors
    /// Returns an error when the adapter cannot enforce its isolation policy.
    fn prepare(
        &self,
        target: &AgentTarget<'_>,
        operation: SandboxOperation<'_>,
    ) -> io::Result<SandboxCommand>;
}

/// Local result of a single selected invocation, independent of task state.
#[derive(Debug, Eq, PartialEq)]
pub enum AgentOutcome {
    /// The invocation exited. The status may describe a failure.
    Exited(ExitStatus),
    /// The supervisor's process group exceeded the invocation deadline.
    TimedOut,
}

/// Refusal or failure at the runner boundary.
#[derive(Debug)]
pub enum RunError {
    /// There is no trusted sandbox adapter for this runner.
    SandboxRequired,
    /// The authorized repository set omits the task's own repository.
    IssueOutsideScope,
    /// An invocation cannot start until a slot is released.
    AtCapacity,
    /// No configured agent passed its initial probe.
    NoAgent,
    /// Agent arguments could not be rendered.
    Settings(SettingsError),
    /// Sandbox admission, process supervision, or temporary storage failed.
    Io(io::Error),
    /// The run's containment unit could not confirm that every supervised
    /// descendant stopped. The run's slot stays held for the runner's lifetime.
    TeardownUnconfirmed(io::Error),
    /// The run failed, and its private runtime could not be removed either.
    /// Both failures are kept: `run` is the run's own error and `cleanup` is
    /// the removal failure.
    CleanupFailed {
        /// The error the run returned before cleanup.
        run: Box<Self>,
        /// The private runtime cleanup failure.
        cleanup: io::Error,
    },
}

impl From<io::Error> for RunError {
    fn from(error: io::Error) -> Self {
        if is_teardown_unconfirmed(&error) {
            Self::TeardownUnconfirmed(error)
        } else {
            Self::Io(error)
        }
    }
}

/// Owns the agent settings and shared capacity for one executor instance.
/// Each admitted target supplies its own trusted sandbox for the run.
pub struct AgentRunner {
    settings: OperatorSettings,
    slots: AgentSlots,
}

impl AgentRunner {
    /// Builds one runner for all target sessions managed by the executor.
    #[must_use]
    pub const fn new(settings: OperatorSettings) -> Self {
        let slots = AgentSlots::new(settings.max_concurrent_agents);
        Self { settings, slots }
    }

    /// Verify sandbox readiness without probing or invoking an agent.
    ///
    /// # Errors
    /// Returns an error when the adapter, target, or effective policy
    /// cannot be verified.
    pub fn verify_sandbox(
        sandbox: Option<&dyn AgentSandbox>,
        target: &AgentTarget<'_>,
    ) -> Result<(), RunError> {
        let sandbox = sandbox.ok_or(RunError::SandboxRequired)?;
        verified_worktree(sandbox, target).map(|_| ())
    }

    /// Selects the first agent that passes its probe and attempts one run.
    ///
    /// # Errors
    /// Returns an error when the runner cannot admit or supervise the run.
    pub fn run(
        &self,
        sandbox: Option<&dyn AgentSandbox>,
        request: &AgentRun<'_>,
    ) -> Result<AgentOutcome, RunError> {
        self.run_until(sandbox, request, &|| false)
    }

    /// Runs like [`AgentRunner::run`], and stops the supervised process
    /// tree as soon as `cancelled` reports true. A cancelled run starts no
    /// further process and returns an [`io::ErrorKind::Interrupted`] error
    /// after the tree is stopped.
    ///
    /// The run's slot is released only after every supervised descendant,
    /// including one that left the supervisor's process group, has stopped.
    ///
    /// # Errors
    /// Returns an error when the runner cannot admit or supervise the run,
    /// or when it was cancelled. [`RunError::TeardownUnconfirmed`] means a
    /// descendant could not be confirmed stopped, and the slot stays held.
    pub fn run_until(
        &self,
        sandbox: Option<&dyn AgentSandbox>,
        request: &AgentRun<'_>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<AgentOutcome, RunError> {
        let sandbox = sandbox.ok_or(RunError::SandboxRequired)?;
        let worktree = verified_worktree(sandbox, &request.target)?;
        let target = AgentTarget {
            worktree: &worktree,
            ..request.target
        };
        let slot = self.slots.try_acquire().ok_or(RunError::AtCapacity)?;
        // The slot is released only after supervision confirmed that every
        // supervised descendant stopped.
        let result = self.select_and_run(sandbox, &target, request, cancelled);
        if result
            .as_ref()
            .is_err_and(RunError::is_teardown_unconfirmed)
        {
            slot.retain();
        }
        result
    }

    fn select_and_run(
        &self,
        sandbox: &dyn AgentSandbox,
        target: &AgentTarget<'_>,
        request: &AgentRun<'_>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<AgentOutcome, RunError> {
        for agent in &self.settings.agents {
            let executable = agent
                .argv
                .first()
                .ok_or(RunError::Settings(SettingsError::Invalid))?;
            let probe = SandboxOperation::Probe {
                executable: OsStr::new(executable),
            };
            let result = sandbox.run(
                target,
                probe,
                agent.timeout.min(PROBE_TIMEOUT),
                None,
                cancelled,
            )?;
            if matches!(result, AgentOutcome::Exited(status) if status.success()) {
                let prompt =
                    PromptFile::new(&std::env::temp_dir(), request.prompt).map_err(RunError::Io)?;
                // Every result after the prompt exists goes through explicit
                // cleanup, so a cleanup failure is never left to `Drop`.
                let result = invoke(sandbox, target, request, agent, &prompt, cancelled);
                return with_cleanup(result, prompt.close());
            }
        }
        Err(RunError::NoAgent)
    }
}

fn invoke(
    sandbox: &dyn AgentSandbox,
    target: &AgentTarget<'_>,
    request: &AgentRun<'_>,
    agent: &AgentSettings,
    prompt: &PromptFile,
    cancelled: &dyn Fn() -> bool,
) -> Result<AgentOutcome, RunError> {
    let argv = agent
        .render_argv(request.prompt, prompt.path(), target.worktree, target.issue)
        .map_err(RunError::Settings)?;
    let lease = prompt.cleanup_lease().map_err(RunError::Io)?;
    let outcome = sandbox.run(
        target,
        SandboxOperation::Invoke {
            argv: &argv,
            prompt_file: prompt.path(),
            timeout: agent.timeout,
        },
        agent.timeout,
        Some(lease),
        cancelled,
    )?;
    Ok(outcome)
}

/// Combines a run's result with its private runtime cleanup. A successful
/// cleanup returns the run's result unchanged; a failed one is reported,
/// together with the run's own error when the run failed too.
fn with_cleanup(
    result: Result<AgentOutcome, RunError>,
    cleanup: io::Result<()>,
) -> Result<AgentOutcome, RunError> {
    match (result, cleanup) {
        (result, Ok(())) => result,
        (Ok(_), Err(cleanup)) => Err(RunError::Io(cleanup)),
        (Err(run), Err(cleanup)) => Err(RunError::CleanupFailed {
            run: Box::new(run),
            cleanup,
        }),
    }
}

impl RunError {
    /// Whether this error, or the run error it keeps beside a cleanup
    /// failure, means a supervised descendant could not be confirmed stopped.
    #[must_use]
    pub fn is_teardown_unconfirmed(&self) -> bool {
        match self {
            Self::TeardownUnconfirmed(_) => true,
            Self::CleanupFailed { run, .. } => run.is_teardown_unconfirmed(),
            _ => false,
        }
    }
}

fn verified_worktree(
    sandbox: &dyn AgentSandbox,
    target: &AgentTarget<'_>,
) -> Result<PathBuf, RunError> {
    if !target.repositories.contains(&Repo::of(target.issue)) {
        return Err(RunError::IssueOutsideScope);
    }
    let worktree = target.worktree.canonicalize().map_err(RunError::Io)?;
    sandbox
        .verify(&AgentTarget {
            worktree: &worktree,
            ..*target
        })
        .map_err(RunError::Io)?;
    Ok(worktree)
}

impl dyn AgentSandbox + '_ {
    fn run(
        &self,
        target: &AgentTarget<'_>,
        operation: SandboxOperation<'_>,
        timeout: Duration,
        cleanup_lease: Option<OwnedFd>,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<AgentOutcome> {
        // Preparing a command can issue the run's scoped credential.
        if cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "host operation cancelled",
            ));
        }
        let needs_credential = matches!(&operation, SandboxOperation::Invoke { .. });
        let launch = self.prepare(target, operation)?;
        if !launch.executable.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "sandbox supervisor must have an absolute path",
            ));
        }
        if needs_credential
            && launch.credential_valid_until.is_none_or(|valid_until| {
                valid_until.saturating_duration_since(Instant::now()) <= timeout
            })
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "scoped credential validity does not cover the agent deadline",
            ));
        }
        supervise_agent(
            &launch.executable,
            &launch.arguments,
            &launch.environment,
            timeout,
            cleanup_lease,
            cancelled,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::io;
    use std::num::NonZeroUsize;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::time::Duration;

    use issue_dag_core::{IssueRef, Repo};

    use super::{
        AgentOutcome, AgentRun, AgentRunner, AgentSandbox, AgentSettings, AgentTarget,
        OperatorSettings, RunError, SandboxCommand, SandboxOperation, SettingsError, with_cleanup,
    };
    use crate::runner::containment::teardown_unconfirmed;

    fn cleanup_failure() -> io::Result<()> {
        Err(io::Error::other("private runtime could not be removed"))
    }

    #[test]
    fn a_successful_cleanup_returns_the_run_result_unchanged() {
        assert!(matches!(
            with_cleanup(Err(RunError::Settings(SettingsError::Invalid)), Ok(())),
            Err(RunError::Settings(SettingsError::Invalid))
        ));
        assert!(matches!(
            with_cleanup(Ok(AgentOutcome::TimedOut), Ok(())),
            Ok(AgentOutcome::TimedOut)
        ));
    }

    #[test]
    fn an_argument_render_error_keeps_the_cleanup_failure() {
        match with_cleanup(
            Err(RunError::Settings(SettingsError::Invalid)),
            cleanup_failure(),
        ) {
            Err(RunError::CleanupFailed { run, cleanup }) => {
                assert!(matches!(*run, RunError::Settings(SettingsError::Invalid)));
                assert_eq!(cleanup.to_string(), "private runtime could not be removed");
            }
            other => panic!("expected both errors, got {other:?}"),
        }
    }

    #[test]
    fn an_unconfirmed_teardown_beside_a_cleanup_failure_is_still_recognised() {
        let combined = with_cleanup(
            Err(RunError::from(teardown_unconfirmed())),
            cleanup_failure(),
        )
        .expect_err("both failed");
        assert!(combined.is_teardown_unconfirmed(), "{combined:?}");
        assert!(!RunError::NoAgent.is_teardown_unconfirmed());
    }

    /// A sandbox whose probe succeeds and whose invocation reports an
    /// unconfirmed teardown. With `break_cleanup`, it first moves the run's
    /// private runtime owner aside, so the runtime cleanup fails as well.
    struct UnconfirmedSandbox {
        break_cleanup: bool,
        moved_owner: Mutex<Option<PathBuf>>,
    }

    impl UnconfirmedSandbox {
        const fn new(break_cleanup: bool) -> Self {
            Self {
                break_cleanup,
                moved_owner: Mutex::new(None),
            }
        }

        /// Removes the moved, already emptied runtime owner.
        fn remove_moved_owner(&self) {
            let moved = self.moved_owner.lock().expect("owner lock").take();
            if let Some(moved) = moved {
                fs::remove_dir(&moved).expect("remove the emptied runtime owner");
            }
        }
    }

    impl AgentSandbox for UnconfirmedSandbox {
        fn verify(&self, _target: &AgentTarget<'_>) -> io::Result<()> {
            Ok(())
        }

        fn prepare(
            &self,
            _target: &AgentTarget<'_>,
            operation: SandboxOperation<'_>,
        ) -> io::Result<SandboxCommand> {
            match operation {
                SandboxOperation::Probe { .. } => Ok(SandboxCommand {
                    executable: "/bin/sh".into(),
                    arguments: vec!["-c".into(), "exit 0".into()],
                    environment: Vec::new(),
                    credential_valid_until: None,
                }),
                SandboxOperation::Invoke { prompt_file, .. } => {
                    if self.break_cleanup {
                        let owner = prompt_file
                            .parent()
                            .and_then(Path::parent)
                            .expect("prompt runtime owner");
                        let mut name = owner.file_name().expect("owner name").to_owned();
                        name.push("-moved");
                        let moved = owner.with_file_name(name);
                        fs::rename(owner, &moved)?;
                        *self.moved_owner.lock().expect("owner lock") = Some(moved);
                    }
                    Err(teardown_unconfirmed())
                }
            }
        }
    }

    /// Runs once against `sandbox` with a single slot, then asserts that a
    /// second run is refused because the first run kept its slot.
    fn assert_slot_held_after(sandbox: &UnconfirmedSandbox, expect_cleanup_failure: bool) {
        let worktree = tempfile::tempdir().expect("fixture worktree");
        let issue = IssueRef::parse("flyingrobots/taskalisk#301").expect("issue reference");
        let repositories = BTreeSet::from([Repo::of(&issue)]);
        let runner = AgentRunner::new(OperatorSettings {
            agents: vec![AgentSettings {
                name: "fixture".into(),
                argv: vec!["fixture".into(), "{prompt_file}".into()],
                timeout: Duration::from_secs(5),
            }],
            trust: Vec::new(),
            max_concurrent_agents: NonZeroUsize::MIN,
            seatbelt: None,
            github_broker: None,
            disk: None,
            ignored_repository_settings: false,
        });
        let request = AgentRun {
            target: AgentTarget {
                issue: &issue,
                worktree: worktree.path(),
                repositories: &repositories,
            },
            prompt: "fixture prompt",
        };
        let first = runner.run(Some(sandbox), &request);
        sandbox.remove_moved_owner();
        match &first {
            Err(RunError::CleanupFailed { run, .. }) if expect_cleanup_failure => {
                assert!(matches!(**run, RunError::TeardownUnconfirmed(_)), "{run:?}");
            }
            Err(RunError::TeardownUnconfirmed(_)) if !expect_cleanup_failure => {}
            other => panic!("unexpected first run result: {other:?}"),
        }
        let second = runner.run(Some(sandbox), &request);
        // A released slot lets the second run reach the sandbox too.
        sandbox.remove_moved_owner();
        assert!(
            matches!(second, Err(RunError::AtCapacity)),
            "the slot was released after an unconfirmed teardown: {second:?}"
        );
    }

    #[test]
    fn an_unconfirmed_teardown_keeps_the_slot_held() {
        assert_slot_held_after(&UnconfirmedSandbox::new(false), false);
    }

    #[test]
    fn an_unconfirmed_teardown_beside_a_cleanup_failure_keeps_the_slot_held() {
        assert_slot_held_after(&UnconfirmedSandbox::new(true), true);
    }
}
