use super::{Fixture, PLAN_STATE, assert_valid, of};

fn assert_checkout_help(text: &str) {
    for required in [
        "taskalisk execute --dry-run --repo . --config-dir DIR",
        "local checkout",
        "DIR must be outside the checkout and contain settings.toml",
        "reports candidates without starting workers",
    ] {
        assert!(text.contains(required), "missing {required:?} in {text}");
    }
}

#[test]
fn structured_help_explains_the_local_dry_run() {
    let run = Fixture::new(PLAN_STATE).run_in("repo", &["execute", "--help"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    assert_valid(&lines);
    let commands = of(&lines, "parley.command");
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0]["name"], "execute");
    assert_checkout_help(commands[0]["intent"].as_str().expect("execute intent"));
}

#[test]
fn human_help_explains_the_local_dry_run() {
    let run = Fixture::new(PLAN_STATE).run_in("repo", &["execute", "--help", "--human"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_checkout_help(&run.text());
}

#[test]
fn execute_rejects_the_plan_root_option() {
    let run = Fixture::new(PLAN_STATE).run_in(
        "repo",
        &[
            "execute",
            "--dry-run",
            "--repo",
            ".",
            "--config-dir",
            "../operator",
            "--root",
            "flyingrobots/geordi#2",
        ],
    );
    assert_eq!(run.status(), 3, "{}", run.explain());
    assert_eq!(run.stdout(), [] as [serde_json::Value; 0]);
    let errors = run.stderr();
    assert_valid(&errors);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["code"], "startup.arguments_invalid");
    assert_eq!(errors[0]["problem"], "unknown execute option --root");
}
