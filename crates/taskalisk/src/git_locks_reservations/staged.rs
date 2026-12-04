//! Staged admission and exact-grant cleanup for local reservations.

use std::collections::BTreeSet;

use issue_dag_core::{IssueRef, MeterClaim};

use crate::claim_authority::{AttemptId, Lease, ScopeId, StoreId};

/// The part of an attempt a store is being asked to reserve.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    /// One atomic reservation for the task and all resources.
    Combined,
    /// The canonical task key in the scope's claim store.
    Task,
    /// The entire resource set in a separately configured authority.
    Resources,
}

/// An exact, authority-bound reservation submission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Submission {
    pub scope: ScopeId,
    pub store: StoreId,
    pub task: IssueRef,
    pub attempt: AttemptId,
    pub stage: Stage,
    pub holds: BTreeSet<String>,
    pub meters: Vec<MeterClaim>,
}

/// A confirmed grant correlated to its original submission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grant {
    pub submission: Submission,
    pub lease: Lease,
}

/// The disposition of one exact submission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Disposition {
    Acquired(Grant),
    Refused,
    Unknown,
}

/// Configuration and admission failures before a full reservation is available.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    SplitResourceAuthorities,
    Rejected,
    OwnershipChanged,
    Recovered,
}

/// The authoritative operations needed for the reservation protocol.
pub trait ReservationAuthority {
    /// Atomically submits one stage, including all resources in that stage.
    fn reserve(&mut self, submission: &Submission) -> Disposition;

    /// Read-only lookup of the original submission, with no retry or rebinding.
    fn reconcile(&mut self, submission: &Submission) -> Disposition;

    /// Checks the exact acquisition and its current authority deadline.
    fn current(&mut self, grant: &Grant) -> bool;

    /// Releases only this acquisition. Repeating after a lost reply must be
    /// safe. True means this acquisition is absent, whether removed by this
    /// call, already gone, or superseded. False leaves cleanup unconfirmed.
    fn release(&mut self, grant: &Grant) -> bool;
}

/// The scope and resource routing chosen by trusted configuration.
pub struct Plan {
    combined: Submission,
    resources_store: StoreId,
}

impl Plan {
    /// Validates routing before any authority operation.
    ///
    /// # Errors
    ///
    /// Refuses a set spanning more than one resource authority.
    pub fn new(combined: Submission, resource_stores: &[StoreId]) -> Result<Self, Refusal> {
        let resources_store = resource_stores.first().copied().unwrap_or(combined.store);
        if resource_stores
            .iter()
            .any(|store| *store != resources_store)
        {
            return Err(Refusal::SplitResourceAuthorities);
        }
        Ok(Self {
            combined: Submission {
                stage: Stage::Combined,
                ..combined
            },
            resources_store,
        })
    }

    /// Acquires all task and resource stages, retaining any unresolved state.
    pub fn acquire(self, authority: &mut impl ReservationAuthority) -> Admission {
        let mut held = Vec::new();
        for submission in self.submissions() {
            if held.iter().any(|grant| !authority.current(grant)) {
                return unwind(authority, held, Refusal::OwnershipChanged);
            }
            match authority.reserve(&submission) {
                Disposition::Acquired(grant) if grant.submission == submission => {
                    held.push(grant);
                }
                Disposition::Refused => return unwind(authority, held, Refusal::Rejected),
                Disposition::Acquired(_) | Disposition::Unknown => {
                    return Admission::Pending(Pending {
                        held,
                        submission: Some(submission),
                        reason: Refusal::Recovered,
                    });
                }
            }
        }
        let reservation = ReservationSet { held };
        if reservation.current(authority) {
            Admission::Ready(reservation)
        } else {
            unwind(authority, reservation.held, Refusal::OwnershipChanged)
        }
    }

    fn submissions(self) -> Vec<Submission> {
        if self.combined.store == self.resources_store
            || (self.combined.holds.is_empty() && self.combined.meters.is_empty())
        {
            return vec![self.combined];
        }
        let task = Submission {
            stage: Stage::Task,
            holds: BTreeSet::new(),
            meters: Vec::new(),
            ..self.combined.clone()
        };
        let resources = Submission {
            store: self.resources_store,
            stage: Stage::Resources,
            ..self.combined
        };
        vec![task, resources]
    }
}

/// The outcome of admission, including state that still needs recovery.
pub enum Admission {
    Ready(ReservationSet),
    Refused(Refusal),
    Pending(Pending),
}

/// Confirmed grants. The executor rechecks these at each protected effect.
pub struct ReservationSet {
    held: Vec<Grant>,
}

impl ReservationSet {
    /// Returns evidence for both stages or the atomic combined stage.
    #[must_use]
    pub fn grants(&self) -> &[Grant] {
        &self.held
    }

    /// Checks fresh ownership and deadlines at the authority.
    pub fn current(&self, authority: &mut impl ReservationAuthority) -> bool {
        self.held.iter().all(|grant| authority.current(grant))
    }

    /// Releases the set in reverse acquisition order.
    pub fn release(self, authority: &mut impl ReservationAuthority) -> Option<Pending> {
        match unwind(authority, self.held, Refusal::Recovered) {
            Admission::Pending(pending) => Some(pending),
            _ => None,
        }
    }
}

/// An ambiguous submission or incomplete exact-grant cleanup.
pub struct Pending {
    held: Vec<Grant>,
    submission: Option<Submission>,
    reason: Refusal,
}

impl Pending {
    /// Returns the unresolved submission, if recovery is awaiting disposition.
    #[must_use]
    pub const fn submission(&self) -> Option<&Submission> {
        self.submission.as_ref()
    }

    /// Returns the already confirmed acquisitions that still require cleanup.
    #[must_use]
    pub fn held(&self) -> &[Grant] {
        &self.held
    }

    /// Settles the exact original attempt and unwinds its owned grants.
    ///
    /// A recovered grant goes through cleanup. Fresh admission is a new attempt
    /// after a terminal outcome, with current eligibility checked by the caller.
    pub fn reconcile(mut self, authority: &mut impl ReservationAuthority) -> Admission {
        if let Some(submission) = &self.submission {
            match authority.reconcile(submission) {
                Disposition::Acquired(grant) if &grant.submission == submission => {
                    self.held.push(grant);
                }
                Disposition::Refused => (),
                Disposition::Acquired(_) | Disposition::Unknown => {
                    return Admission::Pending(self);
                }
            }
        }
        unwind(authority, self.held, self.reason)
    }
}

fn unwind(
    authority: &mut impl ReservationAuthority,
    mut held: Vec<Grant>,
    reason: Refusal,
) -> Admission {
    while let Some(grant) = held.last() {
        if !authority.release(grant) {
            return Admission::Pending(Pending {
                held,
                submission: None,
                reason,
            });
        }
        held.pop();
    }
    Admission::Refused(reason)
}
