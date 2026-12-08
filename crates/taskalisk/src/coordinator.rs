//! One coordinator authorizes multi-host execution (ADR 0015 D1, D6 and D9;
//! flyingrobots/taskalisk#199).
//!
//! A deployment scope has one active coordinator. Supervised worker hosts
//! ask it to acquire, renew and release task claims and to admit protected
//! effects; it owns the claim [`Authority`] and the trusted [`Publisher`],
//! and it supplies authority time. Nothing here is a transport: a host
//! reaches the coordinator through whatever channel the deployment
//! provides, and every request carries a [`Credential`].
//!
//! # Authentication and roles
//!
//! Every request names a registered principal and its secret. The
//! coordinator keeps only a SHA-256 digest of each secret, from the
//! operator-approved [`Registration`]s. Each principal has one [`Role`]: a
//! worker host requests claims and effects; an inspector reads; an operator
//! reads, isolates hosts, recovers tasks, reconciles and resumes admission.
//! No role can do another's work. An isolated host's credential is revoked
//! for good.
//!
//! # Acquisitions are bound to hosts
//!
//! An acquisition belongs to the host that acquired it. A renewal, a
//! release or an effect must come from that host and name that acquisition,
//! and an effect is admitted only after a fresh confirmation at the claim
//! authority and only while coordinator time is before the deadline less
//! the stop margin. A lost, expired or shut down acquisition is stale.
//!
//! # Authority time
//!
//! The coordinator's clock is the only clock that decides expiry. A host
//! receives the lease as a duration ([`Granted::lease`]) for its monotonic
//! watchdog, never an absolute time to compare with its own clock. A clock
//! that is unusable or runs backwards pauses admission.
//!
//! # Pausing, barriers and handoff
//!
//! An unavailable authority, an unconfirmed transition or an unusable clock
//! pauses admission: no new acquisition until an operator resumes it. A
//! holder whose lease expired or was lost blocks the task until operator
//! recovery. Recovery needs positive evidence that the holder can act no
//! more (its own shutdown report, or its isolation) and no unresolved
//! publisher write; it then releases a live lease or recovers an expired
//! one at the authority (`Operation::Recover`). Only then can another host
//! acquire.
//!
//! # State and history
//!
//! Every transition is appended to `transitions.jsonl` in the state
//! directory and synced before it takes effect: a
//! [`TRANSITION_FORMAT`] record with a consecutive version, the coordinator
//! and scope, coordinator time and the authenticated actor. A claim
//! transition is recorded before it is sent. The state is rebuilt from the
//! history at start, so pauses, holders, unresolved transitions, shutdown
//! evidence and isolations survive a restart. A torn final line is not a
//! transition and is dropped; any other gap or inconsistency refuses to
//! start.
//!
//! # One coordinator
//!
//! The coordinator holds an exclusive lock on its state for its lifetime,
//! and the history names the coordinator and scope that wrote it. A second
//! instance, or another coordinator identity on the same state, is refused
//! as ambiguous ownership: there is no automatic failover in the pilot.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::claim_authority::{
    self, AcquisitionId, AttemptId, Authority, Eligibility, Evidence, Lease, Mutation,
    MutationReply, Observation, Operation, OperationId, Outcome, Request, ScopeId, Subject,
    Transition,
};
use crate::claim_watch::Effect;
use crate::publisher::{self, Forge, Publisher};

/// The format of one recorded coordinator transition.
pub const TRANSITION_FORMAT: &str = "taskalisk.coordinator-transition/1";

const HISTORY: &str = "transitions.jsonl";
const LOCK: &str = "coordinator.lock";

macro_rules! identifier {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(
            Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
        )]
        #[serde(transparent)]
        pub struct $name([u8; 16]);

        impl $name {
            /// Wraps a public, opaque identifier.
            #[must_use]
            pub const fn from_bytes(bytes: [u8; 16]) -> Self {
                Self(bytes)
            }
        }
    };
}

identifier!(
    CoordinatorId,
    "The identity of the one coordinator of a scope."
);
identifier!(
    PrincipalId,
    "A registered worker host, inspector or operator."
);

/// The ADR 0015 D6 timing the coordinator supplies with every grant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Timing {
    /// The lease an acquisition or renewal grants.
    pub lease: Duration,
    /// How often a holder renews.
    pub renewal_interval: Duration,
    /// How long before the deadline a holder stops admitting effects.
    pub stop_margin: Duration,
}

impl Timing {
    /// The pilot defaults: a 60-second lease, renewal every 15 seconds and
    /// a 10-second stop margin.
    pub const ADR_0015: Self = Self {
        lease: Duration::from_secs(60),
        renewal_interval: Duration::from_secs(15),
        stop_margin: Duration::from_secs(10),
    };

    /// Usable when renewal and the stop margin both fit inside the lease.
    fn usable(&self) -> bool {
        !self.renewal_interval.is_zero()
            && self.renewal_interval < self.lease
            && self.stop_margin < self.lease
            && u64::try_from(self.lease.as_millis()).is_ok()
    }

    fn stop_margin_ms(&self) -> u64 {
        u64::try_from(self.stop_margin.as_millis()).unwrap_or(u64::MAX)
    }
}

/// What a registered principal may ask of the coordinator.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// A supervised worker host: claims and protected effects.
    Worker,
    /// Read-only inspection.
    Inspector,
    /// Inspection, isolation, recovery, reconciliation and resuming
    /// admission.
    Operator,
}

/// One operator-approved principal and the digest of its secret.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Registration {
    /// The principal.
    pub principal: PrincipalId,
    /// Its one role.
    pub role: Role,
    secret_sha256: [u8; 32],
}

impl Registration {
    /// Registers a principal; only the digest of `secret` is kept.
    #[must_use]
    pub fn new(principal: PrincipalId, role: Role, secret: &[u8]) -> Self {
        Self {
            principal,
            role,
            secret_sha256: secret_digest(secret),
        }
    }
}

fn secret_digest(secret: &[u8]) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"taskalisk-coordinator-credential/1\0");
    digest.update(secret);
    digest.finalize().into()
}

/// Compares two digests without stopping at the first difference.
fn same_digest(left: &[u8; 32], right: &[u8; 32]) -> bool {
    left.iter()
        .zip(right)
        .fold(0_u8, |diff, (a, b)| diff | (a ^ b))
        == 0
}

/// What a caller presents with each request.
#[derive(Clone, Eq, PartialEq)]
pub struct Credential {
    principal: PrincipalId,
    secret: Vec<u8>,
}

impl Credential {
    /// The principal and the secret it claims to hold.
    #[must_use]
    pub const fn new(principal: PrincipalId, secret: Vec<u8>) -> Self {
        Self { principal, secret }
    }
}

impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credential")
            .field("principal", &self.principal)
            .finish_non_exhaustive()
    }
}

/// The coordinator's authority time in milliseconds, or `None` when it is
/// unusable.
pub type Clock = Box<dyn FnMut() -> Option<u64> + Send>;

/// The configuration of the scope's one coordinator.
#[derive(Clone, Debug)]
pub struct Config {
    /// This coordinator's identity.
    pub coordinator: CoordinatorId,
    /// The deployment scope it governs.
    pub scope: ScopeId,
    /// Its own state directory, absolute. Its parent must exist.
    pub state: PathBuf,
    /// The trusted publisher's ledger directory, absolute.
    pub publisher_ledger: PathBuf,
    /// The operator-approved principals.
    pub registrations: Vec<Registration>,
    /// The timing it supplies with every grant.
    pub timing: Timing,
}

/// Why the coordinator did not start.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartError {
    /// A relative path, unusable timing, or a principal registered twice.
    InvalidConfig,
    /// Another coordinator instance holds the state, or the state was
    /// written by another coordinator or for another scope.
    AmbiguousOwnership,
    /// The state could not be read, written or verified.
    Unavailable,
}

/// A grant or renewal, as the holder's watchdog needs it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Granted {
    /// The acquisition, bound to the requesting host.
    pub acquisition: AcquisitionId,
    /// The deadline in coordinator time.
    pub expires_at: u64,
    /// The lease remaining when the grant was confirmed, never more than
    /// the configured lease: the holder adds it to the instant it sent the
    /// request for a conservative local deadline.
    pub lease: Duration,
    /// How often to renew.
    pub renewal_interval: Duration,
    /// How long before the deadline to stop.
    pub stop_margin: Duration,
}

/// Why the coordinator refused a request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// The principal is unknown or isolated, or its secret does not match.
    Unauthenticated,
    /// The principal's role does not allow the request.
    Forbidden,
    /// The subject belongs to another scope.
    Foreign,
    /// Admission is paused after an authority failure.
    Paused,
    /// Another live acquisition holds the task.
    Held,
    /// The acquisition is not this host's live acquisition.
    Stale,
    /// The holder's lease expired, was lost, or its host stopped: operator
    /// recovery first.
    RecoveryRequired,
    /// A claim transition's disposition is unknown: reconcile first.
    ReconciliationRequired,
    /// A protected write may still land.
    EffectsUnresolved,
    /// No positive evidence that the holder's run stopped or its host is
    /// isolated.
    ShutdownEvidenceRequired,
    /// The deadline, less the stop margin, has passed in coordinator time.
    DeadlinePassed,
    /// Nothing to recover or reconcile.
    NothingToDo,
    /// The claim authority's outcome.
    Authority(Outcome),
    /// The coordinator's own state or the publisher's ledger could not be
    /// used.
    Unavailable,
}

/// Positive evidence that a holder can act no more.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shutdown {
    /// The holder host reported that its run tree stopped.
    Stopped,
    /// An operator isolated the holder host.
    Isolated,
}

/// The current holder of a task.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Holding {
    /// The host the acquisition is bound to.
    pub host: PrincipalId,
    /// The acquisition.
    pub acquisition: AcquisitionId,
    /// Its deadline in coordinator time.
    pub expires_at: u64,
    /// Whether the authority no longer confirms it.
    pub lost: bool,
    /// Shutdown evidence, once there is some.
    pub shutdown: Option<Shutdown>,
}

/// Read-only inspection of one task.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskView {
    /// The holder, if any.
    pub holder: Option<Holding>,
    /// Whether a claim transition's disposition is unknown.
    pub unresolved_claim: bool,
    /// Whether the publisher holds a pending write for the task.
    pub unresolved_effects: bool,
    /// Whether admission is paused.
    pub paused: bool,
}

/// Who made a transition.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    /// The authenticated principal.
    pub principal: PrincipalId,
    /// Its role.
    pub role: Role,
}

/// Why admission paused.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PauseReason {
    /// The coordinator clock was unusable or ran backwards.
    ClockUnusable,
    /// The claim authority was unavailable.
    AuthorityUnavailable,
    /// A claim transition's disposition is unknown.
    TransitionUnconfirmed,
}

/// The kind of an admitted effect.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind {
    /// Protected setup.
    Setup,
    /// Launching the worker.
    Launch,
    /// A forge write.
    ForgeWrite,
}

impl From<Effect> for EffectKind {
    fn from(effect: Effect) -> Self {
        match effect {
            Effect::Setup => Self::Setup,
            Effect::Launch => Self::Launch,
            Effect::ForgeWrite => Self::ForgeWrite,
        }
    }
}

/// One recorded coordinator transition. Tasks are named by their canonical
/// task key.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    /// The coordinator started on this state.
    Started,
    /// Admission paused.
    Paused {
        /// Why.
        reason: PauseReason,
    },
    /// An operator resumed admission.
    Resumed,
    /// A claim transition is about to be sent to the authority.
    Submitted {
        /// The host the transition acts for.
        host: PrincipalId,
        /// The exact transition.
        transition: Transition,
    },
    /// The claim authority's evidence for one claim request
    /// (`taskalisk.claim-evidence/1`).
    Settled {
        /// The evidence record.
        evidence: serde_json::Value,
    },
    /// A reconciliation found the disposition of the submitted transition.
    Reconciled {
        /// The authority's reply for that exact transition.
        reply: MutationReply,
    },
    /// The authority no longer confirms the holder's acquisition, or its
    /// deadline passed.
    Lost {
        /// The task key.
        task: String,
        /// The acquisition.
        acquisition: AcquisitionId,
    },
    /// Operator recovery found that the authority holds no lease for the
    /// holder's acquisition.
    Cleared {
        /// The task key.
        task: String,
        /// The acquisition.
        acquisition: AcquisitionId,
    },
    /// A protected effect was admitted.
    EffectAdmitted {
        /// The task key.
        task: String,
        /// The acquisition.
        acquisition: AcquisitionId,
        /// What was admitted.
        effect: EffectKind,
    },
    /// The holder reported that its run stopped.
    ShutdownReported {
        /// The task key.
        task: String,
        /// The acquisition.
        acquisition: AcquisitionId,
    },
    /// An operator isolated a host; its credential is revoked.
    HostIsolated {
        /// The host.
        host: PrincipalId,
    },
}

/// One line of the transition history.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransitionRecord {
    /// Always [`TRANSITION_FORMAT`].
    pub format: String,
    /// The position in the history, from 1.
    pub version: u64,
    /// The coordinator that recorded it.
    pub coordinator: CoordinatorId,
    /// The scope it governs.
    pub scope: ScopeId,
    /// The coordinator time, when the clock was usable.
    pub at: Option<u64>,
    /// The authenticated principal, for a request.
    pub actor: Option<Actor>,
    /// What happened.
    pub event: Event,
}

/// Reads the transition history of a coordinator's state directory. A torn
/// final line is not part of it.
///
/// # Errors
///
/// [`StartError::Unavailable`] when it cannot be read, or its records are
/// malformed or not consecutive.
pub fn history(state: &Path) -> Result<Vec<TransitionRecord>, StartError> {
    let (records, _) = read_history(&state.join(HISTORY))?;
    Ok(records)
}

/// The complete records of a history file and the length they occupy.
fn read_history(path: &Path) -> Result<(Vec<TransitionRecord>, u64), StartError> {
    let mut bytes = Vec::new();
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok((Vec::new(), 0)),
        _ => return Err(StartError::Unavailable),
    }
    File::open(path)
        .and_then(|mut file| file.read_to_end(&mut bytes))
        .map_err(|_| StartError::Unavailable)?;
    let complete = bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |index| index + 1);
    let text = std::str::from_utf8(&bytes[..complete]).map_err(|_| StartError::Unavailable)?;
    let mut records = Vec::new();
    for line in text.lines() {
        let value = issue_dag_bundle::parse_strict_json(line, "coordinator transition")
            .map_err(|_| StartError::Unavailable)?;
        let record: TransitionRecord =
            serde_json::from_value(value).map_err(|_| StartError::Unavailable)?;
        if record.format != TRANSITION_FORMAT || record.version != records.len() as u64 + 1 {
            return Err(StartError::Unavailable);
        }
        records.push(record);
    }
    Ok((records, complete as u64))
}

/// One task as the history leaves it.
#[derive(Clone, Debug)]
struct TaskState {
    holder: Option<Holding>,
    /// A submitted claim transition whose disposition is unknown, and the
    /// host it acts for.
    pending: Option<(PrincipalId, Transition)>,
}

/// The state the history folds to.
#[derive(Debug, Default)]
struct State {
    version: u64,
    last_at: Option<u64>,
    paused: Option<PauseReason>,
    revoked: BTreeSet<PrincipalId>,
    tasks: BTreeMap<String, TaskState>,
}

/// A history that does not fold.
struct Inconsistent;

impl State {
    fn task(&mut self, key: String) -> &mut TaskState {
        self.tasks.entry(key).or_insert(TaskState {
            holder: None,
            pending: None,
        })
    }

    fn holder_mut(&mut self, key: &str, acquisition: &AcquisitionId) -> Option<&mut Holding> {
        self.tasks
            .get_mut(key)
            .and_then(|task| task.holder.as_mut())
            .filter(|holder| &holder.acquisition == acquisition)
    }

    fn apply(&mut self, record: &TransitionRecord) -> Result<(), Inconsistent> {
        if record.version != self.version + 1
            || record
                .at
                .zip(self.last_at)
                .is_some_and(|(at, last)| at < last)
        {
            return Err(Inconsistent);
        }
        self.version = record.version;
        if record.at.is_some() {
            self.last_at = record.at;
        }
        match &record.event {
            Event::Started | Event::EffectAdmitted { .. } => {}
            Event::Paused { reason } => self.paused = Some(*reason),
            Event::Resumed => self.paused = None,
            Event::Submitted { host, transition } => {
                let task = self.task(transition.request.subject.task_key());
                if task.pending.is_some() {
                    return Err(Inconsistent);
                }
                task.pending = Some((*host, transition.clone()));
            }
            Event::Settled { evidence } => self.settle(evidence)?,
            Event::Reconciled { reply } => self.reconciled(reply)?,
            Event::Lost { task, acquisition } => {
                if let Some(holder) = self.holder_mut(task, acquisition) {
                    holder.lost = true;
                }
            }
            Event::Cleared { task, acquisition } => {
                if let Some(state) = self.tasks.get_mut(task) {
                    state
                        .holder
                        .take_if(|holder| &holder.acquisition == acquisition);
                }
            }
            Event::ShutdownReported { task, acquisition } => {
                if let Some(holder) = self.holder_mut(task, acquisition) {
                    holder.shutdown = Some(Shutdown::Stopped);
                }
            }
            Event::HostIsolated { host } => {
                self.revoked.insert(*host);
                for holder in self
                    .tasks
                    .values_mut()
                    .filter_map(|task| task.holder.as_mut())
                    .filter(|holder| holder.host == *host && holder.shutdown.is_none())
                {
                    holder.shutdown = Some(Shutdown::Isolated);
                }
            }
        }
        Ok(())
    }

    /// Applies the evidence of one claim request.
    fn settle(&mut self, evidence: &serde_json::Value) -> Result<(), Inconsistent> {
        let evidence = Evidence::from_json(&evidence.to_string()).map_err(|_| Inconsistent)?;
        let receipt = evidence.receipt();
        let request = receipt.request();
        let task = self.task(request.subject.task_key());
        let pending = task
            .pending
            .take_if(|(_, transition)| transition.request.attempt == request.attempt);
        let outcome = receipt.outcome();
        if outcome == Outcome::Unconfirmed {
            task.pending = Some(pending.ok_or(Inconsistent)?);
            return Ok(());
        }
        match (outcome, &request.operation, receipt.lease()) {
            (Outcome::Acquired, Operation::Acquire, Some((acquisition, expires_at))) => {
                let (host, _) = pending.ok_or(Inconsistent)?;
                task.holder = Some(Holding {
                    host,
                    acquisition: acquisition.clone(),
                    expires_at,
                    lost: false,
                    shutdown: None,
                });
            }
            (Outcome::Renewed, Operation::Renew(named), Some((_, expires_at))) => {
                if let Some(holder) = task.holder.as_mut().filter(|h| &h.acquisition == named) {
                    holder.expires_at = expires_at;
                }
            }
            (Outcome::Released, Operation::Release(named) | Operation::Recover(named), _) => {
                task.holder.take_if(|holder| &holder.acquisition == named);
            }
            (
                Outcome::Superseded | Outcome::Expired,
                Operation::Renew(named) | Operation::Release(named) | Operation::Recover(named),
                _,
            ) => {
                if let Some(holder) = task.holder.as_mut().filter(|h| &h.acquisition == named) {
                    holder.lost = true;
                }
            }
            (Outcome::Acquired | Outcome::Renewed | Outcome::Released, ..) => {
                return Err(Inconsistent);
            }
            _ => {}
        }
        Ok(())
    }

    /// Applies a reconciled disposition of the pending transition.
    fn reconciled(&mut self, reply: &MutationReply) -> Result<(), Inconsistent> {
        let task = self.task(reply.transition.request.subject.task_key());
        let (host, transition) = task
            .pending
            .take_if(|(_, pending)| *pending == reply.transition)
            .ok_or(Inconsistent)?;
        match (&transition.request.operation, &reply.outcome) {
            (Operation::Acquire, Mutation::Granted(lease)) => {
                task.holder = Some(Holding {
                    host,
                    acquisition: lease.acquisition.clone(),
                    expires_at: lease.expires_at,
                    lost: false,
                    shutdown: None,
                });
            }
            (Operation::Renew(named), Mutation::Granted(lease)) if *named == lease.acquisition => {
                if let Some(holder) = task.holder.as_mut().filter(|h| &h.acquisition == named) {
                    holder.expires_at = holder.expires_at.max(lease.expires_at);
                }
            }
            (
                Operation::Release(named) | Operation::Recover(named),
                Mutation::Released(released),
            ) if named == released => {
                task.holder.take_if(|holder| &holder.acquisition == named);
            }
            (
                Operation::Renew(named) | Operation::Release(named) | Operation::Recover(named),
                Mutation::Superseded | Mutation::Expired,
            ) => {
                if let Some(holder) = task.holder.as_mut().filter(|h| &h.acquisition == named) {
                    holder.lost = true;
                }
            }
            (_, Mutation::Contended | Mutation::Unavailable) => {}
            _ => return Err(Inconsistent),
        }
        Ok(())
    }
}

/// The history file and the state it folds to.
struct Ledger {
    coordinator: CoordinatorId,
    scope: ScopeId,
    file: File,
    state: State,
    /// A failed append may have left a torn line: nothing more is written
    /// until a restart repairs it.
    broken: bool,
}

impl Ledger {
    /// Appends and syncs one record, then applies it.
    fn record(
        &mut self,
        actor: Option<&Actor>,
        at: Option<u64>,
        event: Event,
    ) -> Result<(), Refusal> {
        if self.broken {
            return Err(Refusal::Unavailable);
        }
        let record = TransitionRecord {
            format: TRANSITION_FORMAT.to_owned(),
            version: self.state.version + 1,
            coordinator: self.coordinator,
            scope: self.scope,
            at,
            actor: actor.cloned(),
            event,
        };
        let mut line = serde_json::to_vec(&record).map_err(|_| Refusal::Unavailable)?;
        line.push(b'\n');
        if self
            .file
            .write_all(&line)
            .and_then(|()| self.file.sync_data())
            .is_err()
        {
            self.broken = true;
            return Err(Refusal::Unavailable);
        }
        self.state.apply(&record).map_err(|Inconsistent| {
            self.broken = true;
            Refusal::Unavailable
        })
    }

    fn pause(&mut self, reason: PauseReason) {
        if self.state.paused.is_none() {
            // A failed write marks the ledger broken, which refuses every
            // later request, so admission stops either way.
            let _ = self.record(None, None, Event::Paused { reason });
        }
    }
}

/// The claim authority, with each transition recorded before it is sent.
struct Recorded<'a, A> {
    authority: &'a mut A,
    ledger: &'a mut Ledger,
    actor: &'a Actor,
    at: u64,
}

impl<A: Authority> Authority for Recorded<'_, A> {
    fn observe(&mut self, subject: &Subject) -> Observation {
        self.authority.observe(subject)
    }

    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        let submitted = Event::Submitted {
            host: self.actor.principal,
            transition: transition.clone(),
        };
        if self
            .ledger
            .record(Some(self.actor), Some(self.at), submitted)
            .is_err()
        {
            // Nothing was sent.
            return Some(MutationReply {
                transition: transition.clone(),
                outcome: Mutation::Unavailable,
            });
        }
        self.authority.mutate(transition)
    }

    fn reconcile(&mut self, transition: &Transition) -> Option<MutationReply> {
        self.authority.reconcile(transition)
    }
}

/// The one active coordinator of a scope.
pub struct Coordinator<A, F> {
    scope: ScopeId,
    timing: Timing,
    registry: BTreeMap<PrincipalId, Registration>,
    publisher_ledger: PathBuf,
    authority: A,
    publisher: Publisher<F>,
    clock: Clock,
    ledger: Ledger,
    /// Held for the coordinator's lifetime; dropping it unlocks the state.
    _lock: File,
}

impl<A: Authority, F: Forge> Coordinator<A, F> {
    /// Starts the coordinator on its state: takes the state's exclusive
    /// lock, rebuilds the state from the history, and records the start.
    ///
    /// # Errors
    ///
    /// Why it did not start.
    pub fn open(config: Config, authority: A, forge: F, clock: Clock) -> Result<Self, StartError> {
        let Config {
            coordinator,
            scope,
            state,
            publisher_ledger,
            registrations,
            timing,
        } = config;
        if !state.is_absolute() || !publisher_ledger.is_absolute() || !timing.usable() {
            return Err(StartError::InvalidConfig);
        }
        let mut registry = BTreeMap::new();
        for registration in registrations {
            if registry
                .insert(registration.principal, registration)
                .is_some()
            {
                return Err(StartError::InvalidConfig);
            }
        }
        private_directory(&state)?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(state.join(LOCK))
            .map_err(|_| StartError::Unavailable)?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(StartError::AmbiguousOwnership),
            Err(TryLockError::Error(_)) => return Err(StartError::Unavailable),
        }
        let path = state.join(HISTORY);
        let (records, complete) = read_history(&path)?;
        let mut folded = State::default();
        for record in &records {
            if record.coordinator != coordinator || record.scope != scope {
                return Err(StartError::AmbiguousOwnership);
            }
            folded
                .apply(record)
                .map_err(|Inconsistent| StartError::Unavailable)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|_| StartError::Unavailable)?;
        // Drop a torn final line: its write never completed.
        file.set_len(complete)
            .and_then(|()| file.sync_all())
            .and_then(|()| File::open(&state)?.sync_all())
            .map_err(|_| StartError::Unavailable)?;
        let publisher =
            Publisher::open(&publisher_ledger, forge).map_err(|_| StartError::Unavailable)?;
        let mut coordinator = Self {
            scope,
            timing,
            registry,
            publisher_ledger,
            authority,
            publisher,
            clock,
            ledger: Ledger {
                coordinator,
                scope,
                file,
                state: folded,
                broken: false,
            },
            _lock: lock,
        };
        let at = coordinator.read_clock();
        coordinator
            .ledger
            .record(None, at, Event::Started)
            .map_err(|_| StartError::Unavailable)?;
        if at.is_none() {
            coordinator.ledger.pause(PauseReason::ClockUnusable);
        }
        Ok(coordinator)
    }

    /// Whether admission is paused.
    #[must_use]
    pub const fn paused(&self) -> bool {
        self.ledger.state.paused.is_some()
    }

    /// Acquires the task for the requesting worker host. The coordinator's
    /// own eligibility observation for the task is `eligibility`.
    ///
    /// # Errors
    ///
    /// The refusal; a refusal after submission is recorded.
    pub fn acquire(
        &mut self,
        who: &Credential,
        subject: &Subject,
        operation: OperationId,
        attempt: AttemptId,
        eligibility: Eligibility,
    ) -> Result<Granted, Refusal> {
        let actor = self.admit(who, &[Role::Worker], subject)?;
        if self.paused() {
            return Err(Refusal::Paused);
        }
        let now = self.now()?;
        if let Some(task) = self.ledger.state.tasks.get(&subject.task_key()) {
            if task.pending.is_some() {
                return Err(Refusal::ReconciliationRequired);
            }
            if let Some(holder) = &task.holder {
                return Err(if Self::live(holder, now) {
                    Refusal::Held
                } else {
                    Refusal::RecoveryRequired
                });
            }
        }
        let previous = self.settled_publisher(subject)?;
        let request = Request::new(subject.clone(), operation, attempt, Operation::Acquire);
        let evidence = self.submit(&actor, &request, eligibility, now)?;
        let receipt = evidence.receipt();
        match (receipt.outcome(), receipt.lease()) {
            (Outcome::Acquired, Some((acquisition, expires_at))) => {
                let acquisition = acquisition.clone();
                self.hand_publisher(&actor, subject, previous.as_ref(), &acquisition)?;
                Ok(self.granted(acquisition, expires_at))
            }
            (outcome, _) => Err(self.refuse(outcome)),
        }
    }

    /// Renews the host's own acquisition. The coordinator's own eligibility
    /// observation for the task is `eligibility`.
    ///
    /// # Errors
    ///
    /// The refusal. A lost or expired acquisition is [`Refusal::Stale`].
    pub fn renew(
        &mut self,
        who: &Credential,
        subject: &Subject,
        acquisition: &AcquisitionId,
        operation: OperationId,
        attempt: AttemptId,
        eligibility: Eligibility,
    ) -> Result<Granted, Refusal> {
        let actor = self.admit(who, &[Role::Worker], subject)?;
        let holder = self.own_holding(&actor, subject, acquisition)?;
        if holder.lost || holder.shutdown.is_some() {
            return Err(Refusal::Stale);
        }
        if self.unresolved_claim(subject) {
            return Err(Refusal::ReconciliationRequired);
        }
        let now = self.now()?;
        if now >= holder.expires_at {
            self.lose(&actor, subject, acquisition, now)?;
            return Err(Refusal::Stale);
        }
        let request = Request::new(
            subject.clone(),
            operation,
            attempt,
            Operation::Renew(acquisition.clone()),
        );
        let evidence = self.submit(&actor, &request, eligibility, now)?;
        let receipt = evidence.receipt();
        match (receipt.outcome(), receipt.lease()) {
            (Outcome::Renewed, Some((_, expires_at))) => {
                Ok(self.granted(acquisition.clone(), expires_at))
            }
            (Outcome::Superseded | Outcome::Expired, _) => Err(Refusal::Stale),
            (outcome, _) => Err(self.refuse(outcome)),
        }
    }

    /// Releases the host's own acquisition after its run ended and its
    /// writes are resolved.
    ///
    /// # Errors
    ///
    /// The refusal. An acquisition past its deadline needs recovery.
    pub fn release(
        &mut self,
        who: &Credential,
        subject: &Subject,
        acquisition: &AcquisitionId,
        operation: OperationId,
        attempt: AttemptId,
    ) -> Result<(), Refusal> {
        let actor = self.admit(who, &[Role::Worker], subject)?;
        let holder = self.own_holding(&actor, subject, acquisition)?;
        if holder.lost {
            return Err(Refusal::Stale);
        }
        if self.unresolved_claim(subject) {
            return Err(Refusal::ReconciliationRequired);
        }
        self.settled_publisher(subject)?;
        let now = self.now()?;
        let request = Request::new(
            subject.clone(),
            operation,
            attempt,
            Operation::Release(acquisition.clone()),
        );
        let evidence = self.submit(&actor, &request, Eligibility::Eligible, now)?;
        match evidence.receipt().outcome() {
            Outcome::Released => self.clear_publisher(subject, acquisition),
            Outcome::Superseded | Outcome::Expired => Err(Refusal::Stale),
            outcome => Err(self.refuse(outcome)),
        }
    }

    /// Runs one protected effect for the host's live acquisition, after a
    /// fresh confirmation at the claim authority and inside the stop
    /// margin. The effect is recorded before `op` runs; `op` receives the
    /// trusted publisher, which checks its own ledger and claim watch.
    ///
    /// # Errors
    ///
    /// The refusal; `op` did not run.
    pub fn effect<T>(
        &mut self,
        who: &Credential,
        subject: &Subject,
        acquisition: &AcquisitionId,
        effect: Effect,
        op: impl FnOnce(&Publisher<F>) -> T,
    ) -> Result<T, Refusal> {
        let actor = self.admit(who, &[Role::Worker], subject)?;
        let holder = self.own_holding(&actor, subject, acquisition)?;
        if holder.lost || holder.shutdown.is_some() {
            return Err(Refusal::Stale);
        }
        let now = self.now()?;
        if now.saturating_add(self.timing.stop_margin_ms()) >= holder.expires_at {
            return Err(Refusal::DeadlinePassed);
        }
        let observation = self.authority.observe(subject);
        match claim_authority::confirm_current(subject, acquisition, &observation) {
            Ok(()) => {}
            Err(Outcome::Unavailable) => {
                self.ledger.pause(PauseReason::AuthorityUnavailable);
                return Err(Refusal::Authority(Outcome::Unavailable));
            }
            Err(_) => {
                self.lose(&actor, subject, acquisition, now)?;
                return Err(Refusal::Stale);
            }
        }
        self.ledger.record(
            Some(&actor),
            Some(now),
            Event::EffectAdmitted {
                task: subject.task_key(),
                acquisition: acquisition.clone(),
                effect: effect.into(),
            },
        )?;
        Ok(op(&self.publisher))
    }

    /// Records the holder's report that its run tree stopped. From then on
    /// the acquisition admits no effect and no renewal.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn report_shutdown(
        &mut self,
        who: &Credential,
        subject: &Subject,
        acquisition: &AcquisitionId,
    ) -> Result<(), Refusal> {
        let actor = self.admit(who, &[Role::Worker], subject)?;
        self.own_holding(&actor, subject, acquisition)?;
        let at = self.read_clock();
        self.ledger.record(
            Some(&actor),
            at,
            Event::ShutdownReported {
                task: subject.task_key(),
                acquisition: acquisition.clone(),
            },
        )
    }

    /// Isolates a host: its credential is revoked for good, and its
    /// acquisitions count as shut down.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn isolate(&mut self, who: &Credential, host: PrincipalId) -> Result<(), Refusal> {
        let actor = self.authenticate(who, &[Role::Operator])?;
        let at = self.read_clock();
        self.ledger
            .record(Some(&actor), at, Event::HostIsolated { host })
    }

    /// Clears a holder that can act no more, so another host can acquire:
    /// positive shutdown or isolation evidence, then every publisher write
    /// resolved, then a release of a live lease or a recovery of an
    /// expired one at the claim authority.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn recover(
        &mut self,
        who: &Credential,
        subject: &Subject,
        operation: OperationId,
        attempt: AttemptId,
    ) -> Result<(), Refusal> {
        let actor = self.admit(who, &[Role::Operator], subject)?;
        let Some(holder) = self
            .ledger
            .state
            .tasks
            .get(&subject.task_key())
            .and_then(|task| task.holder.clone())
        else {
            return Err(Refusal::NothingToDo);
        };
        if self.unresolved_claim(subject) {
            return Err(Refusal::ReconciliationRequired);
        }
        if holder.shutdown.is_none() && !self.ledger.state.revoked.contains(&holder.host) {
            return Err(Refusal::ShutdownEvidenceRequired);
        }
        let reconciled = self
            .publisher
            .reconcile(subject.issue())
            .map_err(|_| Refusal::Unavailable)?;
        if reconciled.remaining > 0 {
            return Err(Refusal::EffectsUnresolved);
        }
        let now = self.now()?;
        let acquisition = holder.acquisition;
        let clear = if now >= holder.expires_at {
            Operation::Recover(acquisition.clone())
        } else {
            Operation::Release(acquisition.clone())
        };
        let request = Request::new(subject.clone(), operation, attempt, clear);
        let evidence = self.submit(&actor, &request, Eligibility::Eligible, now)?;
        let receipt = evidence.receipt();
        match (receipt.outcome(), receipt.lease()) {
            (Outcome::Released, _) => self.clear_publisher(subject, &acquisition),
            (Outcome::Superseded, None) => {
                self.ledger.record(
                    Some(&actor),
                    Some(now),
                    Event::Cleared {
                        task: subject.task_key(),
                        acquisition: acquisition.clone(),
                    },
                )?;
                self.clear_publisher(subject, &acquisition)
            }
            (outcome, _) => Err(self.refuse(outcome)),
        }
    }

    /// Looks up the task's claim transition whose disposition is unknown,
    /// and records the disposition once the authority establishes it.
    ///
    /// # Errors
    ///
    /// [`Refusal::Authority`] with [`Outcome::Unconfirmed`] while it stays
    /// unknown.
    pub fn reconcile(&mut self, who: &Credential, subject: &Subject) -> Result<(), Refusal> {
        let actor = self.admit(who, &[Role::Operator], subject)?;
        let Some((_, transition)) = self
            .ledger
            .state
            .tasks
            .get(&subject.task_key())
            .and_then(|task| task.pending.clone())
        else {
            return Err(Refusal::NothingToDo);
        };
        let reply = match self.authority.reconcile(&transition) {
            Some(reply)
                if reply.transition == transition && reply.outcome != Mutation::Unconfirmed =>
            {
                reply
            }
            _ => return Err(Refusal::Authority(Outcome::Unconfirmed)),
        };
        let previous = publisher::inspect(&self.publisher_ledger, subject.issue())
            .map_err(|_| Refusal::Unavailable)?
            .holder;
        let at = self.read_clock();
        let outcome = reply.outcome.clone();
        self.ledger
            .record(Some(&actor), at, Event::Reconciled { reply })?;
        match (&transition.request.operation, outcome) {
            (Operation::Acquire, Mutation::Granted(Lease { acquisition, .. })) => {
                self.hand_publisher(&actor, subject, previous.as_ref(), &acquisition)
            }
            (Operation::Release(named) | Operation::Recover(named), Mutation::Released(_)) => {
                self.clear_publisher(subject, named)
            }
            _ => Ok(()),
        }
    }

    /// Resumes admission after an authority failure, once the coordinator
    /// clock is usable again.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn resume(&mut self, who: &Credential) -> Result<(), Refusal> {
        let actor = self.authenticate(who, &[Role::Operator])?;
        let now = self.now()?;
        if self.paused() {
            self.ledger
                .record(Some(&actor), Some(now), Event::Resumed)?;
        }
        Ok(())
    }

    /// Reads one task.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn inspect(&self, who: &Credential, subject: &Subject) -> Result<TaskView, Refusal> {
        self.admit(who, &[Role::Inspector, Role::Operator], subject)?;
        let task = self.ledger.state.tasks.get(&subject.task_key());
        let unresolved_effects = !publisher::inspect(&self.publisher_ledger, subject.issue())
            .map_err(|_| Refusal::Unavailable)?
            .pending
            .is_empty();
        Ok(TaskView {
            holder: task.and_then(|task| task.holder.clone()),
            unresolved_claim: task.is_some_and(|task| task.pending.is_some()),
            unresolved_effects,
            paused: self.paused(),
        })
    }

    // --- Admission helpers.

    fn authenticate(&self, who: &Credential, roles: &[Role]) -> Result<Actor, Refusal> {
        if self.ledger.broken {
            return Err(Refusal::Unavailable);
        }
        let registration = self
            .registry
            .get(&who.principal)
            .ok_or(Refusal::Unauthenticated)?;
        if !same_digest(&registration.secret_sha256, &secret_digest(&who.secret))
            || self.ledger.state.revoked.contains(&who.principal)
        {
            return Err(Refusal::Unauthenticated);
        }
        if !roles.contains(&registration.role) {
            return Err(Refusal::Forbidden);
        }
        Ok(Actor {
            principal: registration.principal,
            role: registration.role,
        })
    }

    fn admit(&self, who: &Credential, roles: &[Role], subject: &Subject) -> Result<Actor, Refusal> {
        let actor = self.authenticate(who, roles)?;
        if subject.scope() != self.scope {
            return Err(Refusal::Foreign);
        }
        Ok(actor)
    }

    /// The holder, when it is the actor's host and the named acquisition.
    fn own_holding(
        &self,
        actor: &Actor,
        subject: &Subject,
        acquisition: &AcquisitionId,
    ) -> Result<Holding, Refusal> {
        self.ledger
            .state
            .tasks
            .get(&subject.task_key())
            .and_then(|task| task.holder.as_ref())
            .filter(|holder| holder.host == actor.principal && &holder.acquisition == acquisition)
            .cloned()
            .ok_or(Refusal::Stale)
    }

    fn unresolved_claim(&self, subject: &Subject) -> bool {
        self.ledger
            .state
            .tasks
            .get(&subject.task_key())
            .is_some_and(|task| task.pending.is_some())
    }

    const fn live(holder: &Holding, now: u64) -> bool {
        !holder.lost && holder.shutdown.is_none() && now < holder.expires_at
    }

    // --- Time.

    /// A clock reading that does not run backwards, or `None`.
    fn read_clock(&mut self) -> Option<u64> {
        let last = self.ledger.state.last_at;
        (self.clock)().filter(|now| last.is_none_or(|last| *now >= last))
    }

    /// Fresh coordinator time; an unusable clock pauses admission.
    fn now(&mut self) -> Result<u64, Refusal> {
        self.read_clock().ok_or_else(|| {
            self.ledger.pause(PauseReason::ClockUnusable);
            Refusal::Authority(Outcome::Unavailable)
        })
    }

    fn granted(&mut self, acquisition: AcquisitionId, expires_at: u64) -> Granted {
        let remaining = self
            .read_clock()
            .map_or(0, |now| expires_at.saturating_sub(now));
        Granted {
            acquisition,
            expires_at,
            lease: self.timing.lease.min(Duration::from_millis(remaining)),
            renewal_interval: self.timing.renewal_interval,
            stop_margin: self.timing.stop_margin,
        }
    }

    // --- The claim authority.

    /// Submits one claim request, recording the transition before it is
    /// sent and the evidence after.
    fn submit(
        &mut self,
        actor: &Actor,
        request: &Request,
        eligibility: Eligibility,
        now: u64,
    ) -> Result<Evidence, Refusal> {
        let mut recorded = Recorded {
            authority: &mut self.authority,
            ledger: &mut self.ledger,
            actor,
            at: now,
        };
        let evidence = claim_authority::attempt(&mut recorded, request, eligibility);
        let value = serde_json::to_value(&evidence).map_err(|_| Refusal::Unavailable)?;
        self.ledger
            .record(Some(actor), Some(now), Event::Settled { evidence: value })?;
        Ok(evidence)
    }

    /// The refusal for an authority outcome; an unavailable authority or an
    /// unconfirmed transition pauses admission.
    fn refuse(&mut self, outcome: Outcome) -> Refusal {
        match outcome {
            Outcome::Unavailable => self.ledger.pause(PauseReason::AuthorityUnavailable),
            Outcome::Unconfirmed => self.ledger.pause(PauseReason::TransitionUnconfirmed),
            _ => {}
        }
        Refusal::Authority(outcome)
    }

    fn lose(
        &mut self,
        actor: &Actor,
        subject: &Subject,
        acquisition: &AcquisitionId,
        now: u64,
    ) -> Result<(), Refusal> {
        self.ledger.record(
            Some(actor),
            Some(now),
            Event::Lost {
                task: subject.task_key(),
                acquisition: acquisition.clone(),
            },
        )
    }

    // --- The publisher.

    /// The publisher's holder for the task, once no write is pending.
    fn settled_publisher(&self, subject: &Subject) -> Result<Option<AcquisitionId>, Refusal> {
        let ledger = publisher::inspect(&self.publisher_ledger, subject.issue())
            .map_err(|_| Refusal::Unavailable)?;
        if ledger.pending.is_empty() {
            Ok(ledger.holder)
        } else {
            Err(Refusal::EffectsUnresolved)
        }
    }

    /// Moves the publisher to a granted acquisition. If it cannot, the
    /// acquisition admits no effect and the task needs recovery.
    fn hand_publisher(
        &mut self,
        actor: &Actor,
        subject: &Subject,
        previous: Option<&AcquisitionId>,
        acquisition: &AcquisitionId,
    ) -> Result<(), Refusal> {
        if self
            .publisher
            .transfer(subject.issue(), previous, acquisition.clone())
            .is_ok()
        {
            return Ok(());
        }
        let at = self.read_clock();
        self.ledger.record(
            Some(actor),
            at,
            Event::Lost {
                task: subject.task_key(),
                acquisition: acquisition.clone(),
            },
        )?;
        Err(Refusal::EffectsUnresolved)
    }

    /// Clears the publisher's holder if it is the released acquisition.
    fn clear_publisher(
        &self,
        subject: &Subject,
        acquisition: &AcquisitionId,
    ) -> Result<(), Refusal> {
        let holder = publisher::inspect(&self.publisher_ledger, subject.issue())
            .map_err(|_| Refusal::Unavailable)?
            .holder;
        if holder.as_ref() == Some(acquisition) {
            self.publisher
                .release(subject.issue(), acquisition)
                .map_err(|_| Refusal::Unavailable)?;
        }
        Ok(())
    }
}

fn private_directory(path: &Path) -> Result<(), StartError> {
    use std::os::unix::fs::DirBuilderExt;

    match fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            match fs::symlink_metadata(path) {
                Ok(metadata) if metadata.is_dir() => Ok(()),
                _ => Err(StartError::Unavailable),
            }
        }
        Err(_) => Err(StartError::Unavailable),
    }
}
