//! One coordinator authorizes multi-host execution (flyingrobots/taskalisk#199,
//! ADR 0015 D1, D6 and D9).
//!
//! The claim authority is an in-memory store with the journal's lease rules,
//! driven by the same simulated coordinator clock as the coordinator, so a
//! test can partition it, lose its replies, skew the clock or restart the
//! coordinator on the same state at a chosen moment. The forge is scripted,
//! so a test can leave a protected write unresolved.

#![cfg(unix)]

use std::collections::VecDeque;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, IssueState};
use taskalisk::claim_authority::Eligibility;
use taskalisk::claim_authority::{
    AcquisitionId, AttemptId, Authority, Lease, Mutation, MutationReply, Observation, Operation,
    OperationId, Outcome, ScopeId, StoreId, StoreRevision, Subject, Transition,
};
use taskalisk::claim_watch::{
    Acquisition, ClaimWatch, DraftReading, Effect, EligibilitySource, Expected, ExpectedDraft,
    Grant, IssueReading, Ownership, Policy, approval_digest,
};
use taskalisk::coordinator::{
    Config, Coordinator, CoordinatorId, Credential, Event, Granted, PrincipalId, Refusal,
    Registration, Role, Shutdown, StartError, TRANSITION_FORMAT, Timing, history,
};
use taskalisk::publisher::{
    EffectRecord, Forge, Lookup, ProtectedRequest, Publication, PublicationKind, Published,
    PublisherError, Sent,
};

const START: u64 = 1_700_000_000_000;
const LEASE: u64 = 60_000;
const SCOPE: ScopeId = ScopeId::from_bytes([1; 16]);
const STORE: StoreId = StoreId::from_bytes([2; 16]);
const COORDINATOR: CoordinatorId = CoordinatorId::from_bytes([3; 16]);
const HOST_A: PrincipalId = PrincipalId::from_bytes([0xa; 16]);
const HOST_B: PrincipalId = PrincipalId::from_bytes([0xb; 16]);
const INSPECTOR: PrincipalId = PrincipalId::from_bytes([0xc; 16]);
const OPERATOR: PrincipalId = PrincipalId::from_bytes([0xd; 16]);
const STRANGER: PrincipalId = PrincipalId::from_bytes([0xe; 16]);
const BODY: &str = "## Outcome\n\nOne coordinator grants claim authority.\n";

fn issue() -> IssueRef {
    IssueRef::parse("flyingrobots/taskalisk#199").expect("canonical issue")
}

fn subject() -> Subject {
    Subject::github_com(
        SCOPE,
        STORE,
        NonZeroU64::new(4_199).expect("issue ID"),
        issue(),
    )
}

fn host_a() -> Credential {
    Credential::new(HOST_A, b"secret of host a".to_vec())
}

fn host_b() -> Credential {
    Credential::new(HOST_B, b"secret of host b".to_vec())
}

fn inspector() -> Credential {
    Credential::new(INSPECTOR, b"secret of the inspector".to_vec())
}

fn operator() -> Credential {
    Credential::new(OPERATOR, b"secret of the operator".to_vec())
}

// --- The simulated coordinator clock.

struct SharedClock {
    now: AtomicU64,
    usable: AtomicBool,
}

impl SharedClock {
    fn read(&self) -> Option<u64> {
        self.usable
            .load(Ordering::SeqCst)
            .then(|| self.now.load(Ordering::SeqCst))
    }
}

// --- An in-memory claim authority with the journal's lease rules.

#[derive(Default)]
struct Inner {
    lease: Option<Lease>,
    revision: u64,
    landed: Vec<MutationReply>,
    partitioned: bool,
    lose_replies: bool,
}

#[derive(Clone)]
struct Store {
    inner: Arc<Mutex<Inner>>,
    clock: Arc<SharedClock>,
}

impl Store {
    fn with<T>(&self, f: impl FnOnce(&mut Inner) -> T) -> T {
        f(&mut self.inner.lock().expect("store"))
    }

    fn revision(revision: u64) -> Option<StoreRevision> {
        (revision > 0).then(|| {
            let mut bytes = [0; 32];
            bytes[..8].copy_from_slice(&revision.to_be_bytes());
            StoreRevision::from_bytes(bytes)
        })
    }

    fn current(&self) -> Option<Lease> {
        self.with(|inner| inner.lease.clone())
    }
}

fn acquisition_for(attempt: &AttemptId) -> AcquisitionId {
    let bytes = serde_json::to_vec(attempt).expect("attempt");
    AcquisitionId::from_backend_handle(&bytes).expect("acquisition")
}

impl Authority for Store {
    fn observe(&mut self, subject: &Subject) -> Observation {
        let now = self.clock.read();
        self.with(|inner| match now {
            Some(now) if !inner.partitioned => Observation::available(
                subject.clone(),
                now,
                Self::revision(inner.revision),
                inner.lease.clone(),
            ),
            _ => Observation::Unavailable,
        })
    }

    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        let now = self.clock.read();
        self.with(|inner| {
            if inner.partitioned {
                return None;
            }
            if let Some(landed) = inner
                .landed
                .iter()
                .find(|reply| reply.transition.request.attempt == transition.request.attempt)
            {
                return (landed.transition == *transition).then(|| landed.clone());
            }
            let reply = |outcome| MutationReply {
                transition: transition.clone(),
                outcome,
            };
            let Some(now) = now else {
                return Some(reply(Mutation::Unavailable));
            };
            if transition.predecessor != Self::revision(inner.revision) {
                return Some(reply(Mutation::Contended));
            }
            let request = &transition.request;
            let next = match (&request.operation, &inner.lease) {
                (Operation::Acquire, None) => {
                    Some(Lease::new(acquisition_for(&request.attempt), now + LEASE))
                }
                (Operation::Acquire, Some(_)) => return Some(reply(Mutation::Contended)),
                (
                    Operation::Renew(named) | Operation::Release(named) | Operation::Recover(named),
                    Some(lease),
                ) if named != &lease.acquisition => return Some(reply(Mutation::Superseded)),
                (_, None) => return Some(reply(Mutation::Superseded)),
                (Operation::Renew(named), Some(lease)) => {
                    if lease.expires_at <= now {
                        return Some(reply(Mutation::Expired));
                    }
                    Some(Lease::new(named.clone(), now + LEASE))
                }
                (Operation::Release(_), Some(_)) => None,
                (Operation::Recover(_), Some(lease)) => {
                    if lease.expires_at > now {
                        return Some(reply(Mutation::Contended));
                    }
                    None
                }
                (Operation::Observe, Some(_)) => return Some(reply(Mutation::Unavailable)),
            };
            let outcome = next.as_ref().map_or_else(
                || {
                    let released = inner.lease.as_ref().expect("a lease").acquisition.clone();
                    Mutation::Released(released)
                },
                |lease| Mutation::Granted(lease.clone()),
            );
            inner.lease = next;
            inner.revision += 1;
            let landed = reply(outcome);
            inner.landed.push(landed.clone());
            (!inner.lose_replies).then_some(landed)
        })
    }

    fn reconcile(&mut self, transition: &Transition) -> Option<MutationReply> {
        self.with(|inner| {
            if inner.partitioned {
                return None;
            }
            inner
                .landed
                .iter()
                .find(|reply| reply.transition.request.attempt == transition.request.attempt)
                .filter(|reply| reply.transition == *transition)
                .cloned()
        })
    }
}

// --- A scripted forge shared across coordinator restarts.

#[derive(Default)]
struct ForgeInner {
    sent: Mutex<Vec<Publication>>,
    replies: Mutex<VecDeque<Sent>>,
    lookups: Mutex<VecDeque<Lookup>>,
}

#[derive(Clone, Default)]
struct ScriptedForge(Arc<ForgeInner>);

impl ScriptedForge {
    fn reply_next(&self, sent: Sent) {
        self.0.replies.lock().expect("replies").push_back(sent);
    }

    fn answer_lookups(&self, lookup: Lookup) {
        self.0.lookups.lock().expect("lookups").push_back(lookup);
    }

    fn sent(&self) -> usize {
        self.0.sent.lock().expect("sent").len()
    }
}

impl Forge for ScriptedForge {
    fn send(&self, publication: &Publication) -> Sent {
        self.0.sent.lock().expect("sent").push(publication.clone());
        self.0
            .replies
            .lock()
            .expect("replies")
            .pop_front()
            .unwrap_or(Sent::Applied {
                provider_operation: None,
            })
    }

    fn reconcile(&self, _effect: &EffectRecord) -> Lookup {
        self.0
            .lookups
            .lock()
            .expect("lookups")
            .pop_front()
            .unwrap_or(Lookup::Unknown)
    }
}

// --- The worker side of a publication: an open issue and a confirmed watch.

struct OpenIssue;

impl EligibilitySource for OpenIssue {
    fn issue(&self, _issue: &IssueRef, _deadline: Instant) -> Option<IssueReading> {
        Some(IssueReading {
            address: issue(),
            state: IssueState::Open,
            body: BODY.to_owned(),
        })
    }

    fn draft(&self, _draft: &ExpectedDraft, _deadline: Instant) -> Option<DraftReading> {
        None
    }
}

struct Confirmed;

impl Acquisition for Confirmed {
    fn confirm(&mut self, _deadline: Instant) -> Ownership {
        Ownership::Current
    }
}

fn push(operation: u8) -> Publication {
    Publication {
        operation: OperationId::from_bytes([operation; 16]),
        kind: PublicationKind::Push,
        target: "task/199-coordinator-authority".to_owned(),
        content: "0123456789abcdef0123456789abcdef01234567".to_owned(),
    }
}

// --- The fixture.

struct Fixture {
    dir: tempfile::TempDir,
    clock: Arc<SharedClock>,
    store: Store,
    forge: ScriptedForge,
    attempts: AtomicU64,
}

fn fixture() -> Fixture {
    let clock = Arc::new(SharedClock {
        now: AtomicU64::new(START),
        usable: AtomicBool::new(true),
    });
    Fixture {
        dir: tempfile::tempdir().expect("temporary directory"),
        store: Store {
            inner: Arc::default(),
            clock: Arc::clone(&clock),
        },
        clock,
        forge: ScriptedForge::default(),
        attempts: AtomicU64::new(1),
    }
}

impl Fixture {
    fn state(&self) -> PathBuf {
        self.dir.path().join("coordinator")
    }

    fn config(&self, coordinator: CoordinatorId) -> Config {
        Config {
            coordinator,
            scope: SCOPE,
            state: self.state(),
            publisher_ledger: self.dir.path().join("publisher"),
            registrations: vec![
                Registration::new(HOST_A, Role::Worker, b"secret of host a"),
                Registration::new(HOST_B, Role::Worker, b"secret of host b"),
                Registration::new(INSPECTOR, Role::Inspector, b"secret of the inspector"),
                Registration::new(OPERATOR, Role::Operator, b"secret of the operator"),
            ],
            timing: Timing::ADR_0015,
        }
    }

    fn try_open_as(
        &self,
        coordinator: CoordinatorId,
    ) -> Result<Coordinator<Store, ScriptedForge>, StartError> {
        let clock = Arc::clone(&self.clock);
        Coordinator::open(
            self.config(coordinator),
            self.store.clone(),
            self.forge.clone(),
            Box::new(move || clock.read()),
        )
    }

    fn open(&self) -> Coordinator<Store, ScriptedForge> {
        self.try_open_as(COORDINATOR).expect("open the coordinator")
    }

    fn advance(&self, ms: u64) {
        self.clock.now.fetch_add(ms, Ordering::SeqCst);
    }

    fn set_clock(&self, ms: u64) {
        self.clock.now.store(ms, Ordering::SeqCst);
    }

    fn next_ids(&self) -> (OperationId, AttemptId) {
        let n = self.attempts.fetch_add(1, Ordering::SeqCst);
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&n.to_be_bytes());
        let attempt = AttemptId::from_bytes(bytes);
        bytes[15] = 0xff;
        (OperationId::from_bytes(bytes), attempt)
    }

    fn acquire(
        &self,
        coordinator: &mut Coordinator<Store, ScriptedForge>,
        who: &Credential,
    ) -> Result<Granted, Refusal> {
        let (operation, attempt) = self.next_ids();
        coordinator.acquire(who, &subject(), operation, attempt, Eligibility::Eligible)
    }

    fn renew(
        &self,
        coordinator: &mut Coordinator<Store, ScriptedForge>,
        who: &Credential,
        acquisition: &AcquisitionId,
    ) -> Result<Granted, Refusal> {
        let (operation, attempt) = self.next_ids();
        coordinator.renew(
            who,
            &subject(),
            acquisition,
            operation,
            attempt,
            Eligibility::Eligible,
        )
    }

    fn release(
        &self,
        coordinator: &mut Coordinator<Store, ScriptedForge>,
        who: &Credential,
        acquisition: &AcquisitionId,
    ) -> Result<(), Refusal> {
        let (operation, attempt) = self.next_ids();
        coordinator.release(who, &subject(), acquisition, operation, attempt)
    }

    fn recover(
        &self,
        coordinator: &mut Coordinator<Store, ScriptedForge>,
        who: &Credential,
    ) -> Result<(), Refusal> {
        let (operation, attempt) = self.next_ids();
        coordinator.recover(who, &subject(), operation, attempt)
    }
}

/// A protected setup step: `Ok(true)` when the coordinator ran it.
fn setup(
    coordinator: &mut Coordinator<Store, ScriptedForge>,
    who: &Credential,
    acquisition: &AcquisitionId,
) -> Result<bool, Refusal> {
    coordinator.effect(who, &subject(), acquisition, Effect::Setup, |_| true)
}

/// A protected forge write through the coordinator's publisher.
fn publish(
    coordinator: &mut Coordinator<Store, ScriptedForge>,
    who: &Credential,
    acquisition: &AcquisitionId,
    operation: u8,
) -> Result<Result<Published, PublisherError>, Refusal> {
    let request = ProtectedRequest {
        task: issue(),
        acquisition: acquisition.clone(),
    };
    coordinator.effect(
        who,
        &subject(),
        acquisition,
        Effect::ForgeWrite,
        |publisher| {
            let mut confirmed = Confirmed;
            let watch = ClaimWatch::new(
                Expected::start(issue(), approval_digest(BODY)),
                &OpenIssue,
                &mut confirmed,
                Grant::new(Instant::now(), Duration::from_secs(60)),
                Policy::ADR_0015,
            );
            publisher.publish(&request, &watch, &push(operation))
        },
    )
}

/// Which registered hosts the coordinator would let act for the task now.
fn authoritative_hosts(
    coordinator: &mut Coordinator<Store, ScriptedForge>,
    candidates: &[(&Credential, &AcquisitionId)],
) -> usize {
    candidates
        .iter()
        .filter(|(who, acquisition)| setup(coordinator, who, acquisition) == Ok(true))
        .count()
}

// --- Acceptance: an unregistered host or stale acquisition cannot request an effect.

#[test]
fn an_unregistered_or_misauthenticated_host_cannot_request_anything() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let granted = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    let stranger = Credential::new(STRANGER, b"secret of host a".to_vec());
    let impostor = Credential::new(HOST_A, b"a guessed secret".to_vec());
    for who in [&stranger, &impostor] {
        assert_eq!(
            setup(&mut coordinator, who, &granted.acquisition),
            Err(Refusal::Unauthenticated)
        );
        assert_eq!(
            publish(&mut coordinator, who, &granted.acquisition, 1),
            Err(Refusal::Unauthenticated)
        );
        assert_eq!(
            fx.acquire(&mut coordinator, who),
            Err(Refusal::Unauthenticated)
        );
        assert_eq!(
            fx.renew(&mut coordinator, who, &granted.acquisition),
            Err(Refusal::Unauthenticated)
        );
    }
    assert_eq!(fx.forge.sent(), 0, "nothing reached the forge");
    assert_eq!(
        setup(&mut coordinator, &host_a(), &granted.acquisition),
        Ok(true),
        "the registered holder still acts"
    );
}

#[test]
fn a_stale_or_borrowed_acquisition_cannot_request_an_effect() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let first = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    // Another registered host presents the holder's acquisition.
    assert_eq!(
        setup(&mut coordinator, &host_b(), &first.acquisition),
        Err(Refusal::Stale)
    );
    assert_eq!(
        publish(&mut coordinator, &host_b(), &first.acquisition, 1),
        Err(Refusal::Stale)
    );

    fx.release(&mut coordinator, &host_a(), &first.acquisition)
        .expect("host a releases");
    let second = fx
        .acquire(&mut coordinator, &host_b())
        .expect("host b acquires");
    assert_ne!(first.acquisition, second.acquisition);

    // The earlier holder comes back late with its old acquisition.
    assert_eq!(
        setup(&mut coordinator, &host_a(), &first.acquisition),
        Err(Refusal::Stale)
    );
    assert_eq!(
        publish(&mut coordinator, &host_a(), &first.acquisition, 2),
        Err(Refusal::Stale)
    );
    assert_eq!(
        fx.renew(&mut coordinator, &host_a(), &first.acquisition),
        Err(Refusal::Stale)
    );
    assert_eq!(fx.forge.sent(), 0);
    assert_eq!(
        publish(&mut coordinator, &host_b(), &second.acquisition, 3),
        Ok(Ok(Published::Applied {
            provider_operation: None
        }))
    );
    assert_eq!(fx.forge.sent(), 1);
}

#[test]
fn an_acquisition_the_authority_no_longer_confirms_is_stale() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let granted = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    // The store moved on without this coordinator: ownership is ambiguous.
    fx.store.with(|inner| {
        inner.lease = Some(Lease::new(
            AcquisitionId::from_backend_handle(b"someone else").expect("acquisition"),
            START + LEASE,
        ));
        inner.revision += 1;
    });
    assert_eq!(
        setup(&mut coordinator, &host_a(), &granted.acquisition),
        Err(Refusal::Stale)
    );
    assert_eq!(fx.forge.sent(), 0);
}

#[test]
fn roles_separate_worker_requests_inspection_and_operator_recovery() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let granted = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    // Inspection and recovery are not worker requests.
    assert_eq!(
        coordinator.inspect(&host_a(), &subject()).map(|_| ()),
        Err(Refusal::Forbidden)
    );
    assert_eq!(
        coordinator.isolate(&host_a(), HOST_B),
        Err(Refusal::Forbidden)
    );
    assert_eq!(
        fx.recover(&mut coordinator, &host_a()),
        Err(Refusal::Forbidden)
    );
    assert_eq!(coordinator.resume(&host_a()), Err(Refusal::Forbidden));
    assert_eq!(
        coordinator.reconcile(&host_a(), &subject()),
        Err(Refusal::Forbidden)
    );

    // Inspectors and operators request no claims and no effects.
    for who in [&inspector(), &operator()] {
        assert_eq!(fx.acquire(&mut coordinator, who), Err(Refusal::Forbidden));
        assert_eq!(
            setup(&mut coordinator, who, &granted.acquisition),
            Err(Refusal::Forbidden)
        );
        assert_eq!(
            fx.renew(&mut coordinator, who, &granted.acquisition),
            Err(Refusal::Forbidden)
        );
        assert_eq!(
            coordinator.report_shutdown(who, &subject(), &granted.acquisition),
            Err(Refusal::Forbidden)
        );
    }

    // An inspector cannot recover.
    assert_eq!(
        coordinator.isolate(&inspector(), HOST_A),
        Err(Refusal::Forbidden)
    );
    assert_eq!(
        fx.recover(&mut coordinator, &inspector()),
        Err(Refusal::Forbidden)
    );
    assert_eq!(coordinator.resume(&inspector()), Err(Refusal::Forbidden));

    let view = coordinator
        .inspect(&inspector(), &subject())
        .expect("an inspector reads the task");
    let holder = view.holder.expect("a holder");
    assert_eq!(holder.host, HOST_A);
    assert_eq!(holder.acquisition, granted.acquisition);
    assert_eq!(holder.expires_at, START + LEASE);
}

// --- Authority time: the ADR 0015 pilot timing, supplied by the coordinator.

#[test]
fn grants_carry_the_pilot_timing_in_coordinator_time() {
    assert_eq!(Timing::ADR_0015.lease, Duration::from_secs(60));
    assert_eq!(Timing::ADR_0015.renewal_interval, Duration::from_secs(15));
    assert_eq!(Timing::ADR_0015.stop_margin, Duration::from_secs(10));

    let fx = fixture();
    let mut coordinator = fx.open();
    let granted = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");
    assert_eq!(granted.expires_at, START + LEASE);
    assert_eq!(granted.lease, Duration::from_secs(60));
    assert_eq!(granted.renewal_interval, Duration::from_secs(15));
    assert_eq!(granted.stop_margin, Duration::from_secs(10));

    fx.advance(15_000);
    let renewed = fx
        .renew(&mut coordinator, &host_a(), &granted.acquisition)
        .expect("host a renews");
    assert_eq!(renewed.acquisition, granted.acquisition);
    assert_eq!(renewed.expires_at, START + 15_000 + LEASE);
}

#[test]
fn an_effect_inside_the_stop_margin_is_refused() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let granted = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    fx.advance(LEASE - 10_001);
    assert_eq!(
        setup(&mut coordinator, &host_a(), &granted.acquisition),
        Ok(true)
    );
    fx.advance(1);
    assert_eq!(
        setup(&mut coordinator, &host_a(), &granted.acquisition),
        Err(Refusal::DeadlinePassed)
    );
    assert_eq!(
        publish(&mut coordinator, &host_a(), &granted.acquisition, 1),
        Err(Refusal::DeadlinePassed)
    );
    assert_eq!(fx.forge.sent(), 0);
}

// --- Acceptance: skew, renewal failure, partition and restart never make two
// hosts authoritative for one task.

#[test]
fn clock_skew_never_makes_two_hosts_authoritative() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let a = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    // The coordinator clock runs backwards: authority time is unusable.
    fx.set_clock(START - 30_000);
    assert_eq!(
        setup(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Authority(Outcome::Unavailable))
    );
    assert!(coordinator.paused(), "authority failure pauses admission");
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::Paused)
    );

    // The clock jumps past the lease: the holder is out of time, and the
    // expired lease opens recovery rather than a takeover.
    fx.set_clock(START + LEASE + 1);
    coordinator
        .resume(&operator())
        .expect("the operator resumes");
    assert_eq!(
        setup(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::DeadlinePassed)
    );
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::RecoveryRequired)
    );

    // A clock that returns to before the deadline does not revive the lease.
    fx.set_clock(START + 1_000);
    assert_eq!(
        setup(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Authority(Outcome::Unavailable))
    );
    assert_eq!(
        authoritative_hosts(&mut coordinator, &[(&host_a(), &a.acquisition)]),
        0
    );
    assert_eq!(fx.forge.sent(), 0);
}

#[test]
fn a_renewal_failure_pauses_admission_and_hands_off_to_nobody() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let a = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    fx.store.with(|inner| inner.partitioned = true);
    fx.advance(15_000);
    assert_eq!(
        fx.renew(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Authority(Outcome::Unavailable))
    );
    assert!(coordinator.paused());
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::Paused)
    );
    assert_eq!(
        setup(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Authority(Outcome::Unavailable)),
        "no effect without a fresh confirmation"
    );

    // The authority returns after the lease ran out.
    fx.store.with(|inner| inner.partitioned = false);
    fx.advance(LEASE);
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::Paused)
    );
    coordinator
        .resume(&operator())
        .expect("the operator resumes");
    assert_eq!(
        fx.renew(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Stale),
        "an expired lease is never renewed"
    );
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::RecoveryRequired)
    );
    assert_eq!(
        fx.store.current().map(|lease| lease.acquisition),
        Some(a.acquisition)
    );
}

#[test]
fn a_partitioned_holder_is_replaced_only_after_isolation_and_resolved_effects() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let a = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");

    // Host a sends a write whose reply is lost, then falls silent.
    fx.forge.reply_next(Sent::Unconfirmed {
        provider_operation: Some("op-1".to_owned()),
    });
    assert_eq!(
        publish(&mut coordinator, &host_a(), &a.acquisition, 1),
        Ok(Ok(Published::Unconfirmed))
    );
    fx.advance(LEASE + 1);

    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::RecoveryRequired)
    );
    assert_eq!(
        fx.recover(&mut coordinator, &operator()),
        Err(Refusal::ShutdownEvidenceRequired),
        "an expired lease alone is no evidence that host a stopped"
    );

    coordinator
        .isolate(&operator(), HOST_A)
        .expect("the operator isolates host a");
    assert_eq!(
        fx.recover(&mut coordinator, &operator()),
        Err(Refusal::EffectsUnresolved),
        "the lost write may still land"
    );
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::RecoveryRequired)
    );

    fx.forge.answer_lookups(Lookup::Applied {
        provider_operation: Some("op-1".to_owned()),
    });
    fx.recover(&mut coordinator, &operator())
        .expect("isolation and a resolved write admit recovery");
    assert_eq!(fx.store.current(), None, "the expired lease was recovered");

    let b = fx
        .acquire(&mut coordinator, &host_b())
        .expect("host b acquires");
    assert_eq!(
        setup(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Unauthenticated),
        "an isolated host is fenced"
    );
    assert_eq!(
        authoritative_hosts(
            &mut coordinator,
            &[(&host_a(), &a.acquisition), (&host_b(), &b.acquisition)]
        ),
        1
    );
}

#[test]
fn a_lost_acquisition_reply_holds_the_task_until_it_is_reconciled() {
    let fx = fixture();
    let mut coordinator = fx.open();
    fx.store.with(|inner| inner.lose_replies = true);
    assert_eq!(
        fx.acquire(&mut coordinator, &host_a()),
        Err(Refusal::Authority(Outcome::Unconfirmed))
    );
    fx.store.with(|inner| inner.lose_replies = false);
    assert!(coordinator.paused());
    coordinator
        .resume(&operator())
        .expect("the operator resumes");
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::ReconciliationRequired)
    );

    coordinator
        .reconcile(&operator(), &subject())
        .expect("the landed acquisition is found");
    let view = coordinator
        .inspect(&operator(), &subject())
        .expect("inspect");
    let holder = view.holder.expect("host a holds the task");
    assert_eq!(holder.host, HOST_A);
    assert_eq!(fx.acquire(&mut coordinator, &host_b()), Err(Refusal::Held));
    assert_eq!(
        setup(&mut coordinator, &host_a(), &holder.acquisition),
        Ok(true)
    );
}

#[test]
fn a_restart_keeps_every_barrier() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let a = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");
    fx.forge.reply_next(Sent::Unconfirmed {
        provider_operation: None,
    });
    assert_eq!(
        publish(&mut coordinator, &host_a(), &a.acquisition, 1),
        Ok(Ok(Published::Unconfirmed))
    );
    fx.store.with(|inner| inner.partitioned = true);
    assert_eq!(
        setup(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Authority(Outcome::Unavailable))
    );
    assert!(coordinator.paused());
    drop(coordinator);

    // The coordinator restarts: the pause, the holder and the pending write
    // survive.
    fx.store.with(|inner| inner.partitioned = false);
    let mut coordinator = fx.open();
    assert!(
        coordinator.paused(),
        "admission stays paused across a restart"
    );
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::Paused)
    );
    coordinator
        .resume(&operator())
        .expect("the operator resumes");
    assert_eq!(fx.acquire(&mut coordinator, &host_b()), Err(Refusal::Held));
    assert_eq!(setup(&mut coordinator, &host_a(), &a.acquisition), Ok(true));

    // Host a reports that it stopped; the lease expires.
    coordinator
        .report_shutdown(&host_a(), &subject(), &a.acquisition)
        .expect("host a reports its shutdown");
    fx.advance(LEASE + 1);
    drop(coordinator);

    let mut coordinator = fx.open();
    assert_eq!(
        setup(&mut coordinator, &host_a(), &a.acquisition),
        Err(Refusal::Stale),
        "a host that reported shutdown starts nothing more"
    );
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::RecoveryRequired)
    );
    assert_eq!(
        fx.recover(&mut coordinator, &operator()),
        Err(Refusal::EffectsUnresolved),
        "the pending write survives the restart"
    );
    fx.forge.answer_lookups(Lookup::Excluded);
    fx.recover(&mut coordinator, &operator()).expect("recovery");
    drop(coordinator);

    // An isolation survives a restart too.
    let mut coordinator = fx.open();
    coordinator.isolate(&operator(), HOST_A).expect("isolate");
    drop(coordinator);
    let mut coordinator = fx.open();
    assert_eq!(
        fx.acquire(&mut coordinator, &host_a()),
        Err(Refusal::Unauthenticated)
    );
    fx.acquire(&mut coordinator, &host_b())
        .expect("host b acquires");
}

#[test]
fn a_restart_with_an_unrecorded_reply_reconciles_before_admission() {
    let fx = fixture();
    let mut coordinator = fx.open();
    fx.store.with(|inner| inner.partitioned = true);
    assert_eq!(
        fx.acquire(&mut coordinator, &host_a()),
        Err(Refusal::Authority(Outcome::Unavailable))
    );
    fx.store.with(|inner| {
        inner.partitioned = false;
        inner.lose_replies = true;
    });
    coordinator.resume(&operator()).expect("resume");
    assert_eq!(
        fx.acquire(&mut coordinator, &host_a()),
        Err(Refusal::Authority(Outcome::Unconfirmed))
    );
    drop(coordinator);
    fx.store.with(|inner| inner.lose_replies = false);

    let mut coordinator = fx.open();
    coordinator.resume(&operator()).expect("resume");
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::ReconciliationRequired)
    );
    coordinator
        .reconcile(&operator(), &subject())
        .expect("reconcile after the restart");
    assert_eq!(fx.acquire(&mut coordinator, &host_b()), Err(Refusal::Held));
}

#[test]
fn a_second_coordinator_for_the_same_state_is_refused() {
    let fx = fixture();
    let coordinator = fx.open();
    assert!(matches!(
        fx.try_open_as(COORDINATOR),
        Err(StartError::AmbiguousOwnership)
    ));
    drop(coordinator);

    // No automatic failover: another coordinator identity cannot take the
    // scope's state over.
    assert!(matches!(
        fx.try_open_as(CoordinatorId::from_bytes([9; 16])),
        Err(StartError::AmbiguousOwnership)
    ));
    let _reopened = fx.open();
}

#[test]
fn a_foreign_scope_is_refused() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let (operation, attempt) = fx.next_ids();
    let foreign = Subject::github_com(
        ScopeId::from_bytes([7; 16]),
        STORE,
        NonZeroU64::new(4_199).expect("issue ID"),
        issue(),
    );
    assert_eq!(
        coordinator.acquire(
            &host_a(),
            &foreign,
            operation,
            attempt,
            Eligibility::Eligible
        ),
        Err(Refusal::Foreign)
    );
    assert_eq!(fx.store.current(), None);
}

// --- Acceptance: positive shutdown or isolation evidence and resolved
// effects before a handoff; attributable, versioned transitions.

#[test]
fn a_handoff_needs_shutdown_evidence_and_resolved_effects() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let a = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");
    fx.forge.reply_next(Sent::Unconfirmed {
        provider_operation: None,
    });
    assert_eq!(
        publish(&mut coordinator, &host_a(), &a.acquisition, 1),
        Ok(Ok(Published::Unconfirmed))
    );

    assert_eq!(
        fx.recover(&mut coordinator, &operator()),
        Err(Refusal::ShutdownEvidenceRequired)
    );
    assert_eq!(
        coordinator.report_shutdown(&host_b(), &subject(), &a.acquisition),
        Err(Refusal::Stale),
        "only the holder reports its own shutdown"
    );
    coordinator
        .report_shutdown(&host_a(), &subject(), &a.acquisition)
        .expect("host a reports its shutdown");
    let view = coordinator
        .inspect(&inspector(), &subject())
        .expect("inspect");
    assert_eq!(
        view.holder.expect("holder").shutdown,
        Some(Shutdown::Stopped)
    );
    assert!(view.unresolved_effects);

    assert_eq!(
        fx.recover(&mut coordinator, &operator()),
        Err(Refusal::EffectsUnresolved)
    );
    assert_eq!(
        fx.acquire(&mut coordinator, &host_b()),
        Err(Refusal::RecoveryRequired)
    );
    fx.forge.answer_lookups(Lookup::Applied {
        provider_operation: None,
    });
    fx.recover(&mut coordinator, &operator())
        .expect("a live lease is released after a positive shutdown");
    assert_eq!(fx.store.current(), None);
    let b = fx
        .acquire(&mut coordinator, &host_b())
        .expect("host b acquires");
    assert_eq!(
        publish(&mut coordinator, &host_b(), &b.acquisition, 2),
        Ok(Ok(Published::Applied {
            provider_operation: None
        }))
    );
}

#[test]
fn transitions_are_attributable_and_versioned() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let a = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");
    assert_eq!(setup(&mut coordinator, &host_a(), &a.acquisition), Ok(true));
    coordinator.isolate(&operator(), HOST_A).expect("isolate");
    fx.recover(&mut coordinator, &operator()).expect("recover");
    drop(coordinator);

    let records = history(&fx.state()).expect("the transition history");
    for (index, record) in records.iter().enumerate() {
        assert_eq!(record.format, TRANSITION_FORMAT);
        assert_eq!(record.version, index as u64 + 1, "consecutive versions");
        assert_eq!(record.coordinator, COORDINATOR);
        assert_eq!(record.scope, SCOPE);
    }
    let attributed = |kind: fn(&Event) -> bool| {
        records
            .iter()
            .find(|record| kind(&record.event))
            .and_then(|record| record.actor.clone())
            .map(|actor| (actor.principal, actor.role))
    };
    assert_eq!(
        attributed(|event| matches!(event, Event::Submitted { .. })),
        Some((HOST_A, Role::Worker))
    );
    assert_eq!(
        attributed(|event| matches!(event, Event::EffectAdmitted { .. })),
        Some((HOST_A, Role::Worker))
    );
    assert_eq!(
        attributed(|event| matches!(event, Event::HostIsolated { .. })),
        Some((OPERATOR, Role::Operator))
    );
    let recovered = records
        .iter()
        .rev()
        .find(|record| matches!(record.event, Event::Settled { .. }))
        .expect("the recovery is recorded");
    assert_eq!(
        recovered.actor.as_ref().map(|actor| actor.principal),
        Some(OPERATOR)
    );
    assert!(records.iter().all(|record| record.at.is_some()));
}

#[test]
fn a_tampered_history_refuses_to_start() {
    let fx = fixture();
    let mut coordinator = fx.open();
    fx.acquire(&mut coordinator, &host_a())
        .expect("host a acquires");
    drop(coordinator);

    let log = fx.state().join("transitions.jsonl");
    let text = std::fs::read_to_string(&log).expect("history");
    let mut lines: Vec<&str> = text.lines().collect();
    lines.remove(1);
    std::fs::write(&log, format!("{}\n", lines.join("\n"))).expect("rewrite");
    assert!(matches!(
        fx.try_open_as(COORDINATOR),
        Err(StartError::Unavailable)
    ));
}

#[test]
fn a_torn_final_record_is_not_a_transition() {
    let fx = fixture();
    let mut coordinator = fx.open();
    let a = fx
        .acquire(&mut coordinator, &host_a())
        .expect("host a acquires");
    drop(coordinator);

    let log = fx.state().join("transitions.jsonl");
    let mut text = std::fs::read_to_string(&log).expect("history");
    let complete = text.lines().count();
    text.push_str("{\"format\":\"taskalisk.coordinator-transition/1\",\"vers");
    std::fs::write(&log, text).expect("tear");

    let mut coordinator = fx.open();
    assert_eq!(setup(&mut coordinator, &host_a(), &a.acquisition), Ok(true));
    drop(coordinator);
    let records = history(&fx.state()).expect("history");
    assert!(records.len() > complete);
    for (index, record) in records.iter().enumerate() {
        assert_eq!(record.version, index as u64 + 1);
    }
}
