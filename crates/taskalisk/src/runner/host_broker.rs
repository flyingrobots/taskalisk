//! Runs the host-owned GitHub issue socket for one approved agent session.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::Permissions;
use std::io;
use std::num::{NonZeroU32, NonZeroU64};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use issue_dag_core::Repo;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;

use super::broker_data::ProgressWrite;
use super::github_egress::{GitHubEgress, with_github_egress};
use super::github_issuer::unconfirmed_cleanup;
use super::github_writer::{ProgressWriteFailure, valid_head};
use super::settings::path_within;
use super::unix_broker::refused;
use crate::claim_authority::OperationId;
use crate::claim_watch::ClaimWatch;
use crate::publisher::{
    Forge, ProtectedRequest, Publication, PublicationKind, Published, Publisher,
};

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
        authority: GitHubScopeAuthority,
    ) -> HostGitHubIssueBroker<'a> {
        HostGitHubIssueBroker {
            authority,
            ..HostGitHubIssueBroker::new(
                &self.signer,
                &self.issuer,
                self.gh.as_path(),
                repositories,
            )
        }
    }
}

/// Authority model selected by the trusted lifecycle for the approved scope.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum GitHubScopeAuthority {
    /// The existing scope can give its agent a verified installation credential.
    Existing,
    /// ADR 0015 retains protected credentials in its trusted publisher.
    Mediated,
}

/// Connects operator-owned GitHub App configuration to a Seatbelt issue broker.
pub struct HostGitHubIssueBroker<'a> {
    signer: &'a GitHubAppSigner,
    issuer: &'a GitHubIssueCredentialIssuer,
    gh: &'a Path,
    repositories: &'a BTreeMap<Repo, NonZeroU64>,
    authority: GitHubScopeAuthority,
}

/// Scoped credential and HTTPS route for one run under the existing authority model.
/// The mediated publisher for ADR 0015 scopes uses the separate host-owned path.
pub struct LegacyGitHubAccess<'a> {
    target: &'a AgentTarget<'a>,
    worktree: &'a Path,
    credential: &'a GitHubWriteCredential,
    egress: &'a GitHubEgress,
    broker: &'a dyn SeatbeltBroker,
}

impl LegacyGitHubAccess<'_> {
    fn verify_access(&self, target: &AgentTarget<'_>, duration: Duration) -> io::Result<()> {
        if self.target.issue != target.issue
            || self.target.repositories != target.repositories
            || self.worktree != target.worktree.canonicalize()?
            || self.credential.remaining_validity() <= duration
        {
            return Err(refused(
                "legacy GitHub authority does not cover the target and deadline",
            ));
        }
        Ok(())
    }

    pub(super) const fn port(&self) -> u16 {
        self.egress.port()
    }

    pub(super) fn configure_environment(&self, environment: &mut Vec<(OsString, OsString)>) {
        let (token, _) = self.credential.legacy_environment();
        let git_authorization = format!(
            "Authorization: Basic {}",
            STANDARD.encode(format!("x-access-token:{token}"))
        );
        environment.extend([
            ("GH_TOKEN".into(), token.into()),
            ("HTTPS_PROXY".into(), self.egress.proxy_url().into()),
            ("GIT_CONFIG_COUNT".into(), "1".into()),
            (
                "GIT_CONFIG_KEY_0".into(),
                "http.https://github.com/.extraHeader".into(),
            ),
            ("GIT_CONFIG_VALUE_0".into(), git_authorization.into()),
            ("GIT_TERMINAL_PROMPT".into(), "0".into()),
        ]);
    }
}

impl SeatbeltBroker for LegacyGitHubAccess<'_> {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        self.verify_access(target, Duration::ZERO)?;
        self.broker.verify(target)
    }

    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        self.verify_access(target, timeout)?;
        let mut grant = self.broker.grant(target, timeout)?;
        grant.credential_valid_until = grant
            .credential_valid_until
            .min(self.credential.legacy_environment().1);
        Ok(grant)
    }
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

/// The trusted publisher's admission for progress in a mediated scope
/// (ADR 0015 C14, flyingrobots/taskalisk#291).
///
/// Each progress post becomes one [`Publisher::publish`] call for this
/// request, so the publisher decides it at its point of use: the request's
/// acquisition must be the task's holder, no earlier write may be pending,
/// and the watch must confirm the issue, its approval and the acquisition.
pub struct PublishedProgress<'a, F> {
    /// The scope's trusted publisher, which alone holds the write credential.
    pub publisher: &'a Publisher<F>,
    /// The task and the acquisition the run holds.
    pub request: &'a ProtectedRequest,
    /// The run's claim watch.
    pub watch: &'a ClaimWatch<'a>,
    /// The task's draft pull request, where the progress comment lands.
    pub pull_request: NonZeroU32,
}

/// Where a session's progress posts go, if anywhere.
#[derive(Clone, Copy)]
enum Progress<'p> {
    None,
    Direct(&'p GitHubProgressApproval<'p>),
    Published(&'p ProgressWrite<'p>),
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
            authority: GitHubScopeAuthority::Mediated,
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
        self.run_session(target, maximum_duration, Progress::None, run)
    }

    /// Open a bounded agent credential and GitHub route for an existing authority scope.
    /// The host keeps App signing and ruleset inspection credentials private.
    ///
    /// # Errors
    /// Refuses a mismatched target, insufficient credential lifetime, an unverified
    /// repository inventory or ruleset, or an unavailable sandbox communication route.
    pub fn with_legacy_session<T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        policy_token: &str,
        run: impl FnOnce(&LegacyGitHubAccess<'_>) -> T,
    ) -> io::Result<T> {
        if self.authority != GitHubScopeAuthority::Existing {
            return Err(refused(
                "scope authority does not permit an agent credential",
            ));
        }
        self.verify_target_scope(target, maximum_duration)?;
        let worktree = target.worktree.canonicalize()?;
        let gh = self.host_reader_path(&worktree)?;
        let required = maximum_duration
            .checked_add(LAUNCH_MARGIN)
            .ok_or_else(|| refused("legacy GitHub credential deadline is out of range"))?;
        let credential =
            self.issuer
                .issue_writer(&self.signer.assertion()?, self.repositories, required)?;
        let result = catch_unwind(AssertUnwindSafe(|| {
            credential.writer(&gh, policy_token)?;
            self.with_session(target, maximum_duration, |broker| {
                with_github_egress(|egress| {
                    let access = LegacyGitHubAccess {
                        target,
                        worktree: &worktree,
                        credential: &credential,
                        egress,
                        broker,
                    };
                    access.verify_access(target, required)?;
                    Ok(run(&access))
                })?
            })?
        }));
        let revocation = credential.revoke_legacy();
        match (result, revocation) {
            (Ok(result), Ok(())) => result,
            (Ok(Ok(_)), Err(revocation)) => Err(revocation),
            (Ok(Err(cause)), Err(revocation)) => Err(unconfirmed_cleanup(&cause, &revocation)),
            (Err(payload), Ok(())) => resume_unwind(payload),
            (Err(_), Err(revocation)) => Err(unconfirmed_cleanup(
                &io::Error::other("The legacy agent session panicked"),
                &revocation,
            )),
        }
    }

    /// Enable SHA progress comments on one approved draft for this run of an
    /// existing-authority scope. The confined agent can submit a SHA to the
    /// bound socket. The host retains the GitHub App and ruleset credentials.
    ///
    /// A mediated scope keeps its write credential with the trusted
    /// publisher, so it reports progress through
    /// [`Self::with_published_progress_session`] instead.
    ///
    /// # Errors
    /// Refuses a mediated scope before minting any credential, and an
    /// unapproved target, an unverifiable write scope or branch, or a session
    /// that cannot establish the approved broker authority.
    pub fn with_progress_session<T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        approval: &GitHubProgressApproval<'_>,
        run: impl FnOnce(&dyn SeatbeltBroker) -> T,
    ) -> io::Result<T> {
        if self.authority != GitHubScopeAuthority::Existing {
            return Err(refused(
                "mediated progress writes require the trusted publisher's admission",
            ));
        }
        if !valid_head(approval.branch) {
            return Err(refused("progress requires a valid approved task branch"));
        }
        self.run_session(target, maximum_duration, Progress::Direct(approval), run)
    }

    /// Enable SHA progress comments on the task's draft, each one published
    /// through the trusted publisher's admission. The host broker mints no
    /// write credential for the session.
    ///
    /// # Errors
    /// Refuses an admission for another task, and an unapproved target or a
    /// session that cannot establish the approved broker authority.
    pub fn with_published_progress_session<F: Forge, T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        progress: &PublishedProgress<'_, F>,
        run: impl FnOnce(&dyn SeatbeltBroker) -> T,
    ) -> io::Result<T> {
        if progress.request.task != *target.issue {
            return Err(refused(
                "publisher admission does not name the session's task",
            ));
        }
        let pull_request = format!("{}#{}", Repo::of(target.issue), progress.pull_request);
        let write = |commit: &str| publish_progress(progress, &pull_request, commit);
        self.run_session(target, maximum_duration, Progress::Published(&write), run)
    }

    fn run_session<T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        progress: Progress<'_>,
        run: impl FnOnce(&dyn SeatbeltBroker) -> T,
    ) -> io::Result<T> {
        self.verify_target_scope(target, maximum_duration)?;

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
        let approval = match progress {
            Progress::Direct(approval) => Some(approval),
            Progress::None | Progress::Published(_) => None,
        };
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
        let publish = match progress {
            Progress::None => None,
            Progress::Direct(_) => writer.as_ref().map(|_| &publish as &ProgressWrite<'_>),
            Progress::Published(write) => Some(write),
        };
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

    fn verify_target_scope(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
    ) -> io::Result<()> {
        if maximum_duration.is_zero()
            || !self.repositories.keys().eq(target.repositories.iter())
            || !target.repositories.contains(&Repo::of(target.issue))
        {
            return Err(refused(
                "GitHub broker session requires the exact approved repository IDs",
            ));
        }
        Ok(())
    }

    fn host_reader_path(&self, worktree: &Path) -> io::Result<PathBuf> {
        self.signer.verify_worktree(worktree)?;
        self.issuer.verify_worktree(worktree)?;
        host_gh_path(self.gh, worktree)
    }
}

/// Publishes one progress comment through the publisher's admission. A
/// refusal or an established non-application reports a refusal; a lost reply
/// stays unconfirmed, and the publisher holds the task until it is reconciled.
fn publish_progress<F: Forge>(
    progress: &PublishedProgress<'_, F>,
    pull_request: &str,
    commit: &str,
) -> Result<(), ProgressWriteFailure> {
    let mut operation = [0; 16];
    getrandom::fill(&mut operation)
        .map_err(|_| io::Error::other("could not create a progress operation ID"))?;
    let publication = Publication {
        operation: OperationId::from_bytes(operation),
        kind: PublicationKind::Comment,
        target: pull_request.to_owned(),
        content: commit.to_owned(),
    };
    match progress
        .publisher
        .publish(progress.request, progress.watch, &publication)
    {
        Ok(Published::Applied { .. }) => Ok(()),
        Ok(Published::NotApplied) => {
            Err(refused("GitHub did not apply the progress comment").into())
        }
        Ok(Published::Unconfirmed) => Err(ProgressWriteFailure::Unconfirmed(io::Error::other(
            "the progress comment's outcome is unconfirmed",
        ))),
        Err(_) => Err(refused("the trusted publisher refused the progress write").into()),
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
