//! Operator settings shared by executor preflight and the agent runner.

mod settings;

pub use settings::{AgentSettings, OperatorSettings, SettingsError, load_operator_settings};
