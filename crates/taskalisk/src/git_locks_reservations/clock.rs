//! The adapter's time source.
//!
//! Production builds use only the system clocks. Builds for tests (the
//! crate's own unit tests, or the `test-clock` feature that its integration
//! tests enable) can also construct a manual clock, which moves only when the
//! test advances it, so a slow host cannot expire a deadline. Under a manual
//! clock each adapter wait still ends on its event, or after a real 5-minute
//! safety stop; reaching the safety stop makes the test fail when the clock
//! is dropped.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(any(test, feature = "test-clock"))]
use std::sync::Arc;
#[cfg(any(test, feature = "test-clock"))]
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// The longest real time one adapter wait lasts under a manual clock. It only
/// stops a hung test, and a test that reaches it fails.
#[cfg(any(test, feature = "test-clock"))]
const SAFETY_STOP: Duration = Duration::from_secs(300);

/// Time source for operation deadlines and lease liveness.
#[derive(Clone, Default)]
pub struct Clock {
    #[cfg(any(test, feature = "test-clock"))]
    manual: Option<Arc<Manual>>,
}

#[cfg(any(test, feature = "test-clock"))]
struct Manual {
    origin: Instant,
    wall_origin_ms: u128,
    offset_ms: AtomicU64,
    safety_stopped: AtomicBool,
}

#[cfg(any(test, feature = "test-clock"))]
impl Drop for Manual {
    fn drop(&mut self) {
        assert!(
            !self.safety_stopped.load(Ordering::SeqCst) || std::thread::panicking(),
            "safety stop: a Git Locks adapter wait under a manual clock never ended"
        );
    }
}

impl Clock {
    /// The system monotonic and wall clocks.
    #[must_use]
    pub const fn system() -> Self {
        Self {
            #[cfg(any(test, feature = "test-clock"))]
            manual: None,
        }
    }

    /// A test clock that starts at the current time and moves only when
    /// [`Clock::advance`] is called. Available only to tests.
    #[cfg(any(test, feature = "test-clock"))]
    #[must_use]
    pub fn manual() -> Self {
        let wall_origin_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        Self {
            manual: Some(Arc::new(Manual {
                origin: Instant::now(),
                wall_origin_ms,
                offset_ms: AtomicU64::new(0),
                safety_stopped: AtomicBool::new(false),
            })),
        }
    }

    /// Moves a manual clock forward. The system clock ignores this.
    #[cfg(any(test, feature = "test-clock"))]
    pub fn advance(&self, by: Duration) {
        if let Some(manual) = &self.manual {
            let by = u64::try_from(by.as_millis()).unwrap_or(u64::MAX);
            manual.offset_ms.fetch_add(by, Ordering::SeqCst);
        }
    }

    /// How far a manual clock has been advanced since it was created; zero
    /// for the system clock. Lets a test compare the clock with a deadline.
    #[cfg(any(test, feature = "test-clock"))]
    #[must_use]
    pub fn advanced(&self) -> Duration {
        self.manual.as_ref().map_or(Duration::ZERO, |manual| {
            Duration::from_millis(manual.offset_ms.load(Ordering::SeqCst))
        })
    }

    #[cfg_attr(
        not(any(test, feature = "test-clock")),
        allow(
            clippy::unused_self,
            reason = "production builds have only the system clock"
        )
    )]
    fn now(&self) -> Instant {
        #[cfg(any(test, feature = "test-clock"))]
        if let Some(manual) = &self.manual {
            return manual.origin + Duration::from_millis(manual.offset_ms.load(Ordering::SeqCst));
        }
        Instant::now()
    }

    /// Milliseconds since the Unix epoch, or `None` if the clock is unusable.
    #[cfg_attr(
        not(any(test, feature = "test-clock")),
        allow(
            clippy::unused_self,
            reason = "production builds have only the system clock"
        )
    )]
    pub(super) fn wall_millis(&self) -> Option<u128> {
        #[cfg(any(test, feature = "test-clock"))]
        if let Some(manual) = &self.manual {
            return manual
                .wall_origin_ms
                .checked_add(u128::from(manual.offset_ms.load(Ordering::SeqCst)));
        }
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|since| since.as_millis())
    }

    /// A deadline `after` from now on this clock.
    pub(super) fn deadline(&self, after: Duration) -> Deadline {
        Deadline {
            at: self.now() + after,
            #[cfg(any(test, feature = "test-clock"))]
            started: Instant::now(),
            clock: self.clone(),
        }
    }
}

/// One operation's deadline on its clock.
#[derive(Clone)]
pub(super) struct Deadline {
    clock: Clock,
    at: Instant,
    #[cfg(any(test, feature = "test-clock"))]
    started: Instant,
}

impl Deadline {
    /// Whether the deadline has passed. Under a manual clock it also passes
    /// at the safety stop, which marks the clock so the test fails.
    pub(super) fn expired(&self) -> bool {
        #[cfg(any(test, feature = "test-clock"))]
        if let Some(manual) = &self.clock.manual
            && self.started.elapsed() >= SAFETY_STOP
        {
            manual.safety_stopped.store(true, Ordering::SeqCst);
            return true;
        }
        self.clock.now() >= self.at
    }

    /// How long one blocking wait may last before the deadline is checked.
    pub(super) fn remaining(&self) -> Duration {
        if self.expired() {
            return Duration::ZERO;
        }
        #[cfg(any(test, feature = "test-clock"))]
        if self.clock.manual.is_some() {
            return SAFETY_STOP.saturating_sub(self.started.elapsed());
        }
        self.at.saturating_duration_since(Instant::now())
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
        assert!(deadline.remaining() > Duration::from_secs(240));
        clock.advance(Duration::from_secs(5));
        assert!(deadline.expired());
        assert_eq!(deadline.remaining(), Duration::ZERO);
    }

    #[test]
    #[should_panic(expected = "safety stop")]
    fn a_wait_that_reaches_the_safety_stop_fails_the_test() {
        let clock = Clock::manual();
        let mut deadline = clock.deadline(Duration::from_secs(5));
        deadline.started = Instant::now()
            .checked_sub(SAFETY_STOP)
            .expect("a monotonic clock older than the safety stop");
        assert!(deadline.expired());
        drop(deadline);
        drop(clock);
    }
}
