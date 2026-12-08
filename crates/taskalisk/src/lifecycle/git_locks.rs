//! The same-host task lease through Git Locks (flyingrobots/taskalisk#192
//! and flyingrobots/taskalisk#246).
//!
//! [`GitLocksLease`] reserves the task key, its holds and its meters in one
//! [`GitLocksStore::reserve`], confirms the exact reservation at the store
//! for the claim watch, renews it under its acquisition guard, and releases
//! it through the wrapper's guarded cleanup. A reservation whose outcome is
//! not proven is kept, never dropped, so recovery can settle it
//! (flyingrobots/taskalisk#195).
//!
//! A renewal asks for the reservation's own TTL again, so the store's lease
//! never ends earlier than the one the watch was given. A metered
//! reservation cannot be renewed under the guard (Git Locks 0.9.0): give it
//! a TTL that covers the whole run.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::claim_watch::{Grant, Ownership};
use crate::git_locks_reservations::{
    GitLocksStore, PendingReservation, RenewalError, Reservation, ReservationError, ReserveFailure,
};
use crate::task_lease;

use super::{LeaseError, LeaseGrant, LeaseRequest, TaskLease};

#[derive(Default)]
struct Held {
    reservation: Option<Reservation>,
    unsettled: Vec<PendingReservation>,
}

/// One task's reservation in a configured Git Locks store.
pub struct GitLocksLease<'a> {
    store: &'a GitLocksStore,
    holder: String,
    ttl_seconds: u64,
    held: Mutex<Held>,
}

impl<'a> GitLocksLease<'a> {
    /// A lease taken in `store` by `holder` for `ttl_seconds`, renewed to
    /// the same TTL.
    #[must_use]
    pub fn new(store: &'a GitLocksStore, holder: impl Into<String>, ttl_seconds: u64) -> Self {
        Self {
            store,
            holder: holder.into(),
            ttl_seconds,
            held: Mutex::new(Held::default()),
        }
    }

    fn with_held<T>(&self, work: impl FnOnce(&mut Held) -> T) -> T {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let output = work(&mut held);
        drop(held);
        output
    }

    /// How many reservations with unproven outcomes this lease keeps for
    /// recovery.
    #[must_use]
    pub fn unsettled(&self) -> usize {
        self.with_held(|held| held.unsettled.len())
    }
}

impl TaskLease for GitLocksLease<'_> {
    fn acquire(&self, request: &LeaseRequest<'_>) -> Result<LeaseGrant, LeaseError> {
        // The store spells the key itself; a request with another spelling
        // would hold a different lease from the one dispatch reads.
        if request.key != task_lease::key(request.task) {
            return Err(LeaseError::Unavailable);
        }
        self.with_held(|held| {
            if held.reservation.is_some() {
                return Err(LeaseError::Unavailable);
            }
            let requested_at = Instant::now();
            match self.store.reserve(
                request.task,
                request.attempt,
                &self.holder,
                self.ttl_seconds,
                request.holds,
                request.meters,
            ) {
                Ok(reservation) => {
                    let acquisition = reservation.lease().acquisition.clone();
                    held.reservation = Some(reservation);
                    Ok(LeaseGrant {
                        acquisition,
                        grant: Grant::new(requested_at, Duration::from_secs(self.ttl_seconds)),
                    })
                }
                Err(ReserveFailure::Rejected(error)) => Err(match error {
                    ReservationError::Contended | ReservationError::UndefinedMeter => {
                        LeaseError::Contended
                    }
                    ReservationError::RecoveryRequired | ReservationError::Unconfirmed => {
                        LeaseError::Unconfirmed
                    }
                    ReservationError::InvalidRequest
                    | ReservationError::TaskNamespaceHold
                    | ReservationError::Unavailable => LeaseError::Unavailable,
                }),
                Err(ReserveFailure::Pending(pending)) => {
                    held.unsettled.push(*pending);
                    Err(LeaseError::Unconfirmed)
                }
            }
        })
    }

    fn confirm(&self, _deadline: Instant) -> Ownership {
        self.with_held(|held| {
            let Some(reservation) = held.reservation.as_mut() else {
                return Ownership::Lost;
            };
            match self.store.confirm_current(reservation) {
                Ok(()) => Ownership::Current,
                Err(ReservationError::Unavailable) => Ownership::Unavailable,
                Err(_) => Ownership::Lost,
            }
        })
    }

    fn renew(&self) -> Result<Grant, LeaseError> {
        self.with_held(|held| {
            let reservation = held.reservation.as_mut().ok_or(LeaseError::NotHeld)?;
            let requested_at = Instant::now();
            match self.store.renew(reservation, self.ttl_seconds) {
                Ok(_) => Ok(Grant::new(
                    requested_at,
                    Duration::from_secs(self.ttl_seconds),
                )),
                Err(RenewalError::Metered | RenewalError::NotHeld) => Err(LeaseError::NotHeld),
                Err(RenewalError::Unconfirmed) => Err(LeaseError::Unconfirmed),
                Err(_) => Err(LeaseError::Unavailable),
            }
        })
    }

    fn release(&self) -> Result<(), LeaseError> {
        self.with_held(|held| {
            let reservation = held.reservation.as_mut().ok_or(LeaseError::NotHeld)?;
            match reservation.release() {
                Ok(()) => {
                    held.reservation = None;
                    Ok(())
                }
                Err(_) => Err(LeaseError::Unconfirmed),
            }
        })
    }
}
