//! Exchanges a host-signed GitHub App assertion for an issue-reading credential.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use issue_dag_core::Repo;
use serde::Deserialize;
use serde_json::json;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use super::ScopedGitHubIssueReader;
use super::scoped_github::is_installation_token;
use super::settings::path_within;
use super::unix_broker::{invalid, refused};

const MAX_REPOSITORIES: usize = 500;
const MAX_LIFETIME: Duration = Duration::from_secs(3600);
const MAX_RESPONSE: usize = 2 * 1024 * 1024;

/// Uses a trusted host HTTP executable to exchange signed GitHub App assertions.
pub struct GitHubIssueCredentialIssuer {
    curl: PathBuf,
    installation: NonZeroU64,
}

/// A broker-owned issue credential with GitHub's reported expiry and the requested scope.
pub struct GitHubIssueCredential {
    token: String,
    repositories: BTreeSet<Repo>,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct IssuedToken {
    token: String,
    expires_at: String,
    permissions: BTreeMap<String, String>,
}

impl GitHubIssueCredentialIssuer {
    /// Select an installation and trusted host executable outside the agent.
    /// # Errors
    /// Refuses a relative path, missing executable or non-file.
    pub fn new(curl: &Path, installation: NonZeroU64) -> io::Result<Self> {
        if !curl.is_absolute() {
            return Err(refused(
                "GitHub issuance requires a trusted HTTP executable",
            ));
        }
        let curl = curl.canonicalize()?;
        if !curl.is_file() {
            return Err(refused("GitHub issuer executable must be a regular file"));
        }
        Ok(Self { curl, installation })
    }

    pub(super) fn verify_worktree(&self, worktree: &Path) -> io::Result<()> {
        if path_within(&self.curl, worktree)? {
            return Err(refused(
                "GitHub issuer executable must be outside the task worktree",
            ));
        }
        Ok(())
    }

    /// Issue a credential for exactly the supplied repository IDs with issue read permission.
    /// The host supplies a freshly signed App assertion and its approved repository identities.
    /// # Errors
    /// Refuses malformed assertions, invalid scope, HTTP failure, excess permissions, and a
    /// credential with insufficient remaining validity.
    pub fn issue(
        &self,
        app_assertion: &str,
        repositories: &BTreeMap<Repo, NonZeroU64>,
        minimum_duration: Duration,
    ) -> io::Result<GitHubIssueCredential> {
        let ids: BTreeSet<_> = repositories.values().copied().collect();
        if ids.is_empty() || ids.len() > MAX_REPOSITORIES || ids.len() != repositories.len() {
            return Err(refused(
                "GitHub issuance requires unique approved repository IDs",
            ));
        }
        if minimum_duration.is_zero() || minimum_duration >= MAX_LIFETIME {
            return Err(refused(
                "the run does not fit a GitHub installation credential",
            ));
        }
        if !valid_assertion(app_assertion) {
            return Err(refused("GitHub issuance requires a signed App assertion"));
        }

        let payload = json!({"repository_ids": ids, "permissions": {"issues":"read"}});
        let quoted_payload = serde_json::to_string(&payload.to_string())
            .map_err(|_| invalid("could not encode the GitHub issuance request"))?;
        // Supply authorization on stdin so the assertion stays out of argv and the environment.
        let config = format!(
            "url = \"https://api.github.com/app/installations/{}/access_tokens\"\n\
             header = \"Authorization: Bearer {app_assertion}\"\n\
             data-binary = {quoted_payload}\n",
            self.installation
        );
        let started = Instant::now();
        let issued = self.exchange(&config)?;
        let expires_at = issued.expiry(started, minimum_duration)?;
        Ok(GitHubIssueCredential {
            token: issued.token,
            repositories: repositories.keys().cloned().collect(),
            expires_at,
        })
    }

    fn exchange(&self, config: &str) -> io::Result<IssuedToken> {
        let mut child = Command::new(&self.curl)
            .args([
                "--disable",
                "--silent",
                "--fail",
                "--proto",
                "=https",
                "--max-time",
                "10",
                "--max-filesize",
                &MAX_RESPONSE.to_string(),
                "--header",
                "Accept: application/vnd.github+json",
                "--header",
                "Content-Type: application/json",
                "--header",
                "X-GitHub-Api-Version: 2026-03-10",
                "--write-out",
                "\n%{http_code}",
                "--config",
                "-",
            ])
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()?;
        let delivered = child
            .stdin
            .take()
            .ok_or_else(|| invalid("GitHub issuer has no input pipe"))
            .and_then(|mut input| input.write_all(config.as_bytes()));
        let output = child.wait_with_output()?;
        if delivered.is_err() || !output.status.success() || output.stdout.len() > MAX_RESPONSE {
            return Err(io::Error::other(
                "GitHub installation credential request failed",
            ));
        }
        let body = output
            .stdout
            .strip_suffix(b"\n201")
            .ok_or_else(|| invalid("GitHub did not confirm credential issuance"))?;
        serde_json::from_slice(body).map_err(|_| invalid("invalid GitHub credential response"))
    }
}

impl IssuedToken {
    fn expiry(&self, started: Instant, minimum_duration: Duration) -> io::Result<Instant> {
        if !is_installation_token(&self.token)
            || self.permissions.get("issues").map(String::as_str) != Some("read")
            || self.permissions.iter().any(|(name, value)| {
                !matches!(name.as_str(), "issues" | "metadata") || value != "read"
            })
        {
            return Err(refused(
                "GitHub issued a credential with an unexpected type or permissions",
            ));
        }
        let expires = OffsetDateTime::parse(&self.expires_at, &Rfc3339)
            .map_err(|_| invalid("invalid expiry in GitHub credential response"))?;
        let observed = Instant::now();
        let remaining: Duration = (expires - OffsetDateTime::now_utc())
            .try_into()
            .map_err(|_| refused("GitHub issued an expired credential"))?;
        let expires_at = observed + remaining.min(MAX_LIFETIME.saturating_sub(started.elapsed()));
        if expires_at.saturating_duration_since(Instant::now()) <= minimum_duration {
            return Err(refused("GitHub credential validity does not cover the run"));
        }
        Ok(expires_at)
    }
}

impl GitHubIssueCredential {
    /// Return the conservative monotonic expiry for the broker's grant.
    #[must_use]
    pub const fn valid_until(&self) -> Instant {
        self.expires_at
    }

    /// Open the host reader and independently verify the installation's repository inventory.
    /// # Errors
    /// Refuses a reader with an expired credential or a different repository inventory.
    pub fn reader(&self, gh: &Path) -> io::Result<ScopedGitHubIssueReader<'_>> {
        ScopedGitHubIssueReader::new(gh, &self.token, &self.repositories, self.expires_at)
    }
}

fn valid_assertion(assertion: &str) -> bool {
    assertion.len() <= 4096
        && assertion.split('.').count() == 3
        && assertion.split('.').all(|piece| {
            !piece.is_empty()
                && piece
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
}
