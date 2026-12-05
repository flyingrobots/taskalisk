//! The adapter's time source.
//!
//! Production uses the system clocks. A manual clock lets a test decide when
//! adapter deadlines and lease deadlines pass, so a slow host cannot expire
//! them. Under a manual clock, waits on subprocess output end on the event
//! itself, or at a generous safety stop that reports failure.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The longest real wait for one subprocess event under a manual clock. It
/// only stops a hung test; a manual-clock test never passes by reaching it.
const SAFETY_STOP: Duration = Duration::from_secs(300);

/// Time source for operation deadlines and lease liveness.
#[derive(Clone, Default)]
pub struct Clock(Option<Arc<Manual>>);

struct Manual {
    origin: Instant,
    wall_origin_ms: u128,
    offset_ms: AtomicU64,
}

impl Clock {
    /// The system monotonic and wall clocks.
    #[must_use]
    pub const fn system() -> Self {
        Self(None)
    }

    /// A test clock that starts at the current time and moves only when
    /// [`Clock::advance`] is called.
    #[doc(hidden)]
    #[must_use]
    pub fn manual() -> Self {
        let wall_origin_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        Self(Some(Arc::new(Manual {
            origin: Instant::now(),
            wall_origin_ms,
            offset_ms: AtomicU64::new(0),
        })))
    }

    /// Moves a manual clock forward. The system clock ignores this.
    #[doc(hidden)]
    pub fn advance(&self, by: Duration) {
        if let Some(manual) = &self.0 {
            let by = u64::try_from(by.as_millis()).unwrap_or(u64::MAX);
            manual.offset_ms.fetch_add(by, Ordering::SeqCst);
        }
    }

    fn now(&self) -> Instant {
        self.0.as_ref().map_or_else(Instant::now, |manual| {
            manual.origin + Duration::from_millis(manual.offset_ms.load(Ordering::SeqCst))
        })
    }

    /// Milliseconds since the Unix epoch, or `None` if the clock is unusable.
    pub(super) fn wall_millis(&self) -> Option<u128> {
        self.0.as_ref().map_or_else(
            || {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .map(|since| since.as_millis())
            },
            |manual| {
                manual
                    .wall_origin_ms
                    .checked_add(u128::from(manual.offset_ms.load(Ordering::SeqCst)))
            },
        )
    }

    /// A deadline `after` from now on this clock.
    pub(super) fn deadline(&self, after: Duration) -> Deadline {
        Deadline {
            at: self.now() + after,
            clock: self.clone(),
        }
    }
}

/// One operation's deadline on its clock.
#[derive(Clone)]
pub(super) struct Deadline {
    clock: Clock,
    at: Instant,
}

impl Deadline {
    pub(super) fn expired(&self) -> bool {
        self.clock.now() >= self.at
    }

    /// How long one blocking wait may last before the deadline is checked.
    pub(super) fn remaining(&self) -> Duration {
        if self.expired() {
            return Duration::ZERO;
        }
        match &self.clock.0 {
            None => self.at.saturating_duration_since(Instant::now()),
            Some(_) => SAFETY_STOP,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manual_deadline_passes_only_when_the_clock_advances() {
        let clock = Clock::manual();
        let deadline = clock.deadline(Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(20));
        assert!(!deadline.expired());
        assert_eq!(deadline.remaining(), SAFETY_STOP);
        clock.advance(Duration::from_secs(5));
        assert!(deadline.expired());
        assert_eq!(deadline.remaining(), Duration::ZERO);
    }
}
