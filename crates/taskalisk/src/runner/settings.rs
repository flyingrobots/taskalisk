//! Configuration read from the operator's directory.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read};
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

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
    /// Optional native sandbox settings supplied by the operator.
    pub seatbelt: Option<SeatbeltSettings>,
    /// Host GitHub App configuration selected by the operator.
    pub github_broker: Option<GitHubBrokerSettings>,
    /// The host's disk floor for dispatch, when the operator set one.
    pub disk: Option<DiskSettings>,
    /// Whether repository-supplied settings were found and ignored.
    pub ignored_repository_settings: bool,
}

/// The default build-output directory, relative to each worktree.
pub const DEFAULT_BUILD_OUTPUT: &str = "target";

/// The operator's disk budget for dispatch (flyingrobots/taskalisk#258).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiskSettings {
    /// Dispatch is refused when any measured volume has less free space.
    pub min_free_bytes: u64,
    /// Where builds write: relative to each worktree, or one absolute
    /// directory shared by every worktree.
    pub build_output: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiskEntry {
    min_free_mib: NonZeroU64,
    build_output: Option<PathBuf>,
}

impl DiskEntry {
    fn validate(self) -> Result<DiskSettings, SettingsError> {
        let min_free_bytes = self
            .min_free_mib
            .get()
            .checked_mul(1024 * 1024)
            .ok_or(SettingsError::Invalid)?;
        let build_output = self
            .build_output
            .unwrap_or_else(|| PathBuf::from(DEFAULT_BUILD_OUTPUT));
        let relative_ok = build_output
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)));
        if build_output.as_os_str().is_empty()
            || !(valid_absolute_path(&build_output) || relative_ok)
        {
            return Err(SettingsError::Invalid);
        }
        Ok(DiskSettings {
            min_free_bytes,
            build_output,
        })
    }
}

/// Paths that define the operator's native macOS sandbox.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SeatbeltSettings {
    /// Control socket for the trusted broker.
    pub broker_socket: PathBuf,
    /// Exact executable allowlist.
    pub tools: Vec<PathBuf>,
    /// Exact read-only data files needed by those tools.
    #[serde(default)]
    pub read_only_files: Vec<PathBuf>,
}

impl SeatbeltSettings {
    fn validate(&self) -> Result<(), SettingsError> {
        if self.tools.is_empty()
            || std::iter::once(&self.broker_socket)
                .chain(&self.tools)
                .chain(&self.read_only_files)
                .any(|path| !valid_absolute_path(path))
        {
            return Err(SettingsError::Invalid);
        }
        Ok(())
    }
}

/// Host-only references for a GitHub App installation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GitHubBrokerSettings {
    /// GitHub App client ID used in the signed assertion.
    pub client_id: String,
    /// Absolute path to the private signing key.
    pub key: PathBuf,
    /// Selected GitHub App installation.
    pub installation: NonZeroU64,
    /// Absolute path to the host HTTP client.
    pub curl: PathBuf,
    /// Absolute path to the host GitHub CLI.
    pub gh: PathBuf,
}

impl GitHubBrokerSettings {
    fn validate(&self) -> Result<(), SettingsError> {
        if !valid_app_client_id(&self.client_id)
            || [&self.key, &self.curl, &self.gh]
                .into_iter()
                .any(|path| !valid_absolute_path(path))
        {
            return Err(SettingsError::Invalid);
        }
        Ok(())
    }
}

pub(super) fn valid_app_client_id(client_id: &str) -> bool {
    !client_id.is_empty()
        && client_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.')
}

fn valid_absolute_path(path: &Path) -> bool {
    path.is_absolute() && !path.as_os_str().as_encoded_bytes().contains(&0)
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
    seatbelt: Option<SeatbeltSettings>,
    github_broker: Option<GitHubBrokerSettings>,
    disk: Option<DiskEntry>,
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

/// Check containment even when a filesystem accepts different spellings of
/// the same directory, as case-insensitive macOS volumes do.
pub(super) fn path_within(path: &Path, directory: &Path) -> io::Result<bool> {
    if path.starts_with(directory) {
        return Ok(true);
    }
    #[cfg(unix)]
    {
        let root = directory.metadata()?;
        let id = (root.dev(), root.ino());
        for ancestor in path.ancestors() {
            let entry = ancestor.metadata()?;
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
/// On Unix the opened settings file must have exactly one hard link.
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
    if path_within(&config_directory, &worktree).map_err(|_| SettingsError::Unavailable)?
        || path_within(&file, &worktree).map_err(|_| SettingsError::Unavailable)?
    {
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
    let opened = file.metadata().map_err(|_| SettingsError::Unavailable)?;
    if !opened.is_file() {
        return Err(SettingsError::Invalid);
    }
    #[cfg(unix)]
    if opened.nlink() != 1 {
        return Err(SettingsError::Invalid);
    }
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
    if let Some(seatbelt) = &settings.seatbelt {
        seatbelt.validate()?;
    }
    if let Some(github_broker) = &settings.github_broker {
        github_broker.validate()?;
    }
    let disk = settings.disk.map(DiskEntry::validate).transpose()?;
    let ignored_repository_settings =
        fs::symlink_metadata(worktree.join(".taskalisk").join(FILE)).is_ok();
    Ok(OperatorSettings {
        agents,
        trust: settings.trust,
        max_concurrent_agents: settings.max_concurrent_agents.unwrap_or(NonZeroUsize::MIN),
        seatbelt: settings.seatbelt,
        github_broker: settings.github_broker,
        disk,
        ignored_repository_settings,
    })
}
