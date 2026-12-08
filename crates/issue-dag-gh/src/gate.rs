//! The merge-gate read of one pull request (flyingrobots/taskalisk#256):
//! its head, state, mergeability, review requests, review threads,
//! comments and the checks of its head commit, in one GraphQL query, then
//! the checks its base branch requires.
//!
//! Every list is bounded and fails closed: a list GitHub says is longer
//! than the page read is a [`GhError`], never a shorter answer (threat model
//! C15). The checks must be those of the head the pull request reports.

use std::collections::BTreeSet;

use issue_dag_core::Repo;
use serde_json::Value;

use crate::error::GhError;
use crate::read::{args, graphql_errors, json, required_checks};
use crate::run::Runner;

/// The page size of each list the gate reads.
pub const GATE_PAGE: usize = 100;

const QUERY: &str = "query TaskaliskMergeGate($owner:String!,$name:String!,$number:Int!){repository(owner:$owner,name:$name){pullRequest(number:$number){number state isDraft isCrossRepository headRefOid baseRefName mergeable reviewRequests{totalCount} reviewThreads(first:100){totalCount nodes{isResolved}} comments(last:100){totalCount nodes{author{login __typename} body}} commits(last:1){nodes{commit{oid statusCheckRollup{contexts(first:100){totalCount nodes{__typename ... on CheckRun{name status conclusion checkSuite{app{databaseId}}} ... on StatusContext{context state}}}}}}}}}}";

const HEAD_QUERY: &str = "query TaskaliskMergeGateHead($owner:String!,$name:String!,$number:Int!){repository(owner:$owner,name:$name){pullRequest(number:$number){headRefOid}}}";

/// A pull request comment as the gate reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateComment {
    /// The author's login, `None` for a deleted account. A bot's login is
    /// written `name[bot]`, never the bare name a person could hold.
    pub author: Option<String>,
    /// Whether the author is a bot (a GitHub App or integration).
    pub bot: bool,
    /// The comment's body, as GitHub returned it.
    pub body: String,
}

/// What kind of report a check of the head is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckKind {
    /// A check run, published by an app.
    CheckRun,
    /// A commit status context.
    Status,
}

/// Where a check of the head stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckState {
    /// Completed with success, or neutral or skipped, which GitHub counts
    /// as passing a required check.
    Passed,
    /// Not completed yet: queued, in progress, waiting, pending or expected.
    Pending,
    /// Completed with any other conclusion, or a failed or errored status.
    Failed,
}

/// One check reported for the head commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadCheck {
    /// The check run's name or the status context.
    pub name: String,
    /// The app that published a check run, when GitHub names it.
    pub app: Option<u64>,
    /// A check run or a status context.
    pub kind: CheckKind,
    /// Where it stands.
    pub state: CheckState,
}

/// The merge-gate inputs of one pull request, as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRequestGate {
    /// The head commit SHA every other input belongs to.
    pub head: String,
    /// The base branch.
    pub base: String,
    /// `OPEN`, `CLOSED` or `MERGED`.
    pub state: String,
    /// Whether the pull request is a draft.
    pub draft: bool,
    /// Whether the head is in another repository, such as a fork.
    pub cross_repository: bool,
    /// `MERGEABLE`, `CONFLICTING` or `UNKNOWN`.
    pub mergeable: String,
    /// The open review requests.
    pub open_review_requests: u64,
    /// The review threads not resolved.
    pub unresolved_threads: u64,
    /// The comments, oldest first.
    pub comments: Vec<GateComment>,
    /// The checks of the head commit; empty when no run reported one.
    pub checks: Vec<HeadCheck>,
    /// The checks the base branch requires, each with the app that must
    /// publish it when one is named.
    pub required: BTreeSet<(String, Option<u64>)>,
}

fn gate_args(query: &str, repo: &Repo, number: u64) -> Vec<String> {
    args(&[
        "api",
        "graphql",
        "-f",
        &format!("query={query}"),
        "-f",
        &format!("owner={}", repo.owner()),
        "-f",
        &format!("name={}", repo.name()),
        "-F",
        &format!("number={number}"),
    ])
}

fn is_sha(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn pull_request<'v>(source: &str, data: &'v Value) -> Result<&'v Value, GhError> {
    if !graphql_errors(source, data)?.is_empty() {
        return Err(GhError::invalid(
            source,
            "the pull request query returned errors",
        ));
    }
    data.pointer("/data/repository/pullRequest")
        .filter(|pull| pull.is_object())
        .ok_or_else(|| GhError::invalid(source, "the pull request was not found"))
}

fn head_of(source: &str, pull: &Value) -> Result<String, GhError> {
    pull["headRefOid"]
        .as_str()
        .filter(|sha| is_sha(sha))
        .map(str::to_owned)
        .ok_or_else(|| GhError::invalid(source, "the pull request has no readable head SHA"))
}

/// The nodes of a connection, refused when GitHub counts more than it
/// returned.
fn complete<'v>(source: &str, connection: &'v Value, what: &str) -> Result<&'v [Value], GhError> {
    let nodes = connection["nodes"]
        .as_array()
        .ok_or_else(|| GhError::invalid(source, format!("{what} has no node list")))?;
    let total = connection["totalCount"]
        .as_u64()
        .ok_or_else(|| GhError::invalid(source, format!("{what} has no total count")))?;
    if u64::try_from(nodes.len()).ok() != Some(total) {
        return Err(GhError::invalid(
            source,
            format!(
                "{what} lists {} of {total}; the read is bounded at {GATE_PAGE}",
                nodes.len()
            ),
        ));
    }
    Ok(nodes)
}

fn text<'v>(source: &str, value: &'v Value, what: &str) -> Result<&'v str, GhError> {
    value
        .as_str()
        .ok_or_else(|| GhError::invalid(source, format!("{what} is not a string")))
}

fn comment(source: &str, node: &Value) -> Result<GateComment, GhError> {
    let body = text(source, &node["body"], "a comment body")?.to_owned();
    let (author, bot) = match &node["author"] {
        Value::Null => (None, false),
        author => {
            let login = text(source, &author["login"], "a comment author")?;
            let bot = text(source, &author["__typename"], "a comment author type")? == "Bot";
            let login = if bot && !login.ends_with("[bot]") {
                format!("{login}[bot]")
            } else {
                login.to_owned()
            };
            (Some(login), bot)
        }
    };
    Ok(GateComment { author, bot, body })
}

fn check(source: &str, node: &Value) -> Result<HeadCheck, GhError> {
    match node["__typename"].as_str() {
        Some("CheckRun") => {
            let name = text(source, &node["name"], "a check run name")?.to_owned();
            let state = match (node["status"].as_str(), node["conclusion"].as_str()) {
                (Some("COMPLETED"), Some("SUCCESS" | "NEUTRAL" | "SKIPPED")) => CheckState::Passed,
                (Some("COMPLETED"), Some(_)) => CheckState::Failed,
                (Some("COMPLETED"), None) => {
                    return Err(GhError::invalid(
                        source,
                        "a completed check run has no conclusion",
                    ));
                }
                (Some(_), _) => CheckState::Pending,
                (None, _) => return Err(GhError::invalid(source, "a check run has no status")),
            };
            let app = match &node["checkSuite"]["app"] {
                Value::Null => None,
                app => Some(app["databaseId"].as_u64().ok_or_else(|| {
                    GhError::invalid(source, "a check run's app has no database ID")
                })?),
            };
            Ok(HeadCheck {
                name,
                app,
                kind: CheckKind::CheckRun,
                state,
            })
        }
        Some("StatusContext") => {
            let name = text(source, &node["context"], "a status context")?.to_owned();
            let state = match node["state"].as_str() {
                Some("SUCCESS") => CheckState::Passed,
                Some("PENDING" | "EXPECTED") => CheckState::Pending,
                Some("FAILURE" | "ERROR") => CheckState::Failed,
                _ => {
                    return Err(GhError::invalid(
                        source,
                        "a status context has an unknown state",
                    ));
                }
            };
            Ok(HeadCheck {
                name,
                app: None,
                kind: CheckKind::Status,
                state,
            })
        }
        _ => Err(GhError::invalid(
            source,
            "a check of the head is of an unknown kind",
        )),
    }
}

/// Read the merge-gate inputs of pull request `number` of `repo`.
pub fn pull_request_gate(
    runner: &Runner,
    repo: &Repo,
    number: u64,
) -> Result<PullRequestGate, GhError> {
    let source = format!("gh api graphql (merge gate of {repo}#{number})");
    let source = source.as_str();
    let data = json(
        source,
        &runner.run_strict(source, &gate_args(QUERY, repo, number))?,
    )?;
    let pull = pull_request(source, &data)?;
    let head = head_of(source, pull)?;
    let word = |key: &str, allowed: &[&str]| {
        pull[key]
            .as_str()
            .filter(|value| allowed.contains(value))
            .map(str::to_owned)
            .ok_or_else(|| GhError::invalid(source, format!("{key} is not one GitHub defines")))
    };
    let flag = |key: &str| {
        pull[key]
            .as_bool()
            .ok_or_else(|| GhError::invalid(source, format!("{key} is not a boolean")))
    };
    let threads = complete(source, &pull["reviewThreads"], "the review threads")?;
    let mut unresolved = 0;
    for thread in threads {
        match thread["isResolved"].as_bool() {
            Some(true) => {}
            Some(false) => unresolved += 1,
            None => {
                return Err(GhError::invalid(
                    source,
                    "a review thread has no resolution",
                ));
            }
        }
    }
    let comments = complete(source, &pull["comments"], "the comments")?
        .iter()
        .map(|node| comment(source, node))
        .collect::<Result<Vec<_>, _>>()?;
    let commits = pull["commits"]["nodes"]
        .as_array()
        .filter(|nodes| nodes.len() == 1)
        .ok_or_else(|| GhError::invalid(source, "the head commit was not returned"))?;
    let commit = &commits[0]["commit"];
    if commit["oid"].as_str() != Some(head.as_str()) {
        return Err(GhError::invalid(
            source,
            "the checks read belong to another commit than the head",
        ));
    }
    let checks = match &commit["statusCheckRollup"] {
        Value::Null => Vec::new(),
        rollup => complete(source, &rollup["contexts"], "the checks of the head")?
            .iter()
            .map(|node| check(source, node))
            .collect::<Result<Vec<_>, _>>()?,
    };
    let base = text(source, &pull["baseRefName"], "the base branch")?.to_owned();
    let required = required_checks(runner, repo, &base)?;
    Ok(PullRequestGate {
        head,
        state: word("state", &["OPEN", "CLOSED", "MERGED"])?,
        draft: flag("isDraft")?,
        cross_repository: flag("isCrossRepository")?,
        mergeable: word("mergeable", &["MERGEABLE", "CONFLICTING", "UNKNOWN"])?,
        open_review_requests: pull["reviewRequests"]["totalCount"]
            .as_u64()
            .ok_or_else(|| GhError::invalid(source, "the review requests have no count"))?,
        unresolved_threads: unresolved,
        comments,
        checks,
        required,
        base,
    })
}

/// Read the current head SHA of pull request `number` of `repo` alone.
pub fn pull_request_head(runner: &Runner, repo: &Repo, number: u64) -> Result<String, GhError> {
    let source = format!("gh api graphql (head of {repo}#{number})");
    let source = source.as_str();
    let data = json(
        source,
        &runner.run_strict(source, &gate_args(HEAD_QUERY, repo, number))?,
    )?;
    head_of(source, pull_request(source, &data)?)
}
