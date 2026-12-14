//! Contract of the read-only execution body preview (flyingrobots/taskalisk#529).

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use super::*;

const PREVIEW: &str = "taskalisk.body_preview";
const ARGS: &[&str] = &["execute", "--preview-body", EXECUTOR_ISSUE];

fn preview(fixture: &Fixture) -> Run {
    let run = fixture.run_in("repo", ARGS);
    assert_only_github_reads(fixture);
    assert!(!fixture.repo().join("agent-was-started").exists());
    run
}

pub fn one_observation_yields_the_exact_reviewed_text_and_approval_argument() {
    let mut expected = String::new();
    let fixture = executor_fixture(
        |state| {
            let body = &mut state["issues"][EXECUTOR_ISSUE]["body"];
            let prefix = body.as_str().expect("fixture task");
            expected = format!("{prefix}café  \nreview-only\nLF\n\nend \t ");
            *body = json!(format!("{prefix}café  \r\nreview-only\rLF\n\nend \t "));
            // A second observation would bind the digest to different text.
            state["edit_on_read"] = json!({"issue": EXECUTOR_ISSUE, "read": 2,
                "body": format!("{expected}changed")});
        },
        None,
    );
    let run = preview(&fixture);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    assert_valid(&lines);
    let results = of(&lines, PREVIEW);
    assert_eq!(results.len(), 1, "{}", run.explain());
    let result = results[0];
    assert_eq!(result["issue"], EXECUTOR_ISSUE);
    assert_eq!(result["body"], expected);
    let mut digest = String::new();
    for byte in Sha256::digest(expected.as_bytes()) {
        write!(digest, "{byte:02x}").expect("hex");
    }
    assert_eq!(result["body_sha256"], digest);
    assert_eq!(
        result["approved_body"],
        format!("{EXECUTOR_ISSUE}={digest}")
    );
    assert!(
        of(&lines, "taskalisk.preflight").is_empty(),
        "{}",
        run.explain()
    );
    let receipt = run.receipt();
    assert_valid(&receipt);
    assert!(!json!(receipt).to_string().contains("review-only"));
    let log = fs::read_to_string(fixture.dir.join("log")).expect("GitHub log");
    assert_eq!(log.matches("userContentEdits").count(), 1, "{log}");
}

#[cfg(target_os = "macos")]
#[test]
fn real_preflight_accepts_the_preview_until_the_body_changes() {
    let fixture = executor_fixture(
        |state| {
            let body = &mut state["issues"][EXECUTOR_ISSUE]["body"];
            let raw = format!("{}a\r\nb\rc\nend  \t", body.as_str().expect("task"));
            *body = json!(raw);
            state["edit_on_read"] = json!({"issue": EXECUTOR_ISSUE, "read": 3,
                "body": format!("{raw} ")});
        },
        None,
    );
    let run = preview(&fixture);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let result = of(&lines, PREVIEW)[0];
    let approval = result["approved_body"].as_str().expect("copyable value");
    let flags = ["--approved-body", approval];
    let unchanged = executor_preflight(&fixture, &flags);
    assert_eq!(unchanged.status(), 0, "{}", unchanged.explain());
    let lines = unchanged.stdout();
    let selected = &of(&lines, "taskalisk.preflight")[0]["selected"][0];
    assert_eq!(selected["issue"], EXECUTOR_ISSUE);
    assert_eq!(selected["body_sha256"], result["body_sha256"]);
    executor_exclusion(&executor_preflight(&fixture, &flags), "needs-reapproval");
}

#[test]
fn incomplete_or_untrusted_observations_yield_no_preview() {
    for fault in [
        json!({"graphql_page_info": {"hasNextPage": true, "endCursor": null}}),
        json!({"history_batch_fault": "wrong-identity"}),
        json!({"history_batch_fault": "omit"}),
        json!({"graphql_null_edits": true}),
        json!({"edits_page_size": 1, "history_alias_error": EXECUTOR_ISSUE,
            "issue": {"editors": ["owner", "owner"]}}),
        json!({"issue": {"graphql_body": null}}),
        json!({"issue": {"graphql_body": "```yaml\n.dag: issue-dag/2"}}),
        json!({"issue": {"editors": ["stranger"]}}),
        json!({"issue": {"state": "closed"}}),
        json!({"issue": {"is_pr": true}}),
    ] {
        let fixture = executor_fixture(
            |state| {
                for (key, value) in fault.as_object().expect("fixture fault") {
                    if key == "issue" {
                        state["issues"][EXECUTOR_ISSUE]
                            .as_object_mut()
                            .expect("task")
                            .extend(value.as_object().expect("fields").clone());
                    } else {
                        state[key] = value.clone();
                    }
                }
            },
            None,
        );
        let run = preview(&fixture);
        assert_eq!(run.status(), 2, "{fault} {}", run.explain());
        assert_valid(&run.stderr());
        assert!(
            of(&run.stdout(), PREVIEW).is_empty(),
            "{fault} {}",
            run.explain()
        );
        assert!(!run.explain().contains("approved_body"));
    }
}

#[test]
fn preview_checks_scope_and_authorship_before_reading_a_body() {
    let fixture = executor_fixture(
        |state| state["issues"][EXECUTOR_ISSUE]["association"] = json!("NONE"),
        None,
    );
    for issue in ["outside/repo#1", EXECUTOR_ISSUE] {
        let run = fixture.run_in("repo", &["execute", "--preview-body", issue]);
        assert_eq!(run.status(), 2, "{}", run.explain());
        assert!(of(&run.stdout(), PREVIEW).is_empty(), "{}", run.explain());
    }
    let log = fs::read_to_string(fixture.dir.join("log")).expect("GitHub log");
    assert!(
        !log.contains("outside") && !log.contains("userContentEdits"),
        "{log}"
    );
}

#[test]
fn a_redacted_body_cannot_produce_an_approval_value() {
    let fixture = executor_fixture(|_| {}, None);
    let cwd = fixture.repo();
    let output = fixture
        .command(Path::new(env!("CARGO_BIN_EXE_taskalisk")), &cwd)
        .args(ARGS)
        .env("GH_TOKEN", "Body text.")
        .output()
        .expect("preview runs");
    let run = Run { output, cwd };
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert!(of(&run.stdout(), PREVIEW).is_empty(), "{}", run.explain());
    assert!(!run.explain().contains("Body text."));
    assert!(!run.explain().contains("approved_body"));
}

#[test]
fn human_preview_quotes_control_characters_before_the_copyable_flag() {
    let fixture = executor_fixture(
        |state| {
            let body = &mut state["issues"][EXECUTOR_ISSUE]["body"];
            *body = json!(format!(
                "{}\u{1b}[2J\u{9b}\u{202e}\n--approved-body fake",
                body.as_str().expect("task")
            ));
        },
        None,
    );
    let run = fixture.run_in(
        "repo",
        &["execute", "--human", "--preview-body", EXECUTOR_ISSUE],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let text = run.text();
    assert!(!text.contains(['\u{1b}', '\u{9b}', '\u{202e}']));
    assert!(text.contains("\\u001b[2J\\u009b\\u202e"), "{text}");
    let flags: Vec<_> = text
        .lines()
        .filter(|line| line.starts_with("--approved-body "))
        .collect();
    assert_eq!(flags.len(), 1, "{text}");
    assert!(flags[0].starts_with(&format!("--approved-body {EXECUTOR_ISSUE}=")));
}

#[test]
fn preview_requires_one_full_reference_and_excludes_approval_flags() {
    let fixture = executor_fixture(|_| {}, None);
    let cases: &[&[&str]] = &[
        &["#5"],
        &[EXECUTOR_ISSUE, "--preview-body", EXECUTOR_ISSUE],
        &[EXECUTOR_ISSUE, "--approved-body", EXECUTOR_APPROVED_BODY],
        &[EXECUTOR_ISSUE, "--approve", EXECUTOR_ISSUE],
        &[EXECUTOR_ISSUE, "--dry-run", "--config-dir", "../operator"],
        &[EXECUTOR_ISSUE, "--ack-unmodeled", EXECUTOR_ISSUE],
    ];
    for case in cases {
        let args = [&["execute", "--preview-body"][..], case].concat();
        let run = fixture.run_in("repo", &args);
        assert_eq!(run.status(), 3, "{}", run.explain());
        assert_valid(&run.stderr());
    }
    assert_eq!(
        fs::read_to_string(fixture.dir.join("log")).expect("log"),
        ""
    );
    let help = fixture.run_in("repo", &["execute", "--help"]);
    assert!(
        of(&help.stdout(), "parley.schema")
            .iter()
            .any(|line| line["id"] == PREVIEW)
    );
}
