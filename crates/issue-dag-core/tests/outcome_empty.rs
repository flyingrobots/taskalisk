//! An empty Outcome section (flyingrobots/taskalisk#227): a task whose
//! `## Outcome` section holds no letter or digit outside code and HTML
//! draws `taskalisk.outcome-empty`; a missing heading still draws only
//! `taskalisk.outcome-missing`.

use issue_dag_core::{IssueRef, body_warnings};

const FRONTMATTER: &str =
    "```yaml\n.dag: issue-dag/2\n.id: o/r#1\n.kind: task\n.type: feature\n.blocked_by: []\n```\n";

const REST: &str = "\n## Scope\n\nThe parser.\n\n## Acceptance\n\n- [ ] It parses.\n";

/// The codes of a valid task body whose Outcome section holds `outcome`
/// (`None`: no Outcome heading), with Scope and Acceptance after it.
fn codes(outcome: Option<&str>) -> Vec<&'static str> {
    let section = outcome.map_or_else(String::new, |text| format!("\n## Outcome\n{text}\n"));
    let body = format!("{FRONTMATTER}{section}{REST}");
    let address = IssueRef::parse("o/r#1").expect("the address is a reference");
    body_warnings(&body, &address, None)
        .iter()
        .map(|f| f.code().as_str())
        .collect()
}

#[test]
fn an_outcome_heading_followed_directly_by_the_next_heading_warns() {
    assert_eq!(codes(Some("")), ["taskalisk.outcome-empty"]);
}

#[test]
fn an_outcome_holding_only_a_code_block_warns() {
    assert_eq!(
        codes(Some("\n```text\nThe parser reads the carrier.\n```\n")),
        ["taskalisk.outcome-empty"]
    );
}

#[test]
fn an_outcome_holding_only_an_html_comment_warns() {
    assert_eq!(
        codes(Some("\n<!-- The parser reads the carrier. -->\n")),
        ["taskalisk.outcome-empty"]
    );
}

#[test]
fn an_outcome_holding_only_whitespace_warns() {
    assert_eq!(codes(Some("   \n\t\n")), ["taskalisk.outcome-empty"]);
}

#[test]
fn an_outcome_holding_only_punctuation_warns() {
    assert_eq!(codes(Some("\n... — !\n")), ["taskalisk.outcome-empty"]);
}

#[test]
fn an_outcome_holding_only_an_empty_list_item_warns() {
    assert_eq!(codes(Some("\n-\n")), ["taskalisk.outcome-empty"]);
}

#[test]
fn an_outcome_holding_only_a_code_span_warns() {
    assert_eq!(codes(Some("\n`parse()`\n")), ["taskalisk.outcome-empty"]);
}

#[test]
fn an_empty_outcome_as_the_last_section_warns() {
    let body = format!("{FRONTMATTER}{REST}\n## Outcome\n");
    let address = IssueRef::parse("o/r#1").expect("the address is a reference");
    let found: Vec<&str> = body_warnings(&body, &address, None)
        .iter()
        .map(|f| f.code().as_str())
        .collect();
    assert_eq!(found, ["taskalisk.outcome-empty"]);
}

#[test]
fn a_one_sentence_outcome_draws_nothing() {
    assert_eq!(
        codes(Some("\nThe parser reads the carrier.\n")),
        [] as [&str; 0]
    );
}

#[test]
fn a_single_digit_outcome_draws_nothing() {
    assert_eq!(codes(Some("\nv2\n")), [] as [&str; 0]);
}

#[test]
fn a_missing_outcome_heading_draws_only_outcome_missing() {
    assert_eq!(codes(None), ["taskalisk.outcome-missing"]);
}
