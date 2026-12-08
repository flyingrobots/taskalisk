use issue_dag_core::IssueRef;
use taskalisk::claim_authority::{
    AcquisitionId, AttemptId, Authority, Eligibility, Evidence, Lease, Mutation, MutationReply,
    Observation, Operation, OperationId, Outcome, Request, ScopeId, StoreId, StoreRevision,
    Subject, Transition, attempt, reconcile, replay,
};

const INSTANT: u64 = 1_000;
const EXPIRY: u64 = 2_000;

struct Fake {
    observation: Observation,
    mutation: Mutation,
    calls: Vec<Request>,
    binding_override: Option<Transition>,
    lose_reply: bool,
    lookup: Option<MutationReply>,
    queried: Vec<Transition>,
}

impl Authority for Fake {
    fn observe(&mut self, _: &Subject) -> Observation {
        self.observation.clone()
    }

    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        self.calls.push(transition.request.clone());
        (!self.lose_reply).then(|| MutationReply {
            transition: self
                .binding_override
                .clone()
                .unwrap_or_else(|| transition.clone()),
            outcome: self.mutation.clone(),
        })
    }

    fn reconcile(&mut self, transition: &Transition) -> Option<MutationReply> {
        self.queried.push(transition.clone());
        self.lookup.clone()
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
    AcquisitionId::from_backend_handle(format!("1000000-10125-{x:010}").as_bytes())
        .expect("Git Locks acquisition ID")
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
        binding_override: None,
        lose_reply: false,
        lookup: None,
        queried: Vec::new(),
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

#[test]
fn an_uncorrelated_grant_leaves_acquisition_unconfirmed() {
    let current = request(Operation::Acquire);
    let mut authority = fake(
        subject(1, 1),
        None,
        Mutation::Granted(Lease::new(acquisition(3), EXPIRY)),
    );
    authority.binding_override = Some(Transition {
        request: current.clone(),
        predecessor: Some(StoreRevision::from_bytes([8; 32])),
    });
    let live = attempt(&mut authority, &current, Eligibility::Eligible);
    assert_eq!(live.receipt().outcome(), Outcome::Unconfirmed);
    assert_eq!(live.receipt().lease(), None);
    assert_eq!(
        replay(&live.to_json().expect("JSON")).expect("replay"),
        *live.receipt()
    );
}

#[test]
fn reconciliation_queries_only_the_exact_original_transition() {
    let current = request(Operation::Acquire);
    let mut authority = fake(subject(1, 1), None, Mutation::Unconfirmed);
    let pending = attempt(&mut authority, &current, Eligibility::Eligible);
    let pending = Evidence::from_json(&pending.to_json().expect("persisted inputs"))
        .expect("load pending transition");
    authority.observation = Observation::available(
        subject(1, 1),
        INSTANT + 1,
        Some(StoreRevision::from_bytes([7; 32])),
        None,
    );
    assert_eq!(reconcile(&mut authority, &pending), pending);
    let original = Transition {
        request: current.clone(),
        predecessor: Some(StoreRevision::from_bytes([9; 32])),
    };
    assert_eq!(authority.queried, vec![original.clone()]);
    authority.lookup = Some(MutationReply {
        transition: original.clone(),
        outcome: Mutation::Contended,
    });
    let resolved = reconcile(&mut authority, &pending);
    assert_eq!(resolved.receipt().outcome(), Outcome::Contended);
    assert_eq!(authority.calls, vec![current]);
    assert_eq!(authority.queried, vec![original.clone(), original]);
    assert_eq!(
        replay(&resolved.to_json().expect("JSON")).expect("replay"),
        *resolved.receipt()
    );
}

#[test]
fn claim_evidence_retains_only_the_public_acquisition_fingerprint() {
    let current = request(Operation::Acquire);
    let handle = b"private-authority-token-or-/private/store/acquisition";
    let granted = AcquisitionId::from_backend_handle(handle).expect("nonempty");
    let mut authority = fake(
        subject(1, 1),
        None,
        Mutation::Granted(Lease::new(granted.clone(), EXPIRY)),
    );
    let live = attempt(&mut authority, &current, Eligibility::Eligible);
    let retained = live.to_json().expect("JSON");
    assert!(!retained.contains("private-authority-token"));
    assert!(!retained.contains("/private/store"));
    assert_eq!(live.receipt().lease(), Some((&granted, EXPIRY)));
    assert_eq!(replay(&retained).expect("replay"), *live.receipt());
}

#[test]
fn canonical_address_drift_and_different_coordinated_identity_are_distinct_refusals() {
    let coordinated = |id, address| {
        Subject::github_com(
            ScopeId::from_bytes([1; 16]),
            StoreId::from_bytes([1; 16]),
            std::num::NonZeroU64::new(id).expect("ID"),
            IssueRef::parse(address).expect("address"),
        )
    };
    let mut current = request(Operation::Acquire);
    current.subject = coordinated(42, "example/taskalisk#12");
    for (observed, reason) in [
        (
            coordinated(42, "example/moved#12"),
            "canonical_address_changed",
        ),
        (
            coordinated(43, "example/taskalisk#12"),
            "scope_or_task_changed",
        ),
    ] {
        let mut authority = fake(observed, None, Mutation::Unconfirmed);
        let live = attempt(&mut authority, &current, Eligibility::Eligible);
        let json: serde_json::Value =
            serde_json::from_str(&live.to_json().expect("JSON")).expect("object");
        assert_eq!(live.receipt().outcome(), Outcome::Ineligible);
        assert_eq!(json["receipt"]["reason"], reason);
        assert_eq!(authority.calls, Vec::<Request>::new());
    }
}

#[test]
fn produced_records_match_the_published_evidence_schema() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let current = request(Operation::Acquire);
    let mut authority = fake(subject(1, 1), None, Mutation::Unconfirmed);
    let pending = attempt(&mut authority, &current, Eligibility::Eligible);
    let mut second = current.clone();
    second.attempt = AttemptId::from_bytes([3; 16]);
    authority.mutation = Mutation::Granted(Lease::new(acquisition(5), EXPIRY));
    let acquired = attempt(&mut authority, &second, Eligibility::Eligible);
    let mut expired = fake(
        subject(1, 1),
        Some(Lease::new(acquisition(5), INSTANT)),
        Mutation::Released(acquisition(5)),
    );
    let recovered = attempt(
        &mut expired,
        &request(Operation::Recover(acquisition(5))),
        Eligibility::Eligible,
    );
    let records = [
        pending,
        acquired,
        attempt(&mut authority, &current, Eligibility::Ineligible),
        recovered,
    ];
    let mut validator = Command::new("python3")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .arg("-c")
        .arg(
            r"
import json, pathlib, sys
sys.path.insert(0, 'tests/vendor/parley')
from parley_emit import check_record
schema = json.loads(pathlib.Path('docs/topics/output/task-claim-evidence.schema.json').read_text())
defs = schema.pop('$defs')
def expand(node):
    if isinstance(node, list):
        return [expand(item) for item in node]
    if isinstance(node, dict):
        if '$ref' in node:
            return expand(defs[node['$ref'].removeprefix('#/$defs/')])
        return {key: expand(value) for key, value in node.items()}
    return node
expanded = expand(schema)
for record in sys.stdin:
    value = json.loads(record)
    checked = check_record(value, expanded)
    assert checked.ok, checked
    edge = value['request']['subject']['task']
    edge['issue'] = 'example/taskalisk#2147483647'
    assert check_record(value, expanded).ok
    edge['issue'] = 'example/taskalisk#2147483648'
    assert not check_record(value, expanded).ok
    edge['issue'] = 'example/taskalisk#12'
    value['receipt']['reason'] = 'invalid-reason'
    assert not check_record(value, expanded).ok
",
        )
        .stdin(Stdio::piped())
        .spawn()
        .expect("vendored schema validator");
    let mut stdin = validator.stdin.take().expect("validator stdin");
    for record in &records {
        writeln!(stdin, "{}", record.to_json().expect("record")).expect("write record");
    }
    drop(stdin);
    assert!(validator.wait().expect("schema validator exit").success());
}

#[test]
fn replay_requires_explicit_nullable_evidence() {
    let current = request(Operation::Acquire);
    let mut authority = fake(subject(1, 1), None, Mutation::Unconfirmed);
    authority.observation = Observation::available(subject(1, 1), INSTANT, None, None);
    let complete = attempt(&mut authority, &current, Eligibility::Eligible);
    let value: serde_json::Value =
        serde_json::from_str(&complete.to_json().expect("JSON")).expect("evidence");

    for (parent, field) in [
        ("/observation", "lease"),
        ("/observation", "revision"),
        ("/mutation", "reply"),
        ("/mutation/reply/transition", "predecessor"),
        ("/receipt", "acquisition"),
        ("/receipt", "expires_at"),
    ] {
        let mut incomplete = value.clone();
        assert!(
            incomplete
                .pointer_mut(parent)
                .expect("parent")
                .as_object_mut()
                .expect("object")
                .remove(field)
                .is_some()
        );
        assert_eq!(
            replay(&incomplete.to_string()),
            Err(taskalisk::claim_authority::ReplayError::InvalidEvidence),
            "{parent}/{field}"
        );
    }
}

#[test]
fn replay_rejects_surplus_fields_and_unredacted_foreign_observations() {
    use serde_json::json;
    let current = request(Operation::Acquire);
    let mut authority = fake(
        subject(1, 2),
        Some(Lease::new(acquisition(2), EXPIRY)),
        Mutation::Unconfirmed,
    );
    let refused = attempt(&mut authority, &current, Eligibility::Eligible);
    let value: serde_json::Value =
        serde_json::from_str(&refused.to_json().expect("JSON")).expect("evidence");
    for observation in [
        json!({"kind":"foreign", "lease": null}),
        serde_json::to_value(&authority.observation).expect("foreign observation"),
    ] {
        let mut malformed = value.clone();
        malformed["observation"] = observation;
        assert_eq!(
            replay(&malformed.to_string()),
            Err(taskalisk::claim_authority::ReplayError::InvalidEvidence)
        );
    }
    let mut malformed = value;
    malformed["request"]["operation"]["acquisition"] = serde_json::Value::Null;
    assert_eq!(
        replay(&malformed.to_string()),
        Err(taskalisk::claim_authority::ReplayError::InvalidEvidence)
    );
}

#[test]
fn a_late_reconciled_grant_describes_the_original_transition() {
    let current = request(Operation::Acquire);
    let mut authority = fake(subject(1, 1), None, Mutation::Unconfirmed);
    let pending = attempt(&mut authority, &current, Eligibility::Eligible);
    let historical = acquisition(6);
    authority.observation = Observation::available(
        subject(1, 1),
        EXPIRY + 1,
        Some(StoreRevision::from_bytes([7; 32])),
        Some(Lease::new(acquisition(7), EXPIRY + 100)),
    );
    authority.lookup = Some(MutationReply {
        transition: Transition {
            request: current.clone(),
            predecessor: Some(StoreRevision::from_bytes([9; 32])),
        },
        outcome: Mutation::Granted(Lease::new(historical.clone(), EXPIRY)),
    });
    let receipt = reconcile(&mut authority, &pending);
    assert_eq!(receipt.receipt().outcome(), Outcome::Acquired);
    assert_eq!(receipt.receipt().observed_at(), Some(INSTANT));
    assert_eq!(receipt.receipt().lease(), Some((&historical, EXPIRY)));
    assert_eq!(authority.calls, vec![current]);
}

#[test]
fn an_acquire_without_a_lease_cannot_be_confirmed_as_superseded_or_expired() {
    let current = request(Operation::Acquire);
    for outcome in [
        Mutation::Superseded,
        Mutation::Expired,
        Mutation::Released(acquisition(4)),
    ] {
        let mut authority = fake(subject(1, 1), None, outcome.clone());
        let pending = attempt(&mut authority, &current, Eligibility::Eligible);
        assert_eq!(pending.receipt().outcome(), Outcome::Unconfirmed);
        let mut authority = fake(subject(1, 1), None, Mutation::Unconfirmed);
        authority.lose_reply = true;
        let pending = attempt(&mut authority, &current, Eligibility::Eligible);
        authority.lookup = Some(MutationReply {
            transition: Transition {
                request: current.clone(),
                predecessor: Some(StoreRevision::from_bytes([9; 32])),
            },
            outcome,
        });
        assert_eq!(reconcile(&mut authority, &pending), pending);
        assert_eq!(authority.queried.len(), 1);
    }
}

#[test]
fn a_lookup_that_still_reports_unknown_preserves_the_lost_reply_record() {
    let current = request(Operation::Acquire);
    let mut authority = fake(subject(1, 1), None, Mutation::Unconfirmed);
    authority.lose_reply = true;
    let pending = attempt(&mut authority, &current, Eligibility::Eligible);
    authority.lookup = Some(MutationReply {
        transition: Transition {
            request: current.clone(),
            predecessor: Some(StoreRevision::from_bytes([9; 32])),
        },
        outcome: Mutation::Unconfirmed,
    });
    assert_eq!(pending.receipt().outcome(), Outcome::Unconfirmed);
    assert_eq!(reconcile(&mut authority, &pending), pending);
    assert_eq!(authority.calls, vec![current]);
    assert_eq!(authority.queried.len(), 1);
}

/// A store that keys each lease by its subject's task key, as a local
/// claim store does (ADR 0015 D2). It answers for the requested key and
/// resolves no repository alias.
struct KeyedStore {
    held: Subject,
    lease: Lease,
    calls: Vec<Request>,
}

impl Authority for KeyedStore {
    fn observe(&mut self, subject: &Subject) -> Observation {
        if self.held.same_authority_task(subject) {
            Observation::available(
                self.held.clone(),
                INSTANT,
                Some(StoreRevision::from_bytes([9; 32])),
                Some(self.lease.clone()),
            )
        } else {
            Observation::available(subject.clone(), INSTANT, None, None)
        }
    }

    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        self.calls.push(transition.request.clone());
        None
    }

    fn reconcile(&mut self, _: &Transition) -> Option<MutationReply> {
        None
    }
}

/// A local lease taken before a repository move is held under the
/// historical task key. Renewing it under the destination address finds no
/// lease under that key, so the renewal is superseded without a mutation.
/// The same store reaches its mutation for the historical key, which shows
/// the lease is present and only the key differs.
#[test]
fn a_local_lease_under_the_historical_key_is_not_renewed_under_the_canonical_key() {
    let scope = ScopeId::from_bytes([1; 16]);
    let store = StoreId::from_bytes([1; 16]);
    let historical = IssueRef::parse("example/taskalisk#12").expect("historical address");
    let canonical = IssueRef::parse("moved/taskalisk#12").expect("destination address");
    let held = acquisition(5);
    let renew = |issue: &IssueRef| {
        Request::new(
            Subject::local(scope, store, issue.clone()),
            OperationId::from_bytes([6; 16]),
            AttemptId::from_bytes([8; 16]),
            Operation::Renew(held.clone()),
        )
    };
    let mut authority = KeyedStore {
        held: Subject::local(scope, store, historical.clone()),
        lease: Lease::new(held.clone(), EXPIRY),
        calls: Vec::new(),
    };

    let moved = attempt(&mut authority, &renew(&canonical), Eligibility::Eligible);
    let json: serde_json::Value =
        serde_json::from_str(&moved.to_json().expect("JSON")).expect("object");
    assert_eq!(moved.receipt().outcome(), Outcome::Superseded);
    assert_eq!(json["receipt"]["reason"], "acquisition_changed");
    assert_eq!(authority.calls, Vec::<Request>::new());

    let control = renew(&historical);
    attempt(&mut authority, &control, Eligibility::Eligible);
    assert_eq!(authority.calls, vec![control]);
}

/// A coordinated lease is keyed by the stable issue ID and records the
/// address it was taken under. Renewing it under the destination address
/// is refused as an address change, without a mutation (ADR 0015 D2).
#[test]
fn a_coordinated_lease_is_not_renewed_after_its_canonical_address_changed() {
    let scope = ScopeId::from_bytes([1; 16]);
    let store = StoreId::from_bytes([1; 16]);
    let id = std::num::NonZeroU64::new(42).expect("issue ID");
    let historical = IssueRef::parse("example/taskalisk#12").expect("historical address");
    let canonical = IssueRef::parse("moved/taskalisk#12").expect("destination address");
    let held = acquisition(5);
    let resume = Request::new(
        Subject::github_com(scope, store, id, canonical),
        OperationId::from_bytes([6; 16]),
        AttemptId::from_bytes([8; 16]),
        Operation::Renew(held.clone()),
    );
    let mut authority = fake(
        Subject::github_com(scope, store, id, historical),
        Some(Lease::new(held.clone(), EXPIRY)),
        Mutation::Granted(Lease::new(held, EXPIRY + 1)),
    );
    let live = attempt(&mut authority, &resume, Eligibility::Eligible);
    let json: serde_json::Value =
        serde_json::from_str(&live.to_json().expect("JSON")).expect("object");
    assert_eq!(live.receipt().outcome(), Outcome::Ineligible);
    assert_eq!(json["receipt"]["reason"], "canonical_address_changed");
    assert_eq!(authority.calls, Vec::<Request>::new());
}

#[test]
fn recovery_clears_only_the_current_acquisition_after_its_deadline() {
    let operation = Operation::Recover(acquisition(5));

    // A live lease is held: nothing is submitted.
    let mut live = fake(
        subject(1, 1),
        Some(Lease::new(acquisition(5), EXPIRY)),
        Mutation::Released(acquisition(5)),
    );
    let held = attempt(
        &mut live,
        &request(operation.clone()),
        Eligibility::Eligible,
    );
    assert_eq!(held.receipt().outcome(), Outcome::Held);
    assert_eq!(live.calls, Vec::new());

    // Another acquisition is current: nothing is submitted.
    let mut other = fake(
        subject(1, 1),
        Some(Lease::new(acquisition(6), INSTANT)),
        Mutation::Released(acquisition(5)),
    );
    let superseded = attempt(
        &mut other,
        &request(operation.clone()),
        Eligibility::Eligible,
    );
    assert_eq!(superseded.receipt().outcome(), Outcome::Superseded);
    assert_eq!(other.calls, Vec::new());

    // The named lease has passed its deadline: recovery is submitted and
    // needs no eligibility, as a release does.
    let mut expired = fake(
        subject(1, 1),
        Some(Lease::new(acquisition(5), INSTANT)),
        Mutation::Released(acquisition(5)),
    );
    let recovered = attempt(&mut expired, &request(operation), Eligibility::Unavailable);
    assert_eq!(recovered.receipt().outcome(), Outcome::Released);
    assert_eq!(expired.calls.len(), 1);
    let replayed = replay(&recovered.to_json().expect("record")).expect("replay");
    assert_eq!(replayed.outcome(), Outcome::Released);
}
