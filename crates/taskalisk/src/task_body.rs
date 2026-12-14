//! Task body findings from observed issues admitted to the plan.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{
    BodyWarning, Finding, FormatVersion, IssueRef, IssueState, Observations, Observed, Outcome,
    UntrustedIssue, body_warnings_through, title_join,
};
use serde_json::{Value, json};

use crate::render::{message_at, object};
use crate::sha256;

/// The C9 approval digest of an issue body: the SHA-256 of its text after
/// CRLF and lone CR are turned into LF, so the editor that last saved the
/// body does not change its approval.
pub fn approval_digest(text: &str) -> String {
    approval_preview(text).1
}

/// The exact UTF-8 text covered by C9 and its lowercase SHA-256.
pub fn approval_preview(text: &str) -> (String, String) {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let digest = sha256::hex(normalized.as_bytes());
    (normalized, digest)
}

/// The finding schema of a task-writing warning.
const WARNING_VERSION: &str = "1.2.0";
/// The finding schema of a title join, which declares its `detail`
/// (flyingrobots/taskalisk#226).
const TITLE_JOIN_VERSION: &str = "1.3.0";
/// The finding schema that lists `taskalisk.outcome-empty`
/// (flyingrobots/taskalisk#227).
const OUTCOME_EMPTY_VERSION: &str = "1.4.0";

/// A task-writing warning as a plan's `finding` line. A title join names
/// its joiner and offset in `detail`, read from the title it was found in;
/// no line carries title or body text.
pub fn line(warning: &Finding, titles: &BTreeMap<IssueRef, String>) -> Value {
    let mut fields = object(json!({
        "code": warning.code().as_str(),
        "subject": warning.subject.to_string(),
        "severity": "warning",
        "message": warning.message,
    }));
    let code = warning.code().as_str();
    let join = (code == BodyWarning::TitleJoins.code())
        .then(|| titles.get(&warning.subject))
        .flatten()
        .and_then(|title| title_join(title));
    let version = if code == BodyWarning::OutcomeEmpty.code() {
        OUTCOME_EMPTY_VERSION
    } else if let Some(join) = join {
        fields.insert(
            "detail".into(),
            json!({"joiner": join.joiner.as_str(), "offset": join.offset}),
        );
        TITLE_JOIN_VERSION
    } else {
        WARNING_VERSION
    };
    message_at("finding", version, fields)
}

pub fn for_plan(
    observations: &Observations,
    outcome: &Outcome,
    titles: Option<&BTreeMap<IssueRef, String>>,
    latest: FormatVersion,
) -> Vec<Finding> {
    match outcome {
        Outcome::Planned { graph, .. } => findings(
            observations,
            &graph.visit_order,
            &graph.untrusted_issue_reasons,
            titles,
            latest,
        ),
        Outcome::Invalid { discovered, .. } => findings(
            observations,
            &discovered.visit_order,
            &discovered.untrusted_issue_reasons,
            titles,
            latest,
        ),
        _ => Vec::new(),
    }
}

pub fn findings(
    observations: &Observations,
    visited: &[IssueRef],
    untrusted: &BTreeMap<IssueRef, UntrustedIssue>,
    titles: Option<&BTreeMap<IssueRef, String>>,
    latest: FormatVersion,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let references: BTreeSet<_> = visited.iter().collect();
    for reference in references {
        if untrusted.contains_key(reference) {
            continue;
        }
        let (Some(Observed::Value(issue)), Some(Observed::Value(body))) = (
            observations.issues.get(reference),
            observations.bodies.get(reference),
        ) else {
            continue;
        };
        if issue.address != *reference || issue.pull_request || issue.state != IssueState::Open {
            continue;
        }
        let title = titles
            .and_then(|by_issue| by_issue.get(reference))
            .map(String::as_str);
        findings.extend(body_warnings_through(
            &body.text,
            &issue.address,
            title,
            latest,
        ));
    }
    findings
}
