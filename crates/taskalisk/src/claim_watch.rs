//! Stopping a supervised run when its task claim loses eligibility or
//! ownership (ADR 0015 D3 and D6, flyingrobots/taskalisk#193).
//!
//! Skeleton only: the behaviour lands after its tests.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, IssueState};

use crate::claim_authority::{AcquisitionId, Authority, Eligibility, Subject};
use crate::git_locks_reservations::{GitLocksStore, Reservation};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::runner::{AgentOutcome, AgentRun, AgentRunner, AgentSandbox, RunError};

/// The observation cadence and margins of a watched run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Policy {
    /// How often a running task's eligibility and ownership are read.
    pub poll_interval: Duration,
    /// How long one complete check may take before its evidence counts as unavailable.
    pub read_deadline: Duration,
    /// How long before the conservative lease deadline the run stops.
    pub stop_margin: Duration,
}

impl Policy {
    /// The ADR 0015 pilot defaults.
    pub const ADR_0015: Self = Self {
        poll_interval: Duration::ZERO,
        read_deadline: Duration::ZERO,
        stop_margin: Duration::ZERO,
    };
}

impl Default for Policy {
    fn default() -> Self {
        Self::ADR_0015
    }
}

/// The task's draft pull request, once one exists.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedDraft {
    /// The pull request number.
    pub number: u64,
    /// The approved task branch.
    pub branch: String,
}

/// What a run requires of its issue in the current phase.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Expected {
    issue: IssueRef,
    approved_body_sha256: String,
    draft: Option<ExpectedDraft>,
}

impl Expected {
    /// The start phase: the canonical open issue and its approved body.
    #[must_use]
    pub fn start(issue: IssueRef, approved_body_sha256: impl Into<String>) -> Self {
        Self {
            issue,
            approved_body_sha256: approved_body_sha256.into(),
            draft: None,
        }
    }

    /// The resume phase: also the trusted open draft on the approved branch.
    #[must_use]
    pub fn resume(
        issue: IssueRef,
        approved_body_sha256: impl Into<String>,
        draft: ExpectedDraft,
    ) -> Self {
        Self {
            issue,
            approved_body_sha256: approved_body_sha256.into(),
            draft: Some(draft),
        }
    }

    /// The canonical issue.
    #[must_use]
    pub const fn issue(&self) -> &IssueRef {
        &self.issue
    }

    /// The expected draft, if the run has one.
    #[must_use]
    pub const fn draft(&self) -> Option<&ExpectedDraft> {
        self.draft.as_ref()
    }
}

/// A fresh read of the issue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssueReading {
    /// Where the issue lives now.
    pub address: IssueRef,
    /// Open or closed.
    pub state: IssueState,
    /// Lowercase hex SHA-256 of the current body.
    pub body_sha256: String,
}

/// A fresh read of the expected draft pull request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DraftReading {
    /// The pull request number.
    pub number: u64,
    /// Whether it is open.
    pub open: bool,
    /// Whether the trust rules admit its author and head.
    pub trusted: bool,
    /// Whether it was intentionally parked.
    pub parked: bool,
    /// Its head branch.
    pub branch: String,
}

/// Where eligibility evidence is read.
pub trait EligibilitySource {
    /// Reads the issue. `None` when the read failed or cannot finish by `deadline`.
    fn issue(&self, issue: &IssueRef, deadline: Instant) -> Option<IssueReading>;

    /// Reads the expected draft. `None` when the read failed or cannot finish by `deadline`.
    fn draft(&self, draft: &ExpectedDraft, deadline: Instant) -> Option<DraftReading>;
}

/// Why the issue no longer qualifies.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ineligible {
    /// The issue is closed.
    Closed,
    /// The issue now lives at another address.
    Transferred,
    /// The body no longer matches the approved digest.
    ApprovalChanged,
    /// Another pull request answers for the expected draft.
    DraftReplaced,
    /// The draft is closed.
    DraftClosed,
    /// The draft is no longer trusted.
    DraftUntrusted,
    /// The draft was parked.
    DraftParked,
    /// The draft's head is not the approved branch.
    DraftBranchChanged,
}

/// Which evidence could not be established.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unavailable {
    /// The issue read failed.
    Issue,
    /// The draft read failed.
    Draft,
    /// The check did not finish within its read deadline.
    ReadDeadline,
    /// The claim authority could not confirm the acquisition.
    Acquisition,
}

/// The result of one eligibility check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Check {
    /// The issue qualifies for the current phase.
    Eligible,
    /// The issue does not qualify.
    Ineligible(Ineligible),
    /// The evidence could not be established.
    Unavailable(Unavailable),
}

impl Check {
    /// The claim authority's view of this check.
    #[must_use]
    pub const fn eligibility(self) -> Eligibility {
        Eligibility::Eligible
    }
}

/// Checks the issue, its approval and the expected draft within one read deadline.
#[must_use]
pub fn check(
    expected: &Expected,
    source: &dyn EligibilitySource,
    read_deadline: Duration,
) -> Check {
    let _ = (expected, source, read_deadline);
    Check::Eligible
}

/// A confirmation of the live acquisition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ownership {
    /// The exact acquisition is current and within its deadline.
    Current,
    /// The acquisition is gone, replaced or expired.
    Lost,
    /// The authority could not answer.
    Unavailable,
}

/// The live acquisition held for a run.
pub trait Acquisition {
    /// Confirms the exact acquisition against the authority now.
    fn confirm(&mut self) -> Ownership;
}

/// An acquisition confirmed through a [`claim_authority::Authority`](crate::claim_authority::Authority).
pub struct AuthorityAcquisition<'a, A> {
    authority: &'a mut A,
    subject: Subject,
    acquisition: AcquisitionId,
}

impl<'a, A: Authority> AuthorityAcquisition<'a, A> {
    /// Watches the exact acquisition of the subject.
    pub const fn new(authority: &'a mut A, subject: Subject, acquisition: AcquisitionId) -> Self {
        Self {
            authority,
            subject,
            acquisition,
        }
    }
}

impl<A: Authority> Acquisition for AuthorityAcquisition<'_, A> {
    fn confirm(&mut self) -> Ownership {
        let _ = (&mut self.authority, &self.subject, &self.acquisition);
        Ownership::Current
    }
}

/// A same-host Git Locks reservation confirmed at its store.
pub struct GitLocksAcquisition<'a> {
    store: &'a GitLocksStore,
    reservation: &'a mut Reservation,
}

impl<'a> GitLocksAcquisition<'a> {
    /// Watches the reservation in its store.
    pub const fn new(store: &'a GitLocksStore, reservation: &'a mut Reservation) -> Self {
        Self { store, reservation }
    }
}

impl Acquisition for GitLocksAcquisition<'_> {
    fn confirm(&mut self) -> Ownership {
        let _ = (self.store, &mut self.reservation);
        Ownership::Current
    }
}

/// A confirmed grant or renewal, measured on the executor's monotonic clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Grant {
    requested_at: Instant,
    lease: Duration,
}

impl Grant {
    /// `requested_at` is taken before the request was sent; `lease` is the
    /// confirmed lease duration.
    #[must_use]
    pub const fn new(requested_at: Instant, lease: Duration) -> Self {
        Self {
            requested_at,
            lease,
        }
    }

    /// The local instant at which the run must have stopped.
    #[must_use]
    pub fn stop_at(&self, margin: Duration) -> Instant {
        let _ = margin;
        self.requested_at + self.lease
    }
}

/// Why a watched run stopped admitting effects.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopReason {
    /// The issue no longer qualifies.
    Ineligible(Ineligible),
    /// Required evidence was unavailable.
    Unavailable(Unavailable),
    /// The acquisition was lost.
    AcquisitionLost,
    /// The conservative local deadline passed without a confirmed renewal.
    DeadlinePassed,
}

/// A protected effect that requires a fresh check at its point of use.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    /// Protected setup, such as creating a worktree or a branch.
    Setup,
    /// Launching the worker.
    Launch,
    /// A forge mutation, such as a push or a pull request write.
    ForgeWrite,
}

/// The result of a supervised run that was admitted.
#[derive(Debug)]
pub struct Supervised<T> {
    /// What the run returned.
    pub output: T,
    /// Why the watch stopped, if it did.
    pub stopped: Option<StopReason>,
}

/// The eligibility and ownership watch of one claimed task.
pub struct ClaimWatch<'a> {
    source: &'a (dyn EligibilitySource + Sync),
    acquisition: Mutex<&'a mut (dyn Acquisition + Send)>,
    expected: Expected,
    grant: Grant,
    policy: Policy,
}

impl<'a> ClaimWatch<'a> {
    /// Starts watching a task whose acquisition was granted as `grant`.
    pub fn new(
        expected: Expected,
        source: &'a (dyn EligibilitySource + Sync),
        acquisition: &'a mut (dyn Acquisition + Send),
        grant: Grant,
        policy: Policy,
    ) -> Self {
        Self {
            source,
            acquisition: Mutex::new(acquisition),
            expected,
            grant,
            policy,
        }
    }

    /// One complete check now.
    ///
    /// # Errors
    ///
    /// The reason the run stopped.
    pub fn check(&self) -> Result<(), StopReason> {
        let _ = (self.source, &self.acquisition, &self.expected, self.grant);
        let _ = self.policy;
        Ok(())
    }

    /// Checks, then performs the effect.
    ///
    /// # Errors
    ///
    /// The reason the run stopped; the effect did not start.
    pub fn guard<T>(&self, effect: Effect, op: impl FnOnce() -> T) -> Result<T, StopReason> {
        let _ = effect;
        Ok(op())
    }

    /// Records a confirmed renewal.
    pub fn renewed(&self, grant: Grant) {
        let _ = grant;
    }

    /// Records the run's own draft; later checks require it.
    pub fn draft_created(&self, draft: ExpectedDraft) {
        let _ = draft;
    }

    /// Why the watch stopped, if it has.
    #[must_use]
    pub const fn stopped(&self) -> Option<StopReason> {
        None
    }

    /// Every effect admitted so far, in order.
    #[must_use]
    pub const fn admitted(&self) -> Vec<Effect> {
        Vec::new()
    }

    /// Checks, then runs `run` while polling.
    ///
    /// # Errors
    ///
    /// The reason the run was refused before it started.
    pub fn supervise<T>(
        &self,
        run: impl FnOnce(&dyn Fn() -> bool) -> T,
    ) -> Result<Supervised<T>, StopReason> {
        Ok(Supervised {
            output: run(&|| false),
            stopped: None,
        })
    }

    /// Launches the agent under this watch.
    ///
    /// # Errors
    ///
    /// The reason the launch was refused before any agent process started.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub fn run_agent(
        &self,
        runner: &AgentRunner,
        sandbox: Option<&dyn AgentSandbox>,
        request: &AgentRun<'_>,
    ) -> Result<Supervised<Result<AgentOutcome, RunError>>, StopReason> {
        self.supervise(|_| runner.run(sandbox, request))
    }
}
