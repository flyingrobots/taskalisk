//! Configuration read from the operator's directory.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::Read;
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::Path;
use std::time::Duration;

use issue_dag_core::IssueRef;
use serde::Deserialize;

const FILE: &str = "settings.toml";
const SETTINGS_SIZE_LIMIT: u64 = 1024 * 1024;

/// One coding-agent command in preference order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentSettings {
    /// The operator's name for the agent.
    pub name: String,
    /// The executable and its arguments, in order.
    pub argv: Vec<String>,
    /// Maximum time allowed for one invocation.
    pub timeout: Duration,
}

impl AgentSettings {
    /// Builds the argument vector for one invocation.
    ///
    /// # Errors
    /// Returns an error if an argument template or value is invalid.
    pub fn render_argv(
        &self,
        prompt: &str,
        prompt_file: &Path,
        worktree: &Path,
        issue: &IssueRef,
    ) -> Result<Vec<OsString>, SettingsError> {
        let (executable, arguments) = self.argv.split_first().ok_or(SettingsError::Invalid)?;
        if !valid_executable(executable) {
            return Err(SettingsError::Invalid);
        }
        let issue = issue.to_string();
        let value = |placeholder| match placeholder {
            Placeholder::Prompt => OsStr::new(prompt),
            Placeholder::PromptFile => prompt_file.as_os_str(),
            Placeholder::Worktree => worktree.as_os_str(),
            Placeholder::Issue => OsStr::new(&issue),
        };
        let mut argv = Vec::with_capacity(self.argv.len());
        argv.push(OsString::from(executable));
        for argument in arguments {
            argv.push(expand_argument(argument, value)?);
        }
        Ok(argv)
    }
}

/// Agent settings and whether the worktree tried to provide settings.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatorSettings {
    /// The configured agents in preference order.
    pub agents: Vec<AgentSettings>,
    /// Explicitly trusted identities for planning, supplied by the operator.
    pub trust: Vec<String>,
    /// Maximum simultaneous invocations made by this runner.
    pub max_concurrent_agents: NonZeroUsize,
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsFile {
    agent: Vec<AgentEntry>,
    #[serde(default)]
    trust: Vec<String>,
    max_concurrent_agents: Option<NonZeroUsize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentEntry {
    name: String,
    argv: Vec<String>,
    timeout_minutes: Option<NonZeroU64>,
}

impl AgentEntry {
    fn validate(self) -> Result<AgentSettings, SettingsError> {
        let (executable, arguments) = self.argv.split_first().ok_or(SettingsError::Invalid)?;
        if self.name.trim().is_empty() || !valid_executable(executable) {
            return Err(SettingsError::Invalid);
        }
        for argument in arguments {
            expand_argument(argument, |_| OsStr::new(""))?;
        }
        let seconds = self
            .timeout_minutes
            .map_or(90, NonZeroU64::get)
            .checked_mul(60)
            .ok_or(SettingsError::Invalid)?;
        Ok(AgentSettings {
            name: self.name,
            argv: self.argv,
            timeout: Duration::from_secs(seconds),
        })
    }
}

fn valid_executable(name: &str) -> bool {
    !name.trim().is_empty() && !name.contains(['{', '}', '\0'])
}

enum Placeholder {
    Prompt,
    PromptFile,
    Worktree,
    Issue,
}

fn expand_argument<'a>(
    mut template: &str,
    value: impl Fn(Placeholder) -> &'a OsStr,
) -> Result<OsString, SettingsError> {
    let mut argument = OsString::new();
    while let Some(index) = template.find(['{', '}']) {
        let (literal, tail) = template.split_at(index);
        let (name, rest) = tail
            .strip_prefix('{')
            .and_then(|tail| tail.split_once('}'))
            .ok_or(SettingsError::Invalid)?;
        let placeholder = match name {
            "prompt" => Placeholder::Prompt,
            "prompt_file" => Placeholder::PromptFile,
            "workdir" => Placeholder::Worktree,
            "issue" => Placeholder::Issue,
            _ => return Err(SettingsError::Invalid),
        };
        argument.push(literal);
        argument.push(value(placeholder));
        template = rest;
    }
    argument.push(template);
    if argument.as_encoded_bytes().contains(&0) {
        return Err(SettingsError::Invalid);
    }
    Ok(argument)
}

/// Reject different filesystem spellings of the same worktree. In particular,
/// a case alias on macOS cannot change where command authority comes from.
fn inside_worktree(path: &Path, worktree: &Path) -> Result<bool, SettingsError> {
    if path.starts_with(worktree) {
        return Ok(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;

        let root = worktree
            .metadata()
            .map_err(|_| SettingsError::Unavailable)?;
        let id = (root.dev(), root.ino());
        for ancestor in path.ancestors() {
            let entry = ancestor
                .metadata()
                .map_err(|_| SettingsError::Unavailable)?;
            if (entry.dev(), entry.ino()) == id {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Reads the operator's settings for a run scoped to a worktree. A file
/// inside the worktree can be detected but is never parsed as settings.
///
/// # Errors
///
/// Returns an error if an operator file is unavailable or cannot be admitted.
pub fn load_operator_settings(
    config_directory: &Path,
    worktree: &Path,
) -> Result<OperatorSettings, SettingsError> {
    let worktree = worktree
        .canonicalize()
        .map_err(|_| SettingsError::Unavailable)?;
    let config_directory = config_directory
        .canonicalize()
        .map_err(|_| SettingsError::Unavailable)?;
    let file = config_directory
        .join(FILE)
        .canonicalize()
        .map_err(|_| SettingsError::Unavailable)?;
    if inside_worktree(&config_directory, &worktree)? || inside_worktree(&file, &worktree)? {
        return Err(SettingsError::Invalid);
    }
    if !file
        .metadata()
        .map_err(|_| SettingsError::Unavailable)?
        .is_file()
    {
        return Err(SettingsError::Invalid);
    }
    let file = File::open(file).map_err(|_| SettingsError::Unavailable)?;
    let mut text = String::new();
    file.take(SETTINGS_SIZE_LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|_| SettingsError::Unavailable)?;
    if text.len() as u64 > SETTINGS_SIZE_LIMIT {
        return Err(SettingsError::Invalid);
    }
    let settings: SettingsFile = toml::from_str(&text).map_err(|_| SettingsError::Invalid)?;
    if settings.agent.is_empty()
        || settings.trust.iter().any(|identity| {
            identity.is_empty()
                || identity
                    .chars()
                    .any(|ch| ch.is_whitespace() || ch.is_control())
        })
    {
        return Err(SettingsError::Invalid);
    }
    let agents: Vec<_> = settings
        .agent
        .into_iter()
        .map(AgentEntry::validate)
        .collect::<Result<_, _>>()?;
    let names: BTreeSet<_> = agents.iter().map(|agent| &agent.name).collect();
    if names.len() != agents.len() {
        return Err(SettingsError::Invalid);
    }
    let ignored_repository_settings =
        fs::symlink_metadata(worktree.join(".taskalisk").join(FILE)).is_ok();
    Ok(OperatorSettings {
        agents,
        trust: settings.trust,
        max_concurrent_agents: settings.max_concurrent_agents.unwrap_or(NonZeroUsize::MIN),
        ignored_repository_settings,
    })
}
