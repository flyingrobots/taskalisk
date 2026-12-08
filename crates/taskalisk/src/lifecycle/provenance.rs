//! C10 Stage 1 provenance of a task branch (flyingrobots/taskalisk#10).
//!
//! The executor's empty first commit on a task branch carries two trailers
//! in the Git trailer convention (keys of letters, digits and hyphens;
//! single-line values): `Issue: owner/repo#N` and `Body-SHA256:` with the
//! approved C9 digest of the issue body. The draft pull request's body
//! mirrors both in one marker line, [`MARKER`]. A resume
//! (flyingrobots/taskalisk#15) checks them before it checks the branch out.
//! Stage 2 (a signed first commit with an `Approval:` trailer) is deferred.

use issue_dag_core::IssueRef;

/// The start of the pull request body's provenance marker line.
pub const MARKER: &str = "<!-- taskalisk:provenance v1";

/// The trailer naming the task.
pub const ISSUE_TRAILER: &str = "Issue";

/// The trailer carrying the approved body digest.
pub const BODY_TRAILER: &str = "Body-SHA256";

/// The message of the empty first commit.
#[must_use]
pub fn first_commit_message(task: &IssueRef, body_sha256: &str) -> String {
    format!(
        "chore(task): start {task}\n\n{ISSUE_TRAILER}: {task}\n{BODY_TRAILER}: {}\n",
        single_line(body_sha256)
    )
}

/// The body of the task's draft pull request.
#[must_use]
pub fn pull_request_body(task: &IssueRef, body_sha256: &str) -> String {
    format!(
        "Closes {task}\n\nStarted by the Taskalisk executor. Task state is this pull request's state: a draft is work in progress.\n\n{MARKER} issue={task} body-sha256={} -->\n",
        single_line(body_sha256)
    )
}

/// The task and approved digest a pull request body's marker names: the
/// one marker line, with a canonical task and a 64-digit lowercase digest.
#[must_use]
pub fn marker(body: &str) -> Option<(IssueRef, String)> {
    let mut lines = body
        .lines()
        .filter(|line| line.trim_start().starts_with(MARKER));
    let line = lines.next()?;
    if lines.next().is_some() {
        return None;
    }
    let fields = line
        .trim()
        .strip_prefix(MARKER)?
        .strip_suffix("-->")?
        .split_whitespace()
        .collect::<Vec<_>>();
    let [issue, digest] = fields.as_slice() else {
        return None;
    };
    let issue = issue.strip_prefix("issue=")?;
    let digest = digest.strip_prefix("body-sha256=")?;
    let task = IssueRef::parse(issue).filter(|task| task.to_string() == issue)?;
    let hex = digest.len() == 64
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    hex.then(|| (task, digest.to_owned()))
}

fn single_line(value: &str) -> String {
    value.replace(['\n', '\r'], " ")
}
