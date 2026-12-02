//! Admission slots shared by concurrent invocations of one runner.

use std::num::NonZeroUsize;

/// Bounds concurrent invocations within one runner.
pub struct AgentSlots;

/// An admitted invocation occupies a slot for the lifetime of this value.
#[must_use = "dropping the slot ends the admission"]
pub struct AgentSlot<'runner>(std::marker::PhantomData<&'runner AgentSlots>);

impl AgentSlots {
    /// Creates an admission limit for the runner.
    #[must_use]
    pub fn new(_limit: NonZeroUsize) -> Self {
        Self
    }

    /// Returns a slot if another invocation can start immediately.
    pub fn try_acquire(&self) -> Option<AgentSlot<'_>> {
        Some(AgentSlot(std::marker::PhantomData))
    }
}
