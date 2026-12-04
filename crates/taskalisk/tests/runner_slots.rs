//! Concurrency admission for the bounded runner (flyingrobots/taskalisk#13).

use std::num::NonZeroUsize;
use std::sync::mpsc;
use std::thread;

use taskalisk::runner::AgentSlots;

#[test]
fn a_concurrent_invocation_cannot_start_when_all_slots_are_in_use() {
    let slots = AgentSlots::new(NonZeroUsize::new(2).expect("positive limit"));
    thread::scope(|scope| {
        let (started, running) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let shared = &slots;
        scope.spawn(move || {
            let _first = shared.try_acquire().expect("one slot available");
            started.send(()).expect("report that a slot is held");
            let _ = released.recv();
        });
        running.recv().expect("worker acquired a slot");
        let second = slots.try_acquire().expect("second slot available");
        let excess = slots.try_acquire();
        drop(second);
        let returned = slots.try_acquire();
        drop(release);
        assert!(excess.is_none(), "both slots are held");
        assert!(returned.is_some(), "the released slot can be reused");
    });
}
