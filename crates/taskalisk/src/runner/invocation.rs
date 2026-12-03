//! Selection and invocation using a trusted sandbox adapter.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};

use super::{AgentSlots, OperatorSettings, PromptFile, SettingsError, process::supervise};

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
    /// Latest time through which scoped credentials are verified for launch.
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
}

/// Selects an agent and coordinates limits for one executor instance.
pub struct AgentRunner<'a> {
    settings: OperatorSettings,
    sandbox: Option<&'a dyn AgentSandbox>,
    slots: AgentSlots,
}

impl<'a> AgentRunner<'a> {
    /// Builds a runner with its trusted sandbox adapter, if available.
    #[must_use]
    pub const fn new(settings: OperatorSettings, sandbox: Option<&'a dyn AgentSandbox>) -> Self {
        let slots = AgentSlots::new(settings.max_concurrent_agents);
        Self {
            settings,
            sandbox,
            slots,
        }
    }

    /// Verify sandbox readiness without probing or invoking an agent.
    ///
    /// # Errors
    /// Returns an error when the adapter, target, or effective policy
    /// cannot be verified.
    pub fn verify_sandbox(&self, target: &AgentTarget<'_>) -> Result<(), RunError> {
        self.verified_worktree(target).map(|_| ())
    }

    fn verified_worktree(
        &self,
        target: &AgentTarget<'_>,
    ) -> Result<(&dyn AgentSandbox, PathBuf), RunError> {
        let sandbox = self.sandbox.ok_or(RunError::SandboxRequired)?;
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
        Ok((sandbox, worktree))
    }

    /// Selects the first agent that passes its probe and attempts one run.
    ///
    /// # Errors
    /// Returns an error when the runner cannot admit or supervise the run.
    pub fn run(&self, request: &AgentRun<'_>) -> Result<AgentOutcome, RunError> {
        let (sandbox, worktree) = self.verified_worktree(&request.target)?;
        let target = AgentTarget {
            worktree: &worktree,
            ..request.target
        };
        let _slot = self.slots.try_acquire().ok_or(RunError::AtCapacity)?;
        for agent in &self.settings.agents {
            let executable = agent
                .argv
                .first()
                .ok_or(RunError::Settings(SettingsError::Invalid))?;
            let probe = SandboxOperation::Probe {
                executable: OsStr::new(executable),
            };
            let result = sandbox
                .run(&target, probe, agent.timeout.min(PROBE_TIMEOUT))
                .map_err(RunError::Io)?;
            if matches!(result, AgentOutcome::Exited(status) if status.success()) {
                let prompt =
                    PromptFile::new(&std::env::temp_dir(), request.prompt).map_err(RunError::Io)?;
                let argv = agent
                    .render_argv(request.prompt, prompt.path(), target.worktree, target.issue)
                    .map_err(RunError::Settings)?;
                let result = sandbox.run(
                    &target,
                    SandboxOperation::Invoke {
                        argv: &argv,
                        prompt_file: prompt.path(),
                        timeout: agent.timeout,
                    },
                    agent.timeout,
                );
                let cleanup = prompt.close();
                let outcome = result.map_err(RunError::Io)?;
                cleanup.map_err(RunError::Io)?;
                return Ok(outcome);
            }
        }
        Err(RunError::NoAgent)
    }
}

impl dyn AgentSandbox + '_ {
    fn run(
        &self,
        target: &AgentTarget<'_>,
        operation: SandboxOperation<'_>,
        timeout: Duration,
    ) -> io::Result<AgentOutcome> {
        let needs_credential = matches!(&operation, SandboxOperation::Invoke { .. });
        let launch = self.prepare(target, operation)?;
        if !launch.executable.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "sandbox supervisor must have an absolute path",
            ));
        }
        let mut command = Command::new(launch.executable);
        command
            .current_dir("/")
            .env_clear()
            .envs(launch.environment)
            .args(launch.arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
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
        supervise(&mut command, timeout)
    }
}
