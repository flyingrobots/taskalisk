use std::path::{Path, PathBuf};
use std::process::Command;

use std::collections::BTreeSet;

use issue_dag_core::{IssueRef, MeterClaim};
use taskalisk::git_locks_reservations::{GitLocksStore, ReservationError, wrapper_args};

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
            Command::new(&bin)
                .args(["sem", "create", meter, "--capacity", slots])
                .env("GIT_LOCKS_STORE", &authority)
                .current_dir(&authority)
                .output()
                .expect("configure test store")
                .status
                .success()
        );
    }
    let backend = GitLocksStore::open(&bin, &authority, &path).expect("open exact isolated store");
    let absent = temp.join("missing");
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
        .reserve(&task, "first", 45, &holds, &[cpu(2), io])
        .expect("whole task and meter grant");
    backend
        .verify_current(&mut claim)
        .expect("current private handle");
    assert!(matches!(
        backend.reserve(
            &task,
            "duplicate",
            45,
            &no_holds,
            std::slice::from_ref(&net)
        ),
        Err(ReservationError::Contended)
    ));
    let sibling_claim = backend
        .reserve(&sibling, "sibling", 45, &no_holds, &[net])
        .expect("independent sibling");
    assert!(matches!(
        backend.reserve(&contender, "loser", 45, &no_holds, &[cpu(1)]),
        Err(ReservationError::Contended)
    ));
    backend
        .reserve(&contender, "loser", 45, &no_holds, &[])
        .expect("loser left no task lease")
        .release()
        .expect("release temporary task lease");
    claim.release().expect("guarded task and meter release");
    sibling_claim
        .release()
        .expect("independent sibling cleanup");
    verify_meter_loss(&backend, &bin, &authority, &task, cpu(2));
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
        .reserve(task, "next", 45, &no_holds, &meters)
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
