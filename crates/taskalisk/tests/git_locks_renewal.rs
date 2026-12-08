//! Guarded renewal of a same-host reservation (flyingrobots/taskalisk#246).
//!
//! The ignored tests need `TASKALISK_TEST_GIT_LOCKS` to name a verified
//! Git Locks 0.9.0 executable. Each test creates its own scratch store and
//! never touches a host store.

#![cfg(unix)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use issue_dag_core::{IssueRef, MeterClaim};
use serde_json::Value;
use taskalisk::claim_authority::AttemptId;
use taskalisk::git_locks_reservations::{
    Clock, GitLocksStore, RENEWAL_INTERVAL, RENEWAL_LEASE_SECONDS, RenewalError, Reservation,
    wrapper_args,
};

const TASK: &str = "example/taskalisk#12";

/// Stops a hung test. A wait on a test-controlled event uses it only to fail
/// loudly; no assertion depends on it.
const SAFETY_STOP: Duration = Duration::from_secs(300);

#[test]
fn the_renewal_cadence_is_the_adr_0015_pilot_default() {
    // ADR 0015 D6: a 60-second lease renewed every 15 seconds.
    assert_eq!(RENEWAL_LEASE_SECONDS, 60);
    assert_eq!(RENEWAL_INTERVAL, Duration::from_secs(15));
}

fn pinned_client() -> PathBuf {
    PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"))
}

fn utilities() -> std::ffi::OsString {
    std::env::var_os("PATH").expect("trusted utilities")
}

fn task() -> IssueRef {
    IssueRef::parse(TASK).expect("canonical task")
}

fn job() -> String {
    wrapper_args(&task(), "holder", 1, &BTreeSet::new(), &[]).expect("job name")[2].clone()
}

/// A scratch store with a two-slot `cpu` meter. The guard removes the
/// scratch directory when dropped, so declare it before anything that
/// holds the store.
fn scratch_store(bin: &Path) -> (tempfile::TempDir, PathBuf) {
    let scratch = tempfile::Builder::new()
        .prefix("taskalisk-renewal-")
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
    let (code, _) = locks(
        bin,
        &authority,
        &["sem", "create", "cpu", "--capacity", "2"],
    );
    assert_eq!(code, Some(0), "configure the scratch meter");
    (scratch, authority)
}

/// Runs the pinned client directly against the scratch store and returns
/// its exit status and every JSON line it printed, stdout then stderr.
fn locks(bin: &Path, authority: &Path, args: &[&str]) -> (Option<i32>, Vec<Value>) {
    let output = Command::new(bin)
        .args(args)
        .env_clear()
        .env("PATH", utilities())
        .env("GIT_LOCKS_STORE", authority)
        .current_dir(authority)
        .output()
        .expect("invoke pinned Git Locks");
    let lines = [output.stdout, output.stderr]
        .iter()
        .flat_map(|bytes| {
            String::from_utf8(bytes.clone())
                .expect("UTF-8 output")
                .lines()
                .map(|line| serde_json::from_str(line).expect("JSON line"))
                .collect::<Vec<Value>>()
        })
        .collect();
    (output.status.code(), lines)
}

/// The authority's current record for the task's job.
fn show(bin: &Path, authority: &Path) -> Value {
    let (code, mut lines) = locks(bin, authority, &["show", "--job", &job()]);
    assert_eq!(code, Some(0), "{lines:?}");
    lines.remove(0)
}

fn held_until(bin: &Path, authority: &Path, path: &str) -> u64 {
    let (code, lines) = locks(bin, authority, &["check", path]);
    // `check` exits 1 when any path it names is held.
    assert_eq!(code, Some(1), "{lines:?}");
    assert_eq!(lines[0]["state"], "held", "{path}: {lines:?}");
    assert_eq!(lines[0]["job"], job().as_str(), "{path}: {lines:?}");
    lines[0]["expires"].as_u64().expect("path expiry")
}

/// The fields that identify one stored acquisition and its lease.
fn identity(record: &Value) -> [Value; 4] {
    ["holder", "acquisition", "record", "expires"].map(|field| record[field].clone())
}

fn reserve(backend: &GitLocksStore, ttl: u64, meters: &[MeterClaim]) -> Reservation {
    backend
        .reserve(
            &task(),
            AttemptId::from_bytes([46; 16]),
            "renewer",
            ttl,
            &BTreeSet::from(["exports".to_owned()]),
            meters,
        )
        .expect("whole reservation")
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn renewing_an_unmetered_reservation_twice_extends_its_job_and_path_leases() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let mut claim = reserve(&backend, 30, &[]);
    let original = claim.lease().clone();
    let acquisition = show(&bin, &authority)["acquisition"].clone();

    let first = backend
        .renew(&mut claim, RENEWAL_LEASE_SECONDS)
        .expect("first guarded renewal");
    assert!(first.expires_at > original.expires_at, "renewal extends");
    let second = backend
        .renew(&mut claim, RENEWAL_LEASE_SECONDS)
        .expect("the acquisition survives renewal, so a second renewal is admitted");
    assert!(second.expires_at >= first.expires_at);

    for lease in [&first, &second] {
        assert_eq!(lease.acquisition, original.acquisition, "same acquisition");
    }
    assert_eq!(
        claim.lease(),
        &second,
        "the handle carries the renewed lease"
    );
    let record = show(&bin, &authority);
    assert_eq!(record["acquisition"], acquisition);
    assert_eq!(
        record["expires"].as_u64().map(|s| s * 1000),
        Some(second.expires_at)
    );
    for path in [format!("task/{TASK}"), "exports/".to_owned()] {
        assert_eq!(
            held_until(&bin, &authority, &path) * 1000,
            second.expires_at,
            "{path} is renewed with the job"
        );
    }
    backend
        .verify_current(&mut claim)
        .expect("the renewed reservation verifies");
    claim
        .release()
        .expect("the wrapper's guarded cleanup releases a renewed reservation");
    let (code, lines) = locks(&bin, &authority, &["show", "--job", &job()]);
    assert_eq!(
        (code, lines[0]["event"].as_str()),
        (Some(1), Some("missing"))
    );
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_renewal_under_a_different_acquisition_is_refused_and_leaves_the_holder_intact() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let mut claim = reserve(&backend, 60, &[]);
    let lease = claim.lease().clone();
    let ours = show(&bin, &authority)["acquisition"].clone();
    // Another process replaces the job with its own acquisition.
    let (code, lines) = locks(&bin, &authority, &["release", "--job", &job()]);
    assert_eq!(code, Some(0), "{lines:?}");
    let task_path = format!("task/{TASK}");
    let (code, lines) = locks(
        &bin,
        &authority,
        &[
            "claim",
            "--job",
            &job(),
            "--holder",
            "intruder",
            "--ttl",
            "45",
            &task_path,
        ],
    );
    assert_eq!(code, Some(0), "{lines:?}");
    let intruder = show(&bin, &authority);
    assert_ne!(intruder["acquisition"], ours, "a different acquisition");

    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::Superseded)
    );
    assert_eq!(identity(&show(&bin, &authority)), identity(&intruder));
    assert_eq!(claim.lease(), &lease, "no confirmed hold");
    assert!(backend.verify_current(&mut claim).is_err());
    let _ = claim.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn renewal_after_release_fails() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let mut claim = reserve(&backend, 60, &[]);
    let lease = claim.lease().clone();
    claim.release().expect("guarded release");
    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::NotHeld)
    );
    assert_eq!(claim.lease(), &lease);
    let (code, lines) = locks(&bin, &authority, &["show", "--job", &job()]);
    assert_eq!(
        (code, lines[0]["event"].as_str()),
        (Some(1), Some("missing")),
        "renewal did not bring the released job back"
    );
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_renewal_that_loses_the_race_with_release_is_missing() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let mut claim = reserve(&backend, 60, &[]);
    let lease = claim.lease().clone();
    // A release commits first; the renewal reaches the authority after it.
    let (code, lines) = locks(&bin, &authority, &["release", "--job", &job()]);
    assert_eq!(code, Some(0), "{lines:?}");
    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::Missing)
    );
    assert_eq!(claim.lease(), &lease, "no confirmed hold");
    let (code, lines) = locks(&bin, &authority, &["show", "--job", &job()]);
    assert_eq!(
        (code, lines[0]["event"].as_str()),
        (Some(1), Some("missing"))
    );
    let _ = claim.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn renewal_after_the_authority_expired_the_lease_is_refused() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let mut claim = reserve(&backend, 60, &[]);
    let lease = claim.lease().clone();
    // The authority's lease runs out while this handle's lease looks live,
    // as it would under clock skew: shorten it under the same acquisition.
    let acquisition = show(&bin, &authority)["acquisition"]
        .as_str()
        .expect("acquisition")
        .to_owned();
    let (code, lines) = locks(
        &bin,
        &authority,
        &[
            "extend",
            "--job",
            &job(),
            "--ttl",
            "1",
            "--acquisition",
            &acquisition,
        ],
    );
    assert_eq!(code, Some(0), "{lines:?}");
    let stop = Instant::now() + SAFETY_STOP;
    while show(&bin, &authority)["state"] != "expired" {
        assert!(
            Instant::now() < stop,
            "safety stop: the lease never expired"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    let expired = show(&bin, &authority);
    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::Expired)
    );
    assert_eq!(identity(&show(&bin, &authority)), identity(&expired));
    assert_eq!(claim.lease(), &lease, "no confirmed hold");
    let _ = claim.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_lease_expired_by_the_local_clock_is_not_submitted() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let clock = Clock::manual();
    let backend = GitLocksStore::open_with_clock(&bin, &authority, &utilities(), clock.clone())
        .expect("open scratch store");
    let mut claim = reserve(&backend, 60, &[]);
    let before = show(&bin, &authority);
    clock.advance(Duration::from_secs(61));
    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::Expired)
    );
    assert_eq!(
        identity(&show(&bin, &authority)),
        identity(&before),
        "nothing was submitted"
    );
    let _ = claim.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_metered_reservation_is_refused_renewal_with_a_stated_reason() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let cpu = MeterClaim {
        name: "cpu".to_owned(),
        slots: 2,
    };
    let mut claim = reserve(&backend, 60, &[cpu]);
    let lease = claim.lease().clone();
    let before = show(&bin, &authority);
    let (_, slots_before) = locks(&bin, &authority, &["sem", "show", "cpu"]);

    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::Metered)
    );
    // Neither the job nor its slots moved: no silent partial renewal.
    assert_eq!(identity(&show(&bin, &authority)), identity(&before));
    let (_, slots_after) = locks(&bin, &authority, &["sem", "show", "cpu"]);
    let slot_identity = |lines: &[Value]| {
        lines[0]["slots"]
            .as_array()
            .expect("slots")
            .iter()
            .map(identity)
            .collect::<Vec<_>>()
    };
    assert_eq!(slot_identity(&slots_after), slot_identity(&slots_before));
    assert_eq!(claim.lease(), &lease);
    backend
        .verify_current(&mut claim)
        .expect("the refused renewal leaves the reservation as it was");
    claim.release().expect("guarded release");
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_ttl_that_cannot_be_represented_is_refused_before_submission() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let mut claim = reserve(&backend, 60, &[]);
    let before = show(&bin, &authority);
    // 1e17 seconds and u64::MAX / 1000 fit Git Locks' signed 64-bit epoch,
    // but the expiry they give, in milliseconds, does not fit a lease.
    for ttl in [
        0,
        100_000_000_000_000_000,
        u64::MAX / 1000,
        i64::MAX.unsigned_abs(),
        u64::MAX,
    ] {
        assert_eq!(
            backend.renew(&mut claim, ttl),
            Err(RenewalError::InvalidRequest),
            "{ttl}"
        );
        assert_eq!(
            identity(&show(&bin, &authority)),
            identity(&before),
            "{ttl}: nothing was submitted"
        );
    }
    claim.release().expect("guarded release");
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable"]
fn a_committed_but_unconfirmed_renewal_keeps_a_conservative_deadline() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let wall_ms = || {
        u64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("working clock")
                .as_millis(),
        )
        .expect("milliseconds fit")
    };
    let origin_low = wall_ms();
    let clock = Clock::manual();
    let origin_high = wall_ms();
    let backend = GitLocksStore::open_with_clock(&bin, &authority, &utilities(), clock.clone())
        .expect("open scratch store");
    // A long single TTL, as flyingrobots/taskalisk#192 takes it.
    let mut claim = reserve(&backend, 3600, &[]);
    let previous = claim.lease().clone();
    // The handle's clock runs 120 s ahead of the store's. The renewal
    // commits at the store's time, now + 60 s, and the confirmation read
    // then finds that lease already over by the handle's clock.
    let skew = 120_000;
    clock.advance(Duration::from_millis(skew));
    assert_eq!(
        backend.renew(&mut claim, RENEWAL_LEASE_SECONDS),
        Err(RenewalError::Unconfirmed)
    );
    let stored = show(&bin, &authority)["expires"]
        .as_u64()
        .expect("stored expiry")
        * 1000;
    assert!(stored < previous.expires_at, "the short renewal committed");

    let lease = claim.lease().clone();
    assert_eq!(lease.acquisition, previous.acquisition);
    assert!(
        lease.expires_at < previous.expires_at,
        "the handle must not keep its earlier, longer deadline"
    );
    // The handle's request start, floored to whole seconds as Git Locks
    // reads `date +%s`, plus the requested lease.
    let bound = |origin: u64| ((origin + skew) / 1000 + RENEWAL_LEASE_SECONDS) * 1000;
    assert!(
        (bound(origin_low)..=bound(origin_high)).contains(&lease.expires_at),
        "{} outside {}..={}",
        lease.expires_at,
        bound(origin_low),
        bound(origin_high)
    );
    assert_ne!(
        lease.expires_at, stored,
        "the client's unverified expiry is never adopted"
    );
    let _ = claim.release();
}
