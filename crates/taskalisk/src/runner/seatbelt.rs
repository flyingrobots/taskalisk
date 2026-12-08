//! Native macOS isolation for an agent using a trusted local broker.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::process::supervise;
use super::settings::path_within;
use super::{
    AgentOutcome, AgentSandbox, AgentTarget, CodexModelEndpoint, LegacyGitHubAccess,
    SandboxCommand, SandboxOperation, SeatbeltSettings,
};

const SEATBELT: &str = "/usr/bin/sandbox-exec";
const ENV: &str = "/usr/bin/env";
const TEST: &str = "/bin/test";
const BASE: &str = "(version 1)\n(deny default)\n(import \"system.sb\")\n(deny network*)\n";

/// A trusted broker for target-specific egress and repository credentials.
pub trait SeatbeltBroker: Sync {
    /// Verify that broker policy and scoped credentials are available.
    ///
    /// # Errors
    /// Refuses a target for which the broker cannot enforce the policy.
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()>;

    /// Provide a broker endpoint for the target and requested run time.
    ///
    /// # Errors
    /// Refuses when the endpoint or credential grant cannot be established.
    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant>;
}

/// An endpoint owned by the trusted broker for one run.
pub struct SeatbeltGrant {
    /// The broker's Unix socket in a private, agent-inaccessible directory.
    pub socket: PathBuf,
    /// Deadline of the verified scoped credential or renewing broker session.
    pub credential_valid_until: Instant,
}

/// Enforces macOS filesystem, execution, and scoped socket policy.
pub struct SeatbeltSandbox<'a> {
    broker: &'a dyn SeatbeltBroker,
    tools: BTreeSet<PathBuf>,
    /// Configured and canonical basenames, each with the canonical executables it names.
    names: BTreeMap<OsString, BTreeSet<PathBuf>>,
    /// PATH entries: configured tool directories, then canonical ones.
    directories: Vec<PathBuf>,
    /// Symbolic links from configured aliases to their tools, in resolved directories.
    /// Seatbelt needs their metadata to follow them; it never executes them.
    links: BTreeSet<PathBuf>,
    tool_path: OsString,
    read_only_files: BTreeSet<PathBuf>,
    model: Option<&'a CodexModelEndpoint>,
    legacy_github: Option<&'a LegacyGitHubAccess<'a>>,
}

impl<'a> SeatbeltSandbox<'a> {
    /// Construct the native sandbox with the operator's executable and data allowlists.
    ///
    /// # Errors
    /// Refuses paths that cannot be admitted by the sandbox.
    pub fn from_settings(
        broker: &'a dyn SeatbeltBroker,
        settings: &SeatbeltSettings,
    ) -> io::Result<Self> {
        Self::new(broker, settings.tools.iter().cloned())?
            .with_read_only_files(settings.read_only_files.iter().cloned())
    }

    /// Load a tool allowlist from trusted operator configuration.
    ///
    /// # Errors
    /// Refuses relative paths, nonregular files, and tool directories that cannot form one PATH entry.
    pub fn new(
        broker: &'a dyn SeatbeltBroker,
        tools: impl IntoIterator<Item = PathBuf>,
    ) -> io::Result<Self> {
        let mut canonical_tools = BTreeSet::new();
        let mut names: BTreeMap<OsString, BTreeSet<PathBuf>> = BTreeMap::new();
        let mut configured_directories = Vec::new();
        let mut links = BTreeSet::new();
        for configured in tools {
            if !configured.is_absolute() {
                return Err(refused("Seatbelt tools must have absolute paths"));
            }
            let tool = configured.canonicalize()?;
            if !tool.is_file() {
                return Err(refused("Seatbelt tools must be regular files"));
            }
            // A configured alias keeps its name and directory. Admission and
            // execution use only the canonical executable.
            for name in [configured.file_name(), tool.file_name()]
                .into_iter()
                .flatten()
            {
                names
                    .entry(name.to_owned())
                    .or_default()
                    .insert(tool.clone());
            }
            if let Some(directory) = configured.parent() {
                configured_directories.push(directory.to_owned());
            }
            links.extend(alias_links(&configured)?);
            canonical_tools.insert(tool);
        }
        let mut directories: Vec<PathBuf> = Vec::new();
        for directory in configured_directories
            .iter()
            .map(PathBuf::as_path)
            .chain(canonical_tools.iter().filter_map(|tool| tool.parent()))
        {
            if !directories.iter().any(|known| known == directory) {
                directories.push(directory.to_owned());
            }
        }
        let tool_path = std::env::join_paths(&directories)
            .map_err(|_| refused("Seatbelt tool directories must be valid PATH entries"))?;
        Ok(Self {
            broker,
            tools: canonical_tools,
            names,
            directories,
            links,
            tool_path,
            read_only_files: BTreeSet::new(),
            model: None,
            legacy_github: None,
        })
    }

    /// Admit the operator-owned model endpoint for this sandbox's invocation.
    /// The default sandbox denies all TCP egress.
    #[must_use]
    pub const fn with_codex_model_endpoint(mut self, endpoint: &'a CodexModelEndpoint) -> Self {
        self.model = Some(endpoint);
        self
    }

    /// Admit the GitHub route and scoped agent credential for an existing authority scope.
    #[must_use]
    pub const fn with_legacy_github_access(mut self, access: &'a LegacyGitHubAccess<'a>) -> Self {
        self.broker = access;
        self.legacy_github = Some(access);
        self
    }

    /// Admit exact read-only data files required by the operator's tools.
    ///
    /// # Errors
    /// Refuses relative paths and paths that do not resolve to regular files.
    pub fn with_read_only_files(
        mut self,
        files: impl IntoIterator<Item = PathBuf>,
    ) -> io::Result<Self> {
        for file in files {
            if !file.is_absolute() {
                return Err(refused("Seatbelt data files must have absolute paths"));
            }
            let file = file.canonicalize()?;
            if !file.is_file() {
                return Err(refused("Seatbelt data files must be regular files"));
            }
            self.read_only_files.insert(file);
        }
        Ok(self)
    }

    fn tool(&self, requested: &OsStr) -> Option<&Path> {
        let path = Path::new(requested);
        if path.is_absolute() {
            return self
                .tools
                .get(&path.canonicalize().ok()?)
                .map(PathBuf::as_path);
        }
        if path.parent()? != Path::new("") {
            return None;
        }
        let mut matches = self.names.get(requested)?.iter();
        let tool = matches.next()?;
        matches.next().is_none().then_some(tool.as_path())
    }

    fn profile(
        &self,
        worktree: &Path,
        temporary: Option<&Path>,
        socket: Option<&Path>,
    ) -> Vec<OsString> {
        let mut source = BASE.to_owned();
        source.push_str("(allow process-fork)\n");
        source.push_str("(allow file-read* file-write* (subpath (param \"WORKTREE\")))\n");
        source.push_str(
            "(allow process-exec file-read* (literal \"/usr/bin/env\") (literal \"/bin/test\"))\n",
        );
        let mut parameters = vec![];
        add_parameter(&mut parameters, "WORKTREE", worktree);
        for (index, tool) in self.tools.iter().enumerate() {
            let key = format!("TOOL{index}");
            // The profile contains only generated keys. Paths travel as parameters.
            let _ = writeln!(
                source,
                "(allow process-exec file-read* file-map-executable (literal (param \"{key}\")))"
            );
            add_parameter(&mut parameters, &key, tool);
        }
        for (index, link) in self.links.iter().enumerate() {
            let key = format!("ALIAS{index}");
            let _ = writeln!(
                source,
                "(allow file-read-metadata (literal (param \"{key}\")))"
            );
            add_parameter(&mut parameters, &key, link);
        }
        for (index, file) in self.read_only_files.iter().enumerate() {
            let key = format!("DATA{index}");
            let _ = writeln!(
                source,
                "(allow file-read* file-test-existence (literal (param \"{key}\")))"
            );
            add_parameter(&mut parameters, &key, file);
        }
        if let Some(temporary) = temporary {
            source.push_str("(allow file-read* file-write* (subpath (param \"OWNED_TEMP\")))\n");
            add_parameter(&mut parameters, "OWNED_TEMP", temporary);
            if self.model.is_some() {
                // Codex canonicalizes its home before opening the generated config.
                // It needs metadata on the ancestor directories, with no listing access.
                let ancestors: BTreeSet<_> = [temporary, worktree]
                    .into_iter()
                    .flat_map(|path| path.ancestors().skip(1))
                    .collect();
                for (index, path) in ancestors.into_iter().enumerate() {
                    let key = format!("ANCESTOR{index}");
                    let _ = writeln!(
                        source,
                        "(allow file-read-metadata (literal (param \"{key}\")))"
                    );
                    add_parameter(&mut parameters, &key, path);
                }
            }
        }
        if let Some(socket) = socket {
            source.push_str(concat!(
                "(allow system-socket (socket-domain AF_UNIX))\n",
                "(allow file-read-metadata (literal (param \"BROKER_SOCKET\")))\n",
                "(allow network-outbound (remote unix-socket (path-literal (param \"BROKER_SOCKET\"))))\n",
            ));
            add_parameter(&mut parameters, "BROKER_SOCKET", socket);
            if let Some(model) = self.model {
                source.push_str(concat!(
                    "(allow system-socket (socket-domain AF_INET))\n",
                    "(allow network-outbound (remote tcp4 (param \"MODEL_ADDRESS\")))\n",
                ));
                let address = format!("localhost:{}", model.port());
                add_parameter(&mut parameters, "MODEL_ADDRESS", Path::new(&address));
            }
            if let Some(github) = self.legacy_github {
                source.push_str(concat!(
                    "(allow system-socket (socket-domain AF_INET))\n",
                    "(allow network-outbound (remote tcp4 (param \"GITHUB_PROXY\")))\n",
                ));
                let address = format!("localhost:{}", github.port());
                add_parameter(&mut parameters, "GITHUB_PROXY", Path::new(&address));
            }
        }
        let mut args = vec!["-p".into(), source.into()];
        args.extend(parameters);
        args
    }
}

impl AgentSandbox for SeatbeltSandbox<'_> {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        if !target.worktree.is_dir() || target.worktree.parent().is_none() {
            return Err(refused("Seatbelt needs a dedicated worktree directory"));
        }
        verify_git_layout(target.worktree)?;
        for tool in self
            .tools
            .iter()
            .chain(&self.read_only_files)
            .chain(&self.directories)
            .chain(&self.links)
            .map(PathBuf::as_path)
            .chain([ENV, TEST, SEATBELT].map(Path::new))
        {
            if path_within(tool, target.worktree)? {
                return Err(refused(
                    "Seatbelt tools and their data files must be outside the writable worktree",
                ));
            }
        }
        let mut check = Command::new(SEATBELT);
        check
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .args(self.profile(target.worktree, None, None))
            .args([
                OsStr::new(TEST),
                OsStr::new("-d"),
                target.worktree.as_os_str(),
            ]);
        if !matches!(supervise(&mut check, Duration::from_secs(2))?, AgentOutcome::Exited(status) if status.success())
        {
            return Err(refused("native Seatbelt policy could not be applied"));
        }
        self.broker.verify(target)
    }

    fn prepare(
        &self,
        target: &AgentTarget<'_>,
        operation: SandboxOperation<'_>,
    ) -> io::Result<SandboxCommand> {
        let mut environment = vec![("PATH".into(), self.tool_path.clone())];
        let (arguments, credential_valid_until) = match operation {
            SandboxOperation::Probe { executable } => {
                let mut arguments = self.profile(target.worktree, None, None);
                if let Some(tool) = self.tool(executable) {
                    // Ask the installed tool to start without task input or an
                    // egress grant. Executable metadata alone cannot distinguish
                    // a working launcher from one with an unavailable interpreter.
                    arguments.extend([tool.as_os_str().into(), "--help".into()]);
                } else {
                    arguments.push(TEST.into());
                }
                (arguments, None)
            }
            SandboxOperation::Invoke {
                argv,
                prompt_file,
                timeout,
            } => {
                let (executable, rest) = argv
                    .split_first()
                    .ok_or_else(|| refused("missing agent executable"))?;
                let tool = self
                    .tool(executable)
                    .ok_or_else(|| refused("agent executable is outside the Seatbelt allowlist"))?;
                let temporary = prompt_file
                    .parent()
                    .ok_or_else(|| refused("missing owned prompt directory"))?
                    .canonicalize()?;
                let owner = temporary
                    .parent()
                    .ok_or_else(|| refused("missing runtime owner directory"))?;
                if path_within(owner, target.worktree)? {
                    return Err(refused(
                        "runtime owner directory must be outside the worktree",
                    ));
                }
                let grant = self.broker.grant(target, timeout)?;
                let socket = grant.socket.canonicalize()?;
                let parent = socket
                    .parent()
                    .ok_or_else(|| refused("missing broker socket directory"))?;
                if !socket.metadata()?.file_type().is_socket()
                    || parent.metadata()?.permissions().mode() & 0o077 != 0
                    || path_within(&socket, target.worktree)?
                    || path_within(&socket, &temporary)?
                {
                    return Err(refused(
                        "broker socket must be outside agent-writable directories",
                    ));
                }
                let mut arguments = self.profile(target.worktree, Some(&temporary), Some(&socket));
                arguments.extend([
                    ENV.into(),
                    "-C".into(),
                    target.worktree.as_os_str().into(),
                    tool.as_os_str().into(),
                ]);
                arguments.extend_from_slice(rest);
                let mut runtime_temp = temporary.clone();
                if let Some(model) = self.model {
                    let codex_home = temporary.join("codex");
                    runtime_temp = temporary.join("tmp");
                    fs::create_dir(&codex_home)?;
                    fs::create_dir(&runtime_temp)?;
                    model.configure(&codex_home)?;
                    environment.extend([
                        ("CODEX_HOME".into(), codex_home.into_os_string()),
                        (
                            CodexModelEndpoint::TOKEN_ENVIRONMENT.into(),
                            model.token().into(),
                        ),
                    ]);
                }
                environment.extend([
                    ("HOME".into(), temporary.as_os_str().into()),
                    ("TMPDIR".into(), runtime_temp.into_os_string()),
                    ("TASKALISK_BROKER_SOCKET".into(), socket.into_os_string()),
                ]);
                if let Some(github) = self.legacy_github {
                    github.configure_environment(&mut environment);
                }
                (arguments, Some(grant.credential_valid_until))
            }
        };
        Ok(SandboxCommand {
            executable: SEATBELT.into(),
            arguments,
            environment,
            credential_valid_until,
        })
    }
}

fn verify_git_layout(worktree: &Path) -> io::Result<()> {
    let git = worktree.join(".git");
    for directory in [&git, &git.join("objects")] {
        if !fs::symlink_metadata(directory).is_ok_and(|entry| entry.is_dir()) {
            return Err(refused(
                "Seatbelt needs a standalone checkout with a local Git object store",
            ));
        }
    }
    for pointer in [
        "commondir",
        "objects/info/alternates",
        "objects/info/http-alternates",
    ] {
        match fs::symlink_metadata(git.join(pointer)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error),
            Ok(_) => {
                return Err(refused(
                    "Seatbelt does not use Git metadata or object stores shared with another checkout",
                ));
            }
        }
    }
    Ok(())
}

/// Lists each symbolic link on the way from a configured tool path to its
/// executable, with the link's directory resolved as Seatbelt sees it.
fn alias_links(configured: &Path) -> io::Result<Vec<PathBuf>> {
    // Bounded like the kernel's own symbolic link limit.
    const LIMIT: usize = 32;
    let mut links = Vec::new();
    let mut path = configured.to_owned();
    for _ in 0..LIMIT {
        let (Some(directory), Some(name)) = (path.parent(), path.file_name()) else {
            return Ok(links);
        };
        let directory = directory.canonicalize()?;
        let link = directory.join(name);
        if !fs::symlink_metadata(&link)?.file_type().is_symlink() {
            return Ok(links);
        }
        path = directory.join(fs::read_link(&link)?);
        links.push(link);
    }
    Err(refused(
        "Seatbelt tool aliases must resolve within the link limit",
    ))
}

fn add_parameter(args: &mut Vec<OsString>, key: &str, path: &Path) {
    let mut value = OsString::from(key);
    value.push("=");
    value.push(path);
    args.extend(["-D".into(), value]);
}

fn refused(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, reason)
}
