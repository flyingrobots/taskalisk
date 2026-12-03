//! Runs the host-owned GitHub issue socket for one approved agent session.

use std::collections::BTreeMap;
use std::fs::Permissions;
use std::io;
use std::num::NonZeroU64;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::Repo;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;

use super::settings::path_within;
use super::unix_broker::refused;
use super::{
    AgentTarget, GitHubAppSigner, GitHubIssueCredentialIssuer, SeatbeltBroker, SeatbeltGrant,
    UnixBrokerIssueService,
};

/// Connects operator-owned GitHub App configuration to a Seatbelt issue broker.
pub struct HostGitHubIssueBroker<'a> {
    signer: &'a GitHubAppSigner,
    issuer: &'a GitHubIssueCredentialIssuer,
    gh: &'a Path,
    repositories: &'a BTreeMap<Repo, NonZeroU64>,
}

struct Session<'a> {
    target: &'a AgentTarget<'a>,
    maximum_duration: Duration,
    grant: &'a SeatbeltGrant,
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
    /// the approved agent. The socket grants read-only issue access.
    /// # Errors
    /// Refuses an unapproved target, an invalid host path, a credential that
    /// cannot cover the duration, or failure to operate the socket service.
    pub fn with_session<T>(
        &self,
        target: &AgentTarget<'_>,
        maximum_duration: Duration,
        run: impl FnOnce(&dyn SeatbeltBroker) -> T,
    ) -> io::Result<T> {
        if !self.repositories.keys().eq(target.repositories.iter())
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
        let credential = self.issuer.issue(
            &self.signer.assertion()?,
            self.repositories,
            maximum_duration,
        )?;
        let reader = credential.reader(&gh)?;
        let directory = tempfile::Builder::new()
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        let grant = SeatbeltGrant {
            socket: directory.path().canonicalize()?.join("issues.sock"),
            credential_valid_until: credential.valid_until(),
        };
        let listener = UnixListener::bind(&grant.socket)?;
        listener.set_nonblocking(true)?;
        let service = UnixBrokerIssueService::with_github(&target, &grant, &reader)?;
        let result =
            run_with_listener(&target, maximum_duration, &grant, &listener, &service, run)?;
        drop(listener);
        directory.close()?;
        Ok(result)
    }

    fn host_reader_path(&self, worktree: &Path) -> io::Result<std::path::PathBuf> {
        self.signer.verify_worktree(worktree)?;
        self.issuer.verify_worktree(worktree)?;
        if !self.gh.is_absolute() {
            return Err(refused("GitHub reader requires a trusted host executable"));
        }
        let gh = self.gh.canonicalize()?;
        if path_within(&gh, worktree)? {
            return Err(refused(
                "GitHub reader executable must be outside the task worktree",
            ));
        }
        Ok(gh)
    }
}

impl SeatbeltBroker for Session<'_> {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        if !self.serving.load(Ordering::Acquire)
            || self.target.issue != target.issue
            || self.target.repositories != target.repositories
            || self.target.worktree != target.worktree.canonicalize()?
            || self.grant.credential_valid_until <= Instant::now()
        {
            return Err(refused(
                "GitHub broker has no active session for the requested target",
            ));
        }
        Ok(())
    }

    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        self.verify(target)?;
        if timeout.is_zero()
            || timeout > self.maximum_duration
            || self
                .grant
                .credential_valid_until
                .saturating_duration_since(Instant::now())
                <= timeout
        {
            return Err(refused(
                "GitHub broker credential cannot cover the requested duration",
            ));
        }
        Ok(SeatbeltGrant {
            socket: self.grant.socket.clone(),
            credential_valid_until: self.grant.credential_valid_until,
        })
    }
}

fn run_with_listener<T>(
    target: &AgentTarget<'_>,
    maximum_duration: Duration,
    grant: &SeatbeltGrant,
    listener: &UnixListener,
    service: &UnixBrokerIssueService<'_>,
    run: impl FnOnce(&dyn SeatbeltBroker) -> T,
) -> io::Result<T> {
    let serving = AtomicBool::new(true);
    thread::scope(|scope| {
        let (shutdown, worker_stop) = UnixStream::pair()?;
        let session = Session {
            target,
            maximum_duration,
            grant,
            serving: &serving,
        };
        let active = &serving;
        let worker = thread::Builder::new().spawn_scoped(scope, move || {
            let result = serve_until_closed(listener, service, &worker_stop);
            active.store(false, Ordering::Release);
            result
        })?;
        session.grant(target, maximum_duration)?;
        let result = run(&session);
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
