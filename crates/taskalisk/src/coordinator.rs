//! One coordinator authorizes multi-host execution (ADR 0015 D1, D6 and D9;
//! flyingrobots/taskalisk#199).
//!
//! Stub: every operation is refused as unavailable.

#![allow(clippy::needless_pass_by_value, clippy::missing_const_for_fn)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::claim_authority::{
    AcquisitionId, AttemptId, Authority, Eligibility, OperationId, Outcome, ScopeId, Subject,
    Transition,
};
use crate::claim_watch::Effect;
use crate::publisher::{Forge, Publisher};

/// The format of one recorded coordinator transition.
pub const TRANSITION_FORMAT: &str = "taskalisk.coordinator-transition/1";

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
}

/// What a registered principal may ask of the coordinator.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// A supervised worker host: claims and protected effects.
    Worker,
    /// Read-only inspection.
    Inspector,
    /// Inspection, isolation, recovery and resuming admission.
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
        let _ = secret;
        Self {
            principal,
            role,
            secret_sha256: [0; 32],
        }
    }
}

/// What a caller presents with each request.
#[derive(Clone, Debug, Eq, PartialEq)]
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
    /// Its own state directory, absolute.
    pub state: PathBuf,
    /// The trusted publisher's ledger directory, absolute.
    pub publisher_ledger: PathBuf,
    /// The operator-approved principals.
    pub registrations: Vec<Registration>,
    /// The timing it supplies with every grant.
    pub timing: Timing,
}

/// Why the coordinator did not start.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StartError {
    /// A relative path or an empty or ambiguous registry.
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
    /// The lease granted, for a conservative local deadline.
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
    /// The holder's lease expired or was lost: operator recovery first.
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
    /// The coordinator's own state could not be written.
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

/// One recorded coordinator transition.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    /// The coordinator started on this state.
    Started,
    /// Admission paused.
    Paused { reason: PauseReason },
    /// An operator resumed admission.
    Resumed,
    /// A claim transition is about to be sent to the authority.
    Submitted {
        host: PrincipalId,
        transition: Transition,
    },
    /// The claim authority's evidence for the submitted transition.
    Settled { evidence: serde_json::Value },
    /// A reconciliation found the submitted transition's disposition.
    Reconciled {
        reply: crate::claim_authority::MutationReply,
    },
    /// The authority no longer confirms the holder's acquisition.
    Lost {
        task: String,
        acquisition: AcquisitionId,
    },
    /// A protected effect was admitted.
    EffectAdmitted {
        task: String,
        acquisition: AcquisitionId,
        effect: EffectKind,
    },
    /// The holder reported that its run stopped.
    ShutdownReported {
        task: String,
        acquisition: AcquisitionId,
    },
    /// An operator isolated a host; its credential is revoked.
    HostIsolated { host: PrincipalId },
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

/// Reads the transition history of a coordinator's state directory.
///
/// # Errors
///
/// [`StartError::Unavailable`] when it cannot be read or verified.
pub fn history(state: &Path) -> Result<Vec<TransitionRecord>, StartError> {
    let _ = state;
    Err(StartError::Unavailable)
}

/// The one active coordinator of a scope.
pub struct Coordinator<A, F> {
    authority: A,
    publisher: Publisher<F>,
}

impl<A: Authority, F: Forge> Coordinator<A, F> {
    /// Starts the coordinator on its state.
    ///
    /// # Errors
    ///
    /// Why it did not start.
    pub fn open(config: Config, authority: A, forge: F, clock: Clock) -> Result<Self, StartError> {
        let _ = clock;
        let publisher = Publisher::open(&config.publisher_ledger, forge)
            .map_err(|_| StartError::Unavailable)?;
        Ok(Self {
            authority,
            publisher,
        })
    }

    /// Whether admission is paused.
    #[must_use]
    pub const fn paused(&self) -> bool {
        false
    }

    /// Acquires the task for the requesting worker host.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn acquire(
        &mut self,
        who: &Credential,
        subject: &Subject,
        operation: OperationId,
        attempt: AttemptId,
        eligibility: Eligibility,
    ) -> Result<Granted, Refusal> {
        let _ = (
            who,
            subject,
            operation,
            attempt,
            eligibility,
            &mut self.authority,
        );
        Err(Refusal::Unavailable)
    }

    /// Renews the host's own acquisition.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn renew(
        &mut self,
        who: &Credential,
        subject: &Subject,
        acquisition: &AcquisitionId,
        operation: OperationId,
        attempt: AttemptId,
        eligibility: Eligibility,
    ) -> Result<Granted, Refusal> {
        let _ = (who, subject, acquisition, operation, attempt, eligibility);
        Err(Refusal::Unavailable)
    }

    /// Releases the host's own acquisition after its run ended.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn release(
        &mut self,
        who: &Credential,
        subject: &Subject,
        acquisition: &AcquisitionId,
        operation: OperationId,
        attempt: AttemptId,
    ) -> Result<(), Refusal> {
        let _ = (who, subject, acquisition, operation, attempt);
        Err(Refusal::Unavailable)
    }

    /// Runs one protected effect for the host's live acquisition.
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
        let _ = (who, subject, acquisition, effect, op, &self.publisher);
        Err(Refusal::Unavailable)
    }

    /// Records the holder's report that its run stopped.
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
        let _ = (who, subject, acquisition);
        Err(Refusal::Unavailable)
    }

    /// Isolates a host: its credential is revoked for good.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn isolate(&mut self, who: &Credential, host: PrincipalId) -> Result<(), Refusal> {
        let _ = (who, host);
        Err(Refusal::Unavailable)
    }

    /// Clears a holder that can act no more, so another host can acquire.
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
        let _ = (who, subject, operation, attempt);
        Err(Refusal::Unavailable)
    }

    /// Looks up a claim transition whose disposition is unknown.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn reconcile(&mut self, who: &Credential, subject: &Subject) -> Result<(), Refusal> {
        let _ = (who, subject);
        Err(Refusal::Unavailable)
    }

    /// Resumes admission after an authority failure.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn resume(&mut self, who: &Credential) -> Result<(), Refusal> {
        let _ = who;
        Err(Refusal::Unavailable)
    }

    /// Reads one task.
    ///
    /// # Errors
    ///
    /// The refusal.
    pub fn inspect(&mut self, who: &Credential, subject: &Subject) -> Result<TaskView, Refusal> {
        let _ = (who, subject);
        Err(Refusal::Unavailable)
    }
}
