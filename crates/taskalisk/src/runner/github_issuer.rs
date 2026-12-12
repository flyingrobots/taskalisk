//! Exchanges a host-signed GitHub App assertion for a repository-scoped credential.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use issue_dag_core::Repo;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use super::AgentOutcome;
use super::process::{CaptureFailure, capture_attempt};
use super::scoped_github::is_installation_token;
use super::settings::path_within;
use super::unix_broker::{invalid, refused};
use super::{GitHubWriteCredential, ScopedGitHubIssueReader};

const MAX_REPOSITORIES: usize = 500;
const MAX_LIFETIME: Duration = Duration::from_secs(3600);
const MAX_RESPONSE: usize = 2 * 1024 * 1024;
const HTTP_TIMEOUT: Duration = Duration::from_secs(10);
const ISSUE_READ: [(&str, &str); 1] = [("issues", "read")];
const AGENT_WRITE: [(&str, &str); 3] = [
    ("contents", "write"),
    ("issues", "write"),
    ("pull_requests", "write"),
];

/// Uses a trusted host HTTP executable to exchange signed GitHub App assertions.
pub struct GitHubIssueCredentialIssuer {
    curl: PathBuf,
    installation: NonZeroU64,
}

/// A broker-owned issue credential with GitHub's reported expiry and the requested scope.
pub struct GitHubIssueCredential {
    token: String,
    repositories: BTreeMap<Repo, NonZeroU64>,
    expires_at: Instant,
}

/// What a failed credential issuance left behind at GitHub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum IssuanceOutcome {
    /// No request reached the HTTP client, so GitHub issued nothing.
    NotStarted,
    /// The outcome is known and no issued credential remains: GitHub refused
    /// the request, or the host refused the credential and confirmed its
    /// revocation.
    Refused,
    /// GitHub may have issued a credential that the host could not revoke.
    /// It can stay valid until it expires. The host never retries the mint.
    Unconfirmed,
}

/// Classify an error returned by [`GitHubIssueCredentialIssuer`]. Returns
/// `None` for an error from anywhere else.
#[must_use]
pub fn issuance_outcome(error: &io::Error) -> Option<IssuanceOutcome> {
    error
        .get_ref()?
        .downcast_ref::<IssuanceError>()
        .map(|failure| failure.outcome)
}

#[derive(Debug)]
struct IssuanceError {
    outcome: IssuanceOutcome,
    message: String,
}

impl std::fmt::Display for IssuanceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for IssuanceError {}

fn classified(outcome: IssuanceOutcome, cause: &io::Error) -> io::Error {
    io::Error::new(
        cause.kind(),
        IssuanceError {
            outcome,
            message: cause.to_string(),
        },
    )
}

/// The mint request may have reached GitHub, and no bearer came back to revoke.
fn unconfirmed_mint(cause: &io::Error) -> io::Error {
    io::Error::new(
        cause.kind(),
        IssuanceError {
            outcome: IssuanceOutcome::Unconfirmed,
            message: format!(
                "{cause}. GitHub may have issued a credential that stays valid until it \
                 expires; credential cleanup is unconfirmed and the request was not retried"
            ),
        },
    )
}

#[derive(Deserialize)]
struct AppIdentity {
    id: NonZeroU64,
}

#[derive(Deserialize)]
struct IssuedToken {
    expires_at: String,
    permissions: BTreeMap<String, String>,
}

struct PendingInstallationToken<'a> {
    curl: &'a Path,
    token: String,
}

impl PendingInstallationToken<'_> {
    fn check<T>(&mut self, result: io::Result<T>) -> io::Result<T> {
        result.map_err(|cause| {
            let token = std::mem::take(&mut self.token);
            match revoke_installation_token(self.curl, &token) {
                Ok(()) => classified(IssuanceOutcome::Refused, &cause),
                Err(revocation) => classified(
                    IssuanceOutcome::Unconfirmed,
                    &unconfirmed_cleanup(&cause, &revocation),
                ),
            }
        })
    }

    fn admit(mut self) -> String {
        std::mem::take(&mut self.token)
    }
}

impl Drop for PendingInstallationToken<'_> {
    fn drop(&mut self) {
        if !self.token.is_empty() {
            let _ = revoke_installation_token(self.curl, &self.token);
        }
    }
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
        self.issue_until(app_assertion, repositories, minimum_duration, &|| false)
    }

    pub(super) fn issue_until(
        &self,
        app_assertion: &str,
        repositories: &BTreeMap<Repo, NonZeroU64>,
        minimum_duration: Duration,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<GitHubIssueCredential> {
        let (token, expires_at) = self.issue_token(
            app_assertion,
            repositories,
            minimum_duration,
            &ISSUE_READ,
            cancelled,
        )?;
        Ok(GitHubIssueCredential {
            token: token.admit(),
            repositories: repositories.clone(),
            expires_at,
        })
    }

    /// Issue exactly the three repository write permissions for an agent.
    /// The host retains this credential and opens a scoped writer separately.
    /// # Errors
    /// Refuses invalid scope, a short-lived token, or unexpected permissions.
    pub fn issue_writer(
        &self,
        app_assertion: &str,
        repositories: &BTreeMap<Repo, NonZeroU64>,
        minimum_duration: Duration,
    ) -> io::Result<GitHubWriteCredential> {
        self.issue_writer_until(app_assertion, repositories, minimum_duration, &|| false)
    }

    pub(super) fn issue_writer_until(
        &self,
        app_assertion: &str,
        repositories: &BTreeMap<Repo, NonZeroU64>,
        minimum_duration: Duration,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<GitHubWriteCredential> {
        let (mut token, expires_at) = self.issue_token(
            app_assertion,
            repositories,
            minimum_duration,
            &AGENT_WRITE,
            cancelled,
        )?;
        let app: AppIdentity = token.check(
            request_until(
                &self.curl,
                "app",
                app_assertion,
                None,
                cancelled,
                HTTP_TIMEOUT,
            )
            .and_then(|reply| reply.json(200)),
        )?;
        Ok(GitHubWriteCredential::new(
            self.curl.clone(),
            token.admit(),
            repositories.clone(),
            expires_at,
            app.id,
        ))
    }

    fn issue_token(
        &self,
        app_assertion: &str,
        repositories: &BTreeMap<Repo, NonZeroU64>,
        minimum_duration: Duration,
        requested: &[(&str, &str)],
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<(PendingInstallationToken<'_>, Instant)> {
        let unstarted = |reason| classified(IssuanceOutcome::NotStarted, &refused(reason));
        let ids: BTreeSet<_> = repositories.values().copied().collect();
        if ids.is_empty() || ids.len() > MAX_REPOSITORIES || ids.len() != repositories.len() {
            return Err(unstarted(
                "GitHub issuance requires unique approved repository IDs",
            ));
        }
        if minimum_duration.is_zero() || minimum_duration >= MAX_LIFETIME {
            return Err(unstarted(
                "the run does not fit a GitHub installation credential",
            ));
        }
        if !valid_assertion(app_assertion) {
            return Err(unstarted("GitHub issuance requires a signed App assertion"));
        }

        let permissions: BTreeMap<_, _> = requested.iter().copied().collect();
        let payload = json!({"repository_ids": ids, "permissions": permissions});
        let started = Instant::now();
        let response = self.mint(app_assertion, &payload, cancelled)?;
        let token = response["token"]
            .as_str()
            .filter(|token| is_installation_token(token))
            .ok_or_else(|| {
                unconfirmed_mint(&refused("GitHub issued an unexpected credential type"))
            })?;
        let mut pending = PendingInstallationToken {
            curl: &self.curl,
            token: token.to_owned(),
        };
        let validated = serde_json::from_value::<IssuedToken>(response)
            .map_err(|_| invalid("GitHub returned an invalid credential response"))
            .and_then(|issued| issued.expiry(started, minimum_duration, &permissions));
        let expires_at = pending.check(validated)?;
        Ok((pending, expires_at))
    }

    /// Send the mint request once. A failure before the HTTP client launched
    /// issued nothing, and a 4xx is GitHub's refusal. Any other failure may
    /// have left a credential whose bearer never reached the host, so it is
    /// reported as unconfirmed and never retried.
    fn mint(
        &self,
        app_assertion: &str,
        payload: &Value,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<Value> {
        let reply = request_attempt(
            &self.curl,
            &format!("app/installations/{}/access_tokens", self.installation),
            app_assertion,
            Method::Post(payload),
            cancelled,
            HTTP_TIMEOUT,
        )
        .map_err(|failure| {
            if failure.started {
                unconfirmed_mint(&failure.error)
            } else {
                classified(IssuanceOutcome::NotStarted, &failure.error)
            }
        })?;
        match reply.status {
            201 => serde_json::from_slice(&reply.body).map_err(|_| {
                unconfirmed_mint(&invalid("GitHub returned an invalid credential response"))
            }),
            400..=499 => Err(classified(
                IssuanceOutcome::Refused,
                &invalid("GitHub refused the credential request"),
            )),
            _ => Err(unconfirmed_mint(&invalid(
                "GitHub did not confirm the expected HTTP status",
            ))),
        }
    }
}

pub(super) struct GitHubReply {
    pub(super) status: u16,
    body: Vec<u8>,
}

impl GitHubReply {
    pub(super) fn json<T: DeserializeOwned>(&self, expected: u16) -> io::Result<T> {
        if self.status != expected {
            return Err(invalid("GitHub did not confirm the expected HTTP status"));
        }
        serde_json::from_slice(&self.body)
            .map_err(|_| invalid("GitHub returned an invalid response"))
    }
}

/// A monotonic time source for credential expiry. Production uses
/// [`SystemClock`]; tests inject a clock they advance by hand.
pub(super) trait Clock: Send + Sync {
    fn now(&self) -> Instant;

    /// The longest a real HTTP request may run when `remaining` of the
    /// credential's lifetime is left. Production caps it at `HTTP_TIMEOUT`.
    /// A test whose clock does not follow real time overrides this, so the
    /// real cap cannot end a request the fake clock has not expired.
    fn request_limit(&self, remaining: Duration) -> Duration {
        remaining.min(HTTP_TIMEOUT)
    }
}

/// The real monotonic clock, the default everywhere outside tests.
pub(super) struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

pub(super) fn request_by(
    clock: &dyn Clock,
    curl: &Path,
    endpoint: &str,
    bearer: &str,
    payload: Option<&Value>,
    deadline: Instant,
) -> io::Result<GitHubReply> {
    request_by_until(clock, curl, endpoint, bearer, payload, deadline, &|| false)
}

pub(super) fn request_by_until(
    clock: &dyn Clock,
    curl: &Path,
    endpoint: &str,
    bearer: &str,
    payload: Option<&Value>,
    deadline: Instant,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<GitHubReply> {
    request_attempt_by_until(clock, curl, endpoint, bearer, payload, deadline, cancelled)
        .map_err(|failure| failure.error)
}

/// [`request_by_until`], reporting whether a failure came after the HTTP
/// client launched. A failure with `started: false` sent nothing, so GitHub
/// cannot have acted on the request; any other failure may have reached it.
pub(super) fn request_attempt_by_until(
    clock: &dyn Clock,
    curl: &Path,
    endpoint: &str,
    bearer: &str,
    payload: Option<&Value>,
    deadline: Instant,
    cancelled: &dyn Fn() -> bool,
) -> Result<GitHubReply, CaptureFailure> {
    let remaining = deadline.saturating_duration_since(clock.now());
    let timed_out = || io::Error::new(io::ErrorKind::TimedOut, "GitHub request deadline expired");
    if remaining.is_zero() {
        return Err(CaptureFailure {
            started: false,
            error: timed_out(),
        });
    }
    let reply = request_attempt(
        curl,
        endpoint,
        bearer,
        payload.map_or(Method::Get, Method::Post),
        &|| cancelled() || clock.now() >= deadline,
        clock.request_limit(remaining),
    );
    if clock.now() >= deadline {
        return Err(CaptureFailure {
            started: reply.as_ref().err().is_none_or(|failure| failure.started),
            error: timed_out(),
        });
    }
    reply
}

fn request_until(
    curl: &Path,
    endpoint: &str,
    bearer: &str,
    payload: Option<&Value>,
    cancelled: &dyn Fn() -> bool,
    timeout: Duration,
) -> io::Result<GitHubReply> {
    request_with_method(
        curl,
        endpoint,
        bearer,
        payload.map_or(Method::Get, Method::Post),
        cancelled,
        timeout,
    )
}

pub(super) fn unconfirmed_cleanup(cause: &io::Error, revocation: &io::Error) -> io::Error {
    io::Error::new(
        cause.kind(),
        format!("{cause}. Credential cleanup is unconfirmed ({revocation})"),
    )
}

pub(super) fn revoke_installation_token(curl: &Path, bearer: &str) -> io::Result<()> {
    let reply = request_with_method(
        curl,
        "installation/token",
        bearer,
        Method::Delete,
        &|| false,
        HTTP_TIMEOUT,
    )?;
    if reply.status != 204 {
        return Err(invalid(
            "GitHub did not confirm revocation of the agent credential",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Method<'a> {
    Get,
    Post(&'a Value),
    Delete,
}

fn request_with_method(
    curl: &Path,
    endpoint: &str,
    bearer: &str,
    method: Method<'_>,
    cancelled: &dyn Fn() -> bool,
    timeout: Duration,
) -> io::Result<GitHubReply> {
    request_attempt(curl, endpoint, bearer, method, cancelled, timeout)
        .map_err(|failure| failure.error)
}

/// Send one request, reporting whether a failure came after the client launched.
fn request_attempt(
    curl: &Path,
    endpoint: &str,
    bearer: &str,
    method: Method<'_>,
    cancelled: &dyn Fn() -> bool,
    timeout: Duration,
) -> Result<GitHubReply, CaptureFailure> {
    let unstarted = |error| CaptureFailure {
        started: false,
        error,
    };
    let started = |error| CaptureFailure {
        started: true,
        error,
    };
    // The callers supply fixed API paths and validated bearer strings.
    // Keep credentials and request bodies out of argv and the environment.
    let mut config = format!(
        "url = \"https://api.github.com/{endpoint}\"\n\
         header = \"Authorization: Bearer {bearer}\"\n"
    );
    if matches!(method, Method::Delete) {
        config.push_str("request = \"DELETE\"\n");
    }
    if let Method::Post(payload) = method {
        use std::fmt::Write as _;
        let quoted = serde_json::to_string(&payload.to_string())
            .map_err(|_| unstarted(invalid("could not encode the GitHub request")))?;
        writeln!(config, "data-binary = {quoted}")
            .map_err(|_| unstarted(invalid("could not encode the GitHub request")))?;
    }
    let mut command = Command::new(curl);
    command
        .args([
            "--disable",
            "--silent",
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
        .stderr(Stdio::null());
    let (outcome, mut response) = capture_attempt(
        &mut command,
        Some(config.as_bytes()),
        MAX_RESPONSE,
        timeout,
        cancelled,
    )?;
    if !matches!(outcome, AgentOutcome::Exited(status) if status.success()) {
        return Err(started(io::Error::other(
            "GitHub request did not confirm its outcome",
        )));
    }
    let delimiter = response
        .iter()
        .rposition(|byte| *byte == b'\n')
        .ok_or_else(|| started(invalid("GitHub request did not confirm an HTTP status")))?;
    let status = std::str::from_utf8(&response[delimiter + 1..])
        .ok()
        .filter(|status| status.len() == 3)
        .and_then(|status| status.parse().ok())
        .filter(|status| (100..600).contains(status))
        .ok_or_else(|| started(invalid("GitHub request returned an invalid HTTP status")))?;
    response.truncate(delimiter);
    Ok(GitHubReply {
        status,
        body: response,
    })
}

impl IssuedToken {
    fn expiry(
        &self,
        started: Instant,
        minimum_duration: Duration,
        expected: &BTreeMap<&str, &str>,
    ) -> io::Result<Instant> {
        if expected
            .iter()
            .any(|(name, level)| self.permissions.get(*name).map(String::as_str) != Some(*level))
            || self.permissions.iter().any(|(name, level)| {
                !(name == "metadata" && level == "read")
                    && expected.get(name.as_str()).copied() != Some(level.as_str())
            })
        {
            return Err(refused(
                "GitHub issued a credential with unexpected permissions",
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
    pub fn reader(&self, gh: &Path) -> io::Result<ScopedGitHubIssueReader> {
        self.reader_until(gh, &|| false)
    }

    pub(super) fn reader_until(
        &self,
        gh: &Path,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<ScopedGitHubIssueReader> {
        ScopedGitHubIssueReader::new_for_verified_ids(
            gh,
            &self.token,
            &self.repositories,
            self.expires_at,
            cancelled,
        )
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

#[cfg(test)]
mod deadline_tests {
    use std::fs;
    use std::io::ErrorKind;
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};

    use super::{SystemClock, request_by};

    #[test]
    fn an_expired_post_never_starts_the_http_client() {
        let fixture = tempfile::tempdir().expect("fixture directory");
        let http = fixture.path().join("fixture-curl");
        let signal = fixture.path().join("launched");
        fs::write(&http, "#!/bin/sh\n/bin/touch -- \"${0%/*}/launched\"\n")
            .expect("install the HTTP launch fixture");
        fs::set_permissions(&http, fs::Permissions::from_mode(0o700)).expect("make it executable");
        let payload = serde_json::json!({"body":"fixture"});
        let Err(error) = request_by(
            &SystemClock,
            &http,
            "fixture",
            "token",
            Some(&payload),
            Instant::now(),
        ) else {
            panic!("an expired POST request was attempted");
        };
        assert_eq!(error.kind(), ErrorKind::TimedOut);
        assert!(!signal.exists(), "expired authorization started the client");
    }

    #[test]
    fn rules_request_stops_at_the_shared_deadline() {
        let fixture = tempfile::tempdir().expect("fixture directory");
        let http = fixture.path().join("fixture-curl");
        fs::write(
            &http,
            r#"#!/bin/sh
/bin/cat >/dev/null
/bin/sleep 2
printf '%s\n200' '{"id":7}'
"#,
        )
        .expect("install the delayed HTTP fixture");
        fs::set_permissions(&http, fs::Permissions::from_mode(0o700)).expect("make it executable");
        let started = Instant::now();
        let deadline = started + Duration::from_millis(200);
        let Err(error) = request_by(&SystemClock, &http, "app", "fixture", None, deadline) else {
            panic!("a request completed after its verification deadline");
        };
        assert_eq!(error.kind(), ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(1));
    }
}

#[cfg(test)]
mod clock_tests {
    use std::time::Duration;

    use super::{Clock, HTTP_TIMEOUT, SystemClock};

    #[test]
    fn the_system_clock_caps_a_request_at_the_http_timeout() {
        for seconds in [0, 1, 9, 10, 11, 3600] {
            let remaining = Duration::from_secs(seconds);
            assert_eq!(
                SystemClock.request_limit(remaining),
                remaining.min(HTTP_TIMEOUT),
                "{remaining:?}"
            );
        }
        assert_eq!(HTTP_TIMEOUT, Duration::from_secs(10));
    }
}
