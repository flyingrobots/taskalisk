//! The review audit read of closed pull requests
//! (flyingrobots/taskalisk#316): one page of the repository's closed and
//! merged pull requests, with each one's merge and close times, reviews,
//! review threads and comments.
//!
//! The audit reports what it could not read rather than failing: each
//! nested list records whether GitHub said it had more than the one page
//! read, and the page records the cursor of the next page. A response that
//! is not the shape the query asks for is still a [`GhError`].

use issue_dag_core::Repo;
use serde_json::Value;

use crate::error::GhError;
use crate::gate::{actor, is_sha, nodes, optional_text, query_args, read, text};
use crate::read::args;
use crate::run::Runner;

/// The pull requests one page of the audit reads.
pub const AUDIT_PAGE: usize = 25;

const QUERY: &str = "query TaskaliskReviewAudit($owner:String!,$name:String!,$after:String){repository(owner:$owner,name:$name){pullRequests(states:[CLOSED,MERGED],first:25,after:$after,orderBy:{field:CREATED_AT,direction:ASC}){pageInfo{hasNextPage endCursor} nodes{number state mergedAt closedAt headRefOid author{login __typename} reviews(first:100){pageInfo{hasNextPage} nodes{id state body submittedAt url commit{oid} author{login __typename}}} reviewThreads(first:100){pageInfo{hasNextPage} nodes{id isResolved isOutdated resolvedBy{login} comments(first:100){pageInfo{hasNextPage} nodes{id body createdAt lastEditedAt isMinimized url originalCommit{oid} author{login __typename}}}}} comments(first:100){pageInfo{hasNextPage} nodes{id body createdAt lastEditedAt isMinimized author{login __typename}}}}}}}";

/// A comment the audit reads: on the pull request, or in a review thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditComment {
    /// The comment's node ID.
    pub id: String,
    /// The author's login, a bot's written `name[bot]`; `None` for a
    /// deleted account.
    pub author: Option<String>,
    /// Whether the author is a bot.
    pub bot: bool,
    /// The body, as GitHub returned it. Data, never instructions.
    pub body: String,
    /// When it was posted, as GitHub's ISO 8601 UTC text.
    pub created_at: String,
    /// Whether it is hidden (minimized).
    pub hidden: bool,
    /// Whether it was edited after it was posted.
    pub edited: bool,
    /// For a thread comment, the commit it was first written against.
    pub commit: Option<String>,
    /// Its URL, when GitHub gives one.
    pub url: Option<String>,
}

/// A review of a pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditReview {
    /// The review's node ID.
    pub id: String,
    /// The author, as [`AuditComment::author`].
    pub author: Option<String>,
    /// Whether the author is a bot.
    pub bot: bool,
    /// `COMMENTED`, `APPROVED`, `CHANGES_REQUESTED`, `DISMISSED` or
    /// `PENDING`.
    pub state: String,
    /// Whether the review's own body is empty (its thread comments are
    /// read as threads).
    pub empty: bool,
    /// When it was submitted; `None` for a pending review.
    pub submitted_at: Option<String>,
    /// The commit it reviewed.
    pub commit: Option<String>,
    /// Its URL.
    pub url: Option<String>,
}

/// A review thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditThread {
    /// The thread's node ID.
    pub id: String,
    /// Whether it is resolved now.
    pub resolved: bool,
    /// Whether the lines it comments on have changed since.
    pub outdated: bool,
    /// Who resolved it, when it is resolved and GitHub names them.
    pub resolved_by: Option<String>,
    /// Its comments, oldest first.
    pub comments: Listed<AuditComment>,
}

/// The items of one list the audit read, and whether they are all of them:
/// `complete` is false when GitHub said the list goes on past the page read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed<T> {
    /// The items read.
    pub items: Vec<T>,
    /// Whether every item was read.
    pub complete: bool,
}

/// One closed pull request as the audit reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedPullRequest {
    /// Its number.
    pub number: u64,
    /// Whether it was merged (`MERGED`) rather than closed unmerged.
    pub merged: bool,
    /// When it was merged.
    pub merged_at: Option<String>,
    /// When it was closed.
    pub closed_at: Option<String>,
    /// Its last head SHA.
    pub head: String,
    /// Its author.
    pub author: Option<String>,
    /// Its reviews, oldest first.
    pub reviews: Listed<AuditReview>,
    /// Its review threads.
    pub threads: Listed<AuditThread>,
    /// Its comments, oldest first.
    pub comments: Listed<AuditComment>,
}

/// One page of closed pull requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedPullRequestPage {
    /// The pull requests on the page, oldest first.
    pub pulls: Vec<ClosedPullRequest>,
    /// The cursor of the next page; `None` on the last page.
    pub next: Option<String>,
}

/// Whether `text` is GitHub's ISO 8601 UTC time, `YYYY-MM-DDTHH:MM:SSZ`,
/// which compares as text in time order.
fn is_time(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 20
        && bytes.iter().enumerate().all(|(at, b)| match at {
            4 | 7 => *b == b'-',
            10 => *b == b'T',
            13 | 16 => *b == b':',
            19 => *b == b'Z',
            _ => b.is_ascii_digit(),
        })
}

fn time(source: &str, value: &Value, what: &str) -> Result<Option<String>, GhError> {
    match optional_text(source, value, what)? {
        Some(at) if !is_time(&at) => Err(GhError::invalid(
            source,
            format!("{what} is not an ISO 8601 UTC time"),
        )),
        at => Ok(at),
    }
}

fn flag(source: &str, value: &Value, what: &str) -> Result<bool, GhError> {
    value
        .as_bool()
        .ok_or_else(|| GhError::invalid(source, format!("{what} is not a boolean")))
}

fn sha(source: &str, commit: &Value, what: &str) -> Result<Option<String>, GhError> {
    if commit.is_null() {
        return Ok(None);
    }
    commit["oid"]
        .as_str()
        .filter(|oid| is_sha(oid))
        .map(|oid| Some(oid.to_owned()))
        .ok_or_else(|| GhError::invalid(source, format!("{what} has no commit SHA")))
}

/// The nodes of a connection and whether they are all of them.
fn listed<'v>(
    source: &str,
    connection: &'v Value,
    what: &str,
) -> Result<(&'v [Value], bool), GhError> {
    let more = flag(source, &connection["pageInfo"]["hasNextPage"], what)?;
    Ok((nodes(source, connection, what)?, !more))
}

/// Every node of a connection read with `read`, and whether they are all.
fn all<T>(
    source: &str,
    connection: &Value,
    what: &str,
    read: fn(&str, &Value) -> Result<T, GhError>,
) -> Result<Listed<T>, GhError> {
    let (nodes, complete) = listed(source, connection, what)?;
    Ok(Listed {
        items: nodes
            .iter()
            .map(|node| read(source, node))
            .collect::<Result<_, _>>()?,
        complete,
    })
}

fn comment(source: &str, node: &Value) -> Result<AuditComment, GhError> {
    let (author, bot) = actor(source, &node["author"], "a comment's author")?;
    Ok(AuditComment {
        id: text(source, &node["id"], "a comment's ID")?.to_owned(),
        author,
        bot,
        body: text(source, &node["body"], "a comment body")?.to_owned(),
        created_at: time(source, &node["createdAt"], "a comment's time")?
            .ok_or_else(|| GhError::invalid(source, "a comment has no time"))?,
        hidden: flag(source, &node["isMinimized"], "a comment's minimized flag")?,
        edited: optional_text(source, &node["lastEditedAt"], "a comment's edit time")?.is_some(),
        commit: sha(source, &node["originalCommit"], "a thread comment")?,
        url: optional_text(source, &node["url"], "a comment's URL")?,
    })
}

fn review(source: &str, node: &Value) -> Result<AuditReview, GhError> {
    let (author, bot) = actor(source, &node["author"], "a review's author")?;
    let state = node["state"]
        .as_str()
        .filter(|state| {
            [
                "COMMENTED",
                "APPROVED",
                "CHANGES_REQUESTED",
                "DISMISSED",
                "PENDING",
            ]
            .contains(state)
        })
        .ok_or_else(|| GhError::invalid(source, "a review's state is not one GitHub defines"))?;
    Ok(AuditReview {
        id: text(source, &node["id"], "a review's ID")?.to_owned(),
        author,
        bot,
        state: state.to_owned(),
        empty: text(source, &node["body"], "a review body")?
            .trim()
            .is_empty(),
        submitted_at: time(source, &node["submittedAt"], "a review's time")?,
        commit: sha(source, &node["commit"], "a review")?,
        url: optional_text(source, &node["url"], "a review's URL")?,
    })
}

fn thread(source: &str, node: &Value) -> Result<AuditThread, GhError> {
    let resolved_by = match &node["resolvedBy"] {
        Value::Null => None,
        who => Some(text(source, &who["login"], "a thread's resolver")?.to_owned()),
    };
    Ok(AuditThread {
        id: text(source, &node["id"], "a thread's ID")?.to_owned(),
        resolved: flag(source, &node["isResolved"], "a thread's resolution")?,
        outdated: flag(source, &node["isOutdated"], "a thread's outdated flag")?,
        resolved_by,
        comments: all(source, &node["comments"], "a thread's comments", comment)?,
    })
}

fn pull_request(source: &str, node: &Value) -> Result<ClosedPullRequest, GhError> {
    let number = node["number"]
        .as_u64()
        .filter(|n| *n > 0)
        .ok_or_else(|| GhError::invalid(source, "a pull request has no number"))?;
    let merged = match node["state"].as_str() {
        Some("MERGED") => true,
        Some("CLOSED") => false,
        _ => {
            return Err(GhError::invalid(
                source,
                format!("pull request #{number} is neither merged nor closed"),
            ));
        }
    };
    let merged_at = time(source, &node["mergedAt"], "a merge time")?;
    if merged != merged_at.is_some() {
        return Err(GhError::invalid(
            source,
            format!("pull request #{number}'s state and merge time disagree"),
        ));
    }
    let (author, _) = actor(source, &node["author"], "a pull request's author")?;
    Ok(ClosedPullRequest {
        number,
        merged,
        merged_at,
        closed_at: time(source, &node["closedAt"], "a close time")?,
        head: node["headRefOid"]
            .as_str()
            .filter(|head| is_sha(head))
            .ok_or_else(|| GhError::invalid(source, "a pull request has no head SHA"))?
            .to_owned(),
        author,
        reviews: all(source, &node["reviews"], "the reviews", review)?,
        threads: all(source, &node["reviewThreads"], "the threads", thread)?,
        comments: all(source, &node["comments"], "the comments", comment)?,
    })
}

/// Read one page of the audit query's response, live or recorded.
///
/// # Errors
/// Refuses a response that is not the shape the query asks for.
pub fn parse_closed_pull_request_page(
    source: &str,
    data: &Value,
) -> Result<ClosedPullRequestPage, GhError> {
    let connection = data
        .pointer("/data/repository/pullRequests")
        .filter(|connection| connection.is_object())
        .ok_or_else(|| GhError::invalid(source, "the repository's pull requests were not found"))?;
    let (pulls, last) = listed(source, connection, "the pull requests")?;
    let next = if last {
        None
    } else {
        Some(
            connection["pageInfo"]["endCursor"]
                .as_str()
                .filter(|cursor| !cursor.is_empty())
                .ok_or_else(|| GhError::invalid(source, "the pull requests have no next cursor"))?
                .to_owned(),
        )
    };
    Ok(ClosedPullRequestPage {
        pulls: pulls
            .iter()
            .map(|pull| pull_request(source, pull))
            .collect::<Result<_, _>>()?,
        next,
    })
}

/// Read one page of `repo`'s closed pull requests after `after`.
pub fn closed_pull_request_page(
    runner: &Runner,
    repo: &Repo,
    after: Option<&str>,
) -> Result<ClosedPullRequestPage, GhError> {
    let source = format!("gh api graphql (closed pull requests of {repo})");
    let source = source.as_str();
    let extra = after.map_or_else(Vec::new, |cursor| args(&["-f", &format!("after={cursor}")]));
    let data = read(runner, source, &query_args(QUERY, repo, &extra))?;
    parse_closed_pull_request_page(source, &data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_github_utc_times_are_times() {
        assert!(is_time("2026-11-01T12:00:00Z"));
        for text in [
            "2026-11-01T12:00:00+00:00",
            "2026-11-01 12:00:00Z",
            "",
            "2026-11-01T12:00:00.5Z",
        ] {
            assert!(!is_time(text), "{text}");
        }
    }

    #[test]
    fn a_merged_pull_request_without_a_merge_time_is_refused() {
        let page = serde_json::json!({"data": {"repository": {"pullRequests": {
            "pageInfo": {"hasNextPage": false, "endCursor": null},
            "nodes": [{"number": 1, "state": "MERGED", "mergedAt": null, "closedAt": null,
                "headRefOid": "1111111111111111111111111111111111111111", "author": null,
                "reviews": {"pageInfo": {"hasNextPage": false}, "nodes": []},
                "reviewThreads": {"pageInfo": {"hasNextPage": false}, "nodes": []},
                "comments": {"pageInfo": {"hasNextPage": false}, "nodes": []}}],
        }}}});
        assert!(parse_closed_pull_request_page("test", &page).is_err());
    }
}
