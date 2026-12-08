//! Same-host contention against the pinned Git Locks 0.9.0 client.
//!
//! The ignored tests need `TASKALISK_TEST_GIT_LOCKS` to name a verified
//! Git Locks 0.9.0 executable. Each test creates its own scratch store and
//! never touches a host store.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, MeterClaim};
use serde_json::Value;
use taskalisk::claim_authority::AttemptId;
use taskalisk::git_locks_reservations::{Clock, GitLocksStore, ReservationError, ReserveFailure};

mod fixture_executable;
mod scratch_guard;

const RACE_DIR: &str = "TASKALISK_TEST_RACE_DIR";
const RACE_WORKER: &str = "TASKALISK_TEST_RACE_WORKER";
const SAME_TASK: &str = "example/taskalisk#12";
const SAME_TASK_WORKERS: u8 = 4;
/// Worker number, sibling task and the independent meter it reserves.
const SIBLINGS: [(u8, &str, &str); 2] = [
    (5, "example/taskalisk#13", "io"),
    (6, "example/taskalisk#14", "net"),
];

fn pinned_client() -> PathBuf {
    PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"))
}

fn utilities() -> std::ffi::OsString {
    std::env::var_os("PATH").expect("trusted utilities")
}

fn meter(name: &str, slots: u32) -> MeterClaim {
    MeterClaim {
        name: name.to_owned(),
        slots,
    }
}

/// A Git Locks store configured by `bin`. Hold the returned guard for as
/// long as the store is used; dropping it removes the store, including when
/// the test panics (flyingrobots/taskalisk#270).
fn scratch_store(bin: &Path) -> (tempfile::TempDir, PathBuf) {
    let scratch = tempfile::Builder::new()
        .prefix("taskalisk-contention-")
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
    assert!(status.success(), "scratch store was not created");
    for (name, slots) in [("cpu", "2"), ("io", "1"), ("net", "1")] {
        client(
            bin,
            &authority,
            &["sem", "create", name, "--capacity", slots],
        );
    }
    (scratch, authority)
}

/// `scratch_store` with a client that accepts every setup command, so the
/// fixture runs without the pinned Git Locks executable.
fn accepting_scratch_store() -> (tempfile::TempDir, PathBuf) {
    let (scratch, authority) = scratch_store(Path::new("/usr/bin/true"));
    let root = authority.parent().expect("scratch root").to_owned();
    (scratch, root)
}

#[test]
fn the_contention_store_fixture_removes_its_scratch_directory() {
    use scratch_guard::{Ending, assert_removes_scratch};
    assert_removes_scratch(Ending::Passes, accepting_scratch_store);
    assert_removes_scratch(Ending::Panics, accepting_scratch_store);
}

/// Runs one read or setup command of the pinned client in the scratch store.
fn client(bin: &Path, authority: &Path, args: &[&str]) -> Vec<Value> {
    observe(bin, authority, args, &[0])
}

/// `git locks check` exits 1 when any named path is held.
fn check(bin: &Path, authority: &Path, paths: &[&str]) -> Vec<Value> {
    let args = std::iter::once("check")
        .chain(paths.iter().copied())
        .collect::<Vec<_>>();
    observe(bin, authority, &args, &[0, 1])
}

fn observe(bin: &Path, authority: &Path, args: &[&str], exits: &[i32]) -> Vec<Value> {
    let output = Command::new(bin)
        .args(args)
        .env("GIT_LOCKS_STORE", authority)
        .current_dir(authority)
        .output()
        .expect("invoke pinned Git Locks");
    assert!(
        output
            .status
            .code()
            .is_some_and(|code| exits.contains(&code)),
        "Git Locks {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("Git Locks text")
        .lines()
        .map(|line| serde_json::from_str(line).expect("JSON observation"))
        .collect()
}

fn wait_for(path: &Path, limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    while !path.exists() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    true
}

fn publish(directory: &Path, name: &str, text: &str) {
    let staging = directory.join(format!("{name}.partial"));
    std::fs::write(&staging, text).expect("write race record");
    std::fs::rename(&staging, directory.join(name)).expect("publish race record");
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn competing_processes_admit_one_task_owner_and_independent_siblings() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let rendezvous = authority.with_file_name("race");
    std::fs::create_dir(&rendezvous).expect("race directory");
    let workers = (1..=SAME_TASK_WORKERS)
        .chain(SIBLINGS.iter().map(|(worker, _, _)| *worker))
        .collect::<Vec<_>>();
    let mut children = workers
        .iter()
        .map(|worker| {
            Command::new(std::env::current_exe().expect("current test binary"))
                .args(["--exact", "competing_reservation_worker"])
                .env(RACE_DIR, &rendezvous)
                .env(RACE_WORKER, worker.to_string())
                .env("TASKALISK_TEST_STORE", &authority)
                .stdout(Stdio::null())
                .spawn()
                .expect("start worker process")
        })
        .collect::<Vec<_>>();
    for worker in &workers {
        assert!(
            wait_for(
                &rendezvous.join(format!("ready-{worker}")),
                Duration::from_secs(20)
            ),
            "worker {worker} did not open the store"
        );
    }
    publish(&rendezvous, "go", "start");
    let outcomes = workers
        .iter()
        .map(|worker| {
            let path = rendezvous.join(format!("outcome-{worker}"));
            let outcome = if wait_for(&path, Duration::from_secs(30)) {
                std::fs::read_to_string(path).expect("worker outcome")
            } else {
                "no outcome".to_owned()
            };
            (*worker, outcome)
        })
        .collect::<Vec<_>>();
    // Observe the store while the winner still holds, then let every worker
    // finish before asserting so a failure leaves no process behind.
    let holder = check(&bin, &authority, &[&format!("task/{SAME_TASK}")]);
    publish(&rendezvous, "release", "done");
    let statuses = children
        .iter_mut()
        .map(|child| child.wait().expect("reap worker"))
        .collect::<Vec<_>>();

    let same_task = outcomes
        .iter()
        .filter(|(worker, _)| *worker <= SAME_TASK_WORKERS)
        .collect::<Vec<_>>();
    let owners = same_task
        .iter()
        .filter(|(_, outcome)| outcome == "granted")
        .map(|(worker, _)| *worker)
        .collect::<Vec<_>>();
    assert_eq!(owners.len(), 1, "same-task outcomes: {same_task:?}");
    assert!(
        same_task
            .iter()
            .all(|(_, outcome)| outcome == "granted" || outcome == "RecoveryRequired"),
        "a losing same-task process must be refused before any wrapper starts: {same_task:?}"
    );
    assert_eq!(holder.len(), 1);
    assert_eq!(holder[0]["state"], "held");
    assert_eq!(holder[0]["holder"], format!("worker-{}", owners[0]));
    for (worker, _, _) in SIBLINGS {
        assert!(
            outcomes
                .iter()
                .any(|(seen, outcome)| *seen == worker && outcome == "granted"),
            "sibling worker {worker} must reserve its independent resource: {outcomes:?}"
        );
    }

    assert!(
        statuses.iter().all(std::process::ExitStatus::success),
        "a worker failed: {statuses:?}"
    );
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("reopen store");
    let mut successor = backend
        .reserve(
            &IssueRef::parse(SAME_TASK).expect("canonical task"),
            AttemptId::from_bytes([42; 16]),
            "successor",
            45,
            &BTreeSet::new(),
            &[meter("cpu", 2), meter("io", 1), meter("net", 1)],
        )
        .expect("every grant was released after the race");
    successor.release().expect("release successor");
}

/// One worker process of the contention test. It returns at once unless the
/// parent test started it.
#[test]
fn competing_reservation_worker() {
    let Some(rendezvous) = std::env::var_os(RACE_DIR).map(PathBuf::from) else {
        return;
    };
    let worker: u8 = std::env::var(RACE_WORKER)
        .expect("worker number")
        .parse()
        .expect("numeric worker");
    let authority = PathBuf::from(std::env::var_os("TASKALISK_TEST_STORE").expect("store"));
    let (task, meters) = SIBLINGS
        .iter()
        .find(|(sibling, _, _)| *sibling == worker)
        .map_or_else(
            || (SAME_TASK, vec![meter("cpu", 1)]),
            |(_, task, name)| (*task, vec![meter(name, 1)]),
        );
    let task = IssueRef::parse(task).expect("canonical task");
    let backend =
        GitLocksStore::open(&pinned_client(), &authority, &utilities()).expect("open shared store");
    publish(&rendezvous, &format!("ready-{worker}"), "ready");
    assert!(
        wait_for(&rendezvous.join("go"), Duration::from_secs(30)),
        "parent never started the race"
    );
    let outcome = backend.reserve(
        &task,
        AttemptId::from_bytes([worker; 16]),
        &format!("worker-{worker}"),
        45,
        &BTreeSet::new(),
        &meters,
    );
    match outcome {
        Ok(mut reservation) => {
            publish(&rendezvous, &format!("outcome-{worker}"), "granted");
            assert!(
                wait_for(&rendezvous.join("release"), Duration::from_secs(60)),
                "parent never released the winner"
            );
            reservation.release().expect("guarded release");
        }
        Err(ReserveFailure::Rejected(error)) => {
            publish(
                &rendezvous,
                &format!("outcome-{worker}"),
                &format!("{error:?}"),
            );
        }
        Err(ReserveFailure::Pending(_)) => {
            publish(&rendezvous, &format!("outcome-{worker}"), "pending");
            panic!("worker {worker} left an unresolved submission");
        }
    }
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn a_contended_meter_grants_nothing_and_leaves_no_task_lease() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let holder_task = IssueRef::parse("example/taskalisk#20").expect("holder task");
    let loser_task = IssueRef::parse("example/taskalisk#21").expect("losing task");
    let mut holder = backend
        .reserve(
            &holder_task,
            AttemptId::from_bytes([20; 16]),
            "holder",
            45,
            &BTreeSet::new(),
            &[meter("cpu", 2)],
        )
        .expect("holder takes the whole cpu meter");
    let holds = BTreeSet::from(["exports".to_owned()]);
    let request = [meter("io", 1), meter("net", 1), meter("cpu", 1)];
    let refused = backend.reserve(
        &loser_task,
        AttemptId::from_bytes([21; 16]),
        "loser",
        45,
        &holds,
        &request,
    );
    assert!(
        matches!(
            refused,
            Err(ReserveFailure::Rejected(ReservationError::Contended))
        ),
        "a full meter is a definitive refusal, so no reservation handle exists to launch from"
    );

    for name in ["io", "net"] {
        let shown = client(&bin, &authority, &["sem", "show", name]);
        assert_eq!(shown[0]["live"], 0, "free meter {name} was partly granted");
    }
    let paths = check(&bin, &authority, &["task/example/taskalisk#21", "exports/"]);
    assert_eq!(paths.len(), 2);
    assert!(
        paths.iter().all(|path| path["state"] == "free"),
        "the losing task left a path behind: {paths:?}"
    );
    assert_eq!(backend.pending_attempt(&loser_task), Ok(None));

    holder.release().expect("release holder");
    backend
        .reserve(
            &loser_task,
            AttemptId::from_bytes([22; 16]),
            "retry",
            45,
            &holds,
            &request,
        )
        .expect("the refused request succeeds once the meter is free")
        .release()
        .expect("release retry");
}

/// Fixture Git commands in the scratch store, with a private index so the
/// store's own index is never touched.
fn store_git(authority: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .env_clear()
        .env("PATH", utilities())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_INDEX_FILE", authority.with_file_name("fixture-index"))
        .current_dir(authority)
        .args(["--git-dir=.", "--work-tree=."])
        .args(args)
        .output()
        .expect("invoke fixture git");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("git text")
        .trim()
        .to_owned()
}

/// The current state tree with one entry added or one removed.
fn edited_tree(authority: &Path, base: &str, add: Option<&str>, remove: Option<&str>) -> String {
    store_git(authority, &["read-tree", base]);
    if let Some(name) = add {
        let blob = store_git(authority, &["hash-object", "-w", "--stdin"]);
        store_git(
            authority,
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("100644,{blob},{name}"),
            ],
        );
    }
    if let Some(name) = remove {
        store_git(authority, &["update-index", "--force-remove", name]);
    }
    store_git(authority, &["write-tree"])
}

/// A Git shim that moves `refs/locks/state` when verification looks up a
/// path index entry. `move-to` names one tree and is used once;
/// `alternate` names two trees and moves between them on every lookup.
fn ref_moving_git(authority: &Path) -> (PathBuf, std::ffi::OsString) {
    let helper = authority.with_file_name("git-shim");
    std::fs::create_dir(&helper).expect("shim directory");
    let real = std::env::split_paths(&utilities())
        .map(|path| path.join("git"))
        .find(|path| path.is_absolute() && path.is_file())
        .expect("absolute fixture git");
    std::fs::write(helper.join("real-git"), format!("{}\n", real.display())).expect("git path");
    let shim = helper.join("git");
    fixture_executable::write(
        &shim,
        concat!(
            "#!/bin/sh\nhelper=${0%/*}\n",
            "IFS= read -r git < \"$helper/real-git\"\n",
            "case \"$*\" in\n",
            "  *ls-tree*paths/*)\n",
            "    if [ -f \"$helper/move-to\" ]; then\n",
            "      IFS= read -r root < \"$helper/move-to\"\n",
            "      /bin/mv \"$helper/move-to\" \"$helper/moved\" || exit 1\n",
            "      \"$git\" --git-dir=. update-ref refs/locks/state \"$root\" || exit 1\n",
            "    elif [ -f \"$helper/alternate\" ]; then\n",
            "      { IFS= read -r first; IFS= read -r second; } < \"$helper/alternate\"\n",
            "      root=$first\n",
            "      [ \"$(\"$git\" --git-dir=. rev-parse refs/locks/state)\" = \"$first\" ] && root=$second\n",
            "      \"$git\" --git-dir=. update-ref refs/locks/state \"$root\" || exit 1\n",
            // Count a move only once update-ref has completed it.
            "      printf 'x' >> \"$helper/moves\"\n",
            "    fi ;;\nesac\nexec \"$git\" \"$@\"\n",
        ),
        0o700,
    );
    let path = std::env::join_paths(
        std::iter::once(helper.clone()).chain(std::env::split_paths(&utilities())),
    )
    .expect("shim PATH");
    (helper, path)
}

/// Stops a hung test; it only fails loudly and never decides a result.
const SAFETY_STOP: Duration = Duration::from_secs(300);

/// Waits until the shim has moved the ref `count` times. Returns false if
/// verification ended first, which the caller reports as a failure.
fn wait_for_moves(log: &Path, count: usize, finished: &AtomicBool) -> bool {
    let stop = Instant::now() + SAFETY_STOP;
    loop {
        if std::fs::read(log).map_or(0, |moves| moves.len()) >= count {
            return true;
        }
        if finished.load(Ordering::SeqCst) {
            return false;
        }
        assert!(
            Instant::now() < stop,
            "safety stop: the ref never moved {count} times"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

struct MovingRef {
    bin: PathBuf,
    authority: PathBuf,
    helper: PathBuf,
    backend: GitLocksStore,
    clock: Clock,
    reservation: taskalisk::git_locks_reservations::Reservation,
    job: String,
    granted: String,
    /// Removes the scratch store when dropped; declared last, so it outlives
    /// the backend and reservation that use the store.
    _scratch: tempfile::TempDir,
}

fn granted_behind_a_moving_ref() -> MovingRef {
    let bin = pinned_client();
    let (scratch, authority) = scratch_store(&bin);
    let (helper, path) = ref_moving_git(&authority);
    // A manual clock: only the test decides when a verification deadline passes.
    let clock = Clock::manual();
    let backend = GitLocksStore::open_with_clock(&bin, &authority, &path, clock.clone())
        .expect("open scratch store");
    let task = IssueRef::parse("example/taskalisk#30").expect("task");
    let meters = [meter("cpu", 2)];
    let reservation = backend
        .reserve(
            &task,
            AttemptId::from_bytes([30; 16]),
            "verifier",
            45,
            &BTreeSet::new(),
            &meters,
        )
        .expect("unarmed shim leaves admission unchanged");
    let job = taskalisk::git_locks_reservations::wrapper_args(
        &task,
        "verifier",
        45,
        &BTreeSet::new(),
        &meters,
    )
    .expect("job name")[2]
        .clone();
    let granted = store_git(&authority, &["rev-parse", "refs/locks/state"]);
    MovingRef {
        bin,
        authority,
        helper,
        backend,
        clock,
        reservation,
        job,
        granted,
        _scratch: scratch,
    }
}

impl MovingRef {
    /// Restores the granted tree, then releases through the wrapper.
    fn release(mut self) {
        for trigger in ["move-to", "alternate"] {
            let _ = std::fs::remove_file(self.helper.join(trigger));
        }
        let current = store_git(&self.authority, &["rev-parse", "refs/locks/state"]);
        store_git(
            &self.authority,
            &["update-ref", "refs/locks/state", &self.granted, &current],
        );
        self.reservation.release().expect("guarded release");
        let left = check(&self.bin, &self.authority, &["task/example/taskalisk#30"]);
        assert_eq!(left[0]["state"], "free");
    }
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn verification_follows_a_moved_ref_that_still_holds_the_grant() {
    let mut fixture = granted_behind_a_moving_ref();
    let kept = edited_tree(
        &fixture.authority,
        &fixture.granted,
        Some("fixture/unrelated"),
        None,
    );
    std::fs::write(fixture.helper.join("move-to"), format!("{kept}\n")).expect("arm one move");
    assert_eq!(
        fixture.backend.verify_current(&mut fixture.reservation),
        Ok(()),
        "an unrelated commit during the read cannot unconfirm a held grant"
    );
    assert!(
        fixture.helper.join("moved").exists(),
        "the shim moved the ref"
    );
    assert_eq!(
        store_git(&fixture.authority, &["rev-parse", "refs/locks/state"]),
        kept
    );
    fixture.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn verification_refuses_a_moved_ref_without_the_grant() {
    let mut fixture = granted_behind_a_moving_ref();
    let job_entry = format!("jobs/{}", fixture.job);
    let without = edited_tree(&fixture.authority, &fixture.granted, None, Some(&job_entry));
    std::fs::write(fixture.helper.join("move-to"), format!("{without}\n")).expect("arm one move");
    assert_eq!(
        fixture.backend.verify_current(&mut fixture.reservation),
        Err(ReservationError::Unconfirmed),
        "the newer tree no longer holds this acquisition"
    );
    assert!(
        fixture.helper.join("moved").exists(),
        "the shim moved the ref"
    );
    fixture.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn verification_gives_up_when_the_ref_moves_on_every_read() {
    let mut fixture = granted_behind_a_moving_ref();
    let first = edited_tree(
        &fixture.authority,
        &fixture.granted,
        Some("fixture/a"),
        None,
    );
    let second = edited_tree(
        &fixture.authority,
        &fixture.granted,
        Some("fixture/b"),
        None,
    );
    std::fs::write(
        fixture.helper.join("alternate"),
        format!("{first}\n{second}\n"),
    )
    .expect("arm a move on every read");
    // Once the ref has moved on three reads, a helper passes the operation
    // deadline on the injected clock. Real time plays no part.
    let moves_log = fixture.helper.join("moves");
    let clock = fixture.clock.clone();
    let finished = std::sync::Arc::new(AtomicBool::new(false));
    let verification_done = std::sync::Arc::clone(&finished);
    let helper = std::thread::spawn(move || {
        // Never move the clock once verification has returned.
        if wait_for_moves(&moves_log, 3, &verification_done) {
            clock.advance(Duration::from_secs(6));
        }
    });
    // verify_current's deadline is the adapter's 5-second operation
    // deadline (WAIT in process.rs), measured on the injected clock.
    let deadline = fixture.clock.advanced() + Duration::from_secs(5);
    let verified = fixture.backend.verify_current(&mut fixture.reservation);
    // The clock itself shows whether the deadline had passed when
    // verification returned.
    let clock_at_return = fixture.clock.advanced();
    finished.store(true, Ordering::SeqCst);
    helper.join().expect("clock advancer");
    assert_eq!(
        verified,
        Err(ReservationError::Unconfirmed),
        "a tree that never stays current cannot confirm the grant"
    );
    assert!(
        clock_at_return >= deadline,
        "verification returned before the clock passed its deadline: \
         {clock_at_return:?} < {deadline:?}"
    );
    let moves = std::fs::read(fixture.helper.join("moves")).expect("move log");
    assert!(moves.len() >= 3, "the ref moved on every read");
    fixture.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn a_watched_store_read_that_runs_out_of_time_is_unavailable_not_lost() {
    use taskalisk::claim_watch::{Acquisition, GitLocksAcquisition, Ownership};

    let mut fixture = granted_behind_a_moving_ref();
    let first = edited_tree(
        &fixture.authority,
        &fixture.granted,
        Some("fixture/a"),
        None,
    );
    let second = edited_tree(
        &fixture.authority,
        &fixture.granted,
        Some("fixture/b"),
        None,
    );
    std::fs::write(
        fixture.helper.join("alternate"),
        format!("{first}\n{second}\n"),
    )
    .expect("arm a move on every read");
    // As in verification_gives_up_when_the_ref_moves_on_every_read, the
    // operation deadline passes on the injected clock while the store still
    // holds the grant: the read ran out of time, it did not see a loss.
    let moves_log = fixture.helper.join("moves");
    let clock = fixture.clock.clone();
    let finished = std::sync::Arc::new(AtomicBool::new(false));
    let verification_done = std::sync::Arc::clone(&finished);
    let helper = std::thread::spawn(move || {
        if wait_for_moves(&moves_log, 3, &verification_done) {
            clock.advance(Duration::from_secs(6));
        }
    });
    let ownership = GitLocksAcquisition::new(&fixture.backend, &mut fixture.reservation)
        .confirm(Instant::now() + Duration::from_secs(5));
    finished.store(true, Ordering::SeqCst);
    helper.join().expect("clock advancer");
    assert_eq!(ownership, Ownership::Unavailable);
    fixture.release();
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn an_undefined_meter_is_refused_without_a_grant() {
    let bin = pinned_client();
    let (_scratch, authority) = scratch_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &utilities()).expect("open scratch store");
    let task = IssueRef::parse("example/taskalisk#40").expect("task");
    let request = [meter("cpu", 1), meter("gpu", 1)];
    let refused = backend.reserve(
        &task,
        AttemptId::from_bytes([40; 16]),
        "executor",
        45,
        &BTreeSet::new(),
        &request,
    );
    assert!(
        matches!(
            refused,
            Err(ReserveFailure::Rejected(ReservationError::UndefinedMeter))
        ),
        "a meter the store does not define is a definitive refusal: {:?}",
        refused.as_ref().err()
    );
    assert_eq!(backend.pending_attempt(&task), Ok(None), "intent cleared");
    let paths = check(&bin, &authority, &["task/example/taskalisk#40"]);
    assert_eq!(paths[0]["state"], "free");
    let shown = client(&bin, &authority, &["sem", "show", "cpu"]);
    assert_eq!(shown[0]["live"], 0, "no partial meter grant");
}
