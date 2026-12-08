//! Stopping a supervised run when its task claim loses eligibility or
//! ownership (ADR 0015 D3 and D6, flyingrobots/taskalisk#193).
//!
//! A [`ClaimWatch`] belongs to one acquired task. Before every protected
//! setup step, launch and forge write ([`ClaimWatch::guard`]) it reads the
//! issue, its approval and the expected draft afresh, confirms the exact
//! acquisition at its authority, and checks a conservative deadline kept on
//! the executor's monotonic clock. While the worker runs
//! ([`ClaimWatch::supervise`], [`ClaimWatch::run_agent`]) it repeats that
//! check every [`Policy::poll_interval`], and the runner stops the worker's
//! whole process group as soon as the watch stops.
//!
//! The first failure latches. A stopped watch never admits another effect,
//! even if the issue or the claim later looks healthy again: a worker that
//! recovers goes through admission again (RFC 0007).
//!
//! A forge write admitted before the stop may still land, and the executor
//! lifecycle (flyingrobots/taskalisk#10) must reconcile it before any
//! handoff. [`ClaimWatch::admitted`] only lists, in memory, the kinds of
//! effect this watch admitted. It carries no operation identity and is lost
//! when the process exits, so it is not the durable effect-intent record
//! that ADR 0015 D7 requires.
//!
//! A running check that outlives its read deadline stops the worker at
//! once, but [`ClaimWatch::supervise`] returns only after that check
//! returns, so every [`EligibilitySource`] and [`Acquisition`] must bound
//! its own reads by the deadline it is given.
//!
//! Nothing here acquires, renews or releases a claim. Renewal under the
//! acquisition guard is flyingrobots/taskalisk#246; the lifecycle that owns a
//! watch is flyingrobots/taskalisk#10. Phase-specific scheduling and
//! suspension are flyingrobots/taskalisk#189.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, IssueState};

use crate::claim_authority::{self, AcquisitionId, Authority, Eligibility, Outcome, Subject};
use crate::git_locks_reservations::{GitLocksStore, Reservation, ReservationError};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::runner::{AgentOutcome, AgentRun, AgentRunner, AgentSandbox, RunError};

/// The observation cadence and margins of a watched run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Policy {
    /// How often a running task's eligibility and ownership are read.
    pub poll_interval: Duration,
    /// How long one complete check may take before its evidence counts as
    /// unavailable.
    pub read_deadline: Duration,
    /// How long before the conservative lease deadline the run stops.
    pub stop_margin: Duration,
}

impl Policy {
    /// The ADR 0015 pilot defaults: a 15-second poll, a 5-second read
    /// deadline and a 10-second stop margin.
    pub const ADR_0015: Self = Self {
        poll_interval: Duration::from_secs(15),
        read_deadline: Duration::from_secs(5),
        stop_margin: Duration::from_secs(10),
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
    /// The start phase: the canonical open issue whose body still has the
    /// approved digest (C9).
    #[must_use]
    pub fn start(issue: IssueRef, approved_body_sha256: impl Into<String>) -> Self {
        Self {
            issue,
            approved_body_sha256: approved_body_sha256.into(),
            draft: None,
        }
    }

    /// The resume phase: the start conditions, and the trusted, open,
    /// unparked draft on the approved branch.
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
    /// Where the issue lives now. It differs from the address read when the
    /// issue was transferred.
    pub address: IssueRef,
    /// Open or closed.
    pub state: IssueState,
    /// The current body text. [`check`] compares its [`approval_digest`]
    /// with the approved one.
    pub body: String,
}

/// A fresh read of the expected draft pull request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DraftReading {
    /// The pull request number.
    pub number: u64,
    /// Whether it is open.
    pub open: bool,
    /// Whether the trust rules admit it.
    pub trusted: bool,
    /// Whether it was intentionally parked.
    pub parked: bool,
    /// Its head branch.
    pub branch: String,
}

/// Where eligibility evidence is read.
///
/// An implementation bounds each read by `deadline` and answers `None` when
/// the read fails or cannot finish in time, never a guess. A read that still
/// returns after the deadline counts as unavailable.
pub trait EligibilitySource {
    /// Reads the issue.
    fn issue(&self, issue: &IssueRef, deadline: Instant) -> Option<IssueReading>;

    /// Reads the expected draft.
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
    /// The claim authority's view of this check, for
    /// [`claim_authority::attempt`](crate::claim_authority::attempt).
    #[must_use]
    pub const fn eligibility(self) -> Eligibility {
        match self {
            Self::Eligible => Eligibility::Eligible,
            Self::Ineligible(_) => Eligibility::Ineligible,
            Self::Unavailable(_) => Eligibility::Unavailable,
        }
    }
}

/// The C9 approval digest of a body: the lowercase hex SHA-256 of its text
/// after CRLF and lone CR are turned into LF. It is the digest
/// `execute --dry-run` reports and `--approved-body` takes.
#[must_use]
pub fn approval_digest(body: &str) -> String {
    crate::task_body::approval_digest(body)
}

/// Checks the issue, its approval and the expected draft, all within one
/// read deadline.
#[must_use]
pub fn check(
    expected: &Expected,
    source: &dyn EligibilitySource,
    read_deadline: Duration,
) -> Check {
    use Check::{Eligible, Ineligible as No, Unavailable as Unknown};

    let started = Instant::now();
    let deadline = started.checked_add(read_deadline).unwrap_or(started);
    let late = || Instant::now() > deadline;
    let Some(issue) = source.issue(&expected.issue, deadline) else {
        return Unknown(Unavailable::Issue);
    };
    if late() {
        return Unknown(Unavailable::ReadDeadline);
    }
    if issue.address != expected.issue {
        return No(Ineligible::Transferred);
    }
    if issue.state != IssueState::Open {
        return No(Ineligible::Closed);
    }
    if approval_digest(&issue.body) != expected.approved_body_sha256 {
        return No(Ineligible::ApprovalChanged);
    }
    let Some(draft) = &expected.draft else {
        return Eligible;
    };
    let Some(found) = source.draft(draft, deadline) else {
        return Unknown(Unavailable::Draft);
    };
    if late() {
        return Unknown(Unavailable::ReadDeadline);
    }
    if found.number != draft.number {
        No(Ineligible::DraftReplaced)
    } else if !found.open {
        No(Ineligible::DraftClosed)
    } else if !found.trusted {
        No(Ineligible::DraftUntrusted)
    } else if found.parked {
        No(Ineligible::DraftParked)
    } else if found.branch != draft.branch {
        No(Ineligible::DraftBranchChanged)
    } else {
        Eligible
    }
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
    /// Confirms the exact acquisition against its authority now. Never
    /// answers [`Ownership::Current`] from an earlier observation.
    ///
    /// An implementation must return by `deadline`, the end of the check's
    /// read deadline, answering [`Ownership::Unavailable`] when it cannot
    /// confirm in time. The watch stops the worker at the read deadline
    /// either way, but [`ClaimWatch::supervise`] returns only after the
    /// check in flight returns.
    fn confirm(&mut self, deadline: Instant) -> Ownership;
}

/// An acquisition confirmed through a claim [`Authority`].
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
    /// [`Authority::observe`] takes no deadline, so the authority adapter
    /// must bound its own read; a late answer still counts as unavailable
    /// because the whole check is measured against its read deadline.
    fn confirm(&mut self, _deadline: Instant) -> Ownership {
        let observation = self.authority.observe(&self.subject);
        match claim_authority::confirm_current(&self.subject, &self.acquisition, &observation) {
            Ok(()) => Ownership::Current,
            Err(Outcome::Unavailable) => Ownership::Unavailable,
            Err(_) => Ownership::Lost,
        }
    }
}

/// A same-host Git Locks reservation, confirmed at its store with
/// [`GitLocksStore::confirm_current`], which bounds its own read by the
/// adapter's 5-second operation deadline.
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
    fn confirm(&mut self, _deadline: Instant) -> Ownership {
        match self.store.confirm_current(self.reservation) {
            Ok(()) => Ownership::Current,
            Err(ReservationError::Unavailable) => Ownership::Unavailable,
            Err(_) => Ownership::Lost,
        }
    }
}

/// A confirmed grant or renewal, measured on the executor's monotonic clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Grant {
    requested_at: Instant,
    lease: Duration,
}

impl Grant {
    /// `requested_at` is read before the request was sent, so the authority
    /// cannot have started the lease earlier; `lease` is the confirmed lease
    /// duration.
    #[must_use]
    pub const fn new(requested_at: Instant, lease: Duration) -> Self {
        Self {
            requested_at,
            lease,
        }
    }

    /// The local instant by which the run must stop: the request instant
    /// plus the lease, less the margin. A lease no longer than the margin
    /// leaves no time to run.
    #[must_use]
    pub fn stop_at(&self, margin: Duration) -> Instant {
        self.requested_at
            .checked_add(self.lease.saturating_sub(margin))
            .unwrap_or(self.requested_at)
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

struct State<'a> {
    expected: Expected,
    acquisition: &'a mut (dyn Acquisition + Send),
}

/// The eligibility and ownership watch of one acquired task.
pub struct ClaimWatch<'a> {
    source: &'a (dyn EligibilitySource + Sync),
    policy: Policy,
    /// Serializes checks. Held for the whole of one check.
    state: Mutex<State<'a>>,
    stop: Mutex<Option<StopReason>>,
    stop_at: Mutex<Instant>,
    check_started: Mutex<Option<Instant>>,
    admitted: Mutex<Vec<Effect>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<'a> ClaimWatch<'a> {
    /// Starts watching a task whose acquisition was confirmed as `grant`.
    pub fn new(
        expected: Expected,
        source: &'a (dyn EligibilitySource + Sync),
        acquisition: &'a mut (dyn Acquisition + Send),
        grant: Grant,
        policy: Policy,
    ) -> Self {
        Self {
            source,
            policy,
            state: Mutex::new(State {
                expected,
                acquisition,
            }),
            stop: Mutex::new(None),
            stop_at: Mutex::new(grant.stop_at(policy.stop_margin)),
            check_started: Mutex::new(None),
            admitted: Mutex::new(Vec::new()),
        }
    }

    /// One complete check now: the local deadline, the issue, its approval,
    /// the expected draft and the acquisition, within the read deadline.
    ///
    /// # Errors
    ///
    /// The reason the watch stopped. Once stopped, every later check
    /// returns the first reason.
    pub fn check(&self) -> Result<(), StopReason> {
        self.refuse_if_stopped()?;
        let mut state = lock(&self.state);
        self.refuse_if_stopped()?;
        let started = Instant::now();
        *lock(&self.check_started) = Some(started);
        let checked = self.fresh(&mut state, started);
        *lock(&self.check_started) = None;
        drop(state);
        match checked {
            Ok(()) => self.refuse_if_stopped(),
            Err(reason) => Err(self.stop(reason)),
        }
    }

    /// Checks, then performs the effect. The check happens here, at the
    /// point of use, so an earlier check cannot authorize the effect.
    ///
    /// # Errors
    ///
    /// The reason the watch stopped; the effect did not start.
    pub fn guard<T>(&self, effect: Effect, op: impl FnOnce() -> T) -> Result<T, StopReason> {
        self.check()?;
        lock(&self.admitted).push(effect);
        Ok(op())
    }

    /// Records a confirmed renewal. The local deadline only moves later,
    /// and a stopped watch stays stopped.
    pub fn renewed(&self, grant: Grant) {
        let renewed = grant.stop_at(self.policy.stop_margin);
        let mut stop_at = lock(&self.stop_at);
        if self.stopped().is_none() && renewed > *stop_at {
            *stop_at = renewed;
        }
    }

    /// The canonical issue this watch is for.
    #[must_use]
    pub fn issue(&self) -> IssueRef {
        lock(&self.state).expected.issue.clone()
    }

    /// Records the run's own draft. From now on every check requires it,
    /// as in the resume phase.
    pub fn draft_created(&self, draft: ExpectedDraft) {
        lock(&self.state).expected.draft = Some(draft);
    }

    /// Why the watch stopped, if it has.
    #[must_use]
    pub fn stopped(&self) -> Option<StopReason> {
        *lock(&self.stop)
    }

    /// The kinds of effect admitted so far, in order. An admitted forge
    /// write may still land after a stop; the executor lifecycle
    /// (flyingrobots/taskalisk#10) must reconcile it before handoff. This
    /// in-memory list is not the durable effect-intent record of ADR 0015 D7.
    #[must_use]
    pub fn admitted(&self) -> Vec<Effect> {
        lock(&self.admitted).clone()
    }

    /// Checks before launch, then runs `run` while a background thread
    /// repeats the check every poll interval. `run` receives a cancellation
    /// test that turns true when the watch stops, when the local deadline
    /// passes, or when a running check exceeds its read deadline.
    ///
    /// # Errors
    ///
    /// The reason the launch was refused; `run` was not called.
    pub fn supervise<T>(
        &self,
        run: impl FnOnce(&dyn Fn() -> bool) -> T,
    ) -> Result<Supervised<T>, StopReason> {
        self.check()?;
        lock(&self.admitted).push(Effect::Launch);
        let (wake, sleep) = mpsc::channel::<()>();
        let output = thread::scope(|scope| {
            scope.spawn(move || {
                while sleep.recv_timeout(self.policy.poll_interval)
                    == Err(RecvTimeoutError::Timeout)
                {
                    if self.check().is_err() {
                        break;
                    }
                }
            });
            let output = run(&|| self.cancelled());
            drop(wake);
            output
        });
        Ok(Supervised {
            output,
            stopped: self.stopped(),
        })
    }

    /// Launches the agent under this watch. When the watch stops, the
    /// runner stops the agent's whole process group and the output is an
    /// interrupted run.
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
        self.supervise(|cancelled| runner.run_until(sandbox, request, cancelled))
    }

    fn fresh(&self, state: &mut State<'_>, started: Instant) -> Result<(), StopReason> {
        self.within_deadline()?;
        match check(&state.expected, self.source, self.policy.read_deadline) {
            Check::Eligible => {}
            Check::Ineligible(reason) => return Err(StopReason::Ineligible(reason)),
            Check::Unavailable(reason) => return Err(StopReason::Unavailable(reason)),
        }
        match state
            .acquisition
            .confirm(started + self.policy.read_deadline)
        {
            Ownership::Current => {}
            Ownership::Lost => return Err(StopReason::AcquisitionLost),
            Ownership::Unavailable => {
                return Err(StopReason::Unavailable(Unavailable::Acquisition));
            }
        }
        if started.elapsed() > self.policy.read_deadline {
            return Err(StopReason::Unavailable(Unavailable::ReadDeadline));
        }
        // A process paused during the reads must not act past its deadline.
        self.within_deadline()
    }

    fn within_deadline(&self) -> Result<(), StopReason> {
        if Instant::now() < *lock(&self.stop_at) {
            Ok(())
        } else {
            Err(StopReason::DeadlinePassed)
        }
    }

    fn refuse_if_stopped(&self) -> Result<(), StopReason> {
        self.stopped().map_or(Ok(()), Err)
    }

    fn stop(&self, reason: StopReason) -> StopReason {
        *lock(&self.stop).get_or_insert(reason)
    }

    fn cancelled(&self) -> bool {
        if self.stopped().is_some() {
            return true;
        }
        if self.within_deadline().is_err() {
            self.stop(StopReason::DeadlinePassed);
            return true;
        }
        let hung = lock(&self.check_started)
            .is_some_and(|started| started.elapsed() > self.policy.read_deadline);
        if hung {
            self.stop(StopReason::Unavailable(Unavailable::ReadDeadline));
        }
        hung
    }
}

#[cfg(test)]
mod tests {
    use super::GitLocksAcquisition;

    const fn watchable<T: Send>() {}

    #[test]
    fn a_git_locks_acquisition_can_be_watched_from_the_poll_thread() {
        watchable::<GitLocksAcquisition<'static>>();
    }
}
