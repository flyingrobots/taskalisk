//! Operator settings and bounded process launch for the task executor.

#[cfg(unix)]
mod prompt;
mod settings;
mod slots;

#[cfg(unix)]
pub use prompt::PromptFile;
pub use settings::{AgentSettings, OperatorSettings, SettingsError, load_operator_settings};
pub use slots::{AgentSlot, AgentSlots};
