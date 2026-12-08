//! Checks that a test fixture removes the scratch directory it creates
//! (flyingrobots/taskalisk#270).
//!
//! A fixture that makes a directory under the temporary directory must hand
//! the test a guard that removes it, so the directory goes when the test
//! ends and also when the test fails by panicking.

use std::path::PathBuf;
use std::sync::mpsc;

/// How the fixture's test ends.
#[derive(Clone, Copy, Debug)]
pub enum Ending {
    /// The test returns normally.
    Passes,
    /// The test panics while the fixture is still in scope.
    Panics,
}

/// Runs `fixture` on its own thread, which ends as `ending` says while it
/// still holds the guard the fixture returned, then asserts that the scratch
/// root the fixture reported no longer exists.
///
/// `fixture` returns its guard and the root of the scratch directory it
/// created.
pub fn assert_removes_scratch<G, F>(ending: Ending, fixture: F)
where
    F: FnOnce() -> (G, PathBuf) + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    let test = std::thread::spawn(move || {
        let (guard, root) = fixture();
        assert!(root.is_dir(), "the fixture created {}", root.display());
        sender.send(root).expect("report the scratch root");
        if matches!(ending, Ending::Panics) {
            panic!("intended failure while the fixture is in scope");
        }
        drop(guard);
    });
    let ended = test.join();
    let root = receiver
        .recv()
        .expect("the fixture reported its scratch root");
    assert_eq!(
        ended.is_err(),
        matches!(ending, Ending::Panics),
        "the fixture's test ended as {ending:?}"
    );
    assert!(
        !root.exists(),
        "{ending:?}: the fixture left {} behind",
        root.display()
    );
}
