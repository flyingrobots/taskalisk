//! Admission slots shared by concurrent invocations of one runner.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Bounds concurrent invocations within one runner.
pub struct AgentSlots {
    available: AtomicUsize,
}

/// An admitted invocation occupies a slot for the lifetime of this value.
#[must_use = "dropping the slot ends the admission"]
pub struct AgentSlot<'runner>(&'runner AgentSlots);

impl AgentSlots {
    /// Creates an admission limit for the runner.
    #[must_use]
    pub const fn new(limit: NonZeroUsize) -> Self {
        Self {
            available: AtomicUsize::new(limit.get()),
        }
    }

    /// Returns a slot if another invocation can start immediately.
    pub fn try_acquire(&self) -> Option<AgentSlot<'_>> {
        // The counter controls admission. It does not publish any task state.
        self.available
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |available| {
                available.checked_sub(1)
            })
            .ok()
            .map(|_| AgentSlot(self))
    }
}

impl AgentSlot<'_> {
    /// Keeps the slot occupied for the runner's lifetime. Use it when the
    /// invocation's teardown could not be confirmed, so no new invocation
    /// starts beside processes that may still be running.
    pub const fn retain(self) {
        std::mem::forget(self);
    }
}

impl Drop for AgentSlot<'_> {
    fn drop(&mut self) {
        self.0.available.fetch_add(1, Ordering::Relaxed);
    }
}
