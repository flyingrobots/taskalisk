use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use std::collections::BTreeSet;

#[cfg(unix)]
mod fixture_executable;
mod scratch_guard;

use issue_dag_core::{IssueRef, MeterClaim};
use taskalisk::claim_authority::{AcquisitionId, AttemptId, Lease};
use taskalisk::git_locks_reservations::{
    Clock, GitLocksStore, ReservationError, ReserveFailure, wrapper_args,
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

#[cfg(unix)]
#[test]
fn a_hold_under_the_task_namespace_is_refused_before_submission() {
    // `task/other-owner` would cover every task key of that owner and make
    // unrelated tasks contend with each other.
    let (_scratch, directory, client) = scripted_refusal_store(r#"{"event":"unused"}"#, 1);
    let backend = fixture_backend(&client, &directory);
    let task = IssueRef::parse("example/taskalisk#12").expect("issue");
    for hold in [
        "task/other-owner",
        "task/other-owner/",
        "task/example/taskalisk#13",
        "task/",
        "task",
    ] {
        let holds = BTreeSet::from([hold.to_owned()]);
        assert!(
            wrapper_args(&task, "executor", 45, &holds, &[]).is_none(),
            "{hold} must not become a Git Locks path"
        );
        let refused = backend.reserve(
            &task,
            AttemptId::from_bytes([12; 16]),
            "executor",
            45,
            &holds,
            &[],
        );
        assert!(
            matches!(
                refused,
                Err(ReserveFailure::Rejected(
                    ReservationError::TaskNamespaceHold
                ))
            ),
            "{hold}: {:?}",
            refused.as_ref().err()
        );
    }
    assert!(!directory.join("starts").exists(), "no wrapper was started");
    assert_eq!(backend.pending_attempt(&task), Ok(None));
    for hold in ["tasks/", "taskforce", "exports/task/"] {
        assert!(
            wrapper_args(
                &task,
                "executor",
                45,
                &BTreeSet::from([hold.to_owned()]),
                &[]
            )
            .is_some(),
            "{hold} is outside the task namespace"
        );
    }
}

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn released_git_locks_holds_the_whole_reservation_for_the_caller() {
    let bin =
        PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"));
    let path = std::env::var_os("PATH").expect("trusted utilities");
    let (_scratch, authority) = native_store(&bin);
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
    let marker = scratch_intent(authority);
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

fn scratch_intent(authority: &Path) -> PathBuf {
    std::fs::read_dir(authority.join("taskalisk-admission"))
        .expect("scratch record directory")
        .map(|entry| entry.expect("scratch entry").path())
        .find(|path| path.extension().is_none())
        .expect("fixture task's intent")
}

fn fixture_git() -> Command {
    let mut git = Command::new("git");
    git.env_clear()
        .env("PATH", std::env::var_os("PATH").expect("test PATH"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0");
    git
}

fn scratch_git(authority: &Path, args: &[&str]) -> String {
    let output = fixture_git()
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
}

/// Opens a fixture store on a manual clock, so no adapter deadline can pass
/// on a slow host.
fn fixture_backend(client: &Path, directory: &Path) -> GitLocksStore {
    GitLocksStore::open_with_clock(
        client,
        directory,
        std::ffi::OsStr::new("/usr/bin:/bin"),
        Clock::manual(),
    )
    .expect("open fixture client")
}

/// Stops a hung test. A wait on a test-controlled event uses it only to fail
/// loudly; no assertion, retry or margin depends on it.
const SAFETY_STOP: Duration = Duration::from_secs(300);

/// Waits until `happened` reports the named event, polling without a time
/// budget of its own.
fn await_event(event: &str, mut happened: impl FnMut() -> bool) {
    let stop = Instant::now() + SAFETY_STOP;
    while !happened() {
        assert!(Instant::now() < stop, "safety stop: {event} never happened");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A fresh scratch directory under the temporary directory, named with
/// `prefix`. The returned guard removes it when the test ends, including by
/// panic (flyingrobots/taskalisk#270).
fn scratch_directory(prefix: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir()
        .expect("unique scratch directory")
}

/// A Git Locks store configured by `bin`. Hold the returned guard for as
/// long as the store is used; dropping it removes the store.
fn native_store(bin: &Path) -> (tempfile::TempDir, PathBuf) {
    let scratch = scratch_directory("taskalisk-locks-");
    let authority = scratch.path().join("authority");
    assert!(
        fixture_git()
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
    (scratch, authority)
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
    let git = |args: &[&str]| scratch_git(authority, args);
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

/// A pending-submission fixture store and its scripted client. Hold the
/// returned guard for as long as the store is used; dropping it removes the
/// fixture directory.
#[cfg(unix)]
fn uncertain_store() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let scratch = scratch_directory("taskalisk-pending-");
    // The store sits inside the fixture directory, so the lease marker beside
    // it (flyingrobots/taskalisk#10) stays there too.
    let directory = scratch.path().join("store");
    assert!(
        fixture_git()
            .args(["init", "--bare", "-q"])
            .arg(&directory)
            .status()
            .expect("initialize fixture store")
            .success()
    );
    let client = directory.join("client");
    fixture_executable::write(
        &client,
        concat!(
            "#!/bin/sh\ncase \"$1\" in\n",
            "version) printf '%s\\n' '{\"name\":\"git-locks\",\"version\":\"0.9.0\"}' ;;\n",
            "with) printf 'invocation\\n' >> starts;\n",
            "  if [ -f report-active ]; then\n",
            "    printf '{\"event\":\"refused\",\"reason\":\"active\",\"job\":\"%s\"}\\n' \"$3\" >&2; exit 1; fi\n",
            "  printf 'unexpected output\\n';\n",
            // Waits for the test's `settled` marker. The 30000-step safety
            // stop (at least 5 minutes) only ends a hung test, loudly.
            "  n=0; while [ ! -f settled ]; do\n",
            "    if [ \"$n\" -ge 30000 ]; then : > fixture-safety-stop; exit 3; fi\n",
            "    /bin/sleep 0.01; n=$((n + 1)); done ;;\nesac\n",
        ),
        0o700,
    );
    (scratch, directory, client)
}

/// `native_store` with a client that accepts every setup command, so the
/// fixture runs without the pinned Git Locks executable.
fn accepting_native_store() -> (tempfile::TempDir, PathBuf) {
    let (scratch, authority) = native_store(Path::new("/usr/bin/true"));
    let root = authority.parent().expect("scratch root").to_owned();
    (scratch, root)
}

#[cfg(unix)]
fn uncertain_store_root() -> (tempfile::TempDir, PathBuf) {
    let (scratch, directory, _client) = uncertain_store();
    let root = directory.parent().expect("scratch root").to_owned();
    (scratch, root)
}

#[test]
fn the_native_store_fixture_removes_its_scratch_directory() {
    use scratch_guard::{Ending, assert_removes_scratch};
    assert_removes_scratch(Ending::Passes, accepting_native_store);
    assert_removes_scratch(Ending::Panics, accepting_native_store);
}

#[cfg(unix)]
#[test]
fn the_uncertain_store_fixture_removes_its_scratch_directory() {
    use scratch_guard::{Ending, assert_removes_scratch};
    assert_removes_scratch(Ending::Passes, uncertain_store_root);
    assert_removes_scratch(Ending::Panics, uncertain_store_root);
}

/// A fixture client whose `with` prints one lifecycle line on stderr and
/// exits with `status` before any grant, as Git Locks 0.9.0 does. The
/// returned guard removes the fixture's own directory when dropped.
#[cfg(unix)]
fn scripted_refusal_store(line: &str, status: u8) -> (tempfile::TempDir, PathBuf, PathBuf) {
    scripted_store_with(line, status, "")
}

/// Like [`scripted_refusal_store`], running `prelude` (shell, in the store
/// directory) before the line is printed.
#[cfg(unix)]
fn scripted_store_with(
    line: &str,
    status: u8,
    prelude: &str,
) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let scratch = tempfile::Builder::new()
        .prefix("taskalisk-scripted-")
        .tempdir()
        .expect("unique scratch directory");
    // Inside the scratch directory, with the lease marker beside it.
    let directory = scratch.path().join("store");
    assert!(
        fixture_git()
            .args(["init", "--bare", "-q"])
            .arg(&directory)
            .status()
            .expect("initialize fixture store")
            .success()
    );
    std::fs::write(directory.join("line"), format!("{line}\n")).expect("scripted line");
    let client = directory.join("client");
    fixture_executable::write(
        &client,
        format!(
            concat!(
                "#!/bin/sh\ncase \"$1\" in\n",
                "version) printf '%s\\n' '{{\"name\":\"git-locks\",\"version\":\"0.9.0\"}}' ;;\n",
                "with) printf 'invocation\\n' >> starts; {prelude}\n",
                "  /bin/cat line >&2; exit {status} ;;\nesac\n",
            ),
            status = status,
            prelude = prelude
        ),
        0o700,
    );
    (scratch, directory, client)
}

#[cfg(unix)]
#[test]
fn a_transaction_refusal_is_definitive() {
    // Git Locks 0.9.0 prints this only after every retry found a stale
    // snapshot, which Git rejects before the update is committed.
    let (_scratch, directory, client) = scripted_refusal_store(
        r#"{"event":"refused","reason":"transaction","detail":"cannot lock ref 'refs/locks/state': is at 1 but expected 2"}"#,
        1,
    );
    let backend = fixture_backend(&client, &directory);
    let task = IssueRef::parse("example/taskalisk#41").expect("canonical task");
    let refused = backend.reserve(
        &task,
        AttemptId::from_bytes([41; 16]),
        "executor",
        45,
        &BTreeSet::new(),
        &[],
    );
    assert!(
        matches!(
            refused,
            Err(ReserveFailure::Rejected(ReservationError::Contended))
        ),
        "{:?}",
        refused.as_ref().err()
    );
    assert_eq!(backend.pending_attempt(&task), Ok(None));
    assert_eq!(
        std::fs::read_to_string(directory.join("starts")).expect("one invocation"),
        "invocation\n"
    );
}

/// A refusal line that would be definitive with exit 1 must not settle the
/// attempt with any other exit status.
#[cfg(unix)]
fn assert_pending_on_exit_2(line: &str, meters: &[MeterClaim], task: &str) {
    let (_scratch, directory, client) = scripted_refusal_store(line, 2);
    let backend = fixture_backend(&client, &directory);
    let task = IssueRef::parse(task).expect("canonical task");
    let attempt = AttemptId::from_bytes([43; 16]);
    let Err(ReserveFailure::Pending(mut pending)) =
        backend.reserve(&task, attempt, "executor", 45, &BTreeSet::new(), meters)
    else {
        panic!("{line} with exit 2 must stay unconfirmed");
    };
    for _ in 0..3 {
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    }
    assert_eq!(backend.pending_attempt(&task), Ok(Some(attempt)));
}

#[cfg(unix)]
#[test]
fn a_transaction_refusal_with_exit_2_stays_pending() {
    assert_pending_on_exit_2(
        r#"{"event":"refused","reason":"transaction","detail":"cannot lock ref 'refs/locks/state': is at 1 but expected 2"}"#,
        &[],
        "example/taskalisk#44",
    );
}

#[cfg(unix)]
#[test]
fn an_undefined_meter_with_exit_2_stays_pending() {
    assert_pending_on_exit_2(
        r#"{"event":"missing","semaphore":"gpu"}"#,
        &[MeterClaim {
            name: "gpu".to_owned(),
            slots: 1,
        }],
        "example/taskalisk#45",
    );
}

#[cfg(unix)]
#[test]
fn a_task_path_with_dot_components_is_refused_before_submission() {
    // `..` and `.` parse as names, but Git Locks refuses such a path with
    // exit 2 after the intent is written, which would need host recovery.
    let (_scratch, directory, client) = scripted_refusal_store(r#"{"event":"unused"}"#, 1);
    let backend = fixture_backend(&client, &directory);
    for text in ["../repo#1", "./repo#1", "owner/..#1", "owner/.#1"] {
        let task = IssueRef::parse(text).expect("a name of dots parses");
        assert!(
            wrapper_args(&task, "executor", 45, &BTreeSet::new(), &[]).is_none(),
            "{text} must not become a Git Locks path"
        );
        let refused = backend.reserve(
            &task,
            AttemptId::from_bytes([46; 16]),
            "executor",
            45,
            &BTreeSet::new(),
            &[],
        );
        assert!(
            matches!(
                refused,
                Err(ReserveFailure::Rejected(ReservationError::InvalidRequest))
            ),
            "{text}: {:?}",
            refused.as_ref().err()
        );
        assert_eq!(backend.pending_attempt(&task), Ok(None));
    }
    assert!(!directory.join("starts").exists(), "no wrapper was started");
    let ordinary = IssueRef::parse("o.w-n_er/re.po#1").expect("ordinary task");
    assert!(wrapper_args(&ordinary, "executor", 45, &BTreeSet::new(), &[]).is_some());
}

#[cfg(unix)]
#[test]
fn a_refusal_whose_intent_cannot_be_cleared_keeps_its_handle() {
    use std::os::unix::fs::PermissionsExt;

    // The client makes the admission directory read-only, so removing the
    // intent after its definitive refusal fails once.
    let (_scratch, directory, client) = scripted_store_with(
        r#"{"event":"refused","reason":"transaction","detail":"stale"}"#,
        1,
        "/bin/chmod 555 taskalisk-admission;",
    );
    let backend = fixture_backend(&client, &directory);
    let task = IssueRef::parse("example/taskalisk#47").expect("canonical task");
    let attempt = AttemptId::from_bytes([47; 16]);
    let Err(ReserveFailure::Pending(mut pending)) =
        backend.reserve(&task, attempt, "executor", 45, &BTreeSet::new(), &[])
    else {
        panic!("a refusal whose cleanup failed must keep its handle for a retry");
    };
    assert_eq!(backend.pending_attempt(&task), Ok(Some(attempt)));
    assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    std::fs::set_permissions(
        directory.join("taskalisk-admission"),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("restore the admission directory");
    assert_eq!(pending.poll_cleanup(), Ok(()));
    assert_eq!(backend.pending_attempt(&task), Ok(None));
}

#[cfg(unix)]
#[test]
fn a_store_write_error_stays_unconfirmed() {
    // Exit 2 can follow a failed `update-ref --stdin` commit, so the client
    // cannot show that nothing was committed. The intent stays for recovery.
    let (_scratch, directory, client) = scripted_refusal_store(
        r#"{"event":"error","reason":"store-write","detail":"could not publish the state root"}"#,
        2,
    );
    let backend = fixture_backend(&client, &directory);
    let task = IssueRef::parse("example/taskalisk#42").expect("canonical task");
    let attempt = AttemptId::from_bytes([42; 16]);
    let Err(ReserveFailure::Pending(mut pending)) =
        backend.reserve(&task, attempt, "executor", 45, &BTreeSet::new(), &[])
    else {
        panic!("a store-write error must stay unconfirmed");
    };
    // These polls may run before the client has exited; the test does not
    // wait for exit. The exit-status rule itself is pinned by
    // a_late_refusal_with_exit_2_stays_unconfirmed in process.rs.
    for _ in 0..3 {
        assert_eq!(pending.poll_cleanup(), Err(ReservationError::Unconfirmed));
    }
    assert_eq!(backend.pending_attempt(&task), Ok(Some(attempt)));
}

#[cfg(unix)]
#[test]
fn an_uncertain_submission_retains_the_original_process_until_cleanup() {
    let (_scratch, directory, client) = uncertain_store();
    // A manual clock: no adapter deadline passes, however slow the host.
    let backend = fixture_backend(&client, &directory);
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
    await_event("the settled fixture wrapper's confirmed cleanup", || {
        pending.poll_cleanup().is_ok()
    });
    assert!(!directory.join("fixture-safety-stop").exists());
    assert_eq!(pending.poll_cleanup(), Ok(()));
    assert_eq!(backend.pending_attempt(&task), Ok(None));
    assert_eq!(backend.observe_pending_task_lease(&task), Ok(None));
}

/// A pending reservation whose lease evidence the test writes by hand into
/// the store's state tree.
#[cfg(unix)]
struct EvidenceFixture {
    directory: PathBuf,
    client: PathBuf,
    backend: GitLocksStore,
    task: IssueRef,
    attempt: AttemptId,
    job: String,
    job_oid: String,
    path_oid: String,
    /// Removes the fixture directory when dropped; declared last, so it
    /// outlives the store that uses it.
    _scratch: tempfile::TempDir,
}

#[cfg(unix)]
impl EvidenceFixture {
    const STATE: &str = "refs/locks/state";

    fn new() -> Self {
        let (scratch, directory, client) = uncertain_store();
        let backend = fixture_backend(&client, &directory);
        let task = IssueRef::parse("example/taskalisk#12").expect("canonical task");
        let attempt = AttemptId::from_bytes([6; 16]);
        let Err(ReserveFailure::Pending(_pending)) =
            backend.reserve(&task, attempt, "executor", 45, &BTreeSet::new(), &[])
        else {
            panic!("expected an unresolved submission");
        };
        std::fs::write(directory.join("settled"), b"let the fixture exit").expect("settle fixture");
        let args = wrapper_args(&task, "executor", 45, &BTreeSet::new(), &[]).expect("job key");
        let job = args[2].clone();
        let key = format!("task/{task}");
        let note =
            "taskalisk-attempt-v1:344676f277e8e49a34ac18103730d1627b621a68c87f0f0556a7640f03e4a44a";
        std::fs::write(
            directory.join("job"),
            format!(
                "schema: git-locks/1\njob: {job}\nholder: executor\nacquisition: fixture\nclaimed: 1\nexpires: 60\nfamily: 0\nnote: {note}\npaths:\n{key}\n"
            ),
        )
        .expect("write scratch job record");
        std::fs::write(directory.join("path-key"), &key).expect("write scratch path key");
        let mut fixture = Self {
            directory,
            client,
            backend,
            task,
            attempt,
            job,
            job_oid: String::new(),
            path_oid: String::new(),
            _scratch: scratch,
        };
        fixture.job_oid = fixture.git(&["hash-object", "-w", "job"]);
        fixture.path_oid = fixture.git(&["hash-object", "-w", "path-key"]);
        fixture
    }

    fn git(&self, args: &[&str]) -> String {
        scratch_git(&self.directory, args).trim().to_owned()
    }

    /// Writes a state tree with the job record under `mode` and the task's
    /// path index entry pointing at it, and returns the tree.
    fn tree_with_job_mode(&self, mode: &str) -> String {
        self.git(&["read-tree", "--empty"]);
        self.git(&[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("{mode},{},jobs/{}", self.job_oid, self.job),
        ]);
        self.git(&[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("100644,{},paths/{}", self.job_oid, self.path_oid),
        ]);
        self.git(&["write-tree"])
    }

    /// The lease that a valid evidence tree records.
    fn lease() -> Lease {
        let acquisition = AcquisitionId::from_backend_handle(b"fixture").expect("fixture handle");
        Lease::new(acquisition, 60_000)
    }
}

#[cfg(unix)]
#[test]
fn evidence_entries_must_be_ordinary_record_blobs() {
    // Git Locks 0.9.0 refuses a state tree whose entries are not 100644
    // blobs, so such a tree cannot be evidence of a lease either.
    let fixture = EvidenceFixture::new();
    let ordinary = fixture.tree_with_job_mode("100644");
    let executable = fixture.tree_with_job_mode("100755");
    fixture.git(&["update-ref", EvidenceFixture::STATE, &executable]);
    assert_eq!(
        fixture.backend.observe_pending_task_lease(&fixture.task),
        Err(ReservationError::Unconfirmed),
        "an executable job entry is not a Git Locks record"
    );
    fixture.git(&["update-ref", EvidenceFixture::STATE, &ordinary, &executable]);
    assert_eq!(
        fixture.backend.observe_pending_task_lease(&fixture.task),
        Ok(Some((fixture.attempt, EvidenceFixture::lease()))),
        "the same record as an ordinary blob is valid evidence"
    );
}

/// Each guard on an evidence entry has a case that only it refuses. Real Git
/// never lists a `100644` entry as another object type, under another path,
/// or with a second entry for one literal pathspec, so a scripted `git`
/// answers the job record's `ls-tree` with bytes the test chooses
/// (flyingrobots/taskalisk#274).
#[cfg(unix)]
#[test]
fn an_evidence_entry_is_one_blob_at_exactly_the_requested_path() {
    let fixture = EvidenceFixture::new();
    let root = fixture.tree_with_job_mode("100644");
    fixture.git(&["update-ref", EvidenceFixture::STATE, &root]);

    let helper = fixture.directory.join("ls-tree-helper");
    std::fs::create_dir(&helper).expect("scratch Git shim directory");
    let git = std::env::split_paths(&std::env::var_os("PATH").expect("test PATH"))
        .map(|path| path.join("git"))
        .find(|path| path.is_absolute() && path.is_file())
        .expect("absolute trusted fixture git");
    std::fs::write(helper.join("real-git"), format!("{}\n", git.display())).expect("Git path");
    fixture_executable::write(
        &helper.join("git"),
        concat!(
            "#!/bin/sh\nhelper=${0%/*}\n",
            "IFS= read -r git < \"$helper/real-git\"\n",
            "case \"$*\" in\n",
            "  *ls-tree*jobs/*) exec /bin/cat \"$helper/reply\" ;;\n",
            "esac\nexec \"$git\" \"$@\"\n",
        ),
        0o700,
    );
    let path = std::env::join_paths([helper.as_path(), Path::new("/usr/bin"), Path::new("/bin")])
        .expect("trusted fixture PATH");
    let observer =
        GitLocksStore::open_with_clock(&fixture.client, &fixture.directory, &path, Clock::manual())
            .expect("open observer");

    let job_path = format!("jobs/{}", fixture.job);
    let entry = |kind: &str, path: &str| format!("100644 {kind} {}\t{path}\0", fixture.job_oid);
    let exact = entry("blob", &job_path);
    let observe = |reply: &str| {
        std::fs::write(helper.join("reply"), reply).expect("script the ls-tree reply");
        observer.observe_pending_task_lease(&fixture.task)
    };

    assert_eq!(
        observe(&exact),
        Ok(Some((fixture.attempt, EvidenceFixture::lease()))),
        "the scripted reply of the real entry is valid evidence"
    );
    for (case, reply) in [
        ("a tree object", entry("tree", &job_path)),
        ("a commit object", entry("commit", &job_path)),
        ("another path", entry("blob", &format!("{job_path}-other"))),
        ("a parent path", entry("blob", "jobs")),
        (
            "a trailing entry",
            format!("{exact}{}", entry("blob", &format!("{job_path}-other"))),
        ),
        ("a repeated entry", format!("{exact}{exact}")),
    ] {
        assert_eq!(
            observe(&reply),
            Err(ReservationError::Unconfirmed),
            "{case} at the job record is not lease evidence"
        );
    }
}

#[cfg(unix)]
#[test]
fn recovery_observation_verifies_the_exact_tree_and_intent() {
    const STATE: &str = "refs/locks/state";
    let (_scratch, directory, client) = uncertain_store();
    let backend = fixture_backend(&client, &directory);
    let task = IssueRef::parse("example/taskalisk#12").expect("canonical task");
    let attempt = AttemptId::from_bytes([6; 16]);
    let Err(ReserveFailure::Pending(_pending)) =
        backend.reserve(&task, attempt, "executor", 45, &BTreeSet::new(), &[])
    else {
        panic!("expected an unresolved submission");
    };
    std::fs::write(
        directory.join("settled"),
        b"allow the fixture to exit later",
    )
    .expect("settle wrapper without removing the intent");
    let git = |args: &[&str]| scratch_git(&directory, args).trim().to_owned();
    let empty_root = git(&["write-tree"]);
    git(&["update-ref", STATE, &empty_root]);
    let args = wrapper_args(&task, "executor", 45, &BTreeSet::new(), &[]).expect("job key");
    let job = &args[2];
    let key = format!("task/{task}");
    let note =
        "taskalisk-attempt-v1:344676f277e8e49a34ac18103730d1627b621a68c87f0f0556a7640f03e4a44a";
    let fixture_record = format!(
        "schema: git-locks/1\njob: {job}\nholder: executor\nacquisition: fixture\nclaimed: 1\nexpires: 60\nfamily: 0\nnote: {note}\npaths:\n{key}\n"
    );
    std::fs::write(directory.join("job"), fixture_record).expect("write scratch job record");
    std::fs::write(directory.join("path-key"), key).expect("write scratch path key");
    let job_oid = git(&["hash-object", "-w", "job"]);
    let path_oid = git(&["hash-object", "-w", "path-key"]);
    git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("100644,{job_oid},jobs/{job}"),
    ]);
    git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("100644,{path_oid},paths/{path_oid}"),
    ]);
    let wrong_path_root = git(&["write-tree"]);
    git(&["update-ref", STATE, &wrong_path_root, &empty_root]);
    let marker = scratch_intent(&directory);
    let saved_marker = std::fs::read(&marker).expect("original intent");
    let invocations = std::fs::read(directory.join("starts")).expect("one wrapper invocation");
    let assert_read_only = |expected_root: &str| {
        assert_eq!(git(&["rev-parse", STATE]), expected_root);
        assert_eq!(
            std::fs::read(&marker).expect("unchanged marker"),
            saved_marker
        );
        assert_eq!(
            std::fs::read(directory.join("starts")).expect("unchanged invocations"),
            invocations
        );
    };
    assert_eq!(
        backend.observe_pending_task_lease(&task),
        Err(ReservationError::Unconfirmed),
        "a path index pointing at another record cannot verify this job"
    );
    assert_read_only(&wrong_path_root);

    git(&[
        "update-index",
        "--cacheinfo",
        &format!("100644,{job_oid},paths/{path_oid}"),
    ]);
    let valid_root = git(&["write-tree"]);
    git(&["update-ref", STATE, &valid_root, &wrong_path_root]);
    let acquisition = AcquisitionId::from_backend_handle(b"fixture").expect("fixture handle");
    assert_eq!(
        backend.observe_pending_task_lease(&task),
        Ok(Some((attempt, Lease::new(acquisition, 60_000)))),
        "expired data identifies the exact lease and retains its original deadline"
    );
    assert_read_only(&valid_root);

    git(&["update-index", "--force-remove", &format!("jobs/{job}")]);
    let missing_job_root = git(&["write-tree"]);
    git(&["update-ref", STATE, &missing_job_root, &valid_root]);
    assert_eq!(
        git(&["rev-parse", &format!("{missing_job_root}:paths/{path_oid}")]),
        job_oid
    );
    assert_eq!(
        backend.observe_pending_task_lease(&task),
        Err(ReservationError::Unconfirmed)
    );
    assert_read_only(&missing_job_root);
    git(&["update-ref", STATE, &valid_root, &missing_job_root]);

    verify_intervening_changes(
        &directory,
        &client,
        &task,
        attempt,
        &empty_root,
        &valid_root,
    );
}

#[cfg(unix)]
fn verify_intervening_changes(
    directory: &Path,
    client: &Path,
    task: &IssueRef,
    attempt: AttemptId,
    empty_root: &str,
    valid_root: &str,
) {
    let helper = directory.join("helper");
    std::fs::create_dir(&helper).expect("scratch Git shim directory");
    let git = std::env::split_paths(&std::env::var_os("PATH").expect("test PATH"))
        .map(|path| path.join("git"))
        .find(|path| path.is_absolute() && path.is_file())
        .expect("absolute trusted fixture git");
    std::fs::write(helper.join("real-git"), format!("{}\n", git.display())).expect("Git path");
    let shim = helper.join("git");
    fixture_executable::write(
        &shim,
        concat!(
            "#!/bin/sh\nhelper=${0%/*}\n",
            "IFS= read -r git < \"$helper/real-git\"\n",
            "case \"$*\" in\n",
            "  *ls-tree*paths/*)\n",
            "    if [ -f \"$helper/change-root\" ]; then\n",
            "      IFS= read -r root < \"$helper/change-root\"\n",
            "      \"$git\" --git-dir=. update-ref refs/locks/state \"$root\" || exit 1;\n",
            "    fi\n",
            "    if [ -f \"$helper/change-intent\" ]; then\n",
            "      IFS= read -r intent < \"$helper/change-intent\"\n",
            "      /bin/mv \"$helper/replacement\" \"$intent\" || exit 1;\n",
            "    fi ;;\nesac\nexec \"$git\" \"$@\"\n",
        ),
        0o700,
    );
    let path = std::env::join_paths([helper.as_path(), Path::new("/usr/bin"), Path::new("/bin")])
        .expect("trusted fixture PATH");
    let observer = GitLocksStore::open_with_clock(client, directory, &path, Clock::manual())
        .expect("open observer");
    let marker = scratch_intent(directory);
    let previous = std::fs::read(&marker).expect("original marker");
    let invocations = std::fs::read(directory.join("starts")).expect("one wrapper invocation");
    std::fs::write(helper.join("change-root"), format!("{empty_root}\n")).expect("arm root change");
    assert_eq!(
        observer.observe_pending_task_lease(task),
        Err(ReservationError::Unconfirmed)
    );
    assert_eq!(observer.pending_attempt(task), Ok(Some(attempt)));
    assert_eq!(std::fs::read(&marker).expect("unchanged marker"), previous);
    assert_eq!(
        scratch_git(directory, &["rev-parse", "refs/locks/state"]).trim(),
        empty_root
    );
    assert_eq!(
        std::fs::read(directory.join("starts")).expect("unchanged invocations"),
        invocations
    );

    let root_trigger = helper.join("change-root");
    std::fs::rename(&root_trigger, helper.join("root-change-used"))
        .expect("disarm first interleaving");
    scratch_git(
        directory,
        &["update-ref", "refs/locks/state", valid_root, empty_root],
    );
    let mut replacement: serde_json::Value =
        serde_json::from_slice(&previous).expect("marker JSON");
    let successor = AttemptId::from_bytes([19; 16]);
    replacement["attempt"] = serde_json::to_value(successor).expect("serialize attempt");
    let replacement_bytes = format!("{replacement}\n").into_bytes();
    std::fs::write(helper.join("replacement"), &replacement_bytes).expect("replacement intent");
    std::fs::write(
        helper.join("change-intent"),
        format!("{}\n", marker.display()),
    )
    .expect("arm intent replacement");

    assert_eq!(
        observer.observe_pending_task_lease(task),
        Err(ReservationError::Unconfirmed)
    );
    assert_eq!(observer.pending_attempt(task), Ok(Some(successor)));
    assert_eq!(
        std::fs::read(&marker).expect("exact replacement marker"),
        replacement_bytes
    );
    assert_eq!(
        scratch_git(directory, &["rev-parse", "refs/locks/state"]).trim(),
        valid_root
    );
    assert_eq!(
        std::fs::read(directory.join("starts")).expect("unchanged invocations"),
        invocations
    );
}

#[cfg(unix)]
#[test]
fn an_active_job_response_cannot_disprove_an_unacknowledged_grant() {
    let (_scratch, directory, client) = uncertain_store();
    std::fs::write(directory.join("report-active"), b"1").expect("select uncertain response");
    let backend = fixture_backend(&client, &directory);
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

    let (_scratch, directory, _) = uncertain_store();
    let mut submitter = Command::new(std::env::current_exe().expect("current test binary"))
        .args(["--exact", "submitting_worker_is_terminated_without_drop"])
        .env("TASKALISK_TEST_ADMISSION_STORE", &directory)
        .spawn()
        .expect("start the submitting process");
    let started = directory.join("starts");
    let ready = directory.join("worker-pending");
    let mut exited_early = false;
    await_event("the worker holding a pending reservation", || {
        exited_early = submitter
            .try_wait()
            .expect("poll submitting worker")
            .is_some();
        ready.is_file() || exited_early
    });
    let worker_pending = ready.is_file() && !exited_early;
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
    let backend = GitLocksStore::open_with_clock(
        &directory.join("client"),
        &directory,
        std::ffi::OsStr::new("/usr/bin:/bin"),
        Clock::manual(),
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
    // The parent kills this process; nothing here ends the wait normally.
    await_event("the parent killing the submitting worker", || false);
}

#[cfg(unix)]
#[test]
fn reopened_worker_checks_persisted_admission() {
    let Some(path) = std::env::var_os("TASKALISK_TEST_ADMISSION_STORE") else {
        return;
    };
    let directory = PathBuf::from(path);
    let backend = GitLocksStore::open_with_clock(
        &directory.join("client"),
        &directory,
        std::ffi::OsStr::new("/usr/bin:/bin"),
        Clock::manual(),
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

#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn a_watched_git_locks_acquisition_is_current_until_its_reservation_is_released() {
    use taskalisk::claim_watch::{Acquisition, GitLocksAcquisition, Ownership};

    let bin =
        PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"));
    let path = std::env::var_os("PATH").expect("trusted utilities");
    let (_scratch, authority) = native_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &path).expect("open exact isolated store");
    let task = IssueRef::parse("example/taskalisk#21").expect("canonical task");
    let mut claim = backend
        .reserve(
            &task,
            AttemptId::from_bytes([21; 16]),
            "watched",
            45,
            &BTreeSet::new(),
            &[],
        )
        .expect("task grant");
    assert_eq!(
        GitLocksAcquisition::new(&backend, &mut claim)
            .confirm(Instant::now() + Duration::from_secs(5)),
        Ownership::Current
    );
    claim.release().expect("guarded task release");
    assert_eq!(
        GitLocksAcquisition::new(&backend, &mut claim)
            .confirm(Instant::now() + Duration::from_secs(5)),
        Ownership::Lost,
        "a released reservation no longer authorizes the run"
    );
}

// flyingrobots/taskalisk#10: the lifecycle's lease adapter.

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn the_lifecycle_lease_records_the_store_and_maps_a_definite_refusal() {
    use taskalisk::lifecycle::git_locks::GitLocksLease;
    use taskalisk::lifecycle::{LeaseError, LeaseRequest, TaskLease};

    let (_scratch, directory, client) = scripted_refusal_store(
        r#"{"event":"refused","reason":"transaction","detail":"cannot lock ref 'refs/locks/state': is at 1 but expected 2"}"#,
        1,
    );
    let backend = fixture_backend(&client, &directory);
    let lease = GitLocksLease::new(&backend, "executor", 45);
    let task = IssueRef::parse("example/taskalisk#42").expect("canonical task");
    let holds = BTreeSet::new();
    let request = |key: &'static str| LeaseRequest {
        task: &task,
        key,
        attempt: AttemptId::from_bytes([42; 16]),
        holds: &holds,
        meters: &[],
    };
    assert_eq!(
        lease.acquire(&request("task/Example/Taskalisk#42")).err(),
        Some(LeaseError::Unavailable),
        "a non-canonical key is never submitted"
    );
    assert!(!directory.join("starts").exists());
    assert_eq!(taskalisk::task_lease::taken(&directory).ok(), Some(false));

    assert_eq!(
        lease.acquire(&request("task/example/taskalisk#42")).err(),
        Some(LeaseError::Contended)
    );
    assert_eq!(
        taskalisk::task_lease::taken(&directory).ok(),
        Some(true),
        "the store is recorded before the first lease"
    );
    assert_eq!(lease.unsettled(), 0);
    assert_eq!(lease.release(), Err(LeaseError::NotHeld));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn the_lifecycle_lease_holds_renews_and_releases_the_exact_reservation() {
    use taskalisk::claim_watch::Ownership;
    use taskalisk::lifecycle::git_locks::GitLocksLease;
    use taskalisk::lifecycle::{LeaseRequest, TaskLease};

    let bin =
        PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"));
    let path = std::env::var_os("PATH").expect("trusted utilities");
    let (_scratch, authority) = native_store(&bin);
    let backend = GitLocksStore::open(&bin, &authority, &path).expect("open exact isolated store");
    let lease = GitLocksLease::new(&backend, "lifecycle", 45);
    let task = IssueRef::parse("example/taskalisk#43").expect("canonical task");
    let key = taskalisk::task_lease::key(&task);
    let holds = BTreeSet::from(["exports/".to_owned()]);
    let granted = lease
        .acquire(&LeaseRequest {
            task: &task,
            key: &key,
            attempt: AttemptId::from_bytes([43; 16]),
            holds: &holds,
            meters: &[],
        })
        .expect("task grant");
    let deadline = || Instant::now() + Duration::from_secs(5);
    assert_eq!(lease.confirm(deadline()), Ownership::Current);
    lease.renew().expect("guarded renewal");
    assert_eq!(lease.confirm(deadline()), Ownership::Current);
    let listed = Command::new(&bin)
        .args(["list", "--no-init"])
        .env("GIT_LOCKS_STORE", &authority)
        .current_dir(&authority)
        .output()
        .expect("list leases");
    assert_eq!(
        taskalisk::task_lease::inventory(listed.status.code(), &listed.stdout, &listed.stderr),
        Ok(BTreeSet::from([task])),
        "dispatch reads the key the reservation wrote"
    );
    lease.release().expect("guarded release");
    assert_eq!(lease.confirm(deadline()), Ownership::Lost);
    assert!(taskalisk::task_lease::taken(&authority).expect("marker"));
    let _ = granted;
}
