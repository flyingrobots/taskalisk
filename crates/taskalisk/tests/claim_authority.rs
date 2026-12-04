use issue_dag_core::IssueRef;
use taskalisk::claim_authority::{
    AcquisitionId, AttemptId, Authority, Eligibility, Lease, Mutation, Observation, Operation,
    OperationId, Outcome, Request, ScopeId, StoreId, StoreRevision, Subject, attempt, replay,
};

const INSTANT: u64 = 1_000;
const EXPIRY: u64 = 2_000;

struct Fake {
    observation: Observation,
    mutation: Mutation,
    calls: Vec<Request>,
}

impl Authority for Fake {
    fn observe(&mut self, _: &Subject) -> Observation {
        self.observation.clone()
    }

    fn mutate(&mut self, request: &Request, _: &Observation) -> Mutation {
        self.calls.push(request.clone());
        self.mutation.clone()
    }
}

fn subject(scope: u8, store: u8) -> Subject {
    Subject::local(
        ScopeId::from_bytes([scope; 16]),
        StoreId::from_bytes([store; 16]),
        IssueRef::parse("example/taskalisk#12").expect("canonical issue"),
    )
}

fn request(operation: Operation) -> Request {
    Request::new(
        subject(1, 1),
        OperationId::from_bytes([6; 16]),
        AttemptId::from_bytes([8; 16]),
        operation,
    )
}

fn acquisition(x: u8) -> AcquisitionId {
    AcquisitionId::parse(&format!("1000000-10125-{x:010}")).expect("Git Locks acquisition ID")
}

const fn fake(observed: Subject, lease: Option<Lease>, mutation: Mutation) -> Fake {
    Fake {
        observation: Observation::available(
            observed,
            INSTANT,
            Some(StoreRevision::from_bytes([9; 32])),
            lease,
        ),
        mutation,
        calls: Vec::new(),
    }
}

#[test]
fn a_lost_acquire_reply_is_unconfirmed_in_live_and_replayed_evidence() {
    let request = request(Operation::Acquire);
    let mut authority = fake(subject(1, 1), None, Mutation::Unconfirmed);
    let live = attempt(&mut authority, &request, Eligibility::Eligible);
    assert_eq!(live.receipt().outcome(), Outcome::Unconfirmed);
    assert_eq!(authority.calls, vec![request]);

    let stored = live.to_json().expect("serializable replay evidence");
    let receipt = replay(&stored).expect("offline result");
    assert_eq!(receipt, *live.receipt());
    assert_eq!(receipt.outcome(), Outcome::Unconfirmed);
}

#[test]
fn a_cross_scope_or_cross_store_observation_refuses_before_mutation() {
    let request = request(Operation::Acquire);
    for observed in [subject(2, 1), subject(1, 2)] {
        let grant = Lease::new(acquisition(4), EXPIRY);
        let mut authority = fake(observed, None, Mutation::Granted(grant));
        let live = attempt(&mut authority, &request, Eligibility::Eligible);
        assert_eq!(live.receipt().outcome(), Outcome::Ineligible);
        assert_eq!(authority.calls, Vec::<Request>::new());
    }
}

#[test]
fn stale_renew_and_release_refuse_before_mutation() {
    for operation in [
        Operation::Renew(acquisition(7)),
        Operation::Release(acquisition(7)),
    ] {
        let request = request(operation);
        let current = Lease::new(acquisition(9), EXPIRY);
        let mut authority = fake(subject(1, 1), Some(current), Mutation::Unconfirmed);
        let live = attempt(&mut authority, &request, Eligibility::Eligible);
        assert_eq!(live.receipt().outcome(), Outcome::Superseded);
        assert_eq!(authority.calls, Vec::<Request>::new());
    }
}

#[test]
fn eligibility_and_observation_outcomes_prevent_unadmitted_acquisition() {
    let request = request(Operation::Acquire);
    for (lease, eligibility, available, expected) in [
        (None, Eligibility::Ineligible, true, Outcome::Ineligible),
        (None, Eligibility::Unavailable, true, Outcome::Unavailable),
        (None, Eligibility::Eligible, false, Outcome::Unavailable),
        (
            Some(Lease::new(acquisition(2), EXPIRY)),
            Eligibility::Eligible,
            true,
            Outcome::Contended,
        ),
        (
            Some(Lease::new(acquisition(2), INSTANT)),
            Eligibility::Eligible,
            true,
            Outcome::Expired,
        ),
    ] {
        let mut authority = fake(subject(1, 1), lease, Mutation::Unconfirmed);
        if !available {
            authority.observation = Observation::Unavailable;
        }
        let live = attempt(&mut authority, &request, eligibility);
        assert_eq!(live.receipt().outcome(), expected);
        assert_eq!(authority.calls, Vec::<Request>::new());
    }
}

#[test]
fn a_confirmed_acquisition_records_authority_time_and_exact_identity() {
    let request = request(Operation::Acquire);
    let granted = acquisition(4);
    let mut authority = fake(
        subject(1, 1),
        None,
        Mutation::Granted(Lease::new(granted.clone(), EXPIRY)),
    );
    let live = attempt(&mut authority, &request, Eligibility::Eligible);
    assert_eq!(live.receipt().outcome(), Outcome::Acquired);
    assert_eq!(live.receipt().observed_at(), Some(INSTANT));
    assert_eq!(live.receipt().lease(), Some((&granted, EXPIRY)));
    assert_eq!(authority.calls, vec![request]);

    let raw = live.to_json().expect("retained inputs");
    let mut tampered: serde_json::Value = serde_json::from_str(&raw).expect("JSON");
    tampered["receipt"]["outcome"] = serde_json::json!("free");
    assert_eq!(
        replay(&tampered.to_string()),
        Err(taskalisk::claim_authority::ReplayError::ResultMismatch)
    );
}

#[test]
fn a_live_lease_requires_a_known_predecessor_before_mutation() {
    let current = acquisition(3);
    let request = request(Operation::Renew(current.clone()));
    let mut authority = fake(
        subject(1, 1),
        None,
        Mutation::Granted(Lease::new(current.clone(), EXPIRY + 1)),
    );
    authority.observation = Observation::available(
        subject(1, 1),
        INSTANT,
        None,
        Some(Lease::new(current, EXPIRY)),
    );
    let live = attempt(&mut authority, &request, Eligibility::Eligible);
    assert_eq!(live.receipt().outcome(), Outcome::Unavailable);
    assert_eq!(authority.calls, Vec::<Request>::new());
}
