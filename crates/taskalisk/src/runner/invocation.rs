//! Selection and invocation using a trusted sandbox adapter.

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;

use issue_dag_core::IssueRef;

use super::{AgentSlots, OperatorSettings, PromptFile, SettingsError, process::supervise};

const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// A lifecycle request for a sandboxed agent. The lifecycle supplies its prompt.
pub struct AgentRun<'a> {
    /// Canonical issue identity.
    pub issue: &'a IssueRef,
    /// Worktree prepared for this task.
    pub worktree: &'a Path,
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
        /// The task's worktree.
        worktree: &'a Path,
    },
    /// Launch the selected agent. A final exit means its sandbox was cleaned up.
    Invoke {
        /// Literal argument vector, including the executable.
        argv: &'a [OsString],
        /// The task's worktree.
        worktree: &'a Path,
        /// The private prompt file for the adapter to make available.
        prompt_file: &'a Path,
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
}

/// Trusted implementation of the filesystem, egress, tool, and credential
/// limits in the Taskalisk threat model. Configuration and issue data cannot
/// provide an implementation of this trait.
pub trait AgentSandbox: Sync {
    /// Check the effective runtime policy for this repository and worktree.
    /// This check is read-only and launches neither an agent nor its probe.
    ///
    /// # Errors
    /// Refuses missing, unavailable, or insufficient isolation evidence.
    fn verify(&self, worktree: &Path, issue: &IssueRef) -> io::Result<()>;

    /// Prepares a supervision command for this operation and verified issue.
    /// An error refuses the run. The prepared command must enforce the policy
    /// for this issue and the operation's worktree when it runs.
    /// A successful probe exits zero exactly when it finds a usable
    /// executable inside that boundary.
    ///
    /// # Errors
    /// Returns an error when the adapter cannot enforce its isolation policy.
    fn prepare(
        &self,
        issue: &IssueRef,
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
    pub fn verify_sandbox(&self, worktree: &Path, issue: &IssueRef) -> Result<(), RunError> {
        self.verified_worktree(worktree, issue).map(|_| ())
    }

    fn verified_worktree(
        &self,
        worktree: &Path,
        issue: &IssueRef,
    ) -> Result<(&dyn AgentSandbox, PathBuf), RunError> {
        let sandbox = self.sandbox.ok_or(RunError::SandboxRequired)?;
        let worktree = worktree.canonicalize().map_err(RunError::Io)?;
        sandbox.verify(&worktree, issue).map_err(RunError::Io)?;
        Ok((sandbox, worktree))
    }

    /// Selects the first agent that passes its probe and attempts one run.
    ///
    /// # Errors
    /// Returns an error when the runner cannot admit or supervise the run.
    pub fn run(&self, request: &AgentRun<'_>) -> Result<AgentOutcome, RunError> {
        let (sandbox, worktree) = self.verified_worktree(request.worktree, request.issue)?;
        let _slot = self.slots.try_acquire().ok_or(RunError::AtCapacity)?;
        for agent in &self.settings.agents {
            let executable = agent
                .argv
                .first()
                .ok_or(RunError::Settings(SettingsError::Invalid))?;
            let probe = SandboxOperation::Probe {
                executable: OsStr::new(executable),
                worktree: &worktree,
            };
            let result = sandbox
                .run(request.issue, probe, agent.timeout.min(PROBE_TIMEOUT))
                .map_err(RunError::Io)?;
            if matches!(result, AgentOutcome::Exited(status) if status.success()) {
                let prompt =
                    PromptFile::new(&std::env::temp_dir(), request.prompt).map_err(RunError::Io)?;
                let argv = agent
                    .render_argv(request.prompt, prompt.path(), &worktree, request.issue)
                    .map_err(RunError::Settings)?;
                let result = sandbox.run(
                    request.issue,
                    SandboxOperation::Invoke {
                        argv: &argv,
                        worktree: &worktree,
                        prompt_file: prompt.path(),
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
        issue: &IssueRef,
        operation: SandboxOperation<'_>,
        timeout: Duration,
    ) -> io::Result<AgentOutcome> {
        let launch = self.prepare(issue, operation)?;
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
        supervise(&mut command, timeout)
    }
}
