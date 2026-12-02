//! Configuration read from the operator's directory.

use std::path::Path;

/// One coding-agent command in preference order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentSettings {
    /// The operator's name for the agent.
    pub name: String,
    /// The executable and its arguments, in order.
    pub argv: Vec<String>,
}

/// Agent settings and whether the worktree tried to provide settings.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatorSettings {
    /// The configured agents in preference order.
    pub agents: Vec<AgentSettings>,
    /// Whether repository-supplied settings were found and ignored.
    pub ignored_repository_settings: bool,
}

/// Why the operator settings could not be admitted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingsError {
    /// The operator's settings could not be read.
    Unavailable,
    /// The settings do not satisfy the configuration contract.
    Invalid,
}

/// Reads the operator's settings for a run scoped to a worktree.
///
/// # Errors
///
/// Returns an error if an operator file is unavailable or cannot be admitted.
pub const fn load_operator_settings(
    _config_directory: &Path,
    _worktree: &Path,
) -> Result<OperatorSettings, SettingsError> {
    Err(SettingsError::Unavailable)
}
