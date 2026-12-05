//! Host-side issue reads using a repository-scoped GitHub App credential.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read, Seek};
use std::num::NonZeroU64;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::AgentOutcome;
use super::process::supervise_until;
use super::unix_broker::{invalid, refused};

const PAGE_SIZE: usize = 100;
const MAX_RESPONSE: u64 = 2 * 1024 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(5);
const GITHUB_API: &str = "https://api.github.com/repos/";

/// Read issues with an explicit GitHub App installation credential.
///
/// The host retains the credential. Only the verified issue data may be
/// sent to an agent through the data socket.
pub struct ScopedGitHubIssueReader {
    gh: PathBuf,
    installation_token: String,
    repositories: BTreeSet<Repo>,
    expires_at: Instant,
    config: tempfile::TempDir,
}

#[derive(Deserialize)]
struct RepositoryPage {
    total_count: usize,
    repositories: Vec<RepositoryEntry>,
}

#[derive(Deserialize)]
struct RepositoryEntry {
    id: Option<NonZeroU64>,
    full_name: String,
}

#[derive(Deserialize)]
struct GitHubIssue {
    number: u32,
    repository_url: String,
    title: String,
    body: Option<String>,
    state: String,
    pull_request: Option<Value>,
}

impl ScopedGitHubIssueReader {
    /// Verify the installation's repository inventory against the authorized set.
    ///
    /// # Errors
    /// Refuses an expired or non-installation credential, an unavailable inventory,
    /// an untrusted executable path, or any difference in repository scope.
    pub fn new(
        gh: &Path,
        installation_token: &str,
        repositories: &BTreeSet<Repo>,
        expires_at: Instant,
    ) -> io::Result<Self> {
        Self::new_verified(
            gh,
            installation_token,
            repositories,
            expires_at,
            None,
            &|| false,
        )
    }

    pub(super) fn new_for_verified_ids(
        gh: &Path,
        installation_token: &str,
        repositories: &BTreeMap<Repo, NonZeroU64>,
        expires_at: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<Self> {
        let names = repositories.keys().cloned().collect();
        Self::new_verified(
            gh,
            installation_token,
            &names,
            expires_at,
            Some(repositories),
            cancelled,
        )
    }

    fn new_verified(
        gh: &Path,
        installation_token: &str,
        repositories: &BTreeSet<Repo>,
        expires_at: Instant,
        expected_ids: Option<&BTreeMap<Repo, NonZeroU64>>,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<Self> {
        if !gh.is_absolute() || repositories.is_empty() {
            return Err(refused(
                "GitHub issue reads require a trusted executable and repository scope",
            ));
        }
        if !is_installation_token(installation_token) || expires_at <= Instant::now() {
            return Err(refused(
                "GitHub issue reads require an unexpired installation credential",
            ));
        }
        let gh = gh.canonicalize()?;
        if !gh.is_file() {
            return Err(refused("GitHub reader executable must be a regular file"));
        }
        let reader = Self {
            gh,
            installation_token: installation_token.to_owned(),
            repositories: repositories.clone(),
            expires_at,
            config: tempfile::Builder::new()
                .permissions(std::fs::Permissions::from_mode(0o700))
                .tempdir()?,
        };
        reader.verify_inventory(expected_ids, cancelled)?;
        Ok(reader)
    }

    /// Look up an issue in the verified installation scope.
    ///
    /// # Errors
    /// Refuses an out-of-scope issue, an expired credential, an unavailable
    /// lookup, or a response whose issue identity differs from the request.
    pub fn read(&self, issue: &IssueRef) -> io::Result<Value> {
        self.read_until(issue, &|| false)
    }

    pub(super) fn read_until(
        &self,
        issue: &IssueRef,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<Value> {
        let repo = Repo::of(issue);
        if !self.repositories.contains(&repo) {
            return Err(refused(
                "GitHub issue is outside the verified installation scope",
            ));
        }
        let response: GitHubIssue = self.get(
            &format!("repos/{repo}/issues/{}", issue.number()),
            cancelled,
        )?;
        if response.number != issue.number()
            || response
                .repository_url
                .strip_prefix(GITHUB_API)
                .and_then(Repo::parse)
                .as_ref()
                != Some(&repo)
            || response.pull_request.is_some()
        {
            return Err(invalid("GitHub returned a different issue identity"));
        }
        Ok(json!({
            "number": response.number,
            "title": response.title,
            "body": response.body,
            "state": response.state,
        }))
    }

    pub(super) fn covers(&self, repositories: &BTreeSet<Repo>, through: Instant) -> bool {
        &self.repositories == repositories && self.expires_at >= through
    }

    pub(super) fn remaining_validity(&self) -> Duration {
        self.expires_at.saturating_duration_since(Instant::now())
    }

    fn verify_inventory(
        &self,
        expected_ids: Option<&BTreeMap<Repo, NonZeroU64>>,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        let count = self.repositories.len();
        let mut observed = BTreeSet::new();
        for page in 1..=count.div_ceil(PAGE_SIZE) {
            let response: RepositoryPage = self.get(
                &format!("installation/repositories?per_page={PAGE_SIZE}&page={page}"),
                cancelled,
            )?;
            let expected = (count - (page - 1) * PAGE_SIZE).min(PAGE_SIZE);
            if response.total_count != count || response.repositories.len() != expected {
                return Err(refused(
                    "GitHub installation inventory differs from the authorized scope",
                ));
            }
            for entry in response.repositories {
                let repo = Repo::parse(&entry.full_name)
                    .ok_or_else(|| invalid("invalid repository in installation inventory"))?;
                if !self.repositories.contains(&repo)
                    || expected_ids.is_some_and(|ids| ids.get(&repo).copied() != entry.id)
                    || !observed.insert(repo)
                {
                    return Err(refused(
                        "GitHub installation inventory differs from the authorized scope",
                    ));
                }
            }
        }
        Ok(())
    }

    fn get<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<T> {
        let timeout = self.remaining_validity().min(READ_TIMEOUT);
        if timeout.is_zero() {
            return Err(refused("GitHub installation credential expired"));
        }

        let mut output = tempfile::tempfile_in(self.config.path())?;
        let mut command = Command::new(&self.gh);
        command
            .args([
                "api",
                "--hostname",
                "github.com",
                "--method",
                "GET",
                endpoint,
            ])
            .env_clear()
            .env("GH_TOKEN", &self.installation_token)
            .env("GH_CONFIG_DIR", self.config.path())
            .env("HOME", self.config.path())
            .env("GH_PROMPT_DISABLED", "1")
            .env("GH_NO_UPDATE_NOTIFIER", "1")
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(output.try_clone()?)
            .stderr(Stdio::null());
        match supervise_until(&mut command, timeout, cancelled)? {
            AgentOutcome::Exited(status) if status.success() => (),
            AgentOutcome::TimedOut => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "authenticated GitHub lookup timed out",
                ));
            }
            AgentOutcome::Exited(_) => {
                return Err(io::Error::other("authenticated GitHub lookup failed"));
            }
        }
        if self.expires_at <= Instant::now() {
            return Err(refused(
                "GitHub installation credential expired during lookup",
            ));
        }
        if output.metadata()?.len() > MAX_RESPONSE {
            return Err(invalid("GitHub response exceeds the reader limit"));
        }
        output.rewind()?;
        serde_json::from_reader(output.take(MAX_RESPONSE + 1))
            .map_err(|_| invalid("invalid GitHub response"))
    }
}

pub(super) fn is_installation_token(token: &str) -> bool {
    token.strip_prefix("ghs_").is_some_and(|value| {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    })
}
