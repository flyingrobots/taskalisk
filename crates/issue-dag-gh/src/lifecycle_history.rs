//! Historical and current PR associations for the lifecycle audit.

use issue_dag_core::{Actor, IssueRef, Observed, PullRequest, Repo};
use serde_json::Value;

use crate::gate::{actor, complete, is_sha, nodes, optional_text, query_args, read, text};
use crate::read::args;
use crate::{GhError, GhForge};

const SOURCE: &str = "GitHub lifecycle pull request history";
const QUERY: &str = r"query TaskaliskLifecyclePulls($owner:String!, $name:String!, $after:String) {
  repository(owner:$owner, name:$name) {
    nameWithOwner
    pullRequests(first:50, states:[OPEN,MERGED], after:$after, orderBy:{field:CREATED_AT,direction:ASC}) {
      pageInfo { hasNextPage endCursor }
      nodes { number state mergedAt isDraft headRefName headRefOid
        author { login __typename } headRepository { nameWithOwner }
        closingIssuesReferences(first:100) { totalCount nodes { number repository { nameWithOwner } } }
      }
    }
  }
}";

/// A PR and the exact revision retained for worktree and branch observations.
#[derive(Debug)]
pub struct LifecyclePull {
    /// Canonical repository, author, draft state and closing relationships.
    pub pull: PullRequest,
    /// Merge time for merged PRs; absent for open PRs.
    pub merged_at: Option<String>,
    /// The name of the PR's head branch.
    pub head_ref: String,
    /// Its exact tip.
    pub head_oid: String,
}

/// One page in creation order.
#[derive(Debug)]
pub struct LifecyclePullPage {
    /// Open and merged PRs with explicit closing relationships.
    pub pulls: Vec<LifecyclePull>,
    /// Cursor to pass for another page, if one is required.
    pub next: Option<String>,
}

fn repository(value: &Value) -> Result<Repo, GhError> {
    value["nameWithOwner"]
        .as_str()
        .and_then(Repo::parse)
        .ok_or_else(|| GhError::invalid(SOURCE, "expected a qualified repository name"))
}

fn parse_pull(home: &Repo, row: &Value) -> Result<LifecyclePull, GhError> {
    let closes = complete(
        SOURCE,
        &row["closingIssuesReferences"],
        "closing references",
    )?
    .iter()
    .map(|node| {
        let repo = repository(&node["repository"])?;
        IssueRef::parse(&format!("{repo}#{}", node["number"]))
            .ok_or_else(|| GhError::invalid(SOURCE, "invalid closing reference"))
    })
    .collect::<Result<_, _>>()?;
    parse_associated_pull(home, row, closes)
}

pub fn parse_associated_pull(
    home: &Repo,
    row: &Value,
    closes: Vec<IssueRef>,
) -> Result<LifecyclePull, GhError> {
    let number = row["number"]
        .as_u64()
        .filter(|n| *n > 0)
        .ok_or_else(|| GhError::invalid(SOURCE, "expected a positive PR number"))?;
    let merged_at = optional_text(SOURCE, &row["mergedAt"], "merge time")?;
    if !matches!(
        (row["state"].as_str(), &merged_at),
        (Some("MERGED"), Some(_)) | (Some("OPEN"), None)
    ) {
        return Err(GhError::invalid(SOURCE, "PR state and merge time disagree"));
    }
    let (login, bot) = actor(SOURCE, &row["author"], "PR author")?;
    let head_repository = (!row["headRepository"].is_null())
        .then(|| repository(&row["headRepository"]))
        .transpose()?;
    let draft = row["isDraft"]
        .as_bool()
        .ok_or_else(|| GhError::invalid(SOURCE, "expected a draft flag"))?;
    let head_oid = text(SOURCE, &row["headRefOid"], "PR head SHA")?;
    if !is_sha(head_oid) {
        return Err(GhError::invalid(SOURCE, "invalid PR head SHA"));
    }
    Ok(LifecyclePull {
        pull: PullRequest {
            number,
            repository: home.clone(),
            cross_repository: head_repository.as_ref().map(|r| r != home),
            head_repository,
            draft: Observed::Value(draft),
            closes,
            author: login.map(|login| Actor {
                login,
                actor_type: if bot { "Bot" } else { "User" }.into(),
            }),
        },
        merged_at,
        head_ref: text(SOURCE, &row["headRefName"], "PR head branch")?.into(),
        head_oid: head_oid.into(),
    })
}

/// Parse and validate a live or recorded GraphQL response.
/// # Errors
/// Returns an error when repository identity or completeness is uncertain.
pub fn parse_lifecycle_pull_page(home: &Repo, data: &Value) -> Result<LifecyclePullPage, GhError> {
    let root = &data["data"]["repository"];
    if repository(root)? != *home {
        return Err(GhError::invalid(SOURCE, "repository identity mismatch"));
    }
    let conn = &root["pullRequests"];
    let next = match conn["pageInfo"]["hasNextPage"].as_bool() {
        Some(false) => None,
        Some(true) => Some(
            conn["pageInfo"]["endCursor"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| GhError::invalid(SOURCE, "missing next cursor"))?
                .to_owned(),
        ),
        None => return Err(GhError::invalid(SOURCE, "missing pagination status")),
    };
    Ok(LifecyclePullPage {
        pulls: nodes(SOURCE, conn, "pull requests")?
            .iter()
            .map(|row| parse_pull(home, row))
            .collect::<Result<_, _>>()?,
        next,
    })
}

impl GhForge {
    /// Read one page of PR associations without changing GitHub.
    /// # Errors
    /// Reports failures to read or validate the page.
    pub fn lifecycle_pull_page(&self, after: Option<&str>) -> Result<LifecyclePullPage, GhError> {
        let extra = after.map_or_else(Vec::new, |cursor| args(&["-f", &format!("after={cursor}")]));
        let response = read(&self.runner, SOURCE, &query_args(QUERY, &self.home, &extra))?;
        parse_lifecycle_pull_page(&self.home, &response)
    }
}
