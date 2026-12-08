//! Protected task writes go through the trusted publisher
//! (flyingrobots/taskalisk#194, ADR 0015 C14 and D7).
//!
//! The issue source, the claim acquisition and the forge are scripted, so a
//! test can lose a reply, close the issue during a write, or restart the
//! publisher on the same ledger at a chosen moment.

#![cfg(unix)]

use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, IssueState};
use taskalisk::claim_authority::{AcquisitionId, OperationId};
use taskalisk::claim_watch::{
    Acquisition, ClaimWatch, DraftReading, EligibilitySource, Expected, ExpectedDraft, Grant,
    Ineligible, IssueReading, Ownership, Policy, StopReason, approval_digest,
};
use taskalisk::publisher::{
    Disposition, EffectRecord, Forge, LEDGER_FORMAT, Lookup, ProtectedRequest, Publication,
    PublicationKind, Published, Publisher, PublisherError, Reconciled, Sent, inspect,
};

const BODY: &str = "## Outcome\n\nA protected task write has a durable disposition.\n";

const POLICY: Policy = Policy {
    poll_interval: Duration::from_millis(50),
    read_deadline: Duration::from_millis(500),
    stop_margin: Duration::from_millis(100),
};

fn task() -> IssueRef {
    IssueRef::parse("flyingrobots/taskalisk#194").expect("canonical issue")
}

fn acquisition(tag: &[u8]) -> AcquisitionId {
    AcquisitionId::from_backend_handle(tag).expect("non-empty handle")
}

fn request(acquisition: AcquisitionId) -> ProtectedRequest {
    ProtectedRequest {
        task: task(),
        acquisition,
    }
}

fn push(operation: u8) -> Publication {
    Publication {
        operation: OperationId::from_bytes([operation; 16]),
        kind: PublicationKind::Push,
        target: "task/194-trusted-publisher-gate".to_owned(),
        content: "0123456789abcdef0123456789abcdef01234567".to_owned(),
    }
}

/// An issue that a test can close at any moment.
struct ScriptedIssue(Mutex<IssueState>);

impl ScriptedIssue {
    fn open() -> Arc<Self> {
        Arc::new(Self(Mutex::new(IssueState::Open)))
    }

    fn close(&self) {
        *self.0.lock().expect("scripted issue") = IssueState::Closed;
    }
}

impl EligibilitySource for ScriptedIssue {
    fn issue(&self, _issue: &IssueRef, _deadline: Instant) -> Option<IssueReading> {
        Some(IssueReading {
            address: task(),
            state: *self.0.lock().expect("scripted issue"),
            body: BODY.to_owned(),
        })
    }

    fn draft(&self, _draft: &ExpectedDraft, _deadline: Instant) -> Option<DraftReading> {
        None
    }
}

/// The claim authority's answer, fixed per test.
struct ScriptedAcquisition(Ownership);

impl Acquisition for ScriptedAcquisition {
    fn confirm(&mut self, _deadline: Instant) -> Ownership {
        self.0
    }
}

fn watch<'a>(
    source: &'a ScriptedIssue,
    acquisition: &'a mut ScriptedAcquisition,
) -> ClaimWatch<'a> {
    ClaimWatch::new(
        Expected::start(task(), approval_digest(BODY)),
        source,
        acquisition,
        Grant::new(Instant::now(), Duration::from_secs(60)),
        POLICY,
    )
}

type Hook = Box<dyn Fn(&Publication) + Send + Sync>;

/// A forge with scripted replies that records every write it is asked to
/// send. The hook runs inside `send`, before the reply.
#[derive(Default)]
struct ScriptedForge {
    sent: Mutex<Vec<Publication>>,
    replies: Mutex<VecDeque<Sent>>,
    lookups: Mutex<VecDeque<Lookup>>,
    looked_up: Mutex<Vec<EffectRecord>>,
    hook: Option<Hook>,
}

impl ScriptedForge {
    fn replying(replies: impl IntoIterator<Item = Sent>) -> Self {
        Self {
            replies: Mutex::new(replies.into_iter().collect()),
            ..Self::default()
        }
    }

    fn with_hook(mut self, hook: impl Fn(&Publication) + Send + Sync + 'static) -> Self {
        self.hook = Some(Box::new(hook));
        self
    }

    fn answer_lookups(&self, lookups: impl IntoIterator<Item = Lookup>) {
        self.lookups.lock().expect("lookups").extend(lookups);
    }

    fn sent(&self) -> usize {
        self.sent.lock().expect("sent").len()
    }
}

impl Forge for ScriptedForge {
    fn send(&self, publication: &Publication) -> Sent {
        self.sent.lock().expect("sent").push(publication.clone());
        if let Some(hook) = &self.hook {
            hook(publication);
        }
        self.replies
            .lock()
            .expect("replies")
            .pop_front()
            .expect("a scripted reply for every send")
    }

    fn reconcile(&self, effect: &EffectRecord) -> Lookup {
        self.looked_up
            .lock()
            .expect("looked up")
            .push(effect.clone());
        self.lookups
            .lock()
            .expect("lookups")
            .pop_front()
            .unwrap_or(Lookup::Unknown)
    }
}

fn ledger() -> tempfile::TempDir {
    tempfile::tempdir().expect("scratch ledger")
}

fn pending(directory: &Path) -> Vec<EffectRecord> {
    inspect(directory, &task())
        .expect("readable ledger")
        .pending
}

// Acceptance 1: an early stale request cannot create a worktree, start the
// worker or publish. Workers have no protected write token.

#[test]
fn an_early_stale_request_cannot_set_up_launch_or_publish() {
    let directory = ledger();
    let publisher =
        Publisher::open(directory.path(), ScriptedForge::default()).expect("open publisher");
    let old = acquisition(b"old");
    let current = acquisition(b"current");
    let source = ScriptedIssue::open();
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let watch = watch(&source, &mut owned);

    // Early: a request that arrives before any acquisition was transferred in.
    assert_eq!(
        publisher.setup(&request(old.clone()), &watch, || panic!("worktree created")),
        Err(PublisherError::Stale)
    );

    publisher
        .transfer(&task(), None, old.clone())
        .expect("first holder");
    publisher
        .transfer(&task(), Some(&old), current.clone())
        .expect("successor holder");

    // Late: the predecessor's request after the transfer, even though its own
    // watch still believes the claim is current.
    let stale = request(old);
    assert_eq!(
        publisher.setup(&stale, &watch, || panic!("worktree created")),
        Err(PublisherError::Stale)
    );
    assert_eq!(
        publisher
            .launch(&stale, &watch, |_| panic!("worker started"))
            .map(|run| run.output),
        Err(PublisherError::Stale)
    );
    assert_eq!(
        publisher.publish(&stale, &watch, &push(1)),
        Err(PublisherError::Stale)
    );
    assert_eq!(
        publisher.forge().sent(),
        0,
        "a stale request reached the forge"
    );
    assert_eq!(pending(directory.path()), Vec::<EffectRecord>::new());
    assert!(watch.admitted().is_empty(), "a stale request was admitted");

    // The holder's own request is admitted.
    assert_eq!(
        publisher.setup(&request(current), &watch, || "worktree"),
        Ok("worktree")
    );
}

#[test]
fn a_lost_acquisition_at_the_authority_refuses_the_holder_at_the_point_of_use() {
    let directory = ledger();
    let publisher =
        Publisher::open(directory.path(), ScriptedForge::default()).expect("open publisher");
    let held = acquisition(b"held");
    publisher
        .transfer(&task(), None, held.clone())
        .expect("holder");
    let source = ScriptedIssue::open();
    let mut lost = ScriptedAcquisition(Ownership::Lost);
    let watch = watch(&source, &mut lost);

    let refused = Err(PublisherError::Stopped(StopReason::AcquisitionLost));
    assert_eq!(
        publisher.setup(&request(held.clone()), &watch, || panic!(
            "worktree created"
        )),
        refused
    );
    assert_eq!(
        publisher
            .launch(&request(held.clone()), &watch, |_| panic!("worker started"))
            .map(|run| run.output),
        refused
    );
    assert_eq!(publisher.publish(&request(held), &watch, &push(1)), refused);
    assert_eq!(publisher.forge().sent(), 0);
    assert_eq!(pending(directory.path()), Vec::<EffectRecord>::new());
}

#[test]
fn a_request_for_another_task_is_refused() {
    let directory = ledger();
    let publisher =
        Publisher::open(directory.path(), ScriptedForge::default()).expect("open publisher");
    let held = acquisition(b"held");
    let other = IssueRef::parse("flyingrobots/taskalisk#193").expect("other task");
    publisher
        .transfer(&other, None, held.clone())
        .expect("holder of the other task");
    let source = ScriptedIssue::open();
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let watch = watch(&source, &mut owned);

    let foreign = ProtectedRequest {
        task: other,
        acquisition: held,
    };
    assert_eq!(
        publisher.publish(&foreign, &watch, &push(1)),
        Err(PublisherError::InvalidRequest)
    );
    assert_eq!(publisher.forge().sent(), 0);
}

#[test]
fn the_intent_is_on_stable_storage_before_the_write_is_sent() {
    let directory = ledger();
    let observed = Arc::new(Mutex::new(None));
    let seen = Arc::clone(&observed);
    let path = directory.path().to_path_buf();
    let forge = ScriptedForge::replying([Sent::Applied {
        provider_operation: Some("commit-0123".to_owned()),
    }])
    .with_hook(move |_| {
        *seen.lock().expect("observed") = Some(inspect(&path, &task()).expect("ledger in send"));
    });
    let publisher = Publisher::open(directory.path(), forge).expect("open publisher");
    let held = acquisition(b"held");
    publisher
        .transfer(&task(), None, held.clone())
        .expect("holder");
    let source = ScriptedIssue::open();
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let watch = watch(&source, &mut owned);

    assert_eq!(
        publisher.publish(&request(held.clone()), &watch, &push(7)),
        Ok(Published::Applied {
            provider_operation: Some("commit-0123".to_owned())
        })
    );

    let during = observed
        .lock()
        .expect("observed")
        .clone()
        .expect("the forge was called");
    assert_eq!(during.format, LEDGER_FORMAT);
    assert_eq!(during.task, "flyingrobots/taskalisk#194");
    let [intent] = during.pending.as_slice() else {
        panic!("one pending intent while sending: {during:?}");
    };
    assert_eq!(intent.operation, OperationId::from_bytes([7; 16]));
    assert_eq!(intent.acquisition, held);
    assert_eq!(intent.kind, PublicationKind::Push);
    assert_eq!(intent.disposition, None);
    assert_eq!(intent.content_sha256.len(), 64);
    assert!(
        !serde_json::to_string(&during)
            .expect("ledger json")
            .contains(&push(7).content),
        "the ledger keeps only the content digest"
    );

    let after = inspect(directory.path(), &task()).expect("ledger after send");
    assert_eq!(after.pending, Vec::<EffectRecord>::new());
    let [settled] = after.settled.as_slice() else {
        panic!("one settled write: {after:?}");
    };
    assert_eq!(settled.disposition, Some(Disposition::Applied));
    assert_eq!(settled.provider_operation.as_deref(), Some("commit-0123"));
}

// Acceptance 2: a lost Git or GitHub reply holds successor publication
// until the recorded operation is reconciled.

#[test]
fn a_lost_reply_holds_successor_publication_until_it_is_reconciled() {
    let directory = ledger();
    let forge = ScriptedForge::replying([
        Sent::Unconfirmed {
            provider_operation: Some("request-1".to_owned()),
        },
        Sent::Applied {
            provider_operation: None,
        },
    ]);
    let publisher = Publisher::open(directory.path(), forge).expect("open publisher");
    let first = acquisition(b"first");
    let successor = acquisition(b"successor");
    publisher
        .transfer(&task(), None, first.clone())
        .expect("first holder");
    let source = ScriptedIssue::open();
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let watch = watch(&source, &mut owned);

    assert_eq!(
        publisher.publish(&request(first.clone()), &watch, &push(1)),
        Ok(Published::Unconfirmed)
    );
    let [held] = pending(directory.path())
        .try_into()
        .expect("one pending write");
    assert_eq!(held.provider_operation.as_deref(), Some("request-1"));

    // Neither the holder nor a successor gets past the unresolved write.
    let blocked = Err(PublisherError::ReconciliationRequired);
    assert_eq!(
        publisher.publish(&request(first.clone()), &watch, &push(2)),
        blocked
    );
    assert_eq!(
        publisher.transfer(&task(), Some(&first), successor.clone()),
        blocked.map(|_: Published| ())
    );
    assert_eq!(
        publisher.release(&task(), &first),
        Err(PublisherError::ReconciliationRequired)
    );
    assert_eq!(publisher.forge().sent(), 1);

    // An empty lookup is not absence.
    publisher.forge().answer_lookups([Lookup::Unknown]);
    assert_eq!(
        publisher.reconcile(&task()),
        Ok(Reconciled {
            settled: 0,
            remaining: 1
        })
    );
    assert_eq!(
        publisher.transfer(&task(), Some(&first), successor.clone()),
        Err(PublisherError::ReconciliationRequired)
    );

    publisher.forge().answer_lookups([Lookup::Applied {
        provider_operation: Some("request-1".to_owned()),
    }]);
    assert_eq!(
        publisher.reconcile(&task()),
        Ok(Reconciled {
            settled: 1,
            remaining: 0
        })
    );
    let looked_up = publisher.forge().looked_up.lock().expect("lookups").clone();
    assert!(
        looked_up.iter().all(
            |effect| effect.operation == OperationId::from_bytes([1; 16])
                && effect.provider_operation.as_deref() == Some("request-1")
        ),
        "reconciliation looks up the recorded operation: {looked_up:?}"
    );
    let settled = inspect(directory.path(), &task()).expect("ledger").settled;
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0].disposition, Some(Disposition::Applied));

    publisher
        .transfer(&task(), Some(&first), successor.clone())
        .expect("successor after reconciliation");
    assert_eq!(
        publisher.publish(&request(successor), &watch, &push(3)),
        Ok(Published::Applied {
            provider_operation: None
        })
    );
}

#[test]
fn a_refused_write_settles_as_not_applied() {
    let directory = ledger();
    let publisher = Publisher::open(
        directory.path(),
        ScriptedForge::replying([Sent::NotApplied]),
    )
    .expect("open publisher");
    let held = acquisition(b"held");
    publisher
        .transfer(&task(), None, held.clone())
        .expect("holder");
    let source = ScriptedIssue::open();
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let watch = watch(&source, &mut owned);

    assert_eq!(
        publisher.publish(&request(held.clone()), &watch, &push(1)),
        Ok(Published::NotApplied)
    );
    let after = inspect(directory.path(), &task()).expect("ledger");
    assert_eq!(after.pending, Vec::<EffectRecord>::new());
    assert_eq!(after.settled[0].disposition, Some(Disposition::NotApplied));
    // The same operation ID is never sent twice.
    assert_eq!(
        publisher.publish(&request(held), &watch, &push(1)),
        Err(PublisherError::InvalidRequest)
    );
}

#[test]
fn claim_transfer_waits_for_publication_admission_on_the_same_task() {
    let directory = ledger();
    let (entered_tx, entered) = mpsc::channel::<()>();
    let (release, release_rx) = mpsc::channel::<Sent>();
    let release_rx = Mutex::new(release_rx);
    let entered_tx = Mutex::new(entered_tx);
    let forge = BlockingForge {
        entered: entered_tx,
        release: release_rx,
    };
    let publisher = Publisher::open(directory.path(), forge).expect("open publisher");
    let first = acquisition(b"first");
    let successor = acquisition(b"successor");
    publisher
        .transfer(&task(), None, first.clone())
        .expect("first holder");
    let source = ScriptedIssue::open();
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let watch = watch(&source, &mut owned);

    thread::scope(|scope| {
        let publishing =
            scope.spawn(|| publisher.publish(&request(first.clone()), &watch, &push(1)));
        entered
            .recv_timeout(Duration::from_secs(5))
            .expect("the write reached the forge");
        let (done_tx, done) = mpsc::channel();
        let (publisher, first, successor) = (&publisher, &first, &successor);
        scope.spawn(move || {
            let result = publisher.transfer(&task(), Some(first), successor.clone());
            done_tx.send(result).expect("report transfer");
        });
        assert_eq!(
            done.recv_timeout(Duration::from_millis(300)),
            Err(RecvTimeoutError::Timeout),
            "the transfer ran while a write was being admitted"
        );
        release
            .send(Sent::Applied {
                provider_operation: None,
            })
            .expect("release the write");
        assert_eq!(
            publishing.join().expect("publish thread"),
            Ok(Published::Applied {
                provider_operation: None
            })
        );
        assert_eq!(
            done.recv_timeout(Duration::from_secs(5)),
            Ok(Ok(())),
            "the transfer follows the settled write"
        );
    });
}

/// A forge whose `send` waits until the test releases it.
struct BlockingForge {
    entered: Mutex<Sender<()>>,
    release: Mutex<Receiver<Sent>>,
}

impl Forge for BlockingForge {
    fn send(&self, _publication: &Publication) -> Sent {
        self.entered
            .lock()
            .expect("entered")
            .send(())
            .expect("signal entry");
        self.release
            .lock()
            .expect("release")
            .recv()
            .expect("released")
    }

    fn reconcile(&self, _effect: &EffectRecord) -> Lookup {
        Lookup::Unknown
    }
}

// Acceptance 3: restart evidence shows the same barrier, including when the
// old issue closes immediately after an operation was submitted.

#[test]
fn a_restart_keeps_the_barrier_when_the_issue_closes_right_after_submission() {
    let directory = ledger();
    let source = ScriptedIssue::open();
    let closer = Arc::clone(&source);
    let first = acquisition(b"first");
    let successor = acquisition(b"successor");
    {
        let forge = ScriptedForge::replying([Sent::Unconfirmed {
            provider_operation: None,
        }])
        .with_hook(move |_| closer.close());
        let publisher = Publisher::open(directory.path(), forge).expect("open publisher");
        publisher
            .transfer(&task(), None, first.clone())
            .expect("first holder");
        let mut owned = ScriptedAcquisition(Ownership::Current);
        let watch = watch(&source, &mut owned);
        assert_eq!(
            publisher.publish(&request(first.clone()), &watch, &push(1)),
            Ok(Published::Unconfirmed)
        );
        // The publisher process ends here with the write unresolved.
    }

    let before = inspect(directory.path(), &task()).expect("ledger before restart");
    let restarted =
        Publisher::open(directory.path(), ScriptedForge::default()).expect("reopen publisher");
    assert_eq!(
        inspect(directory.path(), &task()).expect("ledger after restart"),
        before
    );
    let [held] = before.pending.try_into().expect("one pending write");
    assert_eq!(held.operation, OperationId::from_bytes([1; 16]));
    assert_eq!(held.acquisition, first);

    let blocked = Err(PublisherError::ReconciliationRequired);
    assert_eq!(
        restarted.transfer(&task(), Some(&first), successor.clone()),
        blocked
    );
    assert_eq!(restarted.release(&task(), &first), blocked);

    // The closed issue stops the old watch, but closing does not settle the
    // write: the barrier still holds every protected effect.
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let old_watch = watch(&source, &mut owned);
    assert_eq!(
        restarted.setup(&request(first.clone()), &old_watch, || panic!("setup")),
        Err(PublisherError::ReconciliationRequired)
    );
    assert_eq!(
        restarted
            .launch(&request(first.clone()), &old_watch, |_| panic!("launch"))
            .map(|run| run.output),
        Err(PublisherError::ReconciliationRequired)
    );
    assert_eq!(
        restarted.publish(&request(first.clone()), &old_watch, &push(2)),
        Err(PublisherError::ReconciliationRequired)
    );
    assert_eq!(restarted.forge().sent(), 0);

    restarted.forge().answer_lookups([Lookup::Excluded]);
    assert_eq!(
        restarted.reconcile(&task()),
        Ok(Reconciled {
            settled: 1,
            remaining: 0
        })
    );
    let after = inspect(directory.path(), &task()).expect("ledger after reconciliation");
    assert_eq!(after.settled[0].disposition, Some(Disposition::NotApplied));

    // Reconciled, the old holder's watch now refuses on the closed issue.
    assert_eq!(
        restarted.publish(&request(first.clone()), &old_watch, &push(2)),
        Err(PublisherError::Stopped(StopReason::Ineligible(
            Ineligible::Closed
        )))
    );
    restarted
        .transfer(&task(), Some(&first), successor)
        .expect("successor after reconciliation");
}

#[test]
fn an_unreadable_ledger_fails_closed() {
    let directory = ledger();
    let publisher =
        Publisher::open(directory.path(), ScriptedForge::default()).expect("open publisher");
    let held = acquisition(b"held");
    publisher
        .transfer(&task(), None, held.clone())
        .expect("holder");
    let entries: Vec<_> = fs::read_dir(directory.path())
        .expect("ledger directory")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    let [record] = entries.as_slice() else {
        panic!("one ledger record: {entries:?}");
    };
    fs::write(record, b"{\"format\":").expect("corrupt the record");

    let source = ScriptedIssue::open();
    let mut owned = ScriptedAcquisition(Ownership::Current);
    let watch = watch(&source, &mut owned);
    assert_eq!(
        publisher.publish(&request(held.clone()), &watch, &push(1)),
        Err(PublisherError::Unavailable)
    );
    assert_eq!(
        publisher.transfer(&task(), Some(&held), acquisition(b"next")),
        Err(PublisherError::Unavailable)
    );
    assert_eq!(publisher.forge().sent(), 0);
}
