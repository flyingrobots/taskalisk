//! The task lifecycle: from a selected task to a pull request that is ready
//! for review (flyingrobots/taskalisk#10).
//!
//! [`start`] takes one task through these steps, in order, and stops at the
//! first that fails:
//!
//! 1. **Admission.** The task must be a candidate of the current dispatch
//!    selection, and a fresh read must show the canonical issue open, at
//!    the same address, with the approved body digest (C9). A task that
//!    fails here is refused before any lease attempt.
//! 2. **Lease.** The task's lease ([`task_lease::key`]) and its declared
//!    holds and meters are taken in one reservation ([`TaskLease`],
//!    flyingrobots/taskalisk#192). Eligibility is read again at once; if it
//!    changed or cannot be confirmed, only this acquisition is released and
//!    nothing else happens.
//! 3. **Setup.** The trusted publisher (flyingrobots/taskalisk#194) takes
//!    the acquisition as the task's holder, and a [`ClaimWatch`] guards every
//!    later effect. The task's own checkout is created, and the production
//!    sandbox is verified against it before anything is published. A failed
//!    verification releases the acquisition and makes no GitHub write.
//! 4. **Start.** An empty first commit, made with hooks running, carries the
//!    C10 Stage 1 trailers `Issue:` and `Body-SHA256:` ([`provenance`]). It
//!    is pushed, and a draft pull request whose body says
//!    `Closes owner/repo#N` and mirrors the trailers is opened. Both writes
//!    go through the publisher.
//! 5. **Work.** The prompt ([`prompt`]) is built from the issue body, the
//!    closed blockers and their merged pull requests, trusted comments, the
//!    repository's agent instructions read from `main` (C11), the branch
//!    state and the latest CI result. Every string from GitHub is a
//!    delimited data block (C7). The agent runs in the sandbox under the
//!    watch while the lease is renewed.
//! 6. **Publish.** New commits are pushed and a status comment names the
//!    pushed commit's SHA, and nothing else (C14).
//! 7. **Ready.** The pull request is marked ready only when the agent
//!    reported its acceptance criteria met (exit status 0) and CI on the
//!    pushed head is green. Red, pending or unreadable CI leaves it a draft.
//! 8. **Handoff.** Every write whose reply was lost is reconciled. The
//!    acquisition is released only when none is pending; otherwise the task
//!    stays held for reconciliation (ADR 0015 D3 and D7).
//!
//! Task state is the pull request's state, never a label: a draft is `wip`,
//! a pull request marked ready is `in-review`.

pub mod git_locks;
pub mod prompt;
pub mod provenance;
pub mod workspace;

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, MeterClaim, Repo};

use crate::claim_authority::{AcquisitionId, AttemptId, OperationId};
use crate::claim_watch::{
    self, Acquisition, Check, ClaimWatch, EligibilitySource, Expected, ExpectedDraft, Grant,
    Ineligible, Ownership, Policy, StopReason, approval_digest,
};
use crate::publisher::{
    Forge, ProtectedRequest, Publication, PublicationKind, Published, Publisher, PublisherError,
};
use crate::runner::{AgentOutcome, AgentRun, AgentRunner, AgentSandbox, AgentTarget};
use crate::task_lease;

/// One task of the current dispatch selection, as preflight selected it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    /// The canonical task.
    pub issue: IssueRef,
    /// The approved C9 digest of its body.
    pub body_sha256: String,
    /// Its `.blocked_by` prerequisites, all closed when it was selected.
    pub blocked_by: Vec<IssueRef>,
    /// Its declared `.holds`.
    pub holds: BTreeSet<String>,
    /// Its declared `.meters`.
    pub meters: Vec<MeterClaim>,
}

/// One lease request: the canonical key and everything it holds.
pub struct LeaseRequest<'a> {
    /// The canonical task.
    pub task: &'a IssueRef,
    /// The task's lease key, from [`task_lease::key`].
    pub key: &'a str,
    /// The attempt this acquisition belongs to.
    pub attempt: AttemptId,
    /// The declared holds.
    pub holds: &'a BTreeSet<String>,
    /// The declared meters.
    pub meters: &'a [MeterClaim],
}

/// A confirmed acquisition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeaseGrant {
    /// The acquisition's public identity.
    pub acquisition: AcquisitionId,
    /// The confirmed lease on the executor's monotonic clock.
    pub grant: Grant,
}

/// Why a lease operation did not succeed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeaseError {
    /// Another holder has the task or one of its resources.
    Contended,
    /// The store or its client is unavailable, or the request cannot be
    /// represented. Nothing was granted.
    Unavailable,
    /// The outcome is not proven. The adapter keeps what it needs to settle
    /// it; the task is held until recovery settles it.
    Unconfirmed,
    /// The lease is not held, or renewal is not possible for it.
    NotHeld,
}

/// The task lease authority: one reservation of the task key and its resources.
///
/// Implementations serialize their own state, because the watch confirms
/// ownership from its poll thread while the lifecycle renews.
pub trait TaskLease: Sync {
    /// Takes the lease and the resources in one reservation.
    ///
    /// # Errors
    ///
    /// The refusal or the unproven outcome.
    fn acquire(&self, request: &LeaseRequest<'_>) -> Result<LeaseGrant, LeaseError>;

    /// Confirms the held acquisition at its authority now, by `deadline`.
    fn confirm(&self, deadline: Instant) -> Ownership;

    /// Renews the held acquisition.
    ///
    /// # Errors
    ///
    /// Why the lease was not renewed; the watch's deadline then stands.
    fn renew(&self) -> Result<Grant, LeaseError>;

    /// Releases exactly the held acquisition.
    ///
    /// # Errors
    ///
    /// The release was not confirmed; the lease stays with recovery.
    fn release(&self) -> Result<(), LeaseError>;
}

/// The head pull request of a task branch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PullRequestReading {
    /// Its number.
    pub number: u64,
    /// Whether it is a draft.
    pub draft: bool,
}

/// The latest CI result of a commit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CiState {
    /// Every check passed.
    Green,
    /// A check failed.
    Red,
    /// A check has not finished, or none has started.
    Pending,
    /// The result could not be read.
    Unavailable,
}

/// A merged pull request that closed a blocker.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MergedPullRequest {
    /// Where it lives.
    pub repository: Repo,
    /// Its number.
    pub number: u64,
    /// Its description.
    pub body: String,
}

/// A fresh read of one prerequisite.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockerReading {
    /// Whether it is closed.
    pub closed: bool,
    /// Its body.
    pub body: String,
    /// The merged pull requests that closed it.
    pub merged: Vec<MergedPullRequest>,
}

/// One comment on the task's issue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommentReading {
    /// Its author's login.
    pub author: String,
    /// Its text.
    pub body: String,
}

/// The reads the lifecycle makes besides eligibility. Titles are never
/// read (C1, C7). Each read answers `None` when it fails.
pub trait TaskReads: Sync {
    /// The open pull request whose head is `branch` in the task's repository.
    fn pull_request(&self, task: &IssueRef, branch: &str) -> Option<PullRequestReading>;

    /// One prerequisite.
    fn blocker(&self, issue: &IssueRef) -> Option<BlockerReading>;

    /// The comments on the task's issue.
    fn comments(&self, task: &IssueRef) -> Option<Vec<CommentReading>>;

    /// The latest CI result of `head` in the task's repository.
    fn ci(&self, task: &IssueRef, head: &str) -> CiState;
}

/// A repository instruction file read from `main`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstructionFile {
    /// Its path in the repository, such as `AGENTS.md`.
    pub name: String,
    /// Its text on `main`.
    pub text: String,
}

/// The task's own checkout.
pub trait Workspace: Sync {
    /// Creates the task's checkout of `main` on the new branch `branch`.
    ///
    /// # Errors
    ///
    /// The checkout could not be created.
    fn create(&self, task: &IssueRef, branch: &str) -> io::Result<PathBuf>;

    /// `CLAUDE.md` and `AGENTS.md` as they are on `main`, never on the task
    /// branch (C11). A file `main` does not have is left out.
    ///
    /// # Errors
    ///
    /// A file could not be read.
    fn instructions(&self, checkout: &Path) -> io::Result<Vec<InstructionFile>>;

    /// Makes an empty commit with `message`. Hooks run.
    ///
    /// # Errors
    ///
    /// The commit was not made.
    fn commit_empty(&self, checkout: &Path, message: &str) -> io::Result<String>;

    /// The checkout's head commit.
    ///
    /// # Errors
    ///
    /// The head could not be read.
    fn head(&self, checkout: &Path) -> io::Result<String>;
}

/// Everything the lifecycle uses, owned by the host executor.
pub struct Executor<'a, F> {
    /// The trusted publisher of the scope.
    pub publisher: &'a Publisher<F>,
    /// Where eligibility is read.
    pub source: &'a (dyn EligibilitySource + Sync),
    /// The other reads.
    pub reads: &'a dyn TaskReads,
    /// The lease authority.
    pub lease: &'a dyn TaskLease,
    /// The checkout manager.
    pub workspace: &'a dyn Workspace,
    /// The agent runner.
    pub runner: &'a AgentRunner,
    /// The production sandbox.
    pub sandbox: Option<&'a dyn AgentSandbox>,
    /// Repositories in the verified planning closure.
    pub repositories: &'a BTreeSet<Repo>,
    /// Comment authors whose comments may enter the prompt, as data.
    pub trusted: &'a BTreeSet<String>,
    /// The watch's cadence and margins.
    pub policy: Policy,
    /// How often the lease is renewed while the agent runs.
    pub renew_every: Duration,
}

/// Why admission refused the task. Nothing was attempted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// The task is not in the current dispatch selection.
    NotSelected,
    /// The issue is closed.
    Closed,
    /// The issue answers at another address.
    Transferred,
    /// The body no longer has the approved digest.
    ApprovalChanged,
    /// The issue could not be read in time.
    Unavailable,
}

/// Why a task stopped after its lease was taken.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    /// Eligibility changed, or could not be confirmed, right after the lease.
    Ineligible(Refusal),
    /// The watch refused an effect.
    Watch(StopReason),
    /// The publisher refused an effect.
    Publisher(PublisherError),
    /// The checkout could not be created or read.
    Workspace,
    /// The sandbox could not be verified against the checkout.
    Sandbox,
    /// The forge established that a write did not land.
    NotApplied(PublicationKind),
    /// A write's reply was lost.
    Unconfirmed(PublicationKind),
    /// The draft pull request could not be found after it was opened.
    DraftMissing,
    /// A read the prompt needs failed.
    Unreadable,
}

/// What happened to the acquisition at the end.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Release {
    /// The acquisition was released.
    Released,
    /// A write is still pending; the task stays held for reconciliation.
    HeldForReconciliation,
    /// The release was not confirmed; recovery owns it.
    Unconfirmed,
}

/// Why a task failed to reach the end of its run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Failure {
    /// Admission refused it before any lease attempt.
    Refused(Refusal),
    /// The lease was not taken.
    Lease(LeaseError),
    /// It stopped after the lease was taken.
    Stopped {
        /// Why.
        stop: Stop,
        /// What happened to the acquisition.
        release: Release,
        /// The draft pull request, if one was opened.
        pull_request: Option<u64>,
    },
}

/// The task's state, read from its pull request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskState {
    /// An open draft.
    Wip,
    /// Marked ready for review.
    InReview,
}

/// Why the pull request stayed a draft.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DraftReason {
    /// The agent did not report its acceptance criteria met.
    AgentUnfinished,
    /// CI on the pushed head failed.
    CiRed,
    /// CI on the pushed head has not finished.
    CiPending,
    /// CI on the pushed head could not be read.
    CiUnavailable,
}

/// A task that reached the end of its run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    /// The canonical task.
    pub task: IssueRef,
    /// The task branch.
    pub branch: String,
    /// The task's checkout.
    pub checkout: PathBuf,
    /// The draft pull request.
    pub pull_request: u64,
    /// The empty first commit.
    pub first_commit: String,
    /// The last pushed commit.
    pub head: String,
    /// The task's state at the end.
    pub state: TaskState,
    /// Why it is still a draft, if it is.
    pub draft: Option<DraftReason>,
    /// What happened to the acquisition.
    pub release: Release,
}

/// The task branch the executor creates for `task`.
#[must_use]
pub fn branch(task: &IssueRef) -> String {
    format!("task/{}", task.number())
}

/// Takes `task` from lease to a pull request ready for review.
///
/// # Errors
///
/// The [`Failure`]: a refusal before any lease attempt, a lease that was not
/// taken, or a stop after the lease.
pub fn start<F: Forge>(
    executor: &Executor<'_, F>,
    selection: &[Candidate],
    task: &IssueRef,
    attempt: AttemptId,
) -> Result<Report, Failure> {
    let candidate = selection
        .iter()
        .find(|candidate| candidate.issue == *task)
        .ok_or(Failure::Refused(Refusal::NotSelected))?;
    let expected = Expected::start(task.clone(), candidate.body_sha256.clone());
    eligible(&expected, executor).map_err(Failure::Refused)?;

    let key = task_lease::key(task);
    let lease = executor
        .lease
        .acquire(&LeaseRequest {
            task,
            key: &key,
            attempt,
            holds: &candidate.holds,
            meters: &candidate.meters,
        })
        .map_err(Failure::Lease)?;
    let stopped = |stop, release| Failure::Stopped {
        stop,
        release,
        pull_request: None,
    };
    if let Err(refusal) = eligible(&expected, executor) {
        return Err(stopped(
            Stop::Ineligible(refusal),
            release_lease(executor.lease),
        ));
    }
    if let Err(error) = executor
        .publisher
        .transfer(task, None, lease.acquisition.clone())
    {
        return Err(stopped(
            Stop::Publisher(error),
            release_lease(executor.lease),
        ));
    }

    let protected = ProtectedRequest {
        task: task.clone(),
        acquisition: lease.acquisition,
    };
    let mut pull_request = None;
    let outcome = {
        let mut watched = Watched(executor.lease);
        let watch = ClaimWatch::new(
            expected,
            executor.source,
            &mut watched,
            lease.grant,
            executor.policy,
        );
        let mut run = Run {
            executor,
            candidate,
            protected: &protected,
            watch: &watch,
            operations: Operations::new(attempt),
            pull_request: &mut pull_request,
        };
        renewing(executor.lease, &watch, executor.renew_every, || run.run())
    };
    let release = hand_off(executor, &protected);
    match outcome {
        Ok(report) => Ok(Report { release, ..report }),
        Err(stop) => Err(Failure::Stopped {
            stop,
            release,
            pull_request,
        }),
    }
}

/// Admission's fresh read: the canonical issue, open, with the approved
/// body digest, within one read deadline.
fn eligible<F>(expected: &Expected, executor: &Executor<'_, F>) -> Result<(), Refusal> {
    match claim_watch::check(expected, executor.source, executor.policy.read_deadline) {
        Check::Eligible => Ok(()),
        Check::Ineligible(Ineligible::Closed) => Err(Refusal::Closed),
        Check::Ineligible(Ineligible::Transferred) => Err(Refusal::Transferred),
        Check::Ineligible(Ineligible::ApprovalChanged) => Err(Refusal::ApprovalChanged),
        Check::Ineligible(_) | Check::Unavailable(_) => Err(Refusal::Unavailable),
    }
}

fn release_lease(lease: &dyn TaskLease) -> Release {
    match lease.release() {
        Ok(()) => Release::Released,
        Err(_) => Release::Unconfirmed,
    }
}

/// Reconciles every pending write, then releases the publisher's holder and
/// the lease, in that order. A write that may still land keeps both.
fn hand_off<F: Forge>(executor: &Executor<'_, F>, protected: &ProtectedRequest) -> Release {
    match executor.publisher.reconcile(&protected.task) {
        Ok(reconciled) if reconciled.remaining == 0 => {}
        Ok(_) => return Release::HeldForReconciliation,
        Err(_) => return Release::Unconfirmed,
    }
    match executor
        .publisher
        .release(&protected.task, &protected.acquisition)
    {
        Ok(()) => release_lease(executor.lease),
        Err(PublisherError::ReconciliationRequired) => Release::HeldForReconciliation,
        Err(_) => Release::Unconfirmed,
    }
}

/// Renews the lease now and then every `every` while `work` runs, and
/// moves the watch's deadline with each confirmed renewal. A failed renewal
/// leaves the deadline where it was, so the watch stops the run in time.
fn renewing<T>(
    lease: &dyn TaskLease,
    watch: &ClaimWatch<'_>,
    every: Duration,
    work: impl FnOnce() -> T,
) -> T {
    let (wake, sleep) = mpsc::channel::<()>();
    thread::scope(|scope| {
        scope.spawn(move || {
            loop {
                if watch.stopped().is_some() {
                    break;
                }
                if let Ok(grant) = lease.renew() {
                    watch.renewed(grant);
                }
                if sleep.recv_timeout(every) != Err(RecvTimeoutError::Timeout) {
                    break;
                }
            }
        });
        let output = work();
        drop(wake);
        output
    })
}

/// Distinct operation IDs for this attempt's writes.
struct Operations {
    attempt: AttemptId,
    next: u32,
}

impl Operations {
    const fn new(attempt: AttemptId) -> Self {
        Self { attempt, next: 0 }
    }

    fn next(&mut self) -> OperationId {
        use sha2::{Digest, Sha256};

        self.next += 1;
        let mut digest = Sha256::new();
        digest.update(b"taskalisk-lifecycle-operation/1\0");
        digest.update(self.attempt.as_bytes());
        digest.update(self.next.to_be_bytes());
        let digest = digest.finalize();
        let mut bytes = [0; 16];
        bytes.copy_from_slice(&digest[..16]);
        OperationId::from_bytes(bytes)
    }
}

/// One admitted run, from setup to the ready check.
struct Run<'r, 'a, F> {
    executor: &'r Executor<'a, F>,
    candidate: &'r Candidate,
    protected: &'r ProtectedRequest,
    watch: &'r ClaimWatch<'r>,
    operations: Operations,
    pull_request: &'r mut Option<u64>,
}

const fn refused(error: PublisherError) -> Stop {
    match error {
        PublisherError::Stopped(reason) => Stop::Watch(reason),
        error => Stop::Publisher(error),
    }
}

impl<F: Forge> Run<'_, '_, F> {
    fn run(&mut self) -> Result<Report, Stop> {
        let executor = self.executor;
        let task = &self.candidate.issue;
        let branch = branch(task);

        let checkout = executor
            .publisher
            .setup(self.protected, self.watch, || {
                executor.workspace.create(task, &branch)
            })
            .map_err(refused)?
            .map_err(|_| Stop::Workspace)?;
        let target = AgentTarget {
            issue: task,
            worktree: &checkout,
            repositories: executor.repositories,
        };
        AgentRunner::verify_sandbox(executor.sandbox, &target).map_err(|_| Stop::Sandbox)?;

        let message = provenance::first_commit_message(task, &self.candidate.body_sha256);
        let first = executor
            .publisher
            .setup(self.protected, self.watch, || {
                executor.workspace.commit_empty(&checkout, &message)
            })
            .map_err(refused)?
            .map_err(|_| Stop::Workspace)?;
        self.publish(PublicationKind::Push, &branch, &first)?;
        let body = provenance::pull_request_body(task, &self.candidate.body_sha256);
        self.publish(PublicationKind::DraftPullRequest, &branch, &body)?;
        let pull = executor
            .reads
            .pull_request(task, &branch)
            .filter(|pull| pull.draft)
            .ok_or(Stop::DraftMissing)?;
        *self.pull_request = Some(pull.number);
        self.watch.draft_created(ExpectedDraft {
            number: pull.number,
            branch: branch.clone(),
        });

        let prompt = self.prompt(&checkout, &branch, &first)?;
        let request = AgentRun {
            target,
            prompt: &prompt,
        };
        let supervised = executor
            .publisher
            .launch(self.protected, self.watch, |cancelled| {
                executor
                    .runner
                    .run_until(executor.sandbox, &request, cancelled)
            })
            .map_err(refused)?;
        if let Some(reason) = supervised.stopped {
            return Err(Stop::Watch(reason));
        }
        let finished =
            matches!(supervised.output, Ok(AgentOutcome::Exited(status)) if status.success());

        let head = executor
            .workspace
            .head(&checkout)
            .map_err(|_| Stop::Workspace)?;
        let pull_target = format!("{}#{}", Repo::of(task), pull.number);
        if head != first {
            self.publish(PublicationKind::Push, &branch, &head)?;
            self.publish(
                PublicationKind::Comment,
                &pull_target,
                &format!("Pushed {head}."),
            )?;
        }
        let draft = if finished {
            match executor.reads.ci(task, &head) {
                CiState::Green => None,
                CiState::Red => Some(DraftReason::CiRed),
                CiState::Pending => Some(DraftReason::CiPending),
                CiState::Unavailable => Some(DraftReason::CiUnavailable),
            }
        } else {
            Some(DraftReason::AgentUnfinished)
        };
        if draft.is_none() {
            self.publish(
                PublicationKind::PullRequestUpdate,
                &pull_target,
                &format!("ready-for-review {head}"),
            )?;
        }
        Ok(Report {
            task: task.clone(),
            branch,
            checkout,
            pull_request: pull.number,
            first_commit: first,
            head,
            state: if draft.is_none() {
                TaskState::InReview
            } else {
                TaskState::Wip
            },
            draft,
            release: Release::Released,
        })
    }

    fn publish(&mut self, kind: PublicationKind, target: &str, content: &str) -> Result<(), Stop> {
        let publication = Publication {
            operation: self.operations.next(),
            kind,
            target: target.to_owned(),
            content: content.to_owned(),
        };
        match self
            .executor
            .publisher
            .publish(self.protected, self.watch, &publication)
            .map_err(refused)?
        {
            Published::Applied { .. } => Ok(()),
            Published::NotApplied => Err(Stop::NotApplied(kind)),
            Published::Unconfirmed => Err(Stop::Unconfirmed(kind)),
        }
    }

    /// The start prompt, from fresh reads. The body read here must still
    /// have the approved digest.
    fn prompt(&self, checkout: &Path, branch: &str, head: &str) -> Result<String, Stop> {
        let executor = self.executor;
        let task = &self.candidate.issue;
        let deadline = Instant::now()
            .checked_add(executor.policy.read_deadline)
            .unwrap_or_else(Instant::now);
        let issue = executor
            .source
            .issue(task, deadline)
            .ok_or(Stop::Unreadable)?;
        if approval_digest(&issue.body) != self.candidate.body_sha256 {
            return Err(Stop::Ineligible(Refusal::ApprovalChanged));
        }
        let blockers = self
            .candidate
            .blocked_by
            .iter()
            .map(|blocker| {
                executor
                    .reads
                    .blocker(blocker)
                    .map(|read| (blocker.clone(), read))
                    .ok_or(Stop::Unreadable)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let comments = executor.reads.comments(task).ok_or(Stop::Unreadable)?;
        let instructions = executor
            .workspace
            .instructions(checkout)
            .map_err(|_| Stop::Workspace)?;
        Ok(prompt::start(&prompt::StartInputs {
            task,
            body: &issue.body,
            blockers: &blockers,
            comments: &comments,
            trusted: executor.trusted,
            instructions: &instructions,
            branch,
            head,
            ci: executor.reads.ci(task, head),
        }))
    }
}

/// The watch's view of the lifecycle's lease.
struct Watched<'a>(&'a dyn TaskLease);

impl Acquisition for Watched<'_> {
    fn confirm(&mut self, deadline: Instant) -> Ownership {
        self.0.confirm(deadline)
    }
}
