use issue_dag_core::IssueRef;
use taskalisk::claim_authority::{
    AcquisitionId, AttemptId, Authority, Eligibility, Lease, Mutation, Observation, Operation,
    Outcome, Request, ScopeId, StoreId, Subject, attempt, replay,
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
    Request::new(subject(1, 1), AttemptId::from_bytes([8; 16]), operation)
}

fn acquisition(x: u8) -> AcquisitionId {
    AcquisitionId::parse(&format!("1000000-10125-{x:010}")).expect("Git Locks acquisition ID")
}

fn fake(observed: Subject, lease: Option<Lease>, mutation: Mutation) -> Fake {
    Fake {
        observation: Observation::available(observed, INSTANT, lease),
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
        assert!(authority.calls.is_empty());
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
        assert!(authority.calls.is_empty());
    }
}
