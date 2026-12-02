//! The normal frontmatter admission path accepts all filed task forms.

use std::fs;
use std::path::Path;

use issue_dag_core::{IssueRef, Judgement, Kind, TaskType, admit};

const TASK_TYPES: [&str; 7] = [
    "bug",
    "decision",
    "feature",
    "investigation",
    "research",
    "spike",
    "task",
];

fn template(folder: &str, name: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = fs::read_to_string(root.join(folder).join(format!("{name}.md"))).expect("task form");
    let (_, body) = text
        .strip_prefix("---\n")
        .and_then(|text| text.split_once("\n---\n"))
        .expect("GitHub template header");
    body.to_owned()
}

#[test]
fn filed_templates_are_valid_tasks_of_the_expected_type() {
    for (folder, placeholder, address) in [
        (
            "skills/taskalisk/templates/issue",
            "OWNER/REPO#NEW",
            "example-owner/example-repo#7",
        ),
        (
            ".github/ISSUE_TEMPLATE",
            "flyingrobots/taskalisk#NEW",
            "flyingrobots/taskalisk#83",
        ),
    ] {
        let id = IssueRef::parse(address).expect("fixture address");
        for name in TASK_TYPES {
            let body = template(folder, name).replace(placeholder, address);
            let Judgement::Valid { record, .. } = admit(&body, Some(&id)) else {
                panic!("{folder}/{name} is not accepted as a task");
            };
            assert_eq!(record.kind, Kind::Task, "{folder}/{name}");
            assert_eq!(record.task_type, TaskType::parse(name), "{folder}/{name}");
        }
    }
}

#[test]
fn an_unfilled_template_is_rejected() {
    let body = template("skills/taskalisk/templates/issue", "feature");
    let id = IssueRef::parse("example-owner/example-repo#7").expect("fixture address");
    assert!(matches!(admit(&body, Some(&id)), Judgement::Invalid(_)));
}
