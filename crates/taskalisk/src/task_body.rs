//! Task body findings from observed issues admitted to the plan.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{
    Finding, FormatVersion, IssueRef, IssueState, Observations, Observed, Outcome, UntrustedIssue,
    body_warnings_through,
};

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
