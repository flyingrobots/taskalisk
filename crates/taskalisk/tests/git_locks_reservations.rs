use std::collections::BTreeSet;

use issue_dag_core::{IssueRef, MeterClaim};
use taskalisk::git_locks_reservations::wrapper_args;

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
#[ignore = "requires the pinned Git Locks 0.9.0 executable and access to process state"]
fn released_git_locks_holds_the_whole_reservation_for_the_caller() {
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use taskalisk::git_locks_reservations::{GitLocksStore, ReservationError};

    let bin =
        PathBuf::from(std::env::var_os("TASKALISK_TEST_GIT_LOCKS").expect("trusted test binary"));
    let path = std::env::var_os("PATH").expect("trusted utilities");
    let temp = std::env::temp_dir().join(format!("taskalisk-locks-{}", std::process::id()));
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
    backend
        .reserve(&task, "next", 45, &no_holds, &[cpu(2)])
        .expect("task and meters are free after scope exit")
        .release()
        .expect("release exact successor");
}
