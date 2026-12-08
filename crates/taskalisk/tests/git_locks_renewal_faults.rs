//! Guarded renewal against injected client faults (flyingrobots/taskalisk#246).
//!
//! The adapter runs `taskalisk-test-git-locks-fault`, a test-support client
//! built by Cargo, which wraps the verified pinned Git Locks 0.9.0 client
//! named by `TASKALISK_TEST_GIT_LOCKS` and injects one fault into `extend`.
//! Every test uses the system clock, so the handle and the store read one
//! wall clock. Each test creates its own scratch store.

#![cfg(unix)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use taskalisk::claim_authority::AttemptId;
use taskalisk::git_locks_reservations::{
    GitLocksStore, RENEWAL_LEASE_SECONDS, RenewalError, Reservation, wrapper_args,
};

const TASK: &str = "example/taskalisk#12";
const FAULT_CLIENT: &str = env!("CARGO_BIN_EXE_taskalisk-test-git-locks-fault");

fn pinned_client() -> PathBuf {
    PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"))
}

fn utilities() -> std::ffi::OsString {
    std::env::var_os("PATH").expect("trusted utilities")
}

fn job() -> String {
    let task = issue_dag_core::IssueRef::parse(TASK).expect("canonical task");
    wrapper_args(&task, "holder", 1, &BTreeSet::new(), &[]).expect("job name")[2].clone()
}

/// A scratch store whose adapter client is the fault client wrapping the
/// pinned client. The guard removes the scratch directory when dropped, so
/// declare it before anything that holds the store.
fn faulty_store() -> (tempfile::TempDir, PathBuf, GitLocksStore) {
    let bin = pinned_client();
    let scratch = tempfile::Builder::new()
        .prefix("taskalisk-renewal-faults-")
        .tempdir()
        .expect("unique scratch directory");
    let authority = scratch.path().join("authority");
    let status = Command::new("git")
        .env_clear()
        .env("PATH", utilities())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["init", "--bare", "-q"])
        .arg(&authority)
        .status()
        .expect("init scratch store");
    assert!(status.success());
    let real = std::fs::canonicalize(&bin).expect("pinned client path");
    std::fs::write(
        authority.join("fault-real-client"),
        format!("{}\n", real.display()),
    )
    .expect("name the pinned client for the fault client");
    let backend = GitLocksStore::open(Path::new(FAULT_CLIENT), &authority, &utilities())
        .expect("open the scratch store through the fault client");
    (scratch, authority, backend)
}

fn set_fault(authority: &Path, mode: &str) {
    std::fs::write(authority.join("fault-mode"), mode).expect("select the injected fault");
}

/// The job's stored expiry in milliseconds, read with the pinned client.
fn stored_expiry(authority: &Path) -> u64 {
    let output = Command::new(pinned_client())
        .args(["show", "--job", &job()])
        .env_clear()
        .env("PATH", utilities())
        .env("GIT_LOCKS_STORE", authority)
        .current_dir(authority)
        .output()
        .expect("invoke pinned Git Locks");
    assert!(output.status.success(), "the job is stored");
    let record: Value = serde_json::from_slice(&output.stdout).expect("JSON record");
    record["expires"].as_u64().expect("stored expiry") * 1000
}

fn reserve(backend: &GitLocksStore, ttl: u64) -> Reservation {
    backend
        .reserve(
            &issue_dag_core::IssueRef::parse(TASK).expect("canonical task"),
            AttemptId::from_bytes([47; 16]),
            "renewer",
            ttl,
            &BTreeSet::from(["exports".to_owned()]),
            &[],
        )
        .expect("whole reservation")
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_reported_renewal_that_wrote_nothing_is_unconfirmed_and_keeps_the_lease() {
    let (_scratch, authority, backend) = faulty_store();
    let mut claim = reserve(&backend, RENEWAL_LEASE_SECONDS);
    let previous = claim.lease().clone();
    let stored = stored_expiry(&authority);
    assert_eq!(previous.expires_at, stored);

    // The client reports a well-formed renewal, to an expiry one second
    // from now, and writes nothing.
    set_fault(&authority, "extend-fake");
    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::Unconfirmed),
        "an unverified reply is not a renewal"
    );
    assert_eq!(stored_expiry(&authority), stored, "nothing was written");
    assert!(
        claim.lease().expires_at <= previous.expires_at,
        "the lease is no later than before"
    );
    assert_eq!(claim.lease().acquisition, previous.acquisition);
    backend
        .verify_current(&mut claim)
        .expect("the handle still matches the unchanged store");

    set_fault(&authority, "pass");
    claim.release().expect("guarded release");
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_committed_renewal_with_a_lost_reply_leaves_the_lease_no_later_than_the_store() {
    let (_scratch, authority, backend) = faulty_store();
    // A long single TTL, as flyingrobots/taskalisk#192 takes it.
    let mut claim = reserve(&backend, 3600);
    let previous = claim.lease().clone();

    for mode in ["extend-garble", "extend-drop"] {
        set_fault(&authority, mode);
        assert_eq!(
            backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
            Err(RenewalError::Unconfirmed),
            "{mode}"
        );
        let stored = stored_expiry(&authority);
        assert!(
            stored < previous.expires_at,
            "{mode}: the short renewal committed"
        );
        assert!(
            claim.lease().expires_at <= stored,
            "{mode}: the handle's deadline {} is later than the store's {stored}",
            claim.lease().expires_at
        );
        assert_eq!(claim.lease().acquisition, previous.acquisition);
    }

    // A confirmed renewal brings the handle back in step with the store.
    set_fault(&authority, "pass");
    let renewed = backend
        .renew(&mut claim, RENEWAL_LEASE_SECONDS)
        .expect("a confirmed renewal after the lost replies");
    assert_eq!(renewed.expires_at, stored_expiry(&authority));
    backend
        .verify_current(&mut claim)
        .expect("the renewed reservation verifies");
    claim.release().expect("guarded release");
}
