//! The coordinated claim journal: task claims on protected refs of a
//! dedicated Git remote, one ref per task (ADR 0015 D1, D2 and D5;
//! flyingrobots/taskalisk#198).
//!
//! Stub: the behaviour lands with the tests that specify it.

use std::num::NonZeroU64;
use std::path::PathBuf;

use crate::claim_authority::{
    AcquisitionId, AttemptId, Authority, Lease, MutationReply, Observation, ScopeId, StoreId,
    StoreRevision, Subject, Transition,
};

/// The namespace that holds one claim ref per GitHub.com task.
pub const CLAIM_REF_PREFIX: &str = "refs/heads/task-claims/github.com/";

/// The authority time, in milliseconds, or `None` when it is unusable.
pub type Clock = Box<dyn FnMut() -> Option<u64> + Send>;

/// What a coordinator needs to read and write the journal.
#[derive(Clone, Debug)]
pub struct Config {
    /// The deployment scope every record must name.
    pub scope: ScopeId,
    /// The public identity of this journal as a claim store.
    pub store: StoreId,
    /// The coordinator's own Git directory, absolute.
    pub repository: PathBuf,
    /// The dedicated remote that holds the protected claim refs.
    pub remote: String,
    /// The coordinator's SSH signing key, absolute.
    pub signing_key: PathBuf,
    /// The SSH allowed-signers file naming the trusted coordinator keys, absolute.
    pub allowed_signers: PathBuf,
    /// The lease each acquisition or renewal grants, in milliseconds.
    pub lease_ms: NonZeroU64,
}

/// Why the journal could not establish a verified claim history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JournalError {
    /// Git, the remote, the clock or the configuration failed.
    Unavailable(String),
    /// The subject is not a GitHub.com task of this scope and store.
    Foreign,
    /// A record does not follow the journal schema.
    Malformed { commit: String },
    /// A commit is not signed by a trusted coordinator key.
    BadSignature { commit: String },
    /// The history is not one chain of single-parent commits that extends
    /// what this coordinator last fetched.
    UnexpectedAncestry { commit: String },
    /// A well-formed record makes a transition the lease rules forbid.
    IllegalTransition { commit: String },
}

/// One verified transition of a claim ref, oldest first.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    /// The signed commit that records the transition.
    pub commit: String,
    /// The request and predecessor the record binds.
    pub transition: Transition,
    /// The acquisition the transition grants, renews or releases.
    pub acquisition: AcquisitionId,
    /// The coordinator time of the transition.
    pub at: u64,
    /// The deadline the transition grants, if it grants one.
    pub expires_at: Option<u64>,
}

/// A claim ref whose whole history passed verification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Verified {
    /// The verified tip, or `None` when the ref does not exist.
    pub tip: Option<String>,
    /// The digest of the tip, the predecessor of the next transition.
    pub revision: Option<StoreRevision>,
    /// The subject the latest record names, with its last display address.
    pub subject: Option<Subject>,
    /// The current acquisition, which may have passed its deadline.
    pub lease: Option<Lease>,
    /// Every transition, oldest first.
    pub history: Vec<Entry>,
}

/// The result of preparing a transition for submission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Prepared {
    /// A signed commit, recorded as this attempt's intent, ready to push.
    Intent(String),
    /// The disposition is already established without a push.
    Settled(Box<MutationReply>),
}

/// The acquisition identity the journal derives from an acquiring attempt.
#[must_use]
pub fn acquisition_for(attempt: &AttemptId) -> Option<AcquisitionId> {
    let mut handle = b"taskalisk-claim-journal/1:".to_vec();
    handle.extend_from_slice(attempt.as_bytes());
    AcquisitionId::from_backend_handle(&handle)
}

/// A claim authority on a dedicated Git remote.
pub struct GitJournal {
    config: Config,
    clock: Clock,
}

impl GitJournal {
    /// Opens the journal over the coordinator's own Git directory.
    ///
    /// # Errors
    ///
    /// [`JournalError::Unavailable`] for a relative path, an unusable remote
    /// or a repository Git cannot open.
    pub fn open(config: Config, clock: Clock) -> Result<Self, JournalError> {
        Ok(Self { config, clock })
    }

    /// The protected ref that holds the subject's claim history.
    #[must_use]
    pub fn claim_ref(subject: &Subject) -> Option<String> {
        subject
            .github_com_id()
            .map(|id| format!("{CLAIM_REF_PREFIX}{id}"))
    }

    /// Fetches the subject's claim ref and verifies its whole history.
    ///
    /// # Errors
    ///
    /// The first [`JournalError`] that refuses the history.
    pub fn verify(&mut self, subject: &Subject) -> Result<Verified, JournalError> {
        let _ = (subject, &self.config, &mut self.clock);
        Err(JournalError::Unavailable("not implemented".to_owned()))
    }

    /// Builds and signs the transition and records it as this attempt's
    /// intent before anything is pushed.
    pub fn prepare(&mut self, transition: &Transition) -> Prepared {
        let _ = transition;
        Prepared::Settled(Box::new(MutationReply {
            transition: transition.clone(),
            outcome: crate::claim_authority::Mutation::Unavailable,
        }))
    }
}

impl Authority for GitJournal {
    fn observe(&mut self, subject: &Subject) -> Observation {
        let _ = subject;
        Observation::Unavailable
    }

    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        let _ = transition;
        None
    }

    fn reconcile(&mut self, transition: &Transition) -> Option<MutationReply> {
        let _ = transition;
        None
    }
}
