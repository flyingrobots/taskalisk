//! C10 Stage 1 provenance of a task branch (flyingrobots/taskalisk#10).
//!
//! STUB: replaced in the GREEN step.

use issue_dag_core::IssueRef;

/// The message of the empty first commit.
#[must_use]
pub fn first_commit_message(task: &IssueRef, body_sha256: &str) -> String {
    let _ = (task, body_sha256);
    String::new()
}

/// The body of the task's draft pull request.
#[must_use]
pub fn pull_request_body(task: &IssueRef, body_sha256: &str) -> String {
    let _ = (task, body_sha256);
    String::new()
}

/// The task and approved digest a pull request body's marker names.
#[must_use]
pub fn marker(body: &str) -> Option<(IssueRef, String)> {
    let _ = body;
    None
}
