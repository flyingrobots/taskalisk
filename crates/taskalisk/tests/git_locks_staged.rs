use std::collections::BTreeSet;

use issue_dag_core::{IssueRef, MeterClaim};
use taskalisk::claim_authority::{AcquisitionId, AttemptId, Lease, ScopeId, StoreId};
use taskalisk::git_locks_reservations::staged::{
    Admission, Disposition, Grant, Plan, Refusal, ReservationAuthority, Stage, Submission,
};

struct Fixture {
    active: Vec<Grant>,
    called: Vec<Submission>,
    looked_up: Vec<Submission>,
    release_order: Vec<Grant>,
    stop_at: Stage,
    commit_then_lose_ack: bool,
    lookup_available: bool,
    release_available: bool,
    stale_stage: Option<Stage>,
    lose_release_reply_at: Option<Stage>,
}

impl Fixture {
    fn new() -> Self {
        let unrelated = grant(Submission {
            task: IssueRef::parse("example/taskalisk#999").expect("unrelated"),
            ..submission()
        });
        Self {
            active: vec![unrelated],
            called: Vec::new(),
            looked_up: Vec::new(),
            release_order: Vec::new(),
            stop_at: Stage::Resources,
            commit_then_lose_ack: false,
            lookup_available: false,
            release_available: true,
            stale_stage: None,
            lose_release_reply_at: None,
        }
    }
}

impl ReservationAuthority for Fixture {
    fn reserve(&mut self, submission: &Submission) -> Disposition {
        self.called.push(submission.clone());
        if submission.stage == self.stop_at {
            if self.commit_then_lose_ack {
                self.active.push(grant(submission.clone()));
                return Disposition::Unknown;
            }
            return Disposition::Refused;
        }
        let grant = grant(submission.clone());
        self.active.push(grant.clone());
        Disposition::Acquired(grant)
    }

    fn reconcile(&mut self, submission: &Submission) -> Disposition {
        self.looked_up.push(submission.clone());
        if self.lookup_available
            && let Some(grant) = self
                .active
                .iter()
                .find(|grant| &grant.submission == submission)
        {
            return Disposition::Acquired(grant.clone());
        }
        Disposition::Unknown
    }

    fn current(&mut self, grant: &Grant) -> bool {
        (Some(grant.submission.stage) != self.stale_stage) && self.active.contains(grant)
    }

    fn release(&mut self, grant: &Grant) -> bool {
        self.release_order.push(grant.clone());
        if !self.release_available {
            return false;
        }
        self.active.retain(|active| active != grant);
        if self.lose_release_reply_at == Some(grant.submission.stage) {
            self.lose_release_reply_at = None;
            return false;
        }
        true
    }
}

const fn store(id: u8) -> StoreId {
    StoreId::from_bytes([id; 16])
}

fn submission() -> Submission {
    Submission {
        scope: ScopeId::from_bytes([12; 16]),
        store: store(1),
        task: IssueRef::parse("example/taskalisk#2").expect("task"),
        attempt: AttemptId::from_bytes([13; 16]),
        stage: Stage::Combined,
        holds: BTreeSet::from(["reports".to_owned()]),
        meters: vec![MeterClaim {
            name: "cpu".to_owned(),
            slots: 2,
        }],
    }
}

fn grant(submission: Submission) -> Grant {
    let proof = format!(
        "{}-{}-{:?}",
        submission.task, submission.stage as u8, submission.attempt
    );
    Grant {
        submission,
        lease: Lease::new(
            AcquisitionId::from_backend_handle(proof.as_bytes()).expect("handle"),
            5_000,
        ),
    }
}

#[test]
fn split_resource_authorities_are_refused_before_admission() {
    assert!(matches!(
        Plan::new(submission(), &[store(2), store(3)]),
        Err(Refusal::SplitResourceAuthorities)
    ));
}

#[test]
fn staged_refusal_unwinds_the_task_and_preserves_unrelated_grants() {
    let mut authority = Fixture::new();
    let unrelated = authority.active[0].clone();
    let plan = Plan::new(submission(), &[store(2)]).expect("one resource authority");
    assert!(matches!(
        plan.acquire(&mut authority),
        Admission::Refused(Refusal::Rejected)
    ));
    let [task, resources] = authority.called.as_slice() else {
        panic!("one task submission and one resource submission");
    };
    assert_eq!(task.stage, Stage::Task);
    assert!(task.holds.is_empty() && task.meters.is_empty());
    assert_eq!(resources.stage, Stage::Resources);
    assert_eq!(resources.store, store(2));
    assert_eq!(resources.holds, submission().holds);
    assert_eq!(resources.meters, submission().meters);
    assert_eq!(&authority.release_order[0].submission, task);
    assert_eq!(authority.active, vec![unrelated]);
}

#[test]
fn a_lost_resource_reply_preserves_the_task_until_the_exact_attempt_is_settled() {
    let mut authority = Fixture::new();
    let unrelated = authority.active[0].clone();
    authority.commit_then_lose_ack = true;
    let plan = Plan::new(submission(), &[store(2)]).expect("one resource authority");
    let Admission::Pending(pending) = plan.acquire(&mut authority) else {
        panic!("unconfirmed committed reservation");
    };
    assert_eq!(pending.held().len(), 1);
    let uncertain = pending.submission().expect("original submission").clone();
    let Admission::Pending(pending) = pending.reconcile(&mut authority) else {
        panic!("unavailable lookup cannot settle the attempt");
    };
    assert_eq!(authority.release_order.len(), 0);
    assert_eq!(authority.active.len(), 3);
    authority.lookup_available = true;

    assert!(matches!(
        pending.reconcile(&mut authority),
        Admission::Refused(Refusal::Recovered)
    ));
    assert_eq!(authority.called.len(), 2);
    assert_eq!(
        authority.looked_up,
        vec![uncertain.clone(), uncertain.clone()]
    );
    assert_eq!(authority.release_order[0].submission, uncertain);
    assert_eq!(authority.release_order[1].submission.stage, Stage::Task);
    assert_eq!(authority.active, vec![unrelated]);
}

#[test]
fn cleanup_failure_retains_the_exact_task_guard_for_reconciliation() {
    let mut authority = Fixture::new();
    authority.release_available = false;
    let plan = Plan::new(submission(), &[store(2)]).expect("one resource authority");
    let Admission::Pending(pending) = plan.acquire(&mut authority) else {
        panic!("unconfirmed cleanup");
    };
    assert_eq!(pending.submission(), None);
    assert_eq!(pending.held(), authority.release_order.as_slice());
    authority.release_available = true;
    assert!(matches!(
        pending.reconcile(&mut authority),
        Admission::Refused(Refusal::Rejected)
    ));
    assert_eq!(authority.release_order[0], authority.release_order[1]);
    assert_eq!(authority.active.len(), 1);
}

#[test]
fn a_stale_task_lease_prevents_the_resource_submission() {
    let mut authority = Fixture::new();
    authority.stale_stage = Some(Stage::Task);
    let plan = Plan::new(submission(), &[store(2)]).expect("one resource authority");

    assert!(matches!(
        plan.acquire(&mut authority),
        Admission::Refused(Refusal::OwnershipChanged)
    ));
    assert_eq!(authority.called.len(), 1);
    assert_eq!(authority.called[0].stage, Stage::Task);
    assert_eq!(authority.release_order.len(), 1);
    assert_eq!(authority.active.len(), 1, "unrelated grant survives");
}

#[test]
fn a_committed_release_with_a_lost_reply_preserves_its_successor() {
    let mut authority = Fixture::new();
    authority.stop_at = Stage::Combined;
    let plan = Plan::new(submission(), &[store(2)]).expect("one resource authority");
    let Admission::Ready(reservation) = plan.acquire(&mut authority) else {
        panic!("expected the task and resource stages");
    };
    let first_attempt = reservation.grants()[1].clone();
    authority.lose_release_reply_at = Some(Stage::Resources);
    let pending = reservation
        .release(&mut authority)
        .expect("lost release reply");
    assert!(!authority.active.contains(&first_attempt));
    let mut successor_submission = first_attempt.submission;
    successor_submission.attempt = AttemptId::from_bytes([14; 16]);
    let successor = grant(successor_submission);
    authority.active.push(successor.clone());

    assert!(matches!(
        pending.reconcile(&mut authority),
        Admission::Refused(Refusal::Recovered)
    ));
    assert_eq!(authority.active.len(), 2, "successor and unrelated grant");
    assert!(authority.active.contains(&successor));
}
