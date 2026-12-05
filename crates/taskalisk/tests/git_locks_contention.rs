//! Same-host contention against the pinned Git Locks 0.9.0 client.
//!
//! The ignored tests need `TASKALISK_TEST_GIT_LOCKS` to name a verified
//! Git Locks 0.9.0 executable. Each test creates its own scratch store and
//! never touches a host store.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, MeterClaim};
use serde_json::Value;
use taskalisk::claim_authority::AttemptId;
use taskalisk::git_locks_reservations::{GitLocksStore, ReservationError, ReserveFailure};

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

fn scratch_store(bin: &Path) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("working clock")
        .as_nanos();
    let temp = std::env::temp_dir().join(format!(
        "taskalisk-contention-{}-{nonce}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let authority = temp.join("authority");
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
    authority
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
    let authority = scratch_store(&bin);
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
    let authority = scratch_store(&bin);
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
