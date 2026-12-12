//! A claimed task stops when it loses eligibility or ownership
//! (flyingrobots/taskalisk#193, ADR 0015 D3 and D6).
//!
//! The issue source and the claim authority are scripted, so each test can
//! change the issue or the acquisition at a chosen moment. The process tests
//! launch real process groups through the agent runner.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, IssueState, Repo};
use taskalisk::claim_authority::{
    AcquisitionId, Authority, Eligibility, Lease, MutationReply, Observation, ScopeId, StoreId,
    StoreRevision, Subject, Transition,
};
use taskalisk::claim_watch::{
    Acquisition, AuthorityAcquisition, Check, ClaimWatch, DraftReading, Effect, EligibilitySource,
    Expected, ExpectedDraft, Grant, Ineligible, IssueReading, Ownership, Policy, StopReason,
    Unavailable, check,
};
use taskalisk::runner::{
    AgentRun, AgentRunner, AgentSandbox, AgentSettings, AgentTarget, OperatorSettings, RunError,
    SandboxCommand, SandboxOperation,
};

/// The approved issue body, and the SHA-256 of its text (C9).
const BODY: &str = "## Outcome\n\nThe executor stops a task.\n";
const APPROVED: &str = "2fa062c6089711df0c10cbc2849f5816b4819255cac5982e8d8b85aa6aa0178d";
/// The same body as a CRLF editor saves it: still the approved body.
const CRLF_BODY: &str = "## Outcome\r\n\r\nThe executor stops a task.\r\n";
const EDITED: &str = "## Outcome\n\nThe executor stops a task, and more.\n";

/// Short test cadence. The ADR values are checked separately.
const POLICY: Policy = Policy {
    poll_interval: Duration::from_millis(50),
    read_deadline: Duration::from_millis(500),
    stop_margin: Duration::from_millis(100),
};

/// How long a stopped worker may take to disappear in these tests.
const STOP_BOUND: Duration = Duration::from_secs(5);

fn issue() -> IssueRef {
    IssueRef::parse("flyingrobots/taskalisk#193").expect("canonical issue")
}

fn draft() -> ExpectedDraft {
    ExpectedDraft {
        number: 405,
        branch: "task/193-claim-eligibility-stop".to_owned(),
    }
}

fn open_issue() -> IssueReading {
    IssueReading {
        address: issue(),
        state: IssueState::Open,
        body: BODY.to_owned(),
    }
}

fn trusted_draft() -> DraftReading {
    DraftReading {
        number: 405,
        open: true,
        trusted: true,
        parked: false,
        branch: "task/193-claim-eligibility-stop".to_owned(),
    }
}

/// An issue source whose answers a test changes while a run is watched.
struct ScriptedIssue {
    issue: Mutex<Option<IssueReading>>,
    draft: Mutex<Option<DraftReading>>,
    delay: Mutex<Duration>,
    reads: AtomicUsize,
}

impl ScriptedIssue {
    fn new() -> Self {
        Self {
            issue: Mutex::new(Some(open_issue())),
            draft: Mutex::new(Some(trusted_draft())),
            delay: Mutex::new(Duration::ZERO),
            reads: AtomicUsize::new(0),
        }
    }

    fn set_issue(&self, reading: Option<IssueReading>) {
        *self.issue.lock().expect("scripted issue") = reading;
    }

    fn set_draft(&self, reading: Option<DraftReading>) {
        *self.draft.lock().expect("scripted draft") = reading;
    }

    fn close(&self) {
        self.set_issue(Some(IssueReading {
            state: IssueState::Closed,
            ..open_issue()
        }));
    }

    fn edit_body(&self) {
        self.set_issue(Some(IssueReading {
            body: EDITED.to_owned(),
            ..open_issue()
        }));
    }

    fn transfer(&self) {
        self.set_issue(Some(IssueReading {
            address: IssueRef::parse("flyingrobots/elsewhere#7").expect("new address"),
            ..open_issue()
        }));
    }

    fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

impl EligibilitySource for ScriptedIssue {
    fn issue(&self, _issue: &IssueRef, _deadline: Instant) -> Option<IssueReading> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let delay = *self.delay.lock().expect("scripted delay");
        thread::sleep(delay);
        self.issue.lock().expect("scripted issue").clone()
    }

    fn draft(&self, _draft: &ExpectedDraft, _deadline: Instant) -> Option<DraftReading> {
        self.draft.lock().expect("scripted draft").clone()
    }
}

/// An acquisition whose ownership a test changes while a run is watched.
#[derive(Clone)]
struct ScriptedAcquisition(Arc<Mutex<Ownership>>);

impl ScriptedAcquisition {
    fn current() -> Self {
        Self(Arc::new(Mutex::new(Ownership::Current)))
    }

    fn set(&self, ownership: Ownership) {
        *self.0.lock().expect("scripted ownership") = ownership;
    }
}

impl Acquisition for ScriptedAcquisition {
    fn confirm(&mut self, _deadline: Instant) -> Ownership {
        *self.0.lock().expect("scripted ownership")
    }
}

fn long_grant() -> Grant {
    Grant::new(Instant::now(), Duration::from_secs(60))
}

/// A confirmation deadline no fixture reaches.
fn far() -> Instant {
    Instant::now() + Duration::from_secs(60)
}

// Fixtures: start and resume phases, closed or transferred issues, and an
// approval mismatch.

#[test]
fn the_adr_0015_policy_polls_every_15_seconds_with_a_5_second_read_deadline() {
    assert_eq!(
        Policy::ADR_0015,
        Policy {
            poll_interval: Duration::from_secs(15),
            read_deadline: Duration::from_secs(5),
            stop_margin: Duration::from_secs(10),
        }
    );
    assert_eq!(Policy::default(), Policy::ADR_0015);
}

#[test]
fn a_valid_start_phase_is_eligible() {
    let source = ScriptedIssue::new();
    source.set_draft(None);
    let expected = Expected::start(issue(), APPROVED);
    assert_eq!(
        check(&expected, &source, POLICY.read_deadline),
        Check::Eligible
    );
    assert_eq!(Check::Eligible.eligibility(), Eligibility::Eligible);
}

#[test]
fn a_valid_resume_phase_is_eligible() {
    let source = ScriptedIssue::new();
    let expected = Expected::resume(issue(), APPROVED, draft());
    assert_eq!(
        check(&expected, &source, POLICY.read_deadline),
        Check::Eligible
    );
}

fn both_phases() -> [Expected; 2] {
    [
        Expected::start(issue(), APPROVED),
        Expected::resume(issue(), APPROVED, draft()),
    ]
}

#[test]
fn a_closed_issue_is_ineligible_in_start_and_resume() {
    for expected in both_phases() {
        let source = ScriptedIssue::new();
        source.close();
        let checked = check(&expected, &source, POLICY.read_deadline);
        assert_eq!(
            checked,
            Check::Ineligible(Ineligible::Closed),
            "{expected:?}"
        );
        assert_eq!(checked.eligibility(), Eligibility::Ineligible);
    }
}

#[test]
fn a_transferred_issue_is_ineligible_in_start_and_resume() {
    for expected in both_phases() {
        let source = ScriptedIssue::new();
        source.transfer();
        assert_eq!(
            check(&expected, &source, POLICY.read_deadline),
            Check::Ineligible(Ineligible::Transferred),
            "{expected:?}"
        );
    }
}

#[test]
fn an_approval_mismatch_is_ineligible_in_start_and_resume() {
    for expected in both_phases() {
        let source = ScriptedIssue::new();
        source.edit_body();
        assert_eq!(
            check(&expected, &source, POLICY.read_deadline),
            Check::Ineligible(Ineligible::ApprovalChanged),
            "{expected:?}"
        );
    }
}

#[test]
fn a_body_saved_with_other_line_endings_still_matches_its_approved_digest() {
    // C9 hashes the body after turning CRLF and lone CR into LF, as
    // `execute --dry-run` does when it reports the digest to approve.
    let old_mac = BODY.replace('\n', "\r");
    for body in [CRLF_BODY, old_mac.as_str()] {
        for expected in both_phases() {
            let source = ScriptedIssue::new();
            source.set_issue(Some(IssueReading {
                body: body.to_owned(),
                ..open_issue()
            }));
            assert_eq!(
                check(&expected, &source, POLICY.read_deadline),
                Check::Eligible,
                "{body:?} {expected:?}"
            );
        }
    }
}

#[test]
fn a_resume_phase_refuses_a_draft_that_is_no_longer_the_trusted_open_one() {
    let cases = [
        (
            DraftReading {
                number: 406,
                ..trusted_draft()
            },
            Ineligible::DraftReplaced,
        ),
        (
            DraftReading {
                open: false,
                ..trusted_draft()
            },
            Ineligible::DraftClosed,
        ),
        (
            DraftReading {
                trusted: false,
                ..trusted_draft()
            },
            Ineligible::DraftUntrusted,
        ),
        (
            DraftReading {
                parked: true,
                ..trusted_draft()
            },
            Ineligible::DraftParked,
        ),
        (
            DraftReading {
                branch: "task/193-elsewhere".to_owned(),
                ..trusted_draft()
            },
            Ineligible::DraftBranchChanged,
        ),
    ];
    for (reading, reason) in cases {
        let source = ScriptedIssue::new();
        source.set_draft(Some(reading));
        assert_eq!(
            check(
                &Expected::resume(issue(), APPROVED, draft()),
                &source,
                POLICY.read_deadline
            ),
            Check::Ineligible(reason)
        );
    }
}

#[test]
fn an_unreadable_issue_or_draft_is_unavailable() {
    let source = ScriptedIssue::new();
    source.set_issue(None);
    let checked = check(
        &Expected::start(issue(), APPROVED),
        &source,
        POLICY.read_deadline,
    );
    assert_eq!(checked, Check::Unavailable(Unavailable::Issue));
    assert_eq!(checked.eligibility(), Eligibility::Unavailable);

    let source = ScriptedIssue::new();
    source.set_draft(None);
    assert_eq!(
        check(
            &Expected::resume(issue(), APPROVED, draft()),
            &source,
            POLICY.read_deadline
        ),
        Check::Unavailable(Unavailable::Draft)
    );
}

#[test]
fn a_read_that_finishes_after_its_deadline_is_unavailable() {
    let source = ScriptedIssue::new();
    *source.delay.lock().expect("scripted delay") = Duration::from_millis(200);
    assert_eq!(
        check(
            &Expected::start(issue(), APPROVED),
            &source,
            Duration::from_millis(50)
        ),
        Check::Unavailable(Unavailable::ReadDeadline)
    );
}

#[test]
fn once_its_draft_exists_the_start_phase_requires_that_draft() {
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        long_grant(),
        POLICY,
    );
    source.set_draft(None);
    assert_eq!(watch.check(), Ok(()), "no draft is expected yet");
    watch.draft_created(draft());
    assert_eq!(
        watch.check(),
        Err(StopReason::Unavailable(Unavailable::Draft)),
        "the run's own draft is now part of eligibility"
    );
}

// No new worktree, launch or publication starts after loss or
// unavailability. A paused setup process is refused when it resumes after
// losing the claim.

const EFFECTS: [Effect; 3] = [Effect::Setup, Effect::Launch, Effect::ForgeWrite];

#[test]
fn no_worktree_launch_or_forge_write_starts_after_the_claim_is_lost() {
    for effect in EFFECTS {
        let source = ScriptedIssue::new();
        let mut acquisition = ScriptedAcquisition::current();
        let control = acquisition.clone();
        let watch = ClaimWatch::new(
            Expected::start(issue(), APPROVED),
            &source,
            &mut acquisition,
            long_grant(),
            POLICY,
        );
        control.set(Ownership::Lost);
        let started = Mutex::new(false);
        let refused = watch.guard(effect, || *started.lock().expect("effect flag") = true);
        assert_eq!(refused, Err(StopReason::AcquisitionLost), "{effect:?}");
        assert!(!*started.lock().expect("effect flag"), "{effect:?} started");
        assert_eq!(watch.admitted(), [] as [Effect; 0]);
    }
}

#[test]
fn no_worktree_launch_or_forge_write_starts_when_evidence_is_unavailable() {
    type Break = fn(&ScriptedIssue, &ScriptedAcquisition);
    let cases: [(Break, StopReason); 4] = [
        (
            |source, _| source.set_issue(None),
            StopReason::Unavailable(Unavailable::Issue),
        ),
        (
            |source, _| *source.delay.lock().expect("scripted delay") = Duration::from_secs(1),
            StopReason::Unavailable(Unavailable::ReadDeadline),
        ),
        (
            |_, acquisition| acquisition.set(Ownership::Unavailable),
            StopReason::Unavailable(Unavailable::Acquisition),
        ),
        (
            |source, _| source.close(),
            StopReason::Ineligible(Ineligible::Closed),
        ),
    ];
    for (breaks, reason) in cases {
        for effect in EFFECTS {
            let source = ScriptedIssue::new();
            let mut acquisition = ScriptedAcquisition::current();
            let control = acquisition.clone();
            let watch = ClaimWatch::new(
                Expected::start(issue(), APPROVED),
                &source,
                &mut acquisition,
                long_grant(),
                POLICY,
            );
            breaks(&source, &control);
            let refused = watch.guard(effect, || panic!("{effect:?} must not start"));
            assert_eq!(refused, Err(reason), "{effect:?}");
            assert_eq!(watch.stopped(), Some(reason));
        }
    }
}

#[test]
fn a_paused_setup_is_refused_when_it_resumes_after_losing_the_claim() {
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let control = acquisition.clone();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        long_grant(),
        POLICY,
    );
    let (paused, pause) = mpsc::channel();
    let (resume, resumed) = mpsc::channel();
    let steps = Mutex::new(Vec::new());
    thread::scope(|scope| {
        let (watch, steps) = (&watch, &steps);
        let setup = scope.spawn(move || {
            watch
                .guard(Effect::Setup, || {
                    steps.lock().expect("steps").push("worktree");
                })
                .expect("the first setup step is admitted");
            // Paused after its last successful check.
            paused.send(()).expect("report the pause");
            resumed
                .recv_timeout(Duration::from_secs(10))
                .expect("resume");
            let branch = watch.guard(Effect::ForgeWrite, || {
                steps.lock().expect("steps").push("branch");
            });
            let launch = watch.guard(Effect::Launch, || {
                steps.lock().expect("steps").push("launch");
            });
            (branch, launch)
        });
        pause
            .recv_timeout(Duration::from_secs(10))
            .expect("setup paused");
        control.set(Ownership::Lost);
        resume.send(()).expect("resume setup");
        let (branch, launch) = setup.join().expect("setup thread");
        assert_eq!(branch, Err(StopReason::AcquisitionLost));
        assert_eq!(launch, Err(StopReason::AcquisitionLost));
    });
    assert_eq!(*steps.lock().expect("steps"), ["worktree"]);
    assert_eq!(watch.admitted(), [Effect::Setup]);

    // A worker that regains the claim goes through admission again: this
    // watch never admits another effect.
    control.set(Ownership::Current);
    assert_eq!(
        watch.guard(Effect::Setup, || panic!("a stopped watch admitted setup")),
        Err(StopReason::AcquisitionLost)
    );
}

#[test]
fn the_local_deadline_counts_from_the_grant_request_less_the_stop_margin() {
    let requested_at = Instant::now();
    let grant = Grant::new(requested_at, Duration::from_secs(60));
    assert_eq!(
        grant.stop_at(Duration::from_secs(10)),
        requested_at + Duration::from_secs(50)
    );
    // A lease no longer than the margin leaves no time to run.
    let short = Grant::new(requested_at, Duration::from_secs(10));
    assert_eq!(short.stop_at(Duration::from_secs(10)), requested_at);
    let shorter = Grant::new(requested_at, Duration::from_secs(5));
    assert_eq!(shorter.stop_at(Duration::from_secs(10)), requested_at);
}

#[test]
fn effects_stop_at_the_local_deadline_unless_a_renewal_is_confirmed() {
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let lease = POLICY.stop_margin + Duration::from_millis(600);
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        Grant::new(Instant::now(), lease),
        POLICY,
    );
    assert_eq!(watch.guard(Effect::Setup, || ()), Ok(()));
    thread::sleep(Duration::from_millis(300));
    watch.renewed(Grant::new(Instant::now(), lease));
    thread::sleep(Duration::from_millis(400));
    assert_eq!(
        watch.guard(Effect::Setup, || ()),
        Ok(()),
        "the confirmed renewal moved the deadline"
    );
    thread::sleep(Duration::from_millis(600));
    assert_eq!(
        watch.guard(Effect::ForgeWrite, || panic!("a write after the deadline")),
        Err(StopReason::DeadlinePassed)
    );
    // A renewal after the stop does not revive the watch.
    watch.renewed(Grant::new(Instant::now(), Duration::from_secs(60)));
    assert_eq!(
        watch.guard(Effect::Setup, || panic!("revived")),
        Err(StopReason::DeadlinePassed)
    );
}

#[test]
fn a_forge_write_admitted_before_closure_is_kept_for_reconciliation() {
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        long_grant(),
        POLICY,
    );
    let written = watch.guard(Effect::ForgeWrite, || {
        // A human closes the issue while the write is in flight.
        source.close();
        "submitted"
    });
    assert_eq!(written, Ok("submitted"));
    assert_eq!(
        watch.check(),
        Err(StopReason::Ineligible(Ineligible::Closed))
    );
    assert_eq!(
        watch.admitted(),
        [Effect::ForgeWrite],
        "the submitted write stays on record for reconciliation"
    );
}

/// A claim authority that answers one scripted observation.
struct ObservedAuthority(Observation);

impl Authority for ObservedAuthority {
    fn observe(&mut self, _subject: &Subject) -> Observation {
        self.0.clone()
    }

    fn mutate(&mut self, _transition: &Transition) -> Option<MutationReply> {
        panic!("watching never mutates the claim store")
    }

    fn reconcile(&mut self, _transition: &Transition) -> Option<MutationReply> {
        panic!("watching never reconciles")
    }
}

#[test]
fn an_authority_acquisition_is_current_only_for_the_exact_live_lease() {
    let subject = Subject::local(
        ScopeId::from_bytes([1; 16]),
        StoreId::from_bytes([2; 16]),
        issue(),
    );
    let foreign = Subject::local(
        ScopeId::from_bytes([1; 16]),
        StoreId::from_bytes([9; 16]),
        issue(),
    );
    let ours = AcquisitionId::from_backend_handle(b"ours").expect("acquisition");
    let theirs = AcquisitionId::from_backend_handle(b"theirs").expect("acquisition");
    let revision = Some(StoreRevision::from_bytes([3; 32]));
    let at = |subject: &Subject, lease: Option<Lease>| {
        Observation::available(subject.clone(), 1_000, revision, lease)
    };
    let cases = [
        (
            at(&subject, Some(Lease::new(ours.clone(), 2_000))),
            Ownership::Current,
        ),
        (
            at(&subject, Some(Lease::new(theirs, 2_000))),
            Ownership::Lost,
        ),
        (
            at(&subject, Some(Lease::new(ours.clone(), 1_000))),
            Ownership::Lost,
        ),
        (at(&subject, None), Ownership::Lost),
        (
            at(&foreign, Some(Lease::new(ours.clone(), 2_000))),
            Ownership::Lost,
        ),
        (Observation::Foreign, Ownership::Lost),
        (Observation::AddressChanged, Ownership::Lost),
        (Observation::Unavailable, Ownership::Unavailable),
    ];
    for (observation, ownership) in cases {
        let mut authority = ObservedAuthority(observation.clone());
        let mut acquisition =
            AuthorityAcquisition::new(&mut authority, subject.clone(), ours.clone());
        assert_eq!(acquisition.confirm(far()), ownership, "{observation:?}");
    }
}

// The worker process group stops on missed renewal, closure or a changed
// approval digest.

/// A sandbox whose agent starts a long-lived descendant and records its
/// process ID, so a test can see the whole group stop.
struct WorkerSandbox {
    child_file: PathBuf,
    prepared: Mutex<Vec<&'static str>>,
}

impl WorkerSandbox {
    fn new(directory: &tempfile::TempDir) -> Self {
        Self {
            child_file: directory.path().join("worker-child"),
            prepared: Mutex::new(Vec::new()),
        }
    }

    fn child(&self) -> Option<u32> {
        fs::read_to_string(&self.child_file)
            .ok()
            .and_then(|text| text.trim().parse().ok())
    }
}

impl AgentSandbox for WorkerSandbox {
    fn verify(&self, _target: &AgentTarget<'_>) -> io::Result<()> {
        Ok(())
    }

    fn prepare(
        &self,
        _target: &AgentTarget<'_>,
        operation: SandboxOperation<'_>,
    ) -> io::Result<SandboxCommand> {
        let (name, script) = match operation {
            SandboxOperation::Probe { .. } => ("probe", "exit 0"),
            SandboxOperation::Invoke { .. } => (
                "invoke",
                "/bin/sleep 60 &\nprintf '%s\\n' \"$!\" > \"$1\"\nwait",
            ),
        };
        self.prepared
            .lock()
            .expect("prepared operations")
            .push(name);
        Ok(SandboxCommand {
            executable: "/bin/sh".into(),
            arguments: vec![
                "-c".into(),
                script.into(),
                "worker".into(),
                self.child_file.clone().into_os_string(),
            ],
            environment: Vec::new(),
            credential_valid_until: Instant::now().checked_add(Duration::from_secs(600)),
        })
    }
}

fn runner() -> AgentRunner {
    AgentRunner::new(OperatorSettings {
        agents: vec![AgentSettings {
            name: "worker".into(),
            argv: vec!["worker".into(), "{prompt_file}".into()],
            timeout: Duration::from_secs(120),
        }],
        trust: Vec::new(),
        max_concurrent_agents: NonZeroUsize::MIN,
        seatbelt: None,
        github_broker: None,
        disk: None,
        ignored_repository_settings: false,
    })
}

fn alive(pid: u32) -> bool {
    let observed = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("observe the worker descendant");
    observed.status.success() && observed.stdout.trim_ascii_start().first() != Some(&b'Z')
}

fn await_gone(pid: u32) {
    let stop = Instant::now() + STOP_BOUND;
    while alive(pid) {
        assert!(
            Instant::now() < stop,
            "worker descendant {pid} still running"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// Runs a worker under the watch, applies `lose` once the worker's
/// descendant is running, and returns how the watch stopped.
fn watched_worker(
    grant: Grant,
    lose: impl FnOnce(&ScriptedIssue, &ScriptedAcquisition, u32) + Send,
) -> StopReason {
    let directory = tempfile::tempdir().expect("fixture directory");
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let sandbox = WorkerSandbox::new(&directory);
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let control = acquisition.clone();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        grant,
        POLICY,
    );
    let task = issue();
    let repositories = BTreeSet::from([Repo::of(&task)]);
    let request = AgentRun {
        target: AgentTarget {
            issue: &task,
            worktree: worktree.path(),
            repositories: &repositories,
        },
        prompt: "fixture prompt",
    };
    let runner = runner();
    let started = Instant::now();
    let (supervised, child) = thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            let stop = Instant::now() + STOP_BOUND;
            let child = loop {
                if let Some(child) = sandbox.child() {
                    break child;
                }
                assert!(Instant::now() < stop, "the worker never started");
                thread::sleep(Duration::from_millis(5));
            };
            let reads = source.reads();
            lose(&source, &control, child);
            (child, reads)
        });
        let supervised = watch
            .run_agent(&runner, Some(&sandbox), &request)
            .expect("the launch is admitted");
        let (child, reads_before_loss) = watcher.join().expect("watcher thread");
        assert!(
            reads_before_loss >= 1,
            "the launch check read the issue before starting the worker"
        );
        (supervised, child)
    });
    assert!(
        started.elapsed() < STOP_BOUND,
        "the worker ran for {:?} after losing its claim",
        started.elapsed()
    );
    assert!(
        matches!(
            supervised.output,
            Err(RunError::Io(ref error)) if error.kind() == io::ErrorKind::Interrupted
        ),
        "{:?}",
        supervised.output
    );
    await_gone(child);
    assert_eq!(watch.stopped(), supervised.stopped);
    assert_eq!(watch.admitted(), [Effect::Launch]);
    supervised.stopped.expect("the watch stopped the run")
}

#[test]
fn the_worker_group_stops_when_renewal_is_missed() {
    let lease = POLICY.stop_margin + Duration::from_millis(1500);
    let stopped = watched_worker(Grant::new(Instant::now(), lease), |_, _, _| ());
    assert_eq!(stopped, StopReason::DeadlinePassed);
}

#[test]
fn the_worker_group_stops_when_the_issue_closes() {
    let stopped = watched_worker(long_grant(), |source, _, _| source.close());
    assert_eq!(stopped, StopReason::Ineligible(Ineligible::Closed));
}

#[test]
fn the_worker_group_stops_when_the_approval_digest_changes() {
    let stopped = watched_worker(long_grant(), |source, _, _| source.edit_body());
    assert_eq!(stopped, StopReason::Ineligible(Ineligible::ApprovalChanged));
}

#[test]
fn the_worker_group_stops_when_the_issue_is_transferred() {
    let stopped = watched_worker(long_grant(), |source, _, _| source.transfer());
    assert_eq!(stopped, StopReason::Ineligible(Ineligible::Transferred));
}

#[test]
fn the_worker_group_stops_when_the_acquisition_is_lost() {
    let stopped = watched_worker(long_grant(), |_, acquisition, _| {
        acquisition.set(Ownership::Lost);
    });
    assert_eq!(stopped, StopReason::AcquisitionLost);
}

#[test]
fn the_worker_group_stops_when_a_running_read_hangs() {
    // The read hangs for longer than the stop bound, so only hang
    // detection, not the read returning, can stop the worker in time.
    let hang = Duration::from_secs(3);
    let bound = POLICY.poll_interval + POLICY.read_deadline + Duration::from_millis(500);
    let stopped = watched_worker(long_grant(), |source, _, child| {
        *source.delay.lock().expect("scripted delay") = hang;
        let hung_at = Instant::now();
        while alive(child) {
            assert!(
                hung_at.elapsed() < bound,
                "the worker was still running {:?} into a hung read",
                hung_at.elapsed()
            );
            thread::sleep(Duration::from_millis(10));
        }
        assert!(
            hung_at.elapsed() < hang,
            "the worker outlived the hung read"
        );
    });
    assert_eq!(stopped, StopReason::Unavailable(Unavailable::ReadDeadline));
}

#[test]
fn a_check_that_outlasts_the_local_deadline_admits_nothing() {
    // The reads finish within their read deadline, but the local lease
    // deadline passes while they run: the effect must not start.
    let source = ScriptedIssue::new();
    *source.delay.lock().expect("scripted delay") = Duration::from_millis(600);
    let mut acquisition = ScriptedAcquisition::current();
    let policy = Policy {
        read_deadline: Duration::from_secs(2),
        ..POLICY
    };
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        Grant::new(
            Instant::now(),
            policy.stop_margin + Duration::from_millis(200),
        ),
        policy,
    );
    assert_eq!(
        watch.guard(Effect::ForgeWrite, || panic!("a write after the deadline")),
        Err(StopReason::DeadlinePassed)
    );
    assert_eq!(watch.admitted(), [] as [Effect; 0]);
}

#[test]
fn a_renewal_never_moves_the_deadline_earlier() {
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        long_grant(),
        POLICY,
    );
    // A renewal whose deadline falls before the current one.
    watch.renewed(Grant::new(
        Instant::now(),
        POLICY.stop_margin + Duration::from_millis(50),
    ));
    thread::sleep(Duration::from_millis(300));
    assert_eq!(watch.guard(Effect::Setup, || ()), Ok(()));
}

#[test]
fn an_authority_lease_without_a_revision_is_unavailable() {
    // A snapshot that reports a lease but no store revision is
    // inconsistent: it cannot confirm or refute the acquisition.
    let subject = Subject::local(
        ScopeId::from_bytes([1; 16]),
        StoreId::from_bytes([2; 16]),
        issue(),
    );
    let ours = AcquisitionId::from_backend_handle(b"ours").expect("acquisition");
    let mut authority = ObservedAuthority(Observation::available(
        subject.clone(),
        1_000,
        None,
        Some(Lease::new(ours.clone(), 2_000)),
    ));
    let mut acquisition = AuthorityAcquisition::new(&mut authority, subject, ours);
    assert_eq!(acquisition.confirm(far()), Ownership::Unavailable);
}

#[test]
fn a_launch_after_loss_starts_no_agent_process() {
    let directory = tempfile::tempdir().expect("fixture directory");
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let sandbox = WorkerSandbox::new(&directory);
    let source = ScriptedIssue::new();
    source.close();
    let mut acquisition = ScriptedAcquisition::current();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        long_grant(),
        POLICY,
    );
    let task = issue();
    let repositories = BTreeSet::from([Repo::of(&task)]);
    let refused = watch.run_agent(
        &runner(),
        Some(&sandbox),
        &AgentRun {
            target: AgentTarget {
                issue: &task,
                worktree: worktree.path(),
                repositories: &repositories,
            },
            prompt: "fixture prompt",
        },
    );
    assert!(
        matches!(refused, Err(StopReason::Ineligible(Ineligible::Closed))),
        "{:?}",
        refused.map(|supervised| supervised.stopped)
    );
    assert!(
        sandbox
            .prepared
            .lock()
            .expect("prepared operations")
            .is_empty(),
        "no probe or agent was prepared"
    );
    assert_eq!(watch.admitted(), [] as [Effect; 0]);
}

#[test]
fn a_run_that_keeps_its_claim_is_polled_and_finishes_normally() {
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        long_grant(),
        POLICY,
    );
    let supervised = watch
        .supervise(|cancelled| {
            // Wait for the poller, not a wall clock: under CI load a fixed
            // 400 ms window sometimes sees fewer than four reads.
            let bound = Instant::now() + Duration::from_secs(2);
            while source.reads() < 4 {
                assert!(!cancelled(), "an eligible run was cancelled");
                assert!(
                    Instant::now() < bound,
                    "the running poll read the issue only {} times before the bound",
                    source.reads()
                );
                thread::sleep(Duration::from_millis(5));
            }
            "done"
        })
        .expect("admitted");
    assert_eq!(supervised.output, "done");
    assert_eq!(supervised.stopped, None);
    assert!(
        source.reads() >= 4,
        "the running poll read the issue {} times at a 50 ms interval",
        source.reads()
    );
    assert_eq!(watch.admitted(), [Effect::Launch]);
}

#[test]
fn a_supervised_run_is_cancelled_within_the_poll_interval_after_closure() {
    let source = ScriptedIssue::new();
    let mut acquisition = ScriptedAcquisition::current();
    let watch = ClaimWatch::new(
        Expected::start(issue(), APPROVED),
        &source,
        &mut acquisition,
        long_grant(),
        POLICY,
    );
    let supervised = watch
        .supervise(|cancelled| {
            source.close();
            let closed_at = Instant::now();
            while !cancelled() {
                assert!(
                    closed_at.elapsed() < STOP_BOUND,
                    "the closed run was never cancelled"
                );
                thread::sleep(Duration::from_millis(5));
            }
            closed_at.elapsed()
        })
        .expect("admitted");
    assert!(
        supervised.output <= POLICY.poll_interval + POLICY.read_deadline,
        "cancelled after {:?}",
        supervised.output
    );
    assert_eq!(
        supervised.stopped,
        Some(StopReason::Ineligible(Ineligible::Closed))
    );
}
