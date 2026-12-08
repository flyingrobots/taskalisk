//! Claim result classification and source-free replay.

use serde::{Deserialize, Serialize};

use super::{
    AcquisitionId, Authority, Eligibility, Lease, Mutation, MutationReply, Observation, Operation,
    Request, transition,
};

const FORMAT: &str = "taskalisk.claim-evidence/1";

/// A claim outcome. Only a live authority can change ownership.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// No claim was observed.
    Free,
    /// A live claim was observed without acquiring it.
    Held,
    /// The requested operation was outside the current scope or policy.
    Ineligible,
    /// Another transition took precedence.
    Contended,
    /// A required read failed or the backend confirmed that no write could occur.
    Unavailable,
    /// A sent transition may still take effect.
    Unconfirmed,
    /// The named acquisition is no longer current.
    Superseded,
    /// The observed lease has passed its authority deadline.
    Expired,
    /// The authority confirmed an acquisition.
    Acquired,
    /// The authority confirmed renewal of the same acquisition.
    Renewed,
    /// The authority confirmed release of the requested acquisition.
    Released,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Reason {
    ObservedFree,
    ObservedHeld,
    ScopeOrTaskChanged,
    CanonicalAddressChanged,
    EligibilityRefused,
    EligibilityUnavailable,
    StoreUnavailable,
    InconsistentObservation,
    CurrentAcquisition,
    CompetingTransition,
    MutationUnavailable,
    MutationUnconfirmed,
    AcquisitionChanged,
    DeadlinePassed,
    AuthorityConfirmed,
    InconsistentReply,
}

/// The versioned decision derived from a retained claim attempt.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    request: Request,
    observed_at: Option<u64>,
    acquisition: Option<AcquisitionId>,
    expires_at: Option<u64>,
    outcome: Outcome,
    reason: Reason,
}

impl Receipt {
    /// The claim outcome supported by the recorded inputs.
    #[must_use]
    pub const fn outcome(&self) -> Outcome {
        self.outcome
    }

    /// Returns the operation whose decision is recorded here.
    #[must_use]
    pub const fn request(&self) -> &Request {
        &self.request
    }

    /// Returns the observed authority time when a snapshot was available.
    #[must_use]
    pub const fn observed_at(&self) -> Option<u64> {
        self.observed_at
    }

    /// Returns the reported acquisition and deadline, if known.
    ///
    /// This historical observation cannot establish current ownership.
    #[must_use]
    pub fn lease(&self) -> Option<(&AcquisitionId, u64)> {
        self.acquisition.as_ref().zip(self.expires_at)
    }
}

/// Retained inputs and the explanation produced from them.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Evidence(Record);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    format: String,
    request: Request,
    eligibility: Eligibility,
    observation: Observation,
    mutation: Option<Submission>,
    receipt: Receipt,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Submission {
    pub(super) reply: Option<MutationReply>,
}

impl Evidence {
    pub(super) fn new(
        request: Request,
        eligibility: Eligibility,
        observation: Observation,
        mutation: Option<Submission>,
    ) -> Self {
        let submitted = transition(&request, &observation);
        let mutation = mutation.map(|mutation| Submission {
            reply: mutation
                .reply
                .filter(|reply| Some(&reply.transition) == submitted.as_ref()),
        });
        let receipt = decide(&request, eligibility, &observation, mutation.as_ref());
        Self(Record {
            format: FORMAT.to_owned(),
            request,
            eligibility,
            observation,
            mutation,
            receipt,
        })
    }

    pub(super) fn reconcile(&self, authority: &mut impl Authority) -> Self {
        if self.0.receipt.outcome != Outcome::Unconfirmed || validate(&self.0).is_err() {
            return self.clone();
        }
        let Some(submitted) = transition(&self.0.request, &self.0.observation) else {
            return self.clone();
        };
        let Some(reply) = authority.reconcile(&submitted) else {
            return self.clone();
        };
        if reply.transition != submitted {
            return self.clone();
        }
        let reconciled = Self::new(
            self.0.request.clone(),
            self.0.eligibility,
            self.0.observation.clone(),
            Some(Submission { reply: Some(reply) }),
        );
        if reconciled.receipt().outcome() == Outcome::Unconfirmed {
            self.clone()
        } else {
            reconciled
        }
    }

    /// Loads and checks a retained claim record for replay or reconciliation.
    ///
    /// # Errors
    ///
    /// Refuses unsupported formats and evidence inconsistent with the receipt.
    pub fn from_json(text: &str) -> Result<Self, ReplayError> {
        read(text)
    }

    /// Returns the decision stored alongside its evidence.
    #[must_use]
    pub const fn receipt(&self) -> &Receipt {
        &self.0.receipt
    }

    /// Serializes replay evidence without credentials or host paths.
    ///
    /// # Errors
    ///
    /// Returns an error if serialization fails.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/// Why retained evidence did not establish a reproducible decision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplayError {
    /// The input is malformed or uses another evidence format.
    InvalidEvidence,
    /// The inputs or recorded result contradict the decision.
    ResultMismatch,
}

/// Recomputes a decision from a retained file without a route to live authority.
///
/// # Errors
///
/// Refuses malformed, unsupported, or inconsistent evidence.
pub fn replay(text: &str) -> Result<Receipt, ReplayError> {
    Ok(read(text)?.0.receipt)
}

fn read(text: &str) -> Result<Evidence, ReplayError> {
    let value = issue_dag_bundle::parse_strict_json(text, "claim evidence")
        .map_err(|_| ReplayError::InvalidEvidence)?;
    let evidence: Record =
        serde_json::from_value(value.clone()).map_err(|_| ReplayError::InvalidEvidence)?;
    let canonical = serde_json::to_value(&evidence).map_err(|_| ReplayError::InvalidEvidence)?;
    if canonical != value {
        return Err(ReplayError::InvalidEvidence);
    }
    validate(&evidence)?;
    Ok(Evidence(evidence))
}

fn validate(evidence: &Record) -> Result<(), ReplayError> {
    if evidence.format != FORMAT
        || matches!(&evidence.observation, Observation::Available { subject, .. }
            if subject != &evidence.request.subject)
    {
        return Err(ReplayError::InvalidEvidence);
    }
    let allowed = permission(
        &evidence.request,
        evidence.eligibility,
        &evidence.observation,
    )
    .is_ok();
    let submitted = transition(&evidence.request, &evidence.observation);
    if allowed != evidence.mutation.is_some()
        || evidence
            .mutation
            .as_ref()
            .and_then(|mutation| mutation.reply.as_ref())
            .is_some_and(|reply| Some(&reply.transition) != submitted.as_ref())
    {
        return Err(ReplayError::ResultMismatch);
    }
    let replayed = decide(
        &evidence.request,
        evidence.eligibility,
        &evidence.observation,
        evidence.mutation.as_ref(),
    );
    if replayed == evidence.receipt {
        Ok(())
    } else {
        Err(ReplayError::ResultMismatch)
    }
}

pub(super) struct Decision {
    outcome: Outcome,
    reason: Reason,
}

impl Decision {
    const fn new(outcome: Outcome, reason: Reason) -> Self {
        Self { outcome, reason }
    }

    pub(super) const fn outcome(&self) -> Outcome {
        self.outcome
    }
}

pub(super) fn permission(
    request: &Request,
    eligibility: Eligibility,
    observation: &Observation,
) -> Result<(), Decision> {
    use Outcome as O;
    use Reason as R;

    let (subject, revision, observed_at, lease) = match observation {
        Observation::Available {
            subject,
            revision,
            observed_at,
            lease,
        } => (subject, revision, observed_at, lease),
        Observation::Unavailable => return Err(Decision::new(O::Unavailable, R::StoreUnavailable)),
        Observation::Foreign => return Err(Decision::new(O::Ineligible, R::ScopeOrTaskChanged)),
        Observation::AddressChanged => {
            return Err(Decision::new(O::Ineligible, R::CanonicalAddressChanged));
        }
    };
    if !subject.same_authority_task(&request.subject) {
        return Err(Decision::new(O::Ineligible, R::ScopeOrTaskChanged));
    }
    if subject.issue() != request.subject.issue() {
        return Err(Decision::new(O::Ineligible, R::CanonicalAddressChanged));
    }
    if revision.is_none() && lease.is_some() {
        return Err(Decision::new(O::Unavailable, R::InconsistentObservation));
    }
    if matches!(request.operation, Operation::Acquire | Operation::Renew(_)) {
        match eligibility {
            Eligibility::Eligible => (),
            Eligibility::Ineligible => {
                return Err(Decision::new(O::Ineligible, R::EligibilityRefused));
            }
            Eligibility::Unavailable => {
                return Err(Decision::new(O::Unavailable, R::EligibilityUnavailable));
            }
        }
    }
    match (&request.operation, lease) {
        (Operation::Observe, None) => Err(Decision::new(O::Free, R::ObservedFree)),
        (Operation::Renew(_) | Operation::Release(_) | Operation::Recover(_), None) => {
            Err(Decision::new(O::Superseded, R::AcquisitionChanged))
        }
        (
            Operation::Renew(expected)
            | Operation::Release(expected)
            | Operation::Recover(expected),
            Some(current),
        ) if expected != &current.acquisition => {
            Err(Decision::new(O::Superseded, R::AcquisitionChanged))
        }
        // Recovery clears only a lease whose deadline has passed.
        (Operation::Recover(_), Some(current)) if current.expires_at > *observed_at => {
            Err(Decision::new(O::Held, R::ObservedHeld))
        }
        (Operation::Recover(_), Some(_)) => Ok(()),
        (_, Some(current)) if current.expires_at <= *observed_at => {
            Err(Decision::new(O::Expired, R::DeadlinePassed))
        }
        (Operation::Observe, Some(_)) => Err(Decision::new(O::Held, R::ObservedHeld)),
        (Operation::Acquire, Some(_)) => Err(Decision::new(O::Contended, R::CurrentAcquisition)),
        _ => Ok(()),
    }
}

fn decide(
    request: &Request,
    eligibility: Eligibility,
    observation: &Observation,
    mutation: Option<&Submission>,
) -> Receipt {
    let (observed_at, observed_lease) = match observation {
        Observation::Available {
            subject,
            observed_at,
            lease,
            ..
        } if subject == &request.subject => (Some(*observed_at), lease.as_ref()),
        _ => (None, None),
    };
    let (decision, lease) = match permission(request, eligibility, observation) {
        Err(decision) => (decision, observed_lease),
        Ok(()) => match_reply(
            &request.operation,
            observed_at,
            observed_lease,
            mutation
                .and_then(|mutation| mutation.reply.as_ref())
                .map(|reply| &reply.outcome),
        ),
    };
    Receipt {
        request: request.clone(),
        observed_at,
        acquisition: lease.map(|lease| lease.acquisition.clone()),
        expires_at: lease.map(|lease| lease.expires_at),
        outcome: decision.outcome,
        reason: decision.reason,
    }
}

fn match_reply<'a>(
    operation: &Operation,
    observed_at: Option<u64>,
    observed: Option<&'a Lease>,
    reply: Option<&'a Mutation>,
) -> (Decision, Option<&'a Lease>) {
    use Outcome as O;
    use Reason as R;

    let (outcome, reason, lease) = match (operation, reply) {
        (Operation::Acquire, Some(Mutation::Granted(granted)))
            if observed_at.is_some_and(|at| at < granted.expires_at) =>
        {
            (O::Acquired, R::AuthorityConfirmed, Some(granted))
        }
        (Operation::Renew(expected), Some(Mutation::Granted(granted)))
            if expected == &granted.acquisition
                && observed.is_some_and(|lease| lease.expires_at < granted.expires_at) =>
        {
            (O::Renewed, R::AuthorityConfirmed, Some(granted))
        }
        (
            Operation::Release(expected) | Operation::Recover(expected),
            Some(Mutation::Released(released)),
        ) if expected == released => (O::Released, R::AuthorityConfirmed, observed),
        (_, Some(Mutation::Contended)) => (O::Contended, R::CompetingTransition, observed),
        (_, Some(Mutation::Unavailable)) => (O::Unavailable, R::MutationUnavailable, observed),
        (_, None | Some(Mutation::Unconfirmed)) => {
            (O::Unconfirmed, R::MutationUnconfirmed, observed)
        }
        (
            Operation::Renew(_) | Operation::Release(_) | Operation::Recover(_),
            Some(Mutation::Superseded),
        ) => (O::Superseded, R::AcquisitionChanged, observed),
        (Operation::Renew(_) | Operation::Release(_), Some(Mutation::Expired)) => {
            (O::Expired, R::DeadlinePassed, observed)
        }
        _ => (O::Unconfirmed, R::InconsistentReply, observed),
    };
    (Decision::new(outcome, reason), lease)
}
