//! Task addresses and the current closing event, without reading issue bodies.

use issue_dag_core::{Actor, IssueRef, Repo};
use serde_json::Value;

use crate::gate::{actor, complete, is_sha, nodes, optional_text, query_args, read, text};
use crate::read::args;
use crate::{GhError, GhForge, LifecyclePull};

const SOURCE: &str = "GitHub lifecycle issue history";
const QUERY: &str = r"query TaskaliskLifecycleIssues($owner:String!, $name:String!, $after:String) {
  repository(owner:$owner,name:$name) {
    nameWithOwner defaultBranchRef { name target { oid } }
    issues(first:100,after:$after,orderBy:{field:CREATED_AT,direction:ASC}) {
      pageInfo { hasNextPage endCursor }
      nodes { number closedAt
        closedByPullRequestsReferences(first:100,includeClosedPrs:true){totalCount nodes{
          repository{nameWithOwner} number state mergedAt isDraft headRefName headRefOid
          author{login __typename} headRepository{nameWithOwner}
        }}
        timelineItems(last:1,itemTypes:[CLOSED_EVENT,REOPENED_EVENT]) {nodes { __typename
        ... on ClosedEvent { createdAt actor {login __typename} closer {__typename ... on Commit {oid}} }
      }}}
    }
  }
}";

/// One issue address and its most recent effective closure.
#[derive(Debug)]
pub struct LifecycleIssue {
    /// Canonical issue address.
    pub id: IssueRef,
    /// The time of the effective closure. Absent for reopened and open tasks.
    pub closed_at: Option<String>,
    /// The actor responsible for the effective closure.
    pub closed_by: Option<Actor>,
    /// Closing PR relationships, including work delivered in another repository.
    pub linked_pulls: Vec<LifecyclePull>,
    /// Exact revision for a close by a commit keyword.
    pub commit_closer: Option<String>,
}

/// One issue inventory page, including the authoritative default branch tip.
#[derive(Debug)]
pub struct LifecycleIssuePage {
    /// Complete observations for the issues listed on this page.
    pub issues: Vec<LifecycleIssue>,
    /// A successor cursor when the inventory continues.
    pub next: Option<String>,
    /// The authorized default branch name.
    pub default_branch: String,
    /// The revision observed at that branch.
    pub default_tip: String,
}

fn sha(value: &Value) -> Result<String, GhError> {
    value
        .as_str()
        .filter(|s| is_sha(s))
        .map(str::to_owned)
        .ok_or_else(|| GhError::invalid(SOURCE, "missing commit SHA"))
}

fn issue(home: &Repo, row: &Value) -> Result<LifecycleIssue, GhError> {
    let id = IssueRef::parse(&format!("{home}#{}", row["number"]))
        .ok_or_else(|| GhError::invalid(SOURCE, "invalid issue number"))?;
    let closed_at = optional_text(SOURCE, &row["closedAt"], "issue close time")?;
    let (closed_by, commit_closer) = if closed_at.is_some() {
        let events = nodes(SOURCE, &row["timelineItems"], "issue close events")?;
        let [event] = events else {
            return Err(GhError::invalid(
                SOURCE,
                "closed issue lacks its closing event",
            ));
        };
        if event["__typename"] != "ClosedEvent" {
            return Err(GhError::invalid(
                SOURCE,
                "latest lifecycle event on a closed issue is not its close",
            ));
        }
        let (login, bot) = actor(SOURCE, &event["actor"], "closing actor")?;
        let closer = &event["closer"];
        (
            login.map(|login| Actor {
                login,
                actor_type: if bot { "Bot" } else { "User" }.into(),
            }),
            (closer["__typename"] == "Commit")
                .then(|| sha(&closer["oid"]))
                .transpose()?,
        )
    } else {
        (None, None)
    };
    let mut linked_pulls = Vec::new();
    for pr in complete(
        SOURCE,
        &row["closedByPullRequestsReferences"],
        "closing pull requests",
    )? {
        if pr["state"] == "CLOSED" {
            continue;
        }
        let repo = pr["repository"]["nameWithOwner"]
            .as_str()
            .and_then(Repo::parse)
            .ok_or_else(|| GhError::invalid(SOURCE, "invalid closing PR repository"))?;
        linked_pulls.push(crate::lifecycle_history::parse_associated_pull(
            &repo,
            pr,
            vec![id.clone()],
        )?);
    }
    Ok(LifecycleIssue {
        id,
        closed_at,
        closed_by,
        linked_pulls,
        commit_closer,
    })
}

/// Parse one issue metadata page.
/// # Errors
/// An identity mismatch, invalid object or inconsistent close is an unreadable observation.
pub fn parse_lifecycle_issue_page(
    home: &Repo,
    data: &Value,
) -> Result<LifecycleIssuePage, GhError> {
    let root = &data["data"]["repository"];
    if root["nameWithOwner"]
        .as_str()
        .and_then(Repo::parse)
        .as_ref()
        != Some(home)
    {
        return Err(GhError::invalid(SOURCE, "repository identity mismatch"));
    }
    let conn = &root["issues"];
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
    Ok(LifecycleIssuePage {
        issues: nodes(SOURCE, conn, "issues")?
            .iter()
            .map(|row| issue(home, row))
            .collect::<Result<_, _>>()?,
        next,
        default_branch: text(
            SOURCE,
            &root["defaultBranchRef"]["name"],
            "default branch name",
        )?
        .into(),
        default_tip: sha(&root["defaultBranchRef"]["target"]["oid"])?,
    })
}

impl GhForge {
    /// Pin the default branch used for local comparisons in lifecycle planning.
    /// # Errors
    /// Refuses a repository identity mismatch and missing default ref.
    pub fn lifecycle_base(&self) -> Result<(String, String), GhError> {
        let query = "query TaskaliskLifecycleBase($owner:String!,$name:String!){repository(owner:$owner,name:$name){nameWithOwner defaultBranchRef{name target{oid}}}}";
        let data = read(&self.runner, SOURCE, &query_args(query, &self.home, &[]))?;
        let root = &data["data"]["repository"];
        if root["nameWithOwner"]
            .as_str()
            .and_then(Repo::parse)
            .as_ref()
            != Some(&self.home)
        {
            return Err(GhError::invalid(SOURCE, "repository identity mismatch"));
        }
        Ok((
            text(SOURCE, &root["defaultBranchRef"]["name"], "default branch")?.into(),
            sha(&root["defaultBranchRef"]["target"]["oid"])?,
        ))
    }

    /// Read issue addresses and closure metadata, without fetching bodies or comments.
    /// # Errors
    /// Reports failures to read or validate the page.
    pub fn lifecycle_issue_page(&self, after: Option<&str>) -> Result<LifecycleIssuePage, GhError> {
        let extra = after.map_or_else(Vec::new, |cursor| args(&["-f", &format!("after={cursor}")]));
        let response = read(&self.runner, SOURCE, &query_args(QUERY, &self.home, &extra))?;
        parse_lifecycle_issue_page(&self.home, &response)
    }
}
