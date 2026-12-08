//! One task lease key for the code that takes a lease and the preflight
//! that reads the inventory (flyingrobots/taskalisk#10).

use std::collections::BTreeSet;
use std::fs;

use issue_dag_core::IssueRef;
use serde_json::json;
use taskalisk::git_locks_reservations::wrapper_args;
use taskalisk::task_lease::{
    InventoryError, LeasePath, classify, inventory, key, record_taken, taken, taken_marker,
};

fn task() -> IssueRef {
    IssueRef::parse("FlyingRobots/Widgets#7").expect("a reference")
}

fn line(state: &str, paths: &[&str]) -> Vec<u8> {
    let mut text = json!({"state": state, "paths": paths}).to_string();
    text.push('\n');
    text.into_bytes()
}

#[test]
fn the_reservation_holds_the_same_key_the_inventory_reads() {
    assert_eq!(key(&task()), "task/flyingrobots/widgets#7");
    let args = wrapper_args(&task(), "executor", 60, &BTreeSet::new(), &[])
        .expect("a representable reservation");
    let held = &args[args.len() - 2];
    assert_eq!(held, &key(&task()));
    assert_eq!(classify(held), LeasePath::Task(task()));
    assert_eq!(
        inventory(Some(0), &line("live", &[held]), b""),
        Ok(BTreeSet::from([task()]))
    );
}

#[test]
fn a_live_lease_under_a_non_canonical_spelling_refuses_the_inventory() {
    for path in [
        "task/FlyingRobots/Widgets#7",
        "task/flyingrobots/widgets#07",
        "task/flyingrobots/widgets",
        "task/ flyingrobots/widgets#7",
    ] {
        assert_eq!(
            classify(path),
            LeasePath::NonCanonical(path.to_owned()),
            "{path}"
        );
        assert_eq!(
            inventory(Some(0), &line("live", &[path]), b""),
            Err(InventoryError::NonCanonical(path.to_owned())),
            "{path}"
        );
    }
    assert_eq!(classify("exports/report"), LeasePath::Other);
    assert_eq!(
        inventory(
            Some(0),
            &line("expired", &["task/FlyingRobots/Widgets#7"]),
            b""
        ),
        Ok(BTreeSet::new()),
        "an expired lease is not live"
    );
}

#[test]
fn a_missing_store_is_an_error_once_a_lease_was_taken_from_it() {
    let root = tempfile::tempdir().expect("scratch root");
    let store = root.path().join("locks.git");
    let notice = json!({"event": "store-missing", "store": store}).to_string();
    assert_eq!(taken(&store).ok(), Some(false));
    assert_eq!(
        inventory(Some(1), b"", notice.as_bytes()),
        Ok(BTreeSet::new()),
        "a store never used holds no lease"
    );

    record_taken(&store).expect("record the first lease");
    record_taken(&store).expect("recording again is harmless");
    assert_eq!(taken(&store).ok(), Some(true));
    assert!(
        taken_marker(&store)
            .expect("a marker location")
            .starts_with(root.path())
    );
    assert_eq!(
        inventory(Some(1), b"", notice.as_bytes()),
        Err(InventoryError::StoreMissingAfterLease(store.clone()))
    );

    // A marker that is not a plain file cannot be trusted either way.
    let odd = root.path().join("odd.git");
    fs::create_dir(taken_marker(&odd).expect("a marker location")).expect("a directory");
    let notice = json!({"event": "store-missing", "store": odd}).to_string();
    assert_eq!(
        inventory(Some(1), b"", notice.as_bytes()),
        Err(InventoryError::Unreadable)
    );
}

#[test]
fn an_unreadable_inventory_is_refused() {
    assert_eq!(
        inventory(Some(2), b"", b""),
        Err(InventoryError::Unreadable)
    );
    assert_eq!(
        inventory(Some(0), b"not json\n", b""),
        Err(InventoryError::Unreadable)
    );
    let relative = json!({"event": "store-missing", "store": "locks.git"}).to_string();
    assert_eq!(
        inventory(Some(1), b"", relative.as_bytes()),
        Err(InventoryError::Unreadable)
    );
}
