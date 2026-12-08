//! Each read: the `gh` invocation and the reading of its answer. A wrong
//! shape is an error, never a default.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::num::NonZeroU64;

use issue_dag_core::{
    Actor, Body, CodeownersFile, Issue, IssueRef, IssueState, Observed, PullRequest, Repo,
};
use serde_json::{Map, Value};

use crate::error::GhError;
use crate::run::{Refusal, Runner};
use crate::{Limits, RepositoryIdentity};

/// The body and the actor of every body edit, the first edit being the
/// creation, in one query, so the editors are those of the body read. The
/// Python compiler's `EDIT_HISTORY_QUERY`, byte for byte.
pub const EDIT_HISTORY_QUERY: &str = "query($owner:String!,$name:String!,$number:Int!,$after:String){repository(owner:$owner,name:$name){issue(number:$number){body userContentEdits(first:100,after:$after){pageInfo{hasNextPage endCursor} nodes{editor{login __typename}}}}}}";

/// Where CODEOWNERS is looked for, in order (bundle rule OB11).
pub const CODEOWNERS_PATHS: [&str; 3] = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"];

/// The fields `gh pr list` is asked for.
const PULL_REQUEST_FIELDS: &str =
    "number,isDraft,closingIssuesReferences,author,isCrossRepository,url";

pub fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

pub fn json(source: &str, bytes: &[u8]) -> Result<Value, GhError> {
    serde_json::from_slice(bytes)
        .map_err(|error| GhError::invalid(source, format!("unparseable JSON output: {error}")))
}

fn object<'v>(
    source: &str,
    value: &'v Value,
    what: &str,
) -> Result<&'v Map<String, Value>, GhError> {
    value
        .as_object()
        .ok_or_else(|| GhError::invalid(source, format!("expected {what} to be a JSON object")))
}

/// A member that is absent or null is `None`; any other non-string is an
/// error.
fn optional_text(
    source: &str,
    item: &Map<String, Value>,
    key: &str,
) -> Result<Option<String>, GhError> {
    match item.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(GhError::invalid(source, format!("{key} is not a string"))),
    }
}

fn text(source: &str, item: &Map<String, Value>, key: &str) -> Result<String, GhError> {
    optional_text(source, item, key)?
        .ok_or_else(|| GhError::invalid(source, format!("{key} is missing")))
}

fn reference(source: &str, repo: &Repo, item: &Map<String, Value>) -> Result<IssueRef, GhError> {
    let number = item
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(|| GhError::invalid(source, "an item has no integer number"))?;
    IssueRef::parse(&format!("{repo}#{number}"))
        .ok_or_else(|| GhError::invalid(source, format!("{repo}#{number} is not a reference")))
}

pub fn repository_identity(
    runner: &Runner,
    repo: &Repo,
) -> Result<Option<RepositoryIdentity>, GhError> {
    let source = "GitHub repository metadata";
    let valid_path =
        |repo: &Repo| !matches!(repo.owner(), "." | "..") && !matches!(repo.name(), "." | "..");
    if !valid_path(repo) {
        return Err(GhError::invalid(
            source,
            "repository address contains a dot segment",
        ));
    }
    let path = format!("repos/{repo}");
    let out = match runner.run(source, &args(&["api", &path])) {
        Ok(out) => out,
        Err(Refusal::NotFound) => return Ok(None),
        Err(Refusal::Failed(error)) => return Err(error),
    };
    let value = json(source, &out)?;
    let canonical = value["full_name"]
        .as_str()
        .and_then(Repo::parse)
        .filter(valid_path)
        .ok_or_else(|| GhError::invalid(source, "missing or invalid canonical repository name"))?;
    let id = value["id"]
        .as_u64()
        .and_then(NonZeroU64::new)
        .ok_or_else(|| GhError::invalid(source, "missing or invalid numeric repository ID"))?;
    Ok(Some(RepositoryIdentity { canonical, id }))
}

/// What a REST issue object carries only to be shown: its title and its
/// web URL, each `None` when absent or not a string. Never an input to a
/// plan, so a wrong shape here is not an error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Label {
    /// `title`.
    pub title: Option<String>,
    /// `html_url`.
    pub url: Option<String>,
}

fn label(item: &Map<String, Value>) -> Label {
    let shown = |key: &str| item.get(key).and_then(Value::as_str).map(str::to_owned);
    Label {
        title: shown("title"),
        url: shown("html_url"),
    }
}

/// The repository `gh` resolves from its working directory
/// (`gh repo view --json nameWithOwner`), as the Python compiler finds the
/// home repository of `--repo`.
pub fn repository(runner: &Runner) -> Result<Repo, GhError> {
    let source = "gh repo view";
    let out = runner.run_strict(
        source,
        &args(&[
            "repo",
            "view",
            "--json",
            "nameWithOwner",
            "--jq",
            ".nameWithOwner",
        ]),
    )?;
    let text = String::from_utf8_lossy(&out);
    // The server's text is left out of the reason.
    Repo::parse(text.trim())
        .ok_or_else(|| GhError::invalid(source, "the answer is not a repository owner/name"))
}

/// Read a stable main tip with successful observed and required checks.
pub fn green_main(runner: &Runner, repo: &Repo) -> Result<Option<String>, GhError> {
    let head = main_head(runner, repo)?;
    let path = format!("repos/{repo}/commits/{head}/check-runs?per_page=100&filter=latest");
    let source = format!("gh api {path}");
    let bytes = runner.run_strict(&source, &args(&["api", "--paginate", "--slurp", &path]))?;
    let response = json(&source, &bytes)?;
    let pages = response
        .as_array()
        .filter(|pages| !pages.is_empty())
        .ok_or_else(|| GhError::invalid(&source, "expected paginated commit checks"))?;
    let mut total = None;
    let mut seen = BTreeSet::new();
    let mut successful = BTreeSet::new();
    let mut green = true;
    for page in pages {
        let count = page
            .get("total_count")
            .and_then(Value::as_u64)
            .ok_or_else(|| GhError::invalid(&source, "check-run page has no total count"))?;
        if total
            .replace(count)
            .is_some_and(|previous| previous != count)
        {
            return Err(GhError::invalid(
                &source,
                "check-run total changed during pagination",
            ));
        }
        let checks = page
            .get("check_runs")
            .and_then(Value::as_array)
            .ok_or_else(|| GhError::invalid(&source, "check-run page has no array"));
        for check in checks? {
            let id = check
                .get("id")
                .and_then(Value::as_u64)
                .filter(|id| *id > 0)
                .ok_or_else(|| GhError::invalid(&source, "invalid check-run identity"))?;
            if !seen.insert(id) || check["head_sha"] != head {
                return Err(GhError::invalid(
                    &source,
                    "a duplicate or mismatched check run was returned",
                ));
            }
            let passed = check["status"] == "completed" && check["conclusion"] == "success";
            green &= passed;
            if passed {
                let name = check["name"]
                    .as_str()
                    .filter(|name| !name.is_empty())
                    .ok_or_else(|| GhError::invalid(&source, "check run has no context name"))?;
                record_success(&mut successful, name, check["app"]["id"].as_u64());
            }
        }
    }
    if u64::try_from(seen.len()).ok() != total {
        return Err(GhError::invalid(&source, "incomplete check-run inventory"));
    }
    if !green || seen.is_empty() || !green_commit_status(runner, repo, &head, &mut successful)? {
        return Ok(None);
    }
    let required = required_checks(runner, repo, "main")?;
    Ok((required.is_subset(&successful) && main_head(runner, repo)? == head).then_some(head))
}

pub type CheckContext = (String, Option<u64>);

fn record_success(checks: &mut BTreeSet<CheckContext>, name: &str, app: Option<u64>) {
    checks.insert((name.to_owned(), None));
    if let Some(app) = app {
        checks.insert((name.to_owned(), Some(app)));
    }
}

/// Whether a branch name can be put in a request path unescaped.
fn is_plain_branch(branch: &str) -> bool {
    !branch.is_empty()
        && !branch.starts_with('/')
        && !branch.contains("..")
        && branch
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'))
}

/// The checks `branch` of `repo` requires: its active rulesets' required
/// status checks and its classic branch protection's, each with the app
/// that must publish it when one is named.
pub fn required_checks(
    runner: &Runner,
    repo: &Repo,
    branch: &str,
) -> Result<BTreeSet<CheckContext>, GhError> {
    let mut required = BTreeSet::new();
    let path = format!("repos/{repo}/rules/branches/{branch}?per_page=100");
    let source = format!("gh api {path}");
    if !is_plain_branch(branch) {
        return Err(GhError::invalid(
            &source,
            "the branch name is not put in a request path",
        ));
    }
    let bytes = runner.run_strict(&source, &args(&["api", "--paginate", "--slurp", &path]))?;
    let data = json(&source, &bytes)?;
    let pages = data
        .as_array()
        .filter(|pages| !pages.is_empty())
        .ok_or_else(|| GhError::invalid(&source, "expected active branch rule pages"))?;
    for page in pages {
        let rules = page
            .as_array()
            .ok_or_else(|| GhError::invalid(&source, "branch rule page has no array"))?;
        for rule in rules {
            match rule["type"].as_str() {
                Some("required_status_checks") => {
                    insert_required_checks(
                        &mut required,
                        &source,
                        &rule["parameters"]["required_status_checks"],
                        PublisherSource::Ruleset,
                    )?;
                }
                Some("workflows") => {
                    return Err(GhError::invalid(
                        &source,
                        "required workflow qualification is unavailable",
                    ));
                }
                Some(_) => (),
                None => return Err(GhError::invalid(&source, "branch rule has no type")),
            }
        }
    }

    required.extend(classic_checks(runner, repo, branch)?);
    Ok(required)
}

fn classic_checks(
    runner: &Runner,
    repo: &Repo,
    branch: &str,
) -> Result<BTreeSet<CheckContext>, GhError> {
    const QUERY: &str = "query TaskaliskMainProtection($owner:String!,$name:String!,$qualified:String!){repository(owner:$owner,name:$name){ref(qualifiedName:$qualified){branchProtectionRule{requiresStatusChecks requiredStatusCheckContexts requiredStatusChecks{context app{databaseId}}}}}}";
    let source = format!("gh api graphql ({branch} branch protection)");
    let source = source.as_str();
    let response = runner.run_strict(
        source,
        &args(&[
            "api",
            "graphql",
            "-f",
            &format!("query={QUERY}"),
            "-f",
            &format!("owner={}", repo.owner()),
            "-f",
            &format!("name={}", repo.name()),
            "-f",
            &format!("qualified=refs/heads/{branch}"),
        ]),
    )?;
    let data = json(source, &response)?;
    if !graphql_errors(source, &data)?.is_empty() {
        return Err(GhError::invalid(
            source,
            "branch protection query returned errors",
        ));
    }
    let rule = data
        .pointer("/data/repository/ref/branchProtectionRule")
        .ok_or_else(|| GhError::invalid(source, "branch protection is unavailable"))?;
    match rule["requiresStatusChecks"].as_bool() {
        Some(false) => Ok(BTreeSet::new()),
        // GraphQL answers null both for no rule and for a rule the token
        // cannot administer, so the branch itself says which (C15).
        None if rule.is_null() => branch_checks(runner, repo, branch),
        Some(true) => {
            let mut classic = BTreeSet::new();
            insert_required_checks(
                &mut classic,
                source,
                &rule["requiredStatusChecks"],
                PublisherSource::Classic,
            )?;
            let contexts = rule["requiredStatusCheckContexts"]
                .as_array()
                .ok_or_else(|| GhError::invalid(source, "branch protection has no context list"))?;
            for name in contexts {
                let name = name
                    .as_str()
                    .filter(|name| !name.is_empty())
                    .ok_or_else(|| {
                        GhError::invalid(source, "required check has no context name")
                    })?;
                if !classic.iter().any(|(context, _)| context == name) {
                    classic.insert((name.to_owned(), None));
                }
            }
            Ok(classic)
        }
        None => Err(GhError::invalid(source, "branch protection is unavailable")),
    }
}

/// The checks the classic protection of `branch` requires, as the REST
/// branch read shows them to a token that cannot administer the
/// repository: none unless `protection.enabled`. `protected` alone is no
/// answer, since a ruleset also makes a branch protected.
fn branch_checks(
    runner: &Runner,
    repo: &Repo,
    branch: &str,
) -> Result<BTreeSet<CheckContext>, GhError> {
    let path = format!("repos/{repo}/branches/{branch}");
    let source = format!("gh api {path}");
    let source = source.as_str();
    let data = json(source, &runner.run_strict(source, &args(&["api", &path]))?)?;
    let protection = &data["protection"];
    match protection["enabled"].as_bool() {
        Some(false) => return Ok(BTreeSet::new()),
        Some(true) => {}
        None => {
            return Err(GhError::invalid(
                source,
                "the branch does not say whether its protection is enabled",
            ));
        }
    }
    let status = &protection["required_status_checks"];
    match status["enforcement_level"].as_str() {
        Some("off") => return Ok(BTreeSet::new()),
        Some(_) => {}
        None => {
            return Err(GhError::invalid(
                source,
                "the branch protection has no required status checks",
            ));
        }
    }
    let mut classic = BTreeSet::new();
    let checks = status["checks"]
        .as_array()
        .ok_or_else(|| GhError::invalid(source, "expected a list of required checks"))?;
    for check in checks {
        let context = check["context"]
            .as_str()
            .filter(|context| !context.is_empty())
            .ok_or_else(|| GhError::invalid(source, "required check has no context name"))?;
        let app =
            match &check["app_id"] {
                Value::Null => None,
                id => Some(id.as_u64().filter(|id| *id > 0).ok_or_else(|| {
                    GhError::invalid(source, "required check publisher is invalid")
                })?),
            };
        classic.insert((context.to_owned(), app));
    }
    let contexts = status["contexts"]
        .as_array()
        .ok_or_else(|| GhError::invalid(source, "branch protection has no context list"))?;
    for name in contexts {
        let name = name
            .as_str()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| GhError::invalid(source, "required check has no context name"))?;
        if !classic.iter().any(|(context, _)| context == name) {
            classic.insert((name.to_owned(), None));
        }
    }
    Ok(classic)
}

#[derive(Clone, Copy)]
enum PublisherSource {
    Ruleset,
    Classic,
}

fn insert_required_checks(
    required: &mut BTreeSet<CheckContext>,
    source: &str,
    checks: &Value,
    publisher: PublisherSource,
) -> Result<(), GhError> {
    let checks = checks
        .as_array()
        .ok_or_else(|| GhError::invalid(source, "expected a list of required checks"))?;
    for check in checks {
        let context = check["context"]
            .as_str()
            .filter(|context| !context.is_empty())
            .ok_or_else(|| GhError::invalid(source, "required check has no context name"))?;
        let publisher_id = match publisher {
            PublisherSource::Ruleset => check.get("integration_id").filter(|id| !id.is_null()),
            PublisherSource::Classic => match check.get("app") {
                Some(Value::Null) => None,
                Some(app) if app.is_object() => Some(&app["databaseId"]),
                _ => {
                    return Err(GhError::invalid(
                        source,
                        "required check publisher is unavailable",
                    ));
                }
            },
        };
        let app = publisher_id
            .map(|id| {
                id.as_u64()
                    .filter(|id| *id > 0)
                    .ok_or_else(|| GhError::invalid(source, "required check publisher is invalid"))
            })
            .transpose()?;
        required.insert((context.to_owned(), app));
    }
    Ok(())
}

fn green_commit_status(
    runner: &Runner,
    repo: &Repo,
    head: &str,
    successful: &mut BTreeSet<CheckContext>,
) -> Result<bool, GhError> {
    let path = format!("repos/{repo}/commits/{head}/status?per_page=100");
    let source = format!("gh api {path}");
    let bytes = runner.run_strict(&source, &args(&["api", "--paginate", "--slurp", &path]))?;
    let response = json(&source, &bytes)?;
    let pages = response
        .as_array()
        .filter(|pages| !pages.is_empty())
        .ok_or_else(|| GhError::invalid(&source, "expected paginated commit statuses"))?;
    let mut total = None;
    let mut contexts = BTreeSet::new();
    let mut green = true;
    for page in pages {
        let count = page["total_count"]
            .as_u64()
            .ok_or_else(|| GhError::invalid(&source, "commit status page has no total count"))?;
        if page["sha"] != head
            || total
                .replace(count)
                .is_some_and(|previous| previous != count)
        {
            return Err(GhError::invalid(&source, "mismatched commit status page"));
        }
        let statuses = page["statuses"]
            .as_array()
            .ok_or_else(|| GhError::invalid(&source, "commit status page has no status list"))?;
        match (count, statuses.is_empty(), page["state"].as_str()) {
            (0, true, Some("pending")) | (1.., false, Some("success")) => (),
            (1.., false, Some("pending" | "failure" | "error")) => green = false,
            _ => {
                return Err(GhError::invalid(
                    &source,
                    "inconsistent combined commit status",
                ));
            }
        }
        for status in statuses {
            let name = status["context"]
                .as_str()
                .filter(|name| !name.is_empty())
                .ok_or_else(|| GhError::invalid(&source, "commit status has no context name"))?;
            if !contexts.insert(name.to_ascii_lowercase()) {
                return Err(GhError::invalid(&source, "duplicate commit status context"));
            }
            match status["state"].as_str() {
                Some("success") => record_success(successful, name, None),
                Some("pending" | "failure" | "error") => green = false,
                _ => return Err(GhError::invalid(&source, "commit status has unknown state")),
            }
        }
    }
    if u64::try_from(contexts.len()).ok() != total {
        return Err(GhError::invalid(
            &source,
            "incomplete commit status inventory",
        ));
    }
    Ok(green)
}

fn main_head(runner: &Runner, repo: &Repo) -> Result<String, GhError> {
    let path = format!("repos/{repo}/branches/main");
    let source = format!("gh api {path}");
    let bytes = runner.run_strict(&source, &args(&["api", &path]))?;
    let value = json(&source, &bytes)?;
    value
        .pointer("/commit/sha")
        .and_then(Value::as_str)
        .filter(|sha| {
            sha.len() == 40
                && sha
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .map(str::to_owned)
        .ok_or_else(|| GhError::invalid(&source, "main has no readable commit SHA"))
}

/// The open issues of `home` that are not pull requests (bundle rule OB6),
/// each with the issue its listed object reads to, as the Python compiler
/// fills a seed from the listing: a listed issue needs no query of its own
/// (threat model C15).
pub fn home_open_issues(
    runner: &Runner,
    home: &Repo,
    limits: Limits,
) -> Result<Vec<(IssueRef, Issue, Label)>, GhError> {
    let path = format!(
        "repos/{}/{}/issues?state=open&per_page=100",
        home.owner(),
        home.name()
    );
    let source = format!("gh api {path}");
    let out = runner.run_strict(&source, &args(&["api", "--paginate", &path]))?;
    // `--paginate` writes one JSON array per page, one after another.
    let mut pages = 0;
    let mut issues = Vec::new();
    let mut seen = BTreeSet::new();
    for page in serde_json::Deserializer::from_slice(&out).into_iter::<Value>() {
        let page =
            page.map_err(|error| GhError::invalid(&source, format!("unparseable JSON: {error}")))?;
        let items = page
            .as_array()
            .ok_or_else(|| GhError::invalid(&source, "expected a JSON array page"))?;
        pages += 1;
        for item in items {
            let item = object(&source, item, "an issue")?;
            if item.get("pull_request").is_some_and(|pr| !pr.is_null()) {
                continue;
            }
            let listed = reference(&source, home, item)?;
            // Pages shifted under a concurrent change: an issue seen twice
            // means another may have been missed (bundle rule OB6).
            if !seen.insert(listed.clone()) {
                return Err(GhError::invalid(
                    &source,
                    format!("{listed} was listed twice; the pages shifted while they were read"),
                ));
            }
            let issue = rest_issue(&source, item)?;
            issues.push((listed, issue, label(item)));
        }
    }
    if pages == 0 {
        return Err(GhError::invalid(&source, "no page was returned"));
    }
    if issues.len() >= limits.issues {
        return Err(GhError::ListLimitReached {
            source,
            limit: limits.issues,
        });
    }
    Ok(issues)
}

/// The open pull requests of `home` (bundle rule OB7), each with its URL
/// when `gh` gave one as text: shown only, never observed, so it is not
/// part of [`PullRequest`] or of a bundle.
pub fn open_pull_requests(
    runner: &Runner,
    home: &Repo,
    limits: Limits,
) -> Result<Vec<(PullRequest, Option<String>)>, GhError> {
    let (source, items) = pull_inventory(runner, home, limits, PULL_REQUEST_FIELDS)?;
    parse_pull_inventory(home, &source, &items, |_, _, _| Ok(()))
}

pub fn bound_open_pull_requests(
    runner: &Runner,
    home: &Repo,
    limits: Limits,
    id: NonZeroU64,
    recheck: impl FnOnce() -> Result<(), GhError>,
) -> Result<Vec<(PullRequest, Option<String>)>, GhError> {
    let fields = format!("{PULL_REQUEST_FIELDS},id");
    let (source, items) = pull_inventory(runner, home, limits, &fields)?;
    recheck()?;
    parse_pull_inventory(home, &source, &items, |row, pull, url| {
        if !pull.closes.is_empty() {
            // The web URL is useful display data only. Verify the REST
            // response belongs to this exact list row and repository.
            if url.is_none_or(|url| pull_url_repository(url, pull.number).as_ref() != Some(home)) {
                return Err(GhError::invalid(
                    &source,
                    "pull request has an invalid home URL",
                ));
            }
            verify_pull_repositories(runner, home, id, row, pull)?;
        }
        Ok(())
    })
}

fn pull_inventory(
    runner: &Runner,
    home: &Repo,
    limits: Limits,
    fields: &str,
) -> Result<(String, Vec<Value>), GhError> {
    let source = format!("gh pr list --repo {home}");
    let limit = limits.pull_requests.to_string();
    let out = runner.run_strict(
        &source,
        &args(&[
            "pr",
            "list",
            "--repo",
            &home.to_string(),
            "--state",
            "open",
            "--limit",
            &limit,
            "--json",
            fields,
        ]),
    )?;
    let list = json(&source, &out)?;
    let Value::Array(items) = list else {
        return Err(GhError::invalid(&source, "expected a JSON array"));
    };
    if items.len() >= limits.pull_requests {
        return Err(GhError::ListLimitReached {
            source,
            limit: limits.pull_requests,
        });
    }
    Ok((source, items))
}

fn parse_pull_inventory(
    home: &Repo,
    source: &str,
    items: &[Value],
    verify: impl Fn(&Map<String, Value>, &mut PullRequest, Option<&str>) -> Result<(), GhError>,
) -> Result<Vec<(PullRequest, Option<String>)>, GhError> {
    let mut seen = BTreeSet::new();
    items
        .iter()
        .map(|item| {
            let item = object(source, item, "a pull request")?;
            let mut pull = pull_request(source, home, item)?;
            if !seen.insert(pull.number) {
                return Err(GhError::invalid(
                    source,
                    format!("pull request {} was listed twice", pull.number),
                ));
            }
            let url = item.get("url").and_then(Value::as_str);
            verify(item, &mut pull, url)?;
            Ok((pull, url.map(str::to_owned)))
        })
        .collect()
}

fn pull_url_repository(url: &str, number: u64) -> Option<Repo> {
    let path = url.strip_prefix("https://github.com/")?;
    let (repository, suffix) = path.rsplit_once("/pull/")?;
    (suffix == number.to_string())
        .then(|| Repo::parse(repository))
        .flatten()
}

fn verified_pr_repository(value: &Value) -> Option<(Repo, NonZeroU64)> {
    let name = Repo::parse(value["full_name"].as_str()?)?;
    let id = NonZeroU64::new(value["id"].as_u64()?)?;
    Some((name, id))
}

fn verify_pull_repositories(
    runner: &Runner,
    home: &Repo,
    home_id: NonZeroU64,
    row: &Map<String, Value>,
    pull: &mut PullRequest,
) -> Result<(), GhError> {
    let path = format!("repos/{home}/pulls/{}", pull.number);
    let source = "GitHub linked pull request identity";
    let node_id = text(source, row, "id")?;
    let response = runner.run_strict(source, &args(&["api", &path]))?;
    let detail = json(source, &response)?;
    if node_id.is_empty()
        || detail["node_id"].as_str() != Some(&node_id)
        || verified_pr_repository(&detail["base"]["repo"]) != Some((home.clone(), home_id))
    {
        return Err(GhError::invalid(
            source,
            "the pull request or its base identity changed",
        ));
    }
    let (head, id) = verified_pr_repository(&detail["head"]["repo"]).ok_or_else(|| {
        GhError::invalid(
            source,
            "linked pull request has no verified head repository",
        )
    })?;
    let cross = &head != home || id != home_id;
    if pull.cross_repository.is_some_and(|listed| listed != cross) {
        return Err(GhError::invalid(
            source,
            "the pull request head contradicts the inventory",
        ));
    }
    // Keep an unknown inventory flag unknown. Admission treats that PR as
    // untrusted even when its current head identity was observed.
    pull.head_repository = Some(head);
    Ok(())
}

fn pull_request(
    source: &str,
    home: &Repo,
    item: &Map<String, Value>,
) -> Result<PullRequest, GhError> {
    let number = item
        .get("number")
        .and_then(Value::as_u64)
        .filter(|number| *number > 0)
        .ok_or_else(|| GhError::invalid(source, "a pull request has no positive integer number"))?;
    let draft = match item.get("isDraft") {
        Some(Value::Bool(draft)) => Observed::Value(*draft),
        // A draft flag that is not a boolean is unavailable (profile rule I5).
        _ => Observed::Unavailable(format!("pull request {number} has no boolean isDraft")),
    };
    let cross_repository = match item.get("isCrossRepository") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(cross)) => Some(*cross),
        Some(_) => {
            return Err(GhError::invalid(
                source,
                format!("pull request {number} has a non-boolean isCrossRepository"),
            ));
        }
    };
    let author = match item.get("author") {
        None | Some(Value::Null) => None,
        Some(author) => {
            let author = object(source, author, "an author")?;
            let bot = match author.get("is_bot") {
                None | Some(Value::Null) => false,
                Some(Value::Bool(bot)) => *bot,
                Some(_) => return Err(GhError::invalid(source, "is_bot is not a boolean")),
            };
            Some(Actor {
                login: text(source, author, "login")?,
                actor_type: if bot { "Bot" } else { "User" }.to_owned(),
            })
        }
    };
    let references = item
        .get("closingIssuesReferences")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            GhError::invalid(
                source,
                format!("pull request {number} has no closingIssuesReferences list"),
            )
        })?;
    let closes = references
        .iter()
        .map(|closed| {
            let closed = object(source, closed, "a closing reference")?;
            let repo = match closed.get("repository") {
                // The Python compiler's default: the home repository.
                None | Some(Value::Null) => home.clone(),
                Some(repository) => {
                    let repository = object(source, repository, "a repository")?;
                    let owner = repository
                        .get("owner")
                        .and_then(Value::as_object)
                        .ok_or_else(|| GhError::invalid(source, "a repository has no owner"))?;
                    let spelled = format!(
                        "{}/{}",
                        text(source, owner, "login")?,
                        text(source, repository, "name")?
                    );
                    // The server's text is left out of the reason.
                    Repo::parse(&spelled).ok_or_else(|| {
                        GhError::invalid(
                            source,
                            format!(
                                "pull request {number} closes an issue in a repository whose name is not one"
                            ),
                        )
                    })?
                }
            };
            reference(source, &repo, closed)
        })
        .collect::<Result<_, _>>()?;
    Ok(PullRequest {
        number,
        repository: home.clone(),
        head_repository: None,
        cross_repository,
        author,
        draft,
        closes,
    })
}

/// The repository a REST issue's `repository_url` names, as
/// `.../repos/<owner>/<name>`.
fn repository_of(url: &str) -> Option<Repo> {
    let mut parts = url.trim_end_matches('/').rsplit('/');
    let name = parts.next()?;
    let owner = parts.next()?;
    (parts.next()? == "repos")
        .then(|| Repo::parse(&format!("{owner}/{name}")))
        .flatten()
}

/// What a reference resolves to (bundle rule OB8), without its body: the
/// REST issue alone, so that an issue a stranger wrote costs no further
/// query (threat model C15).
pub fn issue(runner: &Runner, reference: &IssueRef) -> Result<Observed<(Issue, Label)>, GhError> {
    let path = format!(
        "repos/{}/{}/issues/{}",
        reference.owner(),
        reference.repo(),
        reference.number()
    );
    let source = format!("gh api {path}");
    let out = match runner.run(&source, &args(&["api", &path])) {
        Ok(out) => out,
        // Profile rule D10: a reference that resolves to nothing visible.
        Err(Refusal::NotFound) => {
            return Ok(Observed::Unavailable(format!(
                "{reference} resolves to no issue gh can see (HTTP 404)"
            )));
        }
        Err(Refusal::Failed(error)) => return Err(error),
    };
    let value = json(&source, &out)?;
    let item = object(&source, &value, "the issue")?;
    rest_issue(&source, item).map(|issue| Observed::Value((issue, label(item))))
}

/// Accept the GitHub REST repository URL shape, including the Enterprise API prefix.
fn relationship_repository(url: &str) -> Option<Repo> {
    let (authority, path) = url.strip_prefix("https://")?.split_once('/')?;
    let host = match authority.split_once(':') {
        Some((host, port))
            if port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok() =>
        {
            host
        }
        Some(_) => return None,
        None => authority,
    };
    if !host.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    }) {
        return None;
    }
    let repo = path
        .strip_prefix("repos/")
        .or_else(|| path.strip_prefix("api/v3/repos/"))?;
    let (owner, name) = repo.split_once('/')?;
    if matches!(owner, "." | "..") || matches!(name, "." | "..") {
        return None;
    }
    Repo::parse(repo)
}

/// One paginated native relationship list. Read only issue identities.
pub fn issue_relationships(
    runner: &Runner,
    subject: &IssueRef,
    endpoint: &str,
    limits: Limits,
) -> Result<BTreeSet<IssueRef>, GhError> {
    let path = format!(
        "repos/{}/{}/issues/{}/{endpoint}?per_page=100",
        subject.owner(),
        subject.repo(),
        subject.number()
    );
    let source = format!("gh api {path}");
    let out = runner.run_strict(&source, &args(&["api", "--paginate", &path]))?;
    let mut pages = 0;
    let mut linked = BTreeSet::new();
    for page in serde_json::Deserializer::from_slice(&out).into_iter::<Value>() {
        let page =
            page.map_err(|error| GhError::invalid(&source, format!("unparseable JSON: {error}")))?;
        let items = page
            .as_array()
            .ok_or_else(|| GhError::invalid(&source, "expected a JSON array page"))?;
        pages += 1;
        for item in items {
            let item = object(&source, item, "a related issue")?;
            if item
                .get("pull_request")
                .is_some_and(|value| !value.is_null())
            {
                return Err(GhError::invalid(
                    &source,
                    "a relationship points to a pull request",
                ));
            }
            let repo = item
                .get("repository_url")
                .and_then(Value::as_str)
                .and_then(relationship_repository)
                .ok_or_else(|| {
                    GhError::invalid(&source, "related issue has no valid repository URL")
                })?;
            let related = reference(&source, &repo, item)?;
            if !linked.insert(related) {
                return Err(GhError::RelationshipPagesChanged {
                    source,
                    detail: "a related issue was listed twice; the pages may have shifted"
                        .to_owned(),
                });
            }
        }
    }
    if pages == 0 {
        return Err(GhError::invalid(&source, "no page was returned"));
    }
    if linked.len() >= limits.issues {
        return Err(GhError::ListLimitReached {
            source,
            limit: limits.issues,
        });
    }
    Ok(linked)
}

/// Whether the account `owner` exists (`gh api users/<owner>`): `false`
/// when GitHub answers HTTP 404. A follow-up of an issue lookup that
/// answered 404 (profile rule D11).
pub fn owner_found(runner: &Runner, owner: &str) -> Result<bool, GhError> {
    let path = format!("users/{owner}");
    let source = format!("gh api {path}");
    if !is_login(owner) {
        return Err(GhError::invalid(
            &source,
            "the owner is not a GitHub login; it is not put in a request path",
        ));
    }
    found(runner, &source, &path, ".login")
}

/// Whether the repository `repo` exists for the token (`gh api
/// repos/<owner>/<repo>`): `false` when GitHub answers HTTP 404, as it does
/// for a private repository the token cannot see (profile rule D12).
pub fn repository_found(runner: &Runner, repo: &Repo) -> Result<bool, GhError> {
    let path = format!("repos/{}/{}", repo.owner(), repo.name());
    let source = format!("gh api {path}");
    if !is_login(repo.owner()) || matches!(repo.name(), "." | "..") {
        return Err(GhError::invalid(
            &source,
            "the repository is not a GitHub repository name; it is not put in a request path",
        ));
    }
    found(runner, &source, &path, ".full_name")
}

/// Whether `gh api <path>` finds what it names: `false` on HTTP 404. An
/// answer whose `field` is empty is not one GitHub gives, and is an error.
fn found(runner: &Runner, source: &str, path: &str, field: &str) -> Result<bool, GhError> {
    match runner.run(source, &args(&["api", path, "--jq", field])) {
        Ok(out) if String::from_utf8_lossy(&out).trim().is_empty() => Err(GhError::invalid(
            source,
            format!("the answer has no {field}"),
        )),
        Ok(_) => Ok(true),
        Err(Refusal::NotFound) => Ok(false),
        Err(Refusal::Failed(error)) => Err(error),
    }
}

/// A REST issue object, as `GET .../issues/N` and the issue listing both
/// return it, read into an [`Issue`].
pub fn rest_issue(source: &str, item: &Map<String, Value>) -> Result<Issue, GhError> {
    let url = text(source, item, "repository_url")?;
    let repo = repository_of(&url)
        .ok_or_else(|| GhError::invalid(source, "the issue has no parseable repository_url"))?;
    let address = reference(source, &repo, item)?;
    let pull_request = item.get("pull_request").is_some_and(|pr| !pr.is_null());
    let state = match text(source, item, "state")?.to_ascii_lowercase().as_str() {
        "open" => IssueState::Open,
        "closed" => IssueState::Closed,
        // The server's text is left out of the reason.
        _ => {
            return Err(GhError::invalid(
                source,
                "the issue's state is neither open nor closed",
            ));
        }
    };
    let author = match item.get("user") {
        None | Some(Value::Null) => None,
        Some(user) => {
            let user = object(source, user, "the user")?;
            Some(Actor {
                login: text(source, user, "login")?,
                actor_type: text(source, user, "type")?,
            })
        }
    };
    Ok(Issue {
        address,
        pull_request,
        state,
        state_reason: optional_text(source, item, "state_reason")?,
        author,
        author_association: optional_text(source, item, "author_association")?,
    })
}

/// Why the body of an issue already read is not read: it is a pull request,
/// or it was transferred (its address may be outside the read scope).
pub fn body_not_read(reference: &IssueRef, issue: &Issue) -> Option<String> {
    if issue.pull_request {
        Some(format!(
            "{reference} is a pull request; its body is not read"
        ))
    } else if issue.address == *reference {
        None
    } else {
        Some(format!(
            "{reference} was transferred to {}; its body is not read",
            issue.address
        ))
    }
}

/// The body and every body editor, every page read (the Python compiler's
/// `gh_issue_edit_history`): a page that claims another without a cursor,
/// a repeated cursor, or more pages than the bound is an error.
pub fn edit_history(
    runner: &Runner,
    reference: &IssueRef,
    limits: Limits,
) -> Result<Body, GhError> {
    let source = format!("gh api graphql (edit history of {reference})");
    let mut history = EditHistory::default();
    for _ in 0..limits.edit_history_pages {
        let mut argv = args(&[
            "api",
            "graphql",
            "-f",
            &format!("query={EDIT_HISTORY_QUERY}"),
            "-f",
            &format!("owner={}", reference.owner()),
            "-f",
            &format!("name={}", reference.repo()),
            "-F",
            &format!("number={}", reference.number()),
        ]);
        if let Some(cursor) = &history.after {
            argv.extend(args(&["-f", &format!("after={cursor}")]));
        }
        let value = json(&source, &runner.run_strict(&source, &argv)?)?;
        let issue = value
            .pointer("/data/repository/issue")
            .and_then(Value::as_object)
            .ok_or_else(|| GhError::invalid(&source, "GraphQL response has no issue"))?;
        if history.push(&source, issue)? {
            return Ok(history.body());
        }
    }
    Err(edit_history_limit(&source, limits))
}

#[derive(Default)]
struct EditHistory {
    body: Option<String>,
    editors: Vec<Option<Actor>>,
    after: Option<String>,
    cursors: BTreeSet<String>,
}

impl EditHistory {
    fn push(&mut self, source: &str, issue: &Map<String, Value>) -> Result<bool, GhError> {
        let body = optional_text(source, issue, "body")?.unwrap_or_default();
        match &self.body {
            None => self.body = Some(body),
            Some(previous) if *previous != body => {
                return Err(GhError::invalid(
                    source,
                    "issue body changed during edit history pagination",
                ));
            }
            Some(_) => {}
        }
        let edits = issue.get("userContentEdits").and_then(Value::as_object);
        let Some(nodes) = edits.and_then(|e| e.get("nodes")).and_then(Value::as_array) else {
            return Err(GhError::invalid(
                source,
                "GraphQL response has no readable userContentEdits connection",
            ));
        };
        for node in nodes {
            self.editors.push(editor(source, node)?);
        }
        let page = edits.and_then(|e| e.get("pageInfo"));
        let Some(&Value::Bool(next)) = page.and_then(|p| p.get("hasNextPage")) else {
            return Err(GhError::invalid(
                source,
                "edit history has no boolean hasNextPage; refusing a partial editor list",
            ));
        };
        if !next {
            return Ok(true);
        }
        let cursor = page.and_then(|p| p.get("endCursor")).and_then(Value::as_str)
            .filter(|cursor| !cursor.is_empty()).ok_or_else(|| GhError::invalid(
                source, "edit history reports another page but no cursor; refusing a partial editor list",
            ))?;
        if !self.cursors.insert(cursor.to_owned()) {
            return Err(GhError::invalid(
                source,
                "edit history repeated a cursor; refusing a partial editor list",
            ));
        }
        self.after = Some(cursor.to_owned());
        Ok(false)
    }

    fn body(self) -> Body {
        Body {
            text: self.body.unwrap_or_default(),
            editors: self.editors,
        }
    }
}

fn edit_history_limit(source: &str, limits: Limits) -> GhError {
    GhError::invalid(
        source,
        format!(
            "edit history ran past {} pages; refusing a partial editor list",
            limits.edit_history_pages,
        ),
    )
}

/// Keep the maximum request at 2,000 edit nodes, with another batch for the rest of a wave.
pub const DISCOVERY_BATCH_SIZE: usize = 20;

const HISTORY_FIELDS: &str = "body userContentEdits(first:100,after:";
const HISTORY_END: &str = "){pageInfo{hasNextPage endCursor} nodes{editor{login __typename}}}";

/// Read the first page of every admitted body's history together, then only
/// the issues still needing pages. A result is present at every input index.
pub fn edit_histories(
    runner: &Runner,
    references: &[IssueRef],
    limits: Limits,
) -> Vec<Result<Body, GhError>> {
    const SOURCE: &str = "gh api graphql (issue edit histories)";
    let mut pending: Vec<_> = references
        .iter()
        .enumerate()
        .map(|(index, reference)| (index, reference, EditHistory::default()))
        .collect();
    let mut results = vec![None; references.len()];
    for _ in 0..limits.edit_history_pages {
        if pending.is_empty() {
            break;
        }
        let rows = match history_rows(
            runner,
            SOURCE,
            &pending
                .iter()
                .map(|(_, reference, history)| (*reference, history.after.as_deref()))
                .collect::<Vec<_>>(),
        ) {
            Ok(rows) => rows,
            Err(error) => {
                for (index, _, _) in pending {
                    results[index] = Some(Err(error.clone()));
                }
                break;
            }
        };
        let mut next = Vec::new();
        for ((index, reference, mut history), row) in pending.into_iter().zip(rows) {
            let row_source = format!("gh api graphql (edit history of {reference})");
            let complete = row.and_then(|row| {
                let issue = checked_issue(&row_source, &row, reference)?;
                history.push(&row_source, issue)
            });
            match complete {
                Ok(false) => next.push((index, reference, history)),
                Ok(true) => results[index] = Some(Ok(history.body())),
                Err(error) => results[index] = Some(Err(error)),
            }
        }
        pending = next;
    }
    results
        .into_iter()
        .zip(references)
        .map(|(result, reference)| {
            result.unwrap_or_else(|| {
                Err(edit_history_limit(
                    &format!("gh api graphql (edit history of {reference})"),
                    limits,
                ))
            })
        })
        .collect()
}

fn history_rows(
    runner: &Runner,
    source: &str,
    requests: &[(&IssueRef, Option<&str>)],
) -> Result<Vec<Result<Value, GhError>>, GhError> {
    let args = discovery_args(requests, DiscoveryRead::History);
    let mut value = json(source, &runner.run_graphql_batch(source, &args)?)?;
    let rows = batch_rows(source, &mut value, requests.len())?;
    let mut failed = BTreeSet::new();
    for error in graphql_errors(source, &value)? {
        let (index, _) = error_path(error, rows.len()).ok_or_else(|| {
            GhError::invalid(source, "GraphQL history error has no matching alias")
        })?;
        failed.insert(index);
    }
    Ok(rows
        .into_iter()
        .zip(requests)
        .enumerate()
        .map(|(index, (row, (reference, _)))| {
            if failed.contains(&index) {
                Err(GhError::invalid(
                    &format!("gh api graphql (edit history of {reference})"),
                    "GraphQL returned an error for this issue",
                ))
            } else {
                Ok(row)
            }
        })
        .collect())
}

pub fn graphql_errors<'a>(source: &str, value: &'a Value) -> Result<&'a [Value], GhError> {
    match value.get("errors") {
        None => Ok(&[]),
        Some(Value::Array(errors)) => Ok(errors),
        Some(_) => Err(GhError::invalid(source, "GraphQL errors is not an array")),
    }
}

fn error_path(error: &Value, alias_count: usize) -> Option<(usize, &[Value])> {
    let path = error.get("path")?.as_array()?;
    let (alias, fields) = path.split_first()?;
    let index = alias_index(alias)?;
    (index < alias_count
        && fields.iter().all(|field| {
            field.as_str().is_some_and(|name| !name.is_empty()) || field.as_u64().is_some()
        }))
    .then_some((index, fields))
}

fn alias_index(value: &Value) -> Option<usize> {
    let alias = value.as_str()?;
    let index: usize = alias.strip_prefix('r')?.parse().ok()?;
    (alias == format!("r{index}")).then_some(index)
}

type IssueMetadata = Option<(Issue, Label)>;

/// Fetch identity and author metadata without requesting bodies. A null alias
/// is resolved through the original REST lookup to preserve transfers and
/// missing owner, repository and issue distinctions.
pub fn issue_metadata(
    runner: &Runner,
    references: &[IssueRef],
) -> Result<Vec<Result<IssueMetadata, GhError>>, GhError> {
    const SOURCE: &str = "gh api graphql (issue metadata)";
    let requests: Vec<_> = references
        .iter()
        .map(|reference| (reference, None))
        .collect();
    let args = discovery_args(&requests, DiscoveryRead::Metadata);
    let mut value = json(SOURCE, &runner.run_graphql_batch(SOURCE, &args)?)?;
    let rows = batch_rows(SOURCE, &mut value, requests.len())?;
    let failed = failed_metadata_aliases(SOURCE, &value, &rows)?;
    Ok(rows
        .iter()
        .zip(references)
        .enumerate()
        .map(|(index, (row, reference))| {
            let source = format!("gh api graphql (metadata of {reference})");
            if failed.contains(&index) {
                return Err(GhError::invalid(
                    &source,
                    "GraphQL returned an error for this issue",
                ));
            }
            metadata_row(&source, row, reference)
        })
        .collect())
}

fn failed_metadata_aliases(
    source: &str,
    value: &Value,
    rows: &[Value],
) -> Result<BTreeSet<usize>, GhError> {
    let mut failed = BTreeSet::new();
    for error in graphql_errors(source, value)? {
        let (index, fields) = error_path(error, rows.len()).ok_or_else(|| {
            GhError::invalid(source, "GraphQL metadata error has no matching alias")
        })?;
        let row = rows.get(index).ok_or_else(|| {
            GhError::invalid(source, "GraphQL metadata error has no matching alias")
        })?;
        let missing = match fields {
            [] => row.is_null(),
            [field] if field == "issueOrPullRequest" => {
                row.get("issueOrPullRequest").is_some_and(Value::is_null)
            }
            _ => false,
        };
        if error["type"] != "NOT_FOUND" || !missing {
            failed.insert(index);
        }
    }
    Ok(failed)
}

fn metadata_row(source: &str, row: &Value, expected: &IssueRef) -> Result<IssueMetadata, GhError> {
    if row.is_null() {
        return Ok(None);
    }
    let item = row.get("issueOrPullRequest").ok_or_else(|| {
        GhError::invalid(source, "GraphQL repository has no issueOrPullRequest field")
    })?;
    if item.is_null() {
        return Ok(None);
    }
    let fields = object(source, item, "an issue or pull request")?;
    let address = graphql_address(source, fields)?;
    if address != *expected {
        // The REST lookup verifies a transfer rather than assigning one alias's data to another.
        return Ok(None);
    }
    let pull_request = match text(source, fields, "__typename")?.as_str() {
        "Issue" => false,
        "PullRequest" => true,
        _ => {
            return Err(GhError::invalid(
                source,
                "GraphQL object is neither an issue nor a pull request",
            ));
        }
    };
    let state_field = if pull_request {
        "pullRequestState"
    } else {
        "issueState"
    };
    let state = match (text(source, fields, state_field)?.as_str(), pull_request) {
        ("OPEN", _) => IssueState::Open,
        ("CLOSED", _) | ("MERGED", true) => IssueState::Closed,
        _ => {
            return Err(GhError::invalid(
                source,
                "GraphQL issue or pull request has an invalid state",
            ));
        }
    };
    let author = match fields.get("author") {
        Some(Value::Null) => None,
        Some(author) => {
            let author = object(source, author, "the author")?;
            Some(Actor {
                login: text(source, author, "login")?,
                actor_type: text(source, author, "__typename")?,
            })
        }
        None => {
            return Err(GhError::invalid(
                source,
                "GraphQL issue or pull request has no author field",
            ));
        }
    };
    if !fields.contains_key("authorAssociation")
        || (!pull_request && !fields.contains_key("stateReason"))
    {
        return Err(GhError::invalid(
            source,
            "GraphQL issue or pull request metadata is incomplete",
        ));
    }
    Ok(Some((
        Issue {
            address,
            pull_request,
            state,
            author,
            state_reason: optional_text(source, fields, "stateReason")?
                .map(|reason| reason.to_ascii_lowercase()),
            author_association: optional_text(source, fields, "authorAssociation")?,
        },
        Label {
            title: fields
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned),
            url: fields.get("url").and_then(Value::as_str).map(str::to_owned),
        },
    )))
}

#[derive(Clone, Copy)]
enum DiscoveryRead {
    Metadata,
    History,
}

fn discovery_args(requests: &[(&IssueRef, Option<&str>)], read: DiscoveryRead) -> Vec<String> {
    let mut args = args(&["api", "graphql"]);
    let mut parameters = Vec::new();
    let mut fields = String::new();
    let query_name = match read {
        DiscoveryRead::Metadata => "TaskaliskIssueMetadata",
        DiscoveryRead::History => "TaskaliskEditHistories",
    };
    for (i, (reference, cursor)) in requests.iter().enumerate() {
        parameters.push(format!(
            "$owner{i}:String!,$name{i}:String!,$number{i}:Int!"
        ));
        for (flag, value) in [
            ("-f", format!("owner{i}={}", reference.owner())),
            ("-f", format!("name{i}={}", reference.repo())),
            ("-F", format!("number{i}={}", reference.number())),
        ] {
            args.extend([flag.to_owned(), value]);
        }
        let _ = write!(fields, "r{i}:repository(owner:$owner{i},name:$name{i}){{");
        match read {
            DiscoveryRead::Metadata => {
                const COMMON: &str = "number repository{nameWithOwner} title url author{login __typename} authorAssociation";
                let _ = write!(
                    fields,
                    "issueOrPullRequest(number:$number{i}){{__typename ... on Issue{{{COMMON} issueState:state stateReason}} ... on PullRequest{{{COMMON} pullRequestState:state}}}}",
                );
            }
            DiscoveryRead::History => {
                parameters.push(format!("$after{i}:String"));
                if let Some(cursor) = cursor {
                    args.extend(["-f".to_owned(), format!("after{i}={cursor}")]);
                }
                let _ = write!(
                    fields,
                    "issue(number:$number{i}){{number repository{{nameWithOwner}} {HISTORY_FIELDS}$after{i}{HISTORY_END}}}",
                );
            }
        }
        fields.push('}');
    }
    let query = format!("query {query_name}({}){{{fields}}}", parameters.join(","));
    args.extend(["-f".to_owned(), format!("query={query}")]);
    args
}

fn batch_rows(source: &str, value: &mut Value, count: usize) -> Result<Vec<Value>, GhError> {
    let data = value
        .get_mut("data")
        .and_then(Value::as_object_mut)
        .filter(|data| data.len() == count)
        .ok_or_else(|| GhError::invalid(source, "GraphQL batch response has incomplete aliases"))?;
    (0..count)
        .map(|i| {
            data.remove(&format!("r{i}")).ok_or_else(|| {
                GhError::invalid(source, "GraphQL batch response has an unexpected alias")
            })
        })
        .collect()
}

fn graphql_address(source: &str, issue: &Map<String, Value>) -> Result<IssueRef, GhError> {
    let repo = issue
        .get("repository")
        .and_then(|r| r.get("nameWithOwner"))
        .and_then(Value::as_str)
        .and_then(Repo::parse)
        .ok_or_else(|| GhError::invalid(source, "GraphQL issue has no repository identity"))?;
    reference(source, &repo, issue)
}

fn checked_issue<'a>(
    source: &str,
    row: &'a Value,
    expected: &IssueRef,
) -> Result<&'a Map<String, Value>, GhError> {
    let issue = row
        .get("issue")
        .and_then(Value::as_object)
        .ok_or_else(|| GhError::invalid(source, "GraphQL response has no issue"))?;
    if graphql_address(source, issue)? != *expected {
        return Err(GhError::invalid(
            source,
            "GraphQL response returned a different issue",
        ));
    }
    if !issue.get("body").is_some_and(Value::is_string) {
        return Err(GhError::invalid(
            source,
            "GraphQL response has no readable issue body",
        ));
    }
    Ok(issue)
}

/// The editor of one edit, `None` for a deleted account.
fn editor(source: &str, node: &Value) -> Result<Option<Actor>, GhError> {
    let editor = match node {
        Value::Null => return Ok(None),
        Value::Object(node) => match node.get("editor") {
            None | Some(Value::Null) => return Ok(None),
            Some(editor) => object(source, editor, "an editor")?,
        },
        _ => return Err(GhError::invalid(source, "an edit is not a JSON object")),
    };
    let Some(login) = optional_text(source, editor, "login")? else {
        return Ok(None);
    };
    Ok(Some(Actor {
        login,
        actor_type: text(source, editor, "__typename")?,
    }))
}

/// Whether a login can be put in a request path: a GitHub login is ASCII
/// letters, digits, `-` and, for managed users, `_`.
fn is_login(login: &str) -> bool {
    !login.is_empty()
        && login
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// The permission of `login` on `repo`, `None` when GitHub answers HTTP 404
/// (not a collaborator), exactly as the Python compiler distinguishes it.
pub fn permission(runner: &Runner, repo: &Repo, login: &str) -> Result<Option<String>, GhError> {
    let path = format!(
        "repos/{}/{}/collaborators/{login}/permission",
        repo.owner(),
        repo.name()
    );
    let source = format!("gh api {path}");
    if !is_login(login) {
        return Err(GhError::invalid(
            &source,
            "the login is not a GitHub login; it is not put in a request path",
        ));
    }
    match runner.run(&source, &args(&["api", &path, "--jq", ".permission"])) {
        Ok(out) => {
            let permission = String::from_utf8(out)
                .map_err(|_| GhError::invalid(&source, "the permission is not UTF-8"))?;
            let permission = permission.trim();
            if permission.is_empty() {
                return Err(GhError::invalid(&source, "the permission is empty"));
            }
            Ok(Some(permission.to_owned()))
        }
        Err(Refusal::NotFound) => Ok(None),
        Err(Refusal::Failed(error)) => Err(error),
    }
}

/// The first CODEOWNERS file of `repo` (bundle rule OB11), `None` when
/// every path answers HTTP 404. Any other failure ends the search.
pub fn codeowners(runner: &Runner, repo: &Repo) -> Result<Option<CodeownersFile>, GhError> {
    codeowners_on(runner, repo, "")
}

pub fn codeowners_on(
    runner: &Runner,
    repo: &Repo,
    query: &str,
) -> Result<Option<CodeownersFile>, GhError> {
    for path in CODEOWNERS_PATHS {
        let api = format!(
            "repos/{}/{}/contents/{path}{query}",
            repo.owner(),
            repo.name()
        );
        let source = format!("gh api {api}");
        let argv = args(&["api", &api, "-H", "Accept: application/vnd.github.raw+json"]);
        match runner.run(&source, &argv) {
            Ok(out) => {
                let text = String::from_utf8(out)
                    .map_err(|_| GhError::invalid(&source, "the file is not UTF-8"))?;
                return Ok(Some(CodeownersFile {
                    path: path.to_owned(),
                    text,
                }));
            }
            Err(Refusal::NotFound) => {}
            Err(Refusal::Failed(error)) => return Err(error),
        }
    }
    Ok(None)
}
