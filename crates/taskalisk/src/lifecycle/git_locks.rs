//! The same-host task lease through Git Locks (flyingrobots/taskalisk#192).
//!
//! STUB: replaced in the GREEN step.

use std::time::Instant;

use crate::claim_watch::{Grant, Ownership};
use crate::git_locks_reservations::GitLocksStore;

use super::{LeaseError, LeaseGrant, LeaseRequest, TaskLease};

/// One task's reservation in a configured Git Locks store.
pub struct GitLocksLease<'a> {
    store: &'a GitLocksStore,
    holder: String,
    ttl_seconds: u64,
}

impl<'a> GitLocksLease<'a> {
    /// A lease taken in `store` by `holder` for `ttl_seconds`.
    #[must_use]
    pub fn new(store: &'a GitLocksStore, holder: impl Into<String>, ttl_seconds: u64) -> Self {
        Self {
            store,
            holder: holder.into(),
            ttl_seconds,
        }
    }
}

impl TaskLease for GitLocksLease<'_> {
    fn acquire(&self, request: &LeaseRequest<'_>) -> Result<LeaseGrant, LeaseError> {
        let _ = (request, self.store, &self.holder, self.ttl_seconds);
        Err(LeaseError::Unavailable)
    }

    fn confirm(&self, deadline: Instant) -> Ownership {
        let _ = deadline;
        Ownership::Unavailable
    }

    fn renew(&self) -> Result<Grant, LeaseError> {
        Err(LeaseError::NotHeld)
    }

    fn release(&self) -> Result<(), LeaseError> {
        Err(LeaseError::NotHeld)
    }
}
