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
