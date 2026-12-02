//! Operator settings and bounded process launch for the task executor.

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod invocation;
#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod process;
#[cfg(unix)]
mod prompt;
mod settings;
mod slots;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use invocation::{
    AgentOutcome, AgentRun, AgentRunner, AgentSandbox, RunError, SandboxCommand, SandboxOperation,
};
#[cfg(unix)]
pub use prompt::PromptFile;
pub use settings::{AgentSettings, OperatorSettings, SettingsError, load_operator_settings};
pub use slots::{AgentSlot, AgentSlots};
