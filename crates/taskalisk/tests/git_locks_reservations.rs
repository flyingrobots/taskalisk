use std::path::{Path, PathBuf};
use std::process::Command;

use std::collections::BTreeSet;

use issue_dag_core::{IssueRef, MeterClaim};
use taskalisk::claim_authority::AttemptId;
use taskalisk::git_locks_reservations::{
    GitLocksStore, ReservationError, ReserveFailure, wrapper_args,
};

#[test]
fn one_wrapper_invocation_reserves_the_canonical_task_and_all_resources() {
    let task = IssueRef::parse("example/taskalisk#12").expect("issue");
    let holds = BTreeSet::from(["export".to_owned()]);
    let meters = [
        MeterClaim {
            name: "cpu".to_owned(),
            slots: 2,
        },
        MeterClaim {
            name: "io".to_owned(),
            slots: 1,
        },
    ];
    let args = wrapper_args(&task, "local-executor", 45, &holds, &meters)
        .expect("representable Git Locks request");

    assert_eq!(args.first().map(String::as_str), Some("with"));
    assert_eq!(
        args.iter()
            .filter(|arg| *arg == "task/example/taskalisk#12")
            .count(),
        1
    );
    assert_eq!(args.iter().filter(|arg| *arg == "export/").count(), 1);
    assert!(args.windows(2).any(|pair| pair == ["--sem", "cpu*2"]));
    assert!(args.windows(2).any(|pair| pair == ["--sem", "io"]));
    assert_eq!(args.last().map(String::as_str), Some("--"));
}

#[test]
fn a_task_with_no_declared_resources_still_reserves_its_task_key() {
    let task = IssueRef::parse("example/taskalisk#12").expect("issue");
    let args = wrapper_args(&task, "local-executor", 45, &BTreeSet::new(), &[])
        .expect("task-only reservation");

    assert!(args.iter().any(|arg| arg == "task/example/taskalisk#12"));
    assert_eq!(args.last().map(String::as_str), Some("--"));
}

#[test]
fn overlapping_hold_cannot_replace_the_exact_task_key() {
    let task = IssueRef::parse("example/taskalisk#12").expect("issue");
    for hold in [
        "task/example/taskalisk#12",
        "task/example/taskalisk#12/",
        "task/example",
    ] {
        assert!(
            wrapper_args(
                &task,
                "executor",
                45,
                &BTreeSet::from([hold.to_owned()]),
                &[]
            )
            .is_none(),
            "cannot substitute {hold} for the task key"
        );
    }
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn released_git_locks_holds_the_whole_reservation_for_the_caller() {
    let bin =
        PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"));
    let path = std::env::var_os("PATH").expect("trusted utilities");
    let authority = native_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &path).expect("open exact isolated store");
    let absent = authority.with_file_name("missing");
    assert!(matches!(
        GitLocksStore::open(&bin, Path::new(&absent), &path),
        Err(ReservationError::Unavailable)
    ));
    assert!(
        !absent.exists(),
        "the adapter must not implicitly create a store"
    );
    let task = IssueRef::parse("example/taskalisk#12").expect("canonical task");
    let sibling = IssueRef::parse("example/taskalisk#13").expect("sibling task");
    let contender = IssueRef::parse("example/taskalisk#14").expect("contending task");
    let cpu = |slots| MeterClaim {
        name: "cpu".to_owned(),
        slots,
    };
    let io = MeterClaim {
        name: "io".to_owned(),
        slots: 1,
    };
    let net = MeterClaim {
        name: "net".to_owned(),
        slots: 1,
    };
    let no_holds = BTreeSet::new();
    let holds = BTreeSet::from(["exports".to_owned()]);
    let mut claim = backend
        .reserve(
            &task,
            AttemptId::from_bytes([1; 16]),
            "first",
            45,
            &holds,
            &[cpu(2), io],
        )
        .expect("whole task and meter grant");
    backend
        .verify_current(&mut claim)
        .expect("current private handle");
    verify_pending_observation(&bin, &authority, &path, &task, claim.lease());
    assert!(matches!(
        backend.reserve(
            &task,
            AttemptId::from_bytes([2; 16]),
            "duplicate",
            45,
            &no_holds,
            std::slice::from_ref(&net)
        ),
        Err(ReserveFailure::Rejected(ReservationError::RecoveryRequired))
    ));
    let mut sibling_claim = backend
        .reserve(
            &sibling,
            AttemptId::from_bytes([3; 16]),
            "sibling",
            45,
            &no_holds,
            &[net],
        )
        .expect("independent sibling");
    assert!(matches!(
        backend.reserve(
            &contender,
            AttemptId::from_bytes([4; 16]),
            "loser",
            45,
            &no_holds,
            &[cpu(1)]
        ),
        Err(ReserveFailure::Rejected(ReservationError::Contended))
    ));
    backend
        .reserve(
            &contender,
            AttemptId::from_bytes([4; 16]),
            "loser",
            45,
            &no_holds,
            &[],
        )
        .expect("loser left no task lease")
        .release()
        .expect("release temporary task lease");
    claim.release().expect("guarded task and meter release");
    sibling_claim
        .release()
        .expect("independent sibling cleanup");
    verify_meter_loss(&backend, &bin, &authority, &task, cpu(2));
}

fn verify_pending_observation(
    bin: &Path,
    authority: &Path,
    path: &std::ffi::OsStr,
    task: &IssueRef,
    lease: &taskalisk::claim_authority::Lease,
) {
    let observer =
        GitLocksStore::open(bin, authority, path).expect("open a fresh read-only observer");
    let (attempt, observed_lease) = observer
        .observe_pending_task_lease(task)
        .expect("inspect correlated task lease")
        .expect("persisted attempt");
    assert_eq!(attempt, AttemptId::from_bytes([1; 16]));
    assert_eq!(&observed_lease, lease);
    let marker = std::fs::read_dir(authority.join("taskalisk-admission"))
        .expect("scratch record directory")
        .map(|entry| entry.expect("scratch entry").path())
        .find(|path| path.extension().is_none())
        .expect("first task's intent");
    let original = std::fs::read(&marker).expect("read intact fixture intent");
    let mut other_attempt: serde_json::Value =
        serde_json::from_slice(&original).expect("decode scratch intent");
    other_attempt["attempt"] =
        serde_json::to_value(AttemptId::from_bytes([99; 16])).expect("encode unrelated attempt");
    let mut changed = serde_json::to_vec(&other_attempt).expect("encode scratch intent");
    changed.push(b'\n');
    std::fs::write(&marker, changed).expect("inject unrelated attempt in the scratch store");
    assert!(matches!(
        observer.observe_pending_task_lease(task),
        Err(ReservationError::Unconfirmed)
    ));
    std::fs::write(&marker, original).expect("restore exact scratch intent");
    assert_eq!(
        observer.pending_attempt(task),
        Ok(Some(AttemptId::from_bytes([1; 16])))
    );
}

fn native_store(bin: &Path) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("working clock")
        .as_nanos();
    let temp = std::env::temp_dir().join(format!("taskalisk-locks-{}-{nonce}", std::process::id()));
    let authority = temp.join("authority");
    assert!(
        Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(&authority)
            .status()
            .expect("init scratch store")
            .success()
    );
    for (meter, slots) in [("cpu", "2"), ("io", "1"), ("net", "1")] {
        assert!(
            Command::new(bin)
                .args(["sem", "create", meter, "--capacity", slots])
                .env("GIT_LOCKS_STORE", &authority)
                .current_dir(&authority)
                .output()
                .expect("configure test store")
                .status
                .success()
        );
    }
    authority
}

fn verify_meter_loss(
    backend: &GitLocksStore,
    bin: &Path,
    authority: &Path,
    task: &IssueRef,
    meter: MeterClaim,
) {
    let no_holds = BTreeSet::new();
    let meters = [meter];
    let mut successor = backend
        .reserve(
            task,
            AttemptId::from_bytes([5; 16]),
            "next",
            45,
            &no_holds,
            &meters,
        )
        .expect("task and meters are free after scope exit");
    verify_snapshot_damage(backend, &mut successor, authority);
    let command = |args: &[&str]| {
        let output = Command::new(bin)
            .args(args)
            .env("GIT_LOCKS_STORE", authority)
            .current_dir(authority)
            .output()
            .expect("invoke pinned Git Locks");
        assert!(
            output.status.success(),
            "Git Locks {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<serde_json::Value>(&output.stdout).expect("JSON observation")
    };
    let args = wrapper_args(task, "next", 45, &no_holds, &meters).expect("wrapper arguments");
    let job = &args[2];
    let record = command(&["show", "--job", job]);
    let acquisition = record["acquisition"].as_str().expect("exact acquisition");
    assert_eq!(
        command(&[
            "sem",
            "release",
            "cpu",
            "--job",
            job,
            "--acquisition",
            acquisition
        ])["event"],
        "released",
    );
    assert_eq!(command(&["show", "--job", job])["state"], "live");
    assert!(matches!(
        backend.verify_current(&mut successor),
        Err(ReservationError::Unconfirmed)
    ));
    let _ = successor.release();
}

fn verify_snapshot_damage(
    backend: &GitLocksStore,
    reservation: &mut taskalisk::git_locks_reservations::Reservation,
    authority: &Path,
) {
    const STATE: &str = "refs/locks/state";
    const ALIAS_TARGET: &str = "refs/taskalisk/snapshot-test";
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(authority)
            .args(["--git-dir=.", "--work-tree=."])
            .args(args)
            .output()
            .expect("invoke git in scratch store");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("git text")
    };
    let original = git(&["rev-parse", "--verify", STATE]);
    let original = original.trim();
    git(&["update-ref", ALIAS_TARGET, original]);
    git(&["symbolic-ref", STATE, ALIAS_TARGET]);
    assert_eq!(git(&["rev-parse", "--verify", STATE]).trim(), original);
    assert!(matches!(
        backend.verify_current(reservation),
        Err(ReservationError::Unconfirmed)
    ));
    git(&["update-ref", "--no-deref", STATE, original]);

    git(&["read-tree", original]);
    git(&["update-index", "--force-remove", "sem/cpu/meta"]);
    let damaged = git(&["write-tree"]);
    let damaged = damaged.trim();
    git(&["update-ref", STATE, damaged, original]);
    assert!(
        !git(&["rev-parse", &format!("{damaged}:sem/cpu/slots")]).is_empty(),
        "slot directory remains"
    );
    assert!(matches!(
        backend.verify_current(reservation),
        Err(ReservationError::Unconfirmed)
    ));
    git(&["update-ref", STATE, original, damaged]);
    let malformed_meta = authority.join("malformed-metadata");
    for content in [
        "schema: git-locks-sem/1\nsemaphore: cpu\ncapacity: 2",
        "schema: git-locks-sem/1\nsemaphore: cpu\ncapacity: 9223372036854775808\ncreated: 0",
    ] {
        std::fs::write(&malformed_meta, content).expect("write scratch metadata");
        let blob = git(&["hash-object", "-w", "malformed-metadata"]);
        git(&["read-tree", original]);
        git(&[
            "update-index",
            "--cacheinfo",
            &format!("100644,{},sem/cpu/meta", blob.trim()),
        ]);
        let damaged = git(&["write-tree"]);
        let damaged = damaged.trim();
        git(&["update-ref", STATE, damaged, original]);
        assert!(matches!(
            backend.verify_current(reservation),
            Err(ReservationError::Unconfirmed)
        ));
        git(&["update-ref", STATE, original, damaged]);
    }
    backend
        .verify_current(reservation)
        .expect("valid after restoring the original scratch store");
}

#[cfg(unix)]
fn uncertain_store() -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("working clock")
        .as_nanos();
    let directory =
        std::env::temp_dir().join(format!("taskalisk-pending-{}-{nonce}", std::process::id()));
    assert!(
        Command::new("git")
            .args(["init", "--bare", "-q"])
            .arg(&directory)
            .status()
            .expect("initialize fixture store")
            .success()
    );
    let client = directory.join("client");
    std::fs::write(
        &client,
        concat!(
            "#!/bin/sh\ncase \"$1\" in\n",
            "version) printf '%s\\n' '{\"name\":\"git-locks\",\"version\":\"0.9.0\"}' ;;\n",
            "with) printf 'invocation\\n' >> starts;\n",
            "  if [ -f report-active ]; then\n",
            "    printf '{\"event\":\"refused\",\"reason\":\"active\",\"job\":\"%s\"}\\n' \"$3\" >&2; exit 1; fi\n",
            "  printf 'unexpected output\\n';\n",
            "  n=0; while [ ! -f settled ] && [ \"$n\" -lt 250 ]; do\n",
            "    /bin/sleep 0.01; n=$((n + 1)); done;\n",
            "  test -f settled ;;\nesac\n",
        ),
    )
    .expect("write isolated reservation client");
    std::fs::set_permissions(&client, std::fs::Permissions::from_mode(0o700))
        .expect("make fixture executable");
    (directory, client)
}

#[cfg(unix)]
#[test]
fn an_uncertain_submission_retains_the_original_process_until_cleanup() {
    use std::time::{Duration, Instant};

    let (directory, client) = uncertain_store();
    let backend = GitLocksStore::open(&client, &directory, std::ffi::OsStr::new("/usr/bin:/bin"))
        .expect("open fixture client");
    let task = IssueRef::parse("example/taskalisk#12").expect("canonical task");
    let Err(ReserveFailure::Pending(mut pending)) = backend.reserve(
        &task,
        AttemptId::from_bytes([6; 16]),
        "executor",
        45,
        &BTreeSet::new(),
        &[],
    ) else {
        panic!("unexpected lifecycle evidence must preserve the exact submission");
    };
    assert!(pending.acquisition().is_none());
    assert_eq!(
        backend.pending_attempt(&task),
        Ok(Some(AttemptId::from_bytes([6; 16])))
    );
    assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    assert_eq!(
        backend.observe_pending_task_lease(&task),
        Err(ReservationError::Unconfirmed)
    );
    std::fs::write(directory.join("settled"), b"cleanup completed")
        .expect("allow original fixture process to exit");
    let deadline = Instant::now() + Duration::from_secs(2);
    while pending.poll_cleanup().is_err() {
        assert!(Instant::now() < deadline, "original process did not exit");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(pending.poll_cleanup(), Ok(()));
    assert_eq!(backend.pending_attempt(&task), Ok(None));
    assert_eq!(backend.observe_pending_task_lease(&task), Ok(None));
}

#[cfg(unix)]
#[test]
fn an_active_job_response_cannot_disprove_an_unacknowledged_grant() {
    let (directory, client) = uncertain_store();
    std::fs::write(directory.join("report-active"), b"1").expect("select uncertain response");
    let backend = GitLocksStore::open(&client, &directory, std::ffi::OsStr::new("/usr/bin:/bin"))
        .expect("open fixture client");
    let task = IssueRef::parse("example/taskalisk#12").expect("canonical task");
    let attempt = AttemptId::from_bytes([6; 16]);
    let Err(ReserveFailure::Pending(mut pending)) =
        backend.reserve(&task, attempt, "executor", 45, &BTreeSet::new(), &[])
    else {
        panic!("an active response cannot prove this attempt was excluded");
    };
    assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    assert_eq!(backend.pending_attempt(&task), Ok(Some(attempt)));
}

#[cfg(unix)]
#[test]
fn an_abandoned_submission_blocks_a_new_process() {
    use std::os::unix::process::ExitStatusExt;
    use std::time::{Duration, Instant};

    let (directory, _) = uncertain_store();
    let mut submitter = Command::new(std::env::current_exe().expect("current test binary"))
        .args(["--exact", "submitting_worker_is_terminated_without_drop"])
        .env("TASKALISK_TEST_ADMISSION_STORE", &directory)
        .spawn()
        .expect("start the submitting process");
    let deadline = Instant::now() + Duration::from_secs(2);
    let started = directory.join("starts");
    let ready = directory.join("worker-pending");
    let worker_pending = loop {
        if ready.is_file() {
            break true;
        }
        if Instant::now() >= deadline
            || submitter
                .try_wait()
                .expect("poll submitting worker")
                .is_some()
        {
            break false;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    if submitter.try_wait().expect("poll for cleanup").is_none() {
        submitter
            .kill()
            .expect("stop the original test worker without running Drop");
    }
    let status = submitter.wait().expect("reap original test worker");
    assert!(
        worker_pending && status.signal() == Some(9),
        "fixture did not hold a pending attempt when stopped with SIGKILL: {status}"
    );
    std::fs::write(
        directory.join("settled"),
        b"allow original executable to stop",
    )
    .expect("settle the fixture subprocess without writing a Taskalisk cleanup decision");

    let child = Command::new(std::env::current_exe().expect("current test binary"))
        .args(["--exact", "reopened_worker_checks_persisted_admission"])
        .env("TASKALISK_TEST_ADMISSION_STORE", &directory)
        .output()
        .expect("run successor in a fresh process");
    assert!(
        child.status.success(),
        "successor assertion failed: {} {}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr),
    );
    assert!(String::from_utf8_lossy(&child.stdout).contains("1 passed"));
    assert_eq!(
        std::fs::read_to_string(&started).expect("wrapper invocation log"),
        "invocation\n"
    );
}

#[cfg(unix)]
#[test]
fn submitting_worker_is_terminated_without_drop() {
    let Some(directory) = std::env::var_os("TASKALISK_TEST_ADMISSION_STORE").map(PathBuf::from)
    else {
        return;
    };
    let backend = GitLocksStore::open(
        &directory.join("client"),
        &directory,
        std::ffi::OsStr::new("/usr/bin:/bin"),
    )
    .expect("open fixture client");
    let task = IssueRef::parse("example/taskalisk#12").expect("canonical task");
    let Err(ReserveFailure::Pending(_pending)) = backend.reserve(
        &task,
        AttemptId::from_bytes([11; 16]),
        "executor",
        45,
        &BTreeSet::new(),
        &[],
    ) else {
        panic!("expected an unresolved submission");
    };
    std::fs::write(directory.join("worker-pending"), b"held")
        .expect("signal ownership of the pending handle");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        std::thread::park_timeout(std::time::Duration::from_millis(100));
    }
    panic!("parent did not terminate the submitting process");
}

#[cfg(unix)]
#[test]
fn reopened_worker_checks_persisted_admission() {
    let Some(path) = std::env::var_os("TASKALISK_TEST_ADMISSION_STORE") else {
        return;
    };
    let directory = PathBuf::from(path);
    let backend = GitLocksStore::open(
        &directory.join("client"),
        &directory,
        std::ffi::OsStr::new("/usr/bin:/bin"),
    )
    .expect("reopen same store as a successor worker");
    let task = IssueRef::parse("example/taskalisk#12").expect("canonical task");
    assert_eq!(
        backend.pending_attempt(&task),
        Ok(Some(AttemptId::from_bytes([11; 16])))
    );
    assert!(matches!(
        backend.reserve(
            &task,
            AttemptId::from_bytes([12; 16]),
            "successor",
            45,
            &BTreeSet::new(),
            &[]
        ),
        Err(ReserveFailure::Rejected(ReservationError::RecoveryRequired))
    ));
}
