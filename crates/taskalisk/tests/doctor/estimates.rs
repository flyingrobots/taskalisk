//! Project sizing policy through the public doctor command (flyingrobots/taskalisk#531).

use serde_json::{Value, json};

use super::{Fixture, SECTIONS, bundle, clean, document, issue, schema, validate};

/// A chain of four open tasks keeps isolation and density warnings out of the comparison.
/// The container and the closed prerequisite both sit at the project limit.
fn estimates() -> Value {
    let task = |id, blocker, estimate| {
        let fields = format!(".kind: task\n.type: feature\n.blocked_by: [{blocker}]\n{estimate}");
        issue(id, &document(id, &fields, SECTIONS), &[])
    };
    let mut closed = task("o/r#5", "", ".size_hours: 8\n");
    closed.1["value"]["state"] = json!("closed");
    closed.1["value"]["state_reason"] = json!("completed");
    let container = document(
        "o/r#6",
        ".kind: container\n.children: [o/r#1, o/r#2, o/r#3, o/r#4]\n.size_hours: 8\n",
        "",
    );
    bundle(
        &["o/r#6"],
        vec![
            task("o/r#1", "o/r#2", ""),
            task("o/r#2", "o/r#3", ".size_hours: 7\n"),
            task("o/r#3", "o/r#4", ".size_hours: 8\n"),
            task("o/r#4", "o/r#5", ".size_hours: 9\n"),
            closed,
            issue("o/r#6", &container, &[]),
        ],
        &[],
    )
}

#[test]
fn only_the_opt_in_limit_warns_at_eight_and_each_open_task_counts_once() {
    let fixture = Fixture::new();
    let file = fixture.bundle("estimates.json", &estimates());
    let default = fixture.doctor(&file, &[]);
    assert_eq!(default.status(), 0, "{}", default.explain());
    assert_eq!(
        default.findings(),
        ["o/r#1 taskalisk.estimate-missing", "o/r#4 format.V10"]
    );
    assert_eq!(default.summary()["warnings"], 2);
    default.validate();

    let limited = fixture.doctor(&file, &["--require-size-below", "8"]);
    assert_eq!(limited.status(), 0, "{}", limited.explain());
    assert_eq!(
        limited.findings(),
        [
            "o/r#1 taskalisk.estimate-missing",
            "o/r#3 taskalisk.estimate-too-large",
            "o/r#4 taskalisk.estimate-too-large",
        ]
    );
    assert_eq!(limited.summary()["warnings"], 3);
    let groups = limited.groups();
    assert_eq!(groups[0]["_schema"]["version"], "1.0.0");
    assert_eq!(groups[1]["_schema"]["version"], "1.5.0");
    assert_eq!(
        groups[1]["findings"][0]["detail"],
        json!({"size_hours": 8, "exclusive_limit_hours": 8})
    );
    assert_eq!(groups[2]["findings"][0]["detail"]["size_hours"], 9);
    assert_eq!(
        limited.receipt()[0]["resolved"]["options"]["require_size_below"],
        8
    );
    limited.validate();
    assert_eq!(fixture.reads(), "");
}

#[test]
fn a_limit_above_nine_keeps_the_independent_format_advisory() {
    let fixture = Fixture::new();
    let file = fixture.bundle("estimates.json", &estimates());
    let run = fixture.doctor(&file, &["--require-size-below", "10"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_eq!(
        run.findings(),
        ["o/r#1 taskalisk.estimate-missing", "o/r#4 format.V10"]
    );
}

#[test]
fn a_custom_limit_warns_at_equality_and_fails_under_strict() {
    let fixture = Fixture::new();
    let file = fixture.bundle("two-hours.json", &clean());
    let run = fixture.doctor(&file, &["--require-size-below=2", "--strict"]);
    assert_eq!(run.status(), 1, "{}", run.explain());
    assert_eq!(run.findings(), ["o/r#1 taskalisk.estimate-too-large"]);
    assert_eq!(run.summary()["ok"], false);
    run.validate();
}

fn rejects_limit(args: &[&str]) {
    let fixture = Fixture::new();
    let run = fixture.run("work", args);
    assert_eq!(run.status(), 3, "{}", run.explain());
    assert_eq!(run.text(), "");
    let errors = run.stderr();
    assert_eq!(errors.len(), 1);
    assert_eq!(schema(&errors[0]), "parley.startup.failed");
    assert_eq!(errors[0]["code"], "startup.arguments_invalid");
    assert!(
        errors[0]["problem"]
            .as_str()
            .unwrap_or_default()
            .contains("positive"),
        "{errors:?}"
    );
    validate(&errors);
    assert_eq!(fixture.reads(), "");
}

#[test]
fn zero_is_a_usage_error_before_any_read() {
    rejects_limit(&["doctor", "--require-size-below", "0"]);
}

#[test]
fn a_negative_limit_is_a_usage_error_before_any_read() {
    rejects_limit(&["doctor", "--require-size-below=-1"]);
}
