//! Selection and invocation using a trusted sandbox adapter.

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use issue_dag_core::IssueRef;

use super::{OperatorSettings, SettingsError};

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

/// A sandbox supervisor command. The supervisor starts the requested agent
/// inside its isolation boundary, and must clean up before it exits.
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
    /// Prepares a supervision command for this operation. An error refuses the
    /// run. A successful probe command exits zero exactly when it finds a
    /// usable executable inside the sandbox.
    ///
    /// # Errors
    /// Returns an error when the adapter cannot enforce its isolation policy.
    fn prepare(&self, operation: SandboxOperation<'_>) -> io::Result<SandboxCommand>;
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
pub struct AgentRunner;

impl AgentRunner {
    /// Builds a runner with its trusted sandbox adapter, if available.
    #[must_use]
    pub fn new(_settings: OperatorSettings, _sandbox: Option<&dyn AgentSandbox>) -> Self {
        Self
    }

    /// Selects the first agent that passes its probe and attempts one run.
    ///
    /// # Errors
    /// Returns an error when the runner cannot admit or supervise the run.
    pub fn run(&self, _request: AgentRun<'_>) -> Result<AgentOutcome, RunError> {
        Err(RunError::SandboxRequired)
    }
}
