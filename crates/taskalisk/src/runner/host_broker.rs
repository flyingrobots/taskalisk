//! Runs the host-owned GitHub issue socket for one approved agent session.

use std::collections::BTreeMap;
use std::fs::Permissions;
use std::io;
use std::num::{NonZeroU32, NonZeroU64};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::Repo;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;

use super::broker_data::ProgressWrite;
use super::github_writer::valid_head;
use super::settings::path_within;
use super::unix_broker::refused;
use super::{
    AgentTarget, GitHubAppSigner, GitHubBrokerSettings, GitHubIssueCredentialIssuer,
    GitHubWriteCredential, ScopedGitHubIssueReader, SeatbeltBroker, SeatbeltGrant,
    UnixBrokerIssueService,
};

const MINIMUM_READ_CREDENTIAL: Duration = Duration::from_secs(5);
const RENEW_BEFORE: Duration = Duration::from_secs(30);
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);
// AgentRunner measures the invocation after preparing the supervisor. The
// broker lease starts at the first grant and gives that preparation a bound.
const LAUNCH_MARGIN: Duration = Duration::from_secs(5);

/// Operator-owned GitHub App material, with the task's repository scope supplied separately.
pub struct ConfiguredGitHubBroker {
    signer: GitHubAppSigner,
    issuer: GitHubIssueCredentialIssuer,
    gh: PathBuf,
}

impl ConfiguredGitHubBroker {
    /// Open the host configuration selected by the operator for a task checkout.
    ///
    /// # Errors
    /// Refuses an unverifiable signing key or a host executable inside the task checkout.
    pub fn new(settings: &GitHubBrokerSettings, worktree: &Path) -> io::Result<Self> {
        let worktree = worktree.canonicalize()?;
        let signer = GitHubAppSigner::new(&settings.client_id, &settings.key, &worktree)?;
        let issuer = GitHubIssueCredentialIssuer::new(&settings.curl, settings.installation)?;
        issuer.verify_worktree(&worktree)?;
        let gh = host_gh_path(&settings.gh, &worktree)?;
        Ok(Self { signer, issuer, gh })
    }

    /// Select the repository IDs approved by the task lifecycle.
    #[must_use]
    pub fn for_scope<'a>(
        &'a self,
        repositories: &'a BTreeMap<Repo, NonZeroU64>,
    ) -> HostGitHubIssueBroker<'a> {
        HostGitHubIssueBroker::new(&self.signer, &self.issuer, self.gh.as_path(), repositories)
    }
}

/// Connects operator-owned GitHub App configuration to a Seatbelt issue broker.
pub struct HostGitHubIssueBroker<'a> {
    signer: &'a GitHubAppSigner,
    issuer: &'a GitHubIssueCredentialIssuer,
    gh: &'a Path,
    repositories: &'a BTreeMap<Repo, NonZeroU64>,
}

/// Exact progress destination authorized by the trusted task lifecycle.
pub struct GitHubProgressApproval<'a> {
    /// The already-approved same-repository draft.
    pub number: NonZeroU32,
    /// The task branch associated with that draft.
    pub branch: &'a str,
    /// Operator credential that can read rulesets and bypass actors.
    pub policy_token: &'a str,
}

struct Session<'a> {
    target: &'a AgentTarget<'a>,
    maximum_duration: Duration,
    socket: &'a Path,
    deadline: &'a OnceLock<Instant>,
    serving: &'a AtomicBool,
}

impl<'a> HostGitHubIssueBroker<'a> {
    /// Bind the operator's signer, installation and repository IDs.
    #[must_use]
    pub const fn new(
        signer: &'a GitHubAppSigner,
        issuer: &'a GitHubIssueCredentialIssuer,
        gh: &'a Path,
        repositories: &'a BTreeMap<Repo, NonZeroU64>,
    ) -> Self {
        Self {
            signer,
            issuer,
            gh,
            repositories,
        }
    }

    /// Run a callback with a scoped broker and tear down its data socket on return.
    ///
    /// The callback may use the broker to construct a Seatbelt sandbox to run
    /// the approved agent. The first grant fixes the session deadline. The
    /// socket grants read-only issue access and renews expiring credentials.
    /// # Errors
    /// Refuses an unapproved target, an invalid host path, a credential that
    /// unavailable at startup, or failure to operate the socket service.
    pub fn with_session<T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        run: impl FnOnce(&dyn SeatbeltBroker) -> T,
    ) -> io::Result<T> {
        self.run_session(target, maximum_duration, None, run)
    }

    /// Enable SHA progress comments on one approved draft for this run.
    /// The confined agent can submit a SHA to the bound socket. The host
    /// retains the GitHub App and ruleset credentials.
    ///
    /// # Errors
    /// Refuses an unapproved target, an unverifiable write scope or branch,
    /// or a session that cannot establish the approved broker authority.
    pub fn with_progress_session<T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        approval: &GitHubProgressApproval<'_>,
        run: impl FnOnce(&dyn SeatbeltBroker) -> T,
    ) -> io::Result<T> {
        if !valid_head(approval.branch) {
            return Err(refused("progress requires a valid approved task branch"));
        }
        self.run_session(target, maximum_duration, Some(approval), run)
    }

    fn run_session<T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        approval: Option<&GitHubProgressApproval<'_>>,
        run: impl FnOnce(&dyn SeatbeltBroker) -> T,
    ) -> io::Result<T> {
        if maximum_duration.is_zero()
            || !self.repositories.keys().eq(target.repositories.iter())
            || !target.repositories.contains(&Repo::of(target.issue))
        {
            return Err(refused(
                "GitHub broker session requires the exact approved repository IDs",
            ));
        }

        let worktree = target.worktree.canonicalize()?;
        let target = AgentTarget {
            worktree: &worktree,
            ..*target
        };
        let gh = self.host_reader_path(&worktree)?;
        let deadline = OnceLock::<Instant>::new();
        let serving = AtomicBool::new(true);
        let cancelled = || {
            !serving.load(Ordering::Acquire)
                || deadline.get().is_some_and(|end| *end <= Instant::now())
        };
        let current = Mutex::new(self.mint_reader(&gh, &cancelled)?);
        let writer = approval
            .map(|approval| {
                let limit = Instant::now() + WRITE_TIMEOUT;
                let credential = self.mint_writer(limit, &cancelled)?;
                credential
                    .writer_before(&gh, approval.policy_token, limit, &cancelled)?
                    .approved_draft_head_before(
                        target.issue,
                        approval.number,
                        approval.branch,
                        limit,
                        &cancelled,
                    )?;
                Ok::<_, io::Error>((approval, Mutex::new(credential)))
            })
            .transpose()?;
        let publish = |commit: &str| {
            let (approval, credential) = writer
                .as_ref()
                .ok_or_else(|| refused("progress writes were not approved"))?;
            let limit = deadline
                .get()
                .copied()
                .ok_or_else(|| refused("the broker has no active grant"))?
                .min(Instant::now() + WRITE_TIMEOUT);
            let cancelled = || cancelled() || Instant::now() >= limit;
            let mut credential = credential
                .lock()
                .map_err(|_| io::Error::other("GitHub writer state is unavailable"))?;
            if credential.remaining_validity() <= RENEW_BEFORE {
                *credential = self.mint_writer(limit, &cancelled)?;
            }
            credential
                .writer_before(&gh, approval.policy_token, limit, &cancelled)?
                .post_progress_before(
                    target.issue,
                    approval.number,
                    approval.branch,
                    commit,
                    limit,
                    &cancelled,
                )
        };
        let publish = writer.as_ref().map(|_| &publish as &ProgressWrite<'_>);
        let lookup = |issue: &issue_dag_core::IssueRef| {
            let mut reader = current
                .lock()
                .map_err(|_| io::Error::other("GitHub broker credential state is unavailable"))?;
            if reader.remaining_validity() <= RENEW_BEFORE {
                *reader = self.mint_reader(&gh, &cancelled)?;
            }
            reader.read_until(issue, &cancelled)
        };
        let directory = tempfile::Builder::new()
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        let socket = directory.path().canonicalize()?.join("issues.sock");
        let listener = UnixListener::bind(&socket)?;
        listener.set_nonblocking(true)?;
        let session = Session {
            target: &target,
            maximum_duration,
            socket: &socket,
            deadline: &deadline,
            serving: &serving,
        };
        let service =
            UnixBrokerIssueService::with_session(&target, &socket, &deadline, &lookup, publish)?;
        let result = run_with_listener(&session, &listener, &service, run)?;
        drop(listener);
        directory.close()?;
        Ok(result)
    }

    fn mint_reader(
        &self,
        gh: &Path,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<ScopedGitHubIssueReader> {
        let reader = self
            .issuer
            .issue_until(
                &self.signer.assertion_until(cancelled)?,
                self.repositories,
                MINIMUM_READ_CREDENTIAL,
                cancelled,
            )?
            .reader_until(gh, cancelled)?;
        if reader.remaining_validity() <= MINIMUM_READ_CREDENTIAL {
            return Err(refused(
                "GitHub credential could not cover an issue read after verification",
            ));
        }
        Ok(reader)
    }

    fn mint_writer(
        &self,
        deadline: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<GitHubWriteCredential> {
        let cancelled = || cancelled() || Instant::now() >= deadline;
        self.issuer.issue_writer_until(
            &self.signer.assertion_until(&cancelled)?,
            self.repositories,
            MINIMUM_READ_CREDENTIAL,
            &cancelled,
        )
    }

    fn host_reader_path(&self, worktree: &Path) -> io::Result<PathBuf> {
        self.signer.verify_worktree(worktree)?;
        self.issuer.verify_worktree(worktree)?;
        host_gh_path(self.gh, worktree)
    }
}

fn host_gh_path(gh: &Path, worktree: &Path) -> io::Result<PathBuf> {
    if !gh.is_absolute() {
        return Err(refused("GitHub reader requires a trusted host executable"));
    }
    let gh = gh.canonicalize()?;
    if !gh.is_file() || path_within(&gh, worktree)? {
        return Err(refused(
            "GitHub reader executable must be a regular file outside the task worktree",
        ));
    }
    Ok(gh)
}

impl SeatbeltBroker for Session<'_> {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        if !self.serving.load(Ordering::Acquire)
            || self.target.issue != target.issue
            || self.target.repositories != target.repositories
            || self.target.worktree != target.worktree.canonicalize()?
            || self.deadline.get().is_some_and(|at| *at <= Instant::now())
        {
            return Err(refused(
                "GitHub broker has no active session for the requested target",
            ));
        }
        Ok(())
    }

    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        self.verify(target)?;
        if timeout.is_zero() || timeout > self.maximum_duration {
            return Err(refused(
                "GitHub broker session cannot cover the requested duration",
            ));
        }
        let requested = Instant::now()
            .checked_add(timeout)
            .and_then(|end| end.checked_add(LAUNCH_MARGIN))
            .ok_or_else(|| refused("GitHub broker session deadline is out of range"))?;
        let valid_until = *self.deadline.get_or_init(|| requested);
        if valid_until.saturating_duration_since(Instant::now()) <= timeout {
            return Err(refused(
                "GitHub broker session cannot extend its original deadline",
            ));
        }
        Ok(SeatbeltGrant {
            socket: self.socket.to_path_buf(),
            credential_valid_until: valid_until,
        })
    }
}

struct SessionShutdown<'a> {
    active: &'a AtomicBool,
    _wake: UnixStream,
}

impl Drop for SessionShutdown<'_> {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Release);
    }
}

fn run_with_listener<T>(
    session: &Session<'_>,
    listener: &UnixListener,
    service: &UnixBrokerIssueService<'_>,
    run: impl FnOnce(&dyn SeatbeltBroker) -> T,
) -> io::Result<T> {
    thread::scope(|scope| {
        let (shutdown, worker_stop) = UnixStream::pair()?;
        let active = session.serving;
        let shutdown = SessionShutdown {
            active,
            _wake: shutdown,
        };
        let worker = thread::Builder::new().spawn_scoped(scope, move || {
            let result = serve_until_closed(listener, service, &worker_stop);
            active.store(false, Ordering::Release);
            result
        })?;
        let result = run(session);
        drop(shutdown);
        worker
            .join()
            .map_err(|_| io::Error::other("GitHub broker worker panicked"))??;
        Ok(result)
    })
}

fn serve_until_closed(
    listener: &UnixListener,
    service: &UnixBrokerIssueService<'_>,
    stop: &UnixStream,
) -> io::Result<()> {
    let mut events = [
        PollFd::new(stop, PollFlags::IN),
        PollFd::new(listener, PollFlags::IN),
    ];
    loop {
        match poll(&mut events, None) {
            Ok(_) => {}
            Err(Errno::INTR) => continue,
            Err(error) => return Err(error.into()),
        }
        if !events[0].revents().is_empty() {
            return Ok(());
        }
        if !events[1].revents().contains(PollFlags::IN) {
            return Err(io::Error::other("GitHub broker listener is unavailable"));
        }
        // Invalid or unavailable requests receive their own denial and do not
        // stop subsequent reads from the approved session.
        let _ = service.serve_next(listener);
    }
}
