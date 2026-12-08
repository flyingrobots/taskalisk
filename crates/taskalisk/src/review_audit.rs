//! `taskalisk review-audit OWNER/REPO`: the review findings of closed pull
//! requests, and the evidence that adjudicated each one
//! (flyingrobots/taskalisk#316).
//!
//! The audit reads the repository's closed and merged pull requests page by
//! page, or replays recorded pages with `--observations FILE`. A finding is
//! a review that asks for changes, an ordinary `COMMENTED` review with a
//! body, a dismissed review, or a review thread. Each is reported with the
//! SHA it reviewed, when it was posted against the merge (`pre_merge`,
//! `post_merge`, or `unmerged` for a pull request closed without a merge),
//! its current resolution and its declared disposition.
//!
//! A disposition is a `taskalisk.finding_disposition` 1.0.0 comment, in the
//! review receipt's marker layout ([`crate::gate::receipt::block`]), that
//! names one finding as `fixed` by a commit, `superseded`, or an
//! `exception`. It counts only when a trusted author wrote it and it was
//! never edited or hidden. Resolving a thread is not a disposition.
//! Evidence the audit could not read in full makes a finding `unknown`,
//! never `unadjudicated`. The command writes nothing to GitHub and never
//! decides what a closure means for completion (#263).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use issue_dag_core::{IssueRef, Repo};
use issue_dag_gh::{
    AuditComment, ClosedPullRequest, GhError, GhForge, parse_closed_pull_request_page,
};
use serde_json::{Map, Value, json};

use crate::cli::{self, SECRETS, TOOL, VERSION};
use crate::gate::receipt::{self, Block, Parsed, Receipt, is_sha};
use crate::gate::{Permissions, Trust};
use crate::human;
use crate::parley::{self, Run, Start, StartupFailure, schema_ref, schemas};
use crate::replay;

pub const COMMAND: &str = "review-audit";
const FINDING: (&str, &str) = ("taskalisk.review_finding", "1.0.0");
const PULL: (&str, &str) = ("taskalisk.review_audit_pull_request", "1.0.0");
const SUMMARY: (&str, &str) = ("taskalisk.review_audit", "1.0.0");
const DISPOSITION: &str = "taskalisk.finding_disposition";
const DESCRIBED: [((&str, &str), &str); 6] = [
    (
        SUMMARY,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.review_audit.schema.json"),
    ),
    (
        PULL,
        include_str!(
            "../../../skills/taskalisk/schemas/taskalisk.review_audit_pull_request.schema.json"
        ),
    ),
    (
        FINDING,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.review_finding.schema.json"),
    ),
    (
        (DISPOSITION, "1.0.0"),
        include_str!("../../../skills/taskalisk/schemas/taskalisk.finding_disposition.schema.json"),
    ),
    (
        schemas::ERROR,
        include_str!("../schemas/parley.error.schema.json"),
    ),
    (
        schemas::STARTUP_FAILED,
        include_str!("../schemas/parley.startup.failed.schema.json"),
    ),
];
const INTENT: &str = "Report the review findings of a repository's closed pull requests: each review or thread with the SHA it reviewed, whether it came before or after the merge, its resolution and its declared taskalisk.finding_disposition. Evidence that could not be read in full is unknown. --observations FILE replays recorded pages. Read-only";
const USAGE: &str =
    "use taskalisk review-audit OWNER/REPO [--observations FILE] [--limit N] [--trust LOGIN]...";

/// The pull requests read when `--limit` is not given.
const DEFAULT_LIMIT: usize = 200;
/// The most `--limit` allows.
const MAX_LIMIT: usize = 10_000;
/// The longest evidence a disposition may carry.
const MAX_EVIDENCE: usize = 1000;

struct Request {
    repo: Repo,
    observations: Option<String>,
    limit: usize,
    trust: Vec<String>,
}

fn parse(args: &[String]) -> Result<(Option<Request>, bool), StartupFailure> {
    let usage = |problem: String| StartupFailure {
        code: "startup.arguments_invalid",
        problem,
        remedy: USAGE.into(),
    };
    let (mut repo, mut observations, mut limit) = (None, None, None);
    let mut trust = Vec::new();
    let (mut help, mut json, mut human) = (false, false, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = cli::split(arg);
        match flag {
            "--help" | "-h" | "--json" | "--human" | "--humanize" if inline.is_none() => {
                help |= matches!(flag, "--help" | "-h");
                json |= flag == "--json";
                human |= matches!(flag, "--human" | "--humanize");
            }
            "--observations" | "--limit" | "--trust" => {
                let value = inline
                    .or_else(|| args.next().map(String::as_str))
                    .filter(|value| !value.is_empty() && !value.starts_with("--"))
                    .ok_or_else(|| usage(format!("{flag} expects a value")))?;
                match flag {
                    "--observations" => {
                        if observations.replace(value.to_owned()).is_some() {
                            return Err(usage("give --observations once".into()));
                        }
                    }
                    "--limit" => {
                        let n = value
                            .parse::<usize>()
                            .ok()
                            .filter(|n| (1..=MAX_LIMIT).contains(n))
                            .ok_or_else(|| {
                                usage(format!(
                                    "--limit expects a whole number from 1 to {MAX_LIMIT}"
                                ))
                            })?;
                        if limit.replace(n).is_some() {
                            return Err(usage("give --limit once".into()));
                        }
                    }
                    _ => trust.push(value.to_ascii_lowercase()),
                }
            }
            _ if !arg.starts_with('-') => {
                if repo.replace(arg.as_str()).is_some() {
                    return Err(usage("give one repository".into()));
                }
            }
            _ => return Err(usage(format!("unrecognized review-audit argument {arg}"))),
        }
    }
    if json && human {
        return Err(usage("--json and --human contradict each other".into()));
    }
    if help {
        return Ok((None, human));
    }
    let text = repo.ok_or_else(|| usage("give the repository as OWNER/REPO".into()))?;
    let repo = Repo::parse(text).ok_or_else(|| usage(format!("{text} is not OWNER/REPO")))?;
    Ok((
        Some(Request {
            repo,
            observations,
            limit: limit.unwrap_or(DEFAULT_LIMIT),
            trust,
        }),
        human,
    ))
}

fn effects(reads: &[&str]) -> Value {
    json!({"reads": reads, "writes": [], "network": reads.contains(&"GitHub"), "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, schemas_requested: bool) {
    let mut effect = effects(&["GitHub", "<observations>"]);
    effect["bookkeeping"] = run.bookkeeping();
    let emits: Vec<Value> = DESCRIBED
        .iter()
        .filter(|((id, _), _)| *id != DISPOSITION)
        .map(|((id, version), _)| json!({"id": id, "version": version}))
        .collect();
    run.describe(
        json!({
            "event": "command", "name": COMMAND, "intent": INTENT, "effects": effect,
            "secrets": SECRETS, "emits": emits,
        }),
        schemas::COMMAND,
    );
    if schemas_requested {
        for ((id, version), text) in DESCRIBED {
            let schema = serde_json::from_str::<Value>(text).unwrap_or_default();
            run.describe(
                json!({"event": "schema", "id": id, "version": version, "schema": schema}),
                schemas::SCHEMA,
            );
        }
    }
}

pub fn main(
    args: &[String],
    cwd: &Path,
    secrets: &[String],
    secret_names: Vec<String>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    let human_asked = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--human" | "--humanize"));
    let (request, human) = match parse(args) {
        Ok(parsed) => parsed,
        Err(error) => {
            return parley::startup_failed(TOOL, VERSION, &error, human_asked, secrets, stderr);
        }
    };
    let file: Option<PathBuf> = request
        .as_ref()
        .and_then(|r| r.observations.as_ref())
        .map(|path| cwd.join(path));
    let shown = file.as_ref().map(|path| cli::relative(path, cwd));
    if shown
        .as_ref()
        .is_some_and(|path| secrets.iter().any(|secret| path.contains(secret.as_str())))
    {
        let failure = StartupFailure {
            code: "startup.secret_in_path",
            problem: "the observations path contains a declared secret".to_owned(),
            remedy: "use input names without credentials".to_owned(),
        };
        return parley::startup_failed(TOOL, VERSION, &failure, human_asked, secrets, stderr);
    }
    let start = Start {
        tool: TOOL,
        v: VERSION,
        command: COMMAND,
        cwd,
        argv: [TOOL, COMMAND]
            .into_iter()
            .map(str::to_owned)
            .chain(args.iter().cloned())
            .collect(),
        resolved: request.as_ref().map_or_else(
            || json!({"discovery": "help", "command": COMMAND}),
            |r| {
                json!({"command": COMMAND, "question": {
                    "repository": r.repo.to_string(), "observations": shown,
                    "limit": r.limit, "trust": r.trust,
                }})
            },
        ),
        inputs: shown
            .iter()
            .map(|path| json!({"path": path, "role": "observations"}))
            .collect(),
        effects: shown
            .as_deref()
            .map_or_else(|| effects(&["GitHub"]), |path| effects(&[path])),
        secrets: secrets.to_vec(),
        secret_names,
        human: human.then_some(human::render as parley::Human),
        retention: 50,
    };
    let protected: Vec<&Path> = file.as_deref().into_iter().collect();
    let mut run = match Run::start_with_inputs(start, stdout, stderr, &protected) {
        Ok(run) => run,
        Err(error) => {
            return parley::startup_failed(TOOL, VERSION, &error, human_asked, secrets, stderr);
        }
    };
    match request {
        Some(request) => audit(&mut run, &request, file.as_deref()),
        None => describe(&mut run, true),
    }
    run.end()
}

/// Permissions recorded beside the pages: login to permission.
struct Recorded(BTreeMap<String, String>);

impl Permissions for Recorded {
    fn permission(&self, login: &str) -> Result<Option<String>, GhError> {
        Ok(self.0.get(&login.to_ascii_lowercase()).cloned())
    }
}

/// The pull requests read, and whether the list of them was read to its
/// end.
struct Read {
    pulls: Vec<ClosedPullRequest>,
    complete: bool,
}

/// Keep up to `limit` pull requests across pages; the list is complete
/// only when the last page says so and nothing was cut.
fn take(read: &mut Read, pulls: Vec<ClosedPullRequest>, limit: usize) -> bool {
    for pull in pulls {
        if read.pulls.len() == limit {
            read.complete = false;
            return false;
        }
        read.pulls.push(pull);
    }
    true
}

fn invalid_observations(run: &mut Run<'_>, problem: &str) {
    run.error(
        "review_audit.observations_invalid",
        &cli::one_sentence(problem),
        Some("give recorded observations: {\"pages\": [GraphQL responses], \"collaborators\": {LOGIN: PERMISSION}}"),
        Some(false),
        None,
    );
}

fn replayed(run: &mut Run<'_>, file: &Path, limit: usize) -> Option<(Read, Recorded)> {
    let text = replay::read_input(run, "--observations", COMMAND, file, Some(0))?;
    let Ok(Value::Object(document)) = serde_json::from_str::<Value>(&text) else {
        invalid_observations(run, "the observations are not a JSON object");
        return None;
    };
    let Some(pages) = document.get("pages").and_then(Value::as_array) else {
        invalid_observations(run, "the observations have no pages array");
        return None;
    };
    let mut collaborators = BTreeMap::new();
    if let Some(listed) = document.get("collaborators") {
        let Some(listed) = listed.as_object() else {
            invalid_observations(run, "the collaborators are not an object");
            return None;
        };
        for (login, permission) in listed {
            let Some(permission) = permission.as_str() else {
                invalid_observations(run, "a collaborator's permission is not a string");
                return None;
            };
            collaborators.insert(login.to_ascii_lowercase(), permission.to_owned());
        }
    }
    let mut read = Read {
        pulls: Vec::new(),
        complete: false,
    };
    for (index, data) in pages.iter().enumerate() {
        let page = match parse_closed_pull_request_page(&format!("recorded page {index}"), data) {
            Ok(page) => page,
            Err(error) => {
                invalid_observations(run, &error.to_string());
                return None;
            }
        };
        let last = page.next.is_none();
        if !take(&mut read, page.pulls, limit) {
            return Some((read, Recorded(collaborators)));
        }
        if last {
            read.complete = true;
            break;
        }
    }
    Some((read, Recorded(collaborators)))
}

fn live(forge: &GhForge, limit: usize) -> Result<Read, GhError> {
    let mut read = Read {
        pulls: Vec::new(),
        complete: false,
    };
    let mut after: Option<String> = None;
    loop {
        let page = forge.closed_pull_request_page(after.as_deref())?;
        if !take(&mut read, page.pulls, limit) {
            return Ok(read);
        }
        match page.next {
            None => {
                read.complete = true;
                return Ok(read);
            }
            Some(_) if read.pulls.len() == limit => return Ok(read),
            Some(cursor) => after = Some(cursor),
        }
    }
}

fn audit(run: &mut Run<'_>, request: &Request, file: Option<&Path>) {
    let forge = GhForge::new(request.repo.clone());
    let recorded;
    let (read, permissions): (Read, &dyn Permissions) = if let Some(file) = file {
        run.step(
            "replay the recorded closed pull requests",
            "--observations names recorded GraphQL pages; nothing is read from GitHub",
            None,
        );
        let Some((read, found)) = replayed(run, file, request.limit) else {
            return;
        };
        recorded = found;
        (read, &recorded)
    } else {
        run.step(
            "read the closed pull requests page by page",
            "each page holds closed and merged pull requests with their reviews, review threads and comments; a nested list longer than one page is reported incomplete",
            Some(json!({"repository": request.repo.to_string(), "limit": request.limit})),
        );
        match live(&forge, request.limit) {
            Ok(read) => (read, &forge),
            Err(error) => return crate::gate::failed(run, &error),
        }
    };
    let mut trust = Trust::new(permissions, &request.trust);
    let mut totals = Totals::default();
    for pull in &read.pulls {
        let Some(reference) = IssueRef::parse(&format!("{}#{}", request.repo, pull.number)) else {
            return invalid_observations(
                run,
                &format!("pull request number {} is out of range", pull.number),
            );
        };
        let audited = match audit_pull(&mut trust, &reference, pull) {
            Ok(audited) => audited,
            Err(error) => return crate::gate::failed(run, &error),
        };
        totals.add(pull, &audited);
        run.result(pull_line(&reference, pull, &audited));
        for finding in audited.findings {
            run.result(finding);
        }
    }
    run.result(totals.line(request, &read, file.is_some()));
}

/// A declared disposition, read from a well-formed marker block.
#[derive(Clone)]
struct Disposition {
    finding: String,
    kind: String,
    evidence: String,
}

/// Read a `taskalisk.finding_disposition` 1.0.0 object for `pull_request`.
/// Every member must be present, once, and well formed; `fixed` evidence is
/// a full lowercase commit SHA.
fn disposition(object: &Map<String, Value>, pull_request: &IssueRef) -> Option<Disposition> {
    const KEYS: [&str; 5] = [
        "_schema",
        "pull_request",
        "finding",
        "disposition",
        "evidence",
    ];
    if object.len() != KEYS.len() || !KEYS.iter().all(|key| object.contains_key(*key)) {
        return None;
    }
    if object["_schema"] != json!({"id": DISPOSITION, "version": "1.0.0"}) {
        return None;
    }
    let named = IssueRef::parse(object["pull_request"].as_str()?)?;
    let finding = object["finding"]
        .as_str()
        .filter(|id| !id.is_empty() && id.len() <= 200)?;
    let kind = object["disposition"]
        .as_str()
        .filter(|kind| ["fixed", "superseded", "exception"].contains(kind))?;
    let evidence = object["evidence"]
        .as_str()
        .filter(|text| !text.trim().is_empty() && text.len() <= MAX_EVIDENCE)
        .filter(|text| kind != "fixed" || is_sha(text))?;
    (named == *pull_request).then(|| Disposition {
        finding: finding.to_owned(),
        kind: kind.to_owned(),
        evidence: evidence.to_owned(),
    })
}

/// What the comments of one pull request declare.
#[derive(Default)]
struct Declared {
    /// The latest trusted disposition of each finding, with its author and
    /// time.
    dispositions: BTreeMap<String, (Disposition, String, String)>,
    /// Well-formed dispositions by untrusted authors, by finding.
    untrusted: BTreeMap<String, u64>,
    /// Disposition markers from trusted authors that cannot be read.
    unreadable: u64,
    /// The latest trusted, readable receipt, its author and time.
    receipt: Option<(Receipt, String, String)>,
}

fn declared(
    trust: &mut Trust<'_>,
    reference: &IssueRef,
    pull: &ClosedPullRequest,
) -> Result<Declared, GhError> {
    let mut found = Declared::default();
    let comments = pull.comments.items.iter().chain(
        pull.threads
            .items
            .iter()
            .flat_map(|thread| thread.comments.items.iter()),
    );
    let mut ordered: Vec<&AuditComment> = comments.collect();
    ordered.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    for comment in ordered {
        let author = comment.author.clone().unwrap_or_default();
        let readable = !comment.hidden && !comment.edited;
        match receipt::block(&comment.body, DISPOSITION) {
            Block::Unmarked => {}
            Block::Object(object) if readable => match disposition(&object, reference) {
                Some(declared) => {
                    if trust.trusted(comment.author.as_deref(), comment.bot)? {
                        found.dispositions.insert(
                            declared.finding.clone(),
                            (declared, author.clone(), comment.created_at.clone()),
                        );
                    } else {
                        *found.untrusted.entry(declared.finding).or_default() += 1;
                    }
                }
                None => {
                    if trust.trusted(comment.author.as_deref(), comment.bot)? {
                        found.unreadable += 1;
                    }
                }
            },
            _ => {
                if trust.trusted(comment.author.as_deref(), comment.bot)? {
                    found.unreadable += 1;
                }
            }
        }
        if let Parsed::Receipt(receipt) = receipt::parse(&comment.body, reference)
            && readable
            && trust.trusted(comment.author.as_deref(), comment.bot)?
        {
            found.receipt = Some((receipt, author, comment.created_at.clone()));
        }
    }
    Ok(found)
}

/// One pull request audited: its finding lines and what it read.
struct Audited {
    findings: Vec<Value>,
    incomplete: Vec<&'static str>,
    declared: Declared,
    matched: usize,
}

/// The parts of a finding that differ between a review and a thread.
struct Observed<'a> {
    kind: &'static str,
    id: &'a str,
    author: Option<&'a str>,
    review_state: Option<&'a str>,
    reviewed_sha: Option<&'a str>,
    at: Option<&'a str>,
    resolution: &'static str,
    resolved_by: Option<&'a str>,
    outdated: Option<bool>,
    /// Whether it blocked the merge if it was visible then: a standing
    /// change request or an unresolved thread.
    blocks: bool,
    url: Option<&'a str>,
}

fn observed(pull: &ClosedPullRequest) -> Vec<Observed<'_>> {
    let reviews = pull
        .reviews
        .items
        .iter()
        .filter(|review| match review.state.as_str() {
            "CHANGES_REQUESTED" | "DISMISSED" => true,
            "COMMENTED" => !review.empty,
            _ => false,
        })
        .map(|review| Observed {
            kind: "review",
            id: &review.id,
            author: review.author.as_deref(),
            review_state: Some(&review.state),
            reviewed_sha: review.commit.as_deref(),
            at: review.submitted_at.as_deref(),
            resolution: if review.state == "DISMISSED" {
                "dismissed"
            } else {
                "standing"
            },
            resolved_by: None,
            outdated: None,
            blocks: review.state == "CHANGES_REQUESTED",
            url: review.url.as_deref(),
        });
    let threads = pull.threads.items.iter().map(|thread| {
        let first = thread.comments.items.first();
        Observed {
            kind: "thread",
            id: &thread.id,
            author: first.and_then(|c| c.author.as_deref()),
            review_state: None,
            reviewed_sha: first.and_then(|c| c.commit.as_deref()),
            at: first.map(|c| c.created_at.as_str()),
            resolution: if thread.resolved {
                "resolved"
            } else {
                "unresolved"
            },
            resolved_by: thread.resolved_by.as_deref(),
            outdated: Some(thread.outdated),
            blocks: !thread.resolved,
            url: first.and_then(|c| c.url.as_deref()),
        }
    });
    reviews.chain(threads).collect()
}

fn timing(pull: &ClosedPullRequest, at: Option<&str>) -> &'static str {
    match (pull.merged_at.as_deref(), at) {
        (None, _) => "unmerged",
        (Some(_), None) => "unknown",
        (Some(merged), Some(at)) if at <= merged => "pre_merge",
        (Some(_), Some(_)) => "post_merge",
    }
}

fn audit_pull(
    trust: &mut Trust<'_>,
    reference: &IssueRef,
    pull: &ClosedPullRequest,
) -> Result<Audited, GhError> {
    let declared = declared(trust, reference, pull)?;
    let mut incomplete = Vec::new();
    if !pull.reviews.complete {
        incomplete.push("reviews");
    }
    if !pull.threads.complete {
        incomplete.push("threads");
    }
    if !pull.comments.complete {
        incomplete.push("comments");
    }
    if pull.threads.items.iter().any(|t| !t.comments.complete) {
        incomplete.push("thread_comments");
    }
    let mut unknown_because: Vec<&str> = incomplete
        .iter()
        .filter(|list| **list != "reviews")
        .map(|list| match *list {
            "threads" => "threads_incomplete",
            "comments" => "comments_incomplete",
            _ => "thread_comments_incomplete",
        })
        .collect();
    if declared.unreadable > 0 {
        unknown_because.push("unreadable_disposition");
    }
    let outcome = if pull.merged {
        "merged"
    } else {
        "closed_unmerged"
    };
    let mut matched = 0;
    let findings = observed(pull)
        .into_iter()
        .map(|finding| {
            let timing = timing(pull, finding.at);
            let chosen = declared.dispositions.get(finding.id);
            matched += usize::from(chosen.is_some());
            let (adjudication, because, disposition) = match chosen {
                Some((declared, author, at)) => (
                    "adjudicated",
                    Vec::new(),
                    json!({"kind": declared.kind, "evidence": declared.evidence, "author": author, "at": at}),
                ),
                None if unknown_because.is_empty() => ("unadjudicated", Vec::new(), Value::Null),
                None => ("unknown", unknown_because.clone(), Value::Null),
            };
            json!({
                "event": "review_finding",
                "repository": Repo::of(reference).to_string(),
                "pull_request": reference.to_string(),
                "outcome": outcome,
                "merged_at": pull.merged_at,
                "closed_at": pull.closed_at,
                "kind": finding.kind,
                "finding": finding.id,
                "author": finding.author,
                "review_state": finding.review_state,
                "reviewed_sha": finding.reviewed_sha,
                "observed_at": finding.at,
                "timing": timing,
                "resolution": finding.resolution,
                "resolved_by": finding.resolved_by,
                "outdated": finding.outdated,
                "blocking": timing == "pre_merge" && finding.blocks,
                "adjudication": adjudication,
                "disposition": disposition,
                "untrusted_dispositions": declared.untrusted.get(finding.id).copied().unwrap_or(0),
                "unknown_because": because,
                "url": finding.url,
                "_schema": schema_ref(FINDING),
            })
        })
        .collect();
    Ok(Audited {
        findings,
        incomplete,
        declared,
        matched,
    })
}

fn pull_line(reference: &IssueRef, pull: &ClosedPullRequest, audited: &Audited) -> Value {
    let receipt =
        audited
            .declared
            .receipt
            .as_ref()
            .map_or(Value::Null, |(receipt, reviewer, at)| {
                json!({
                    "decision": receipt.decision, "head": receipt.head, "scope": receipt.scope,
                    "open_findings": receipt.open_findings, "reviewer": reviewer, "at": at,
                    "at_head": receipt.head == pull.head,
                })
            });
    json!({
        "event": "review_audit_pull_request",
        "repository": Repo::of(reference).to_string(),
        "pull_request": reference.to_string(),
        "outcome": if pull.merged { "merged" } else { "closed_unmerged" },
        "merged_at": pull.merged_at,
        "closed_at": pull.closed_at,
        "head": pull.head,
        "author": pull.author,
        "findings": audited.findings.len(),
        "evidence_complete": audited.incomplete.is_empty(),
        "incomplete": audited.incomplete,
        "unreadable_dispositions": audited.declared.unreadable,
        "unmatched_dispositions": audited.declared.dispositions.len() - audited.matched,
        "receipt": receipt,
        "_schema": schema_ref(PULL),
    })
}

#[derive(Default)]
struct Totals {
    merged: u64,
    unmerged: u64,
    counts: BTreeMap<&'static str, u64>,
    incomplete: Vec<String>,
}

impl Totals {
    fn add(&mut self, pull: &ClosedPullRequest, audited: &Audited) {
        if pull.merged {
            self.merged += 1;
        } else {
            self.unmerged += 1;
        }
        if !audited.incomplete.is_empty() {
            self.incomplete.push(format!("#{}", pull.number));
        }
        for finding in &audited.findings {
            *self.counts.entry("total").or_default() += 1;
            for key in ["timing", "adjudication"] {
                if let Some(word) = finding[key].as_str() {
                    let word = match word {
                        "unknown" if key == "timing" => "unknown_timing",
                        "pre_merge" => "pre_merge",
                        "post_merge" => "post_merge",
                        "unmerged" => "unmerged",
                        "adjudicated" => "adjudicated",
                        "unadjudicated" => "unadjudicated",
                        _ => "unknown",
                    };
                    *self.counts.entry(word).or_default() += 1;
                }
            }
            if finding["blocking"] == true {
                *self.counts.entry("blocking_pre_merge").or_default() += 1;
            }
        }
    }

    fn line(&self, request: &Request, read: &Read, replayed: bool) -> Value {
        let count = |key: &str| self.counts.get(key).copied().unwrap_or(0);
        let findings: Map<String, Value> = [
            "total",
            "pre_merge",
            "post_merge",
            "unmerged",
            "unknown_timing",
            "blocking_pre_merge",
            "adjudicated",
            "unadjudicated",
            "unknown",
        ]
        .into_iter()
        .map(|key| (key.to_owned(), json!(count(key))))
        .collect();
        json!({
            "event": "review_audit",
            "repository": request.repo.to_string(),
            "source": if replayed { "observations" } else { "github" },
            "pull_request_limit": request.limit,
            "pull_requests": {
                "read": read.pulls.len(), "merged": self.merged, "closed_unmerged": self.unmerged,
            },
            "pull_requests_complete": read.complete,
            "incomplete_pull_requests": self
                .incomplete
                .iter()
                .map(|number| format!("{}{number}", request.repo))
                .collect::<Vec<_>>(),
            "complete": read.complete && self.incomplete.is_empty(),
            "findings": findings,
            "forge_writes": 0,
            "_schema": schema_ref(SUMMARY),
        })
    }
}

/// A line of the audit as prose.
pub fn prose(line: &Value) -> String {
    let hs = human::hs;
    match line["event"].as_str() {
        Some("review_finding") => format!(
            "{} {} {} on {}: {}, {}, {}.",
            hs(&line["timing"]),
            hs(&line["kind"]),
            hs(&line["finding"]),
            hs(&line["pull_request"]),
            hs(&line["resolution"]),
            hs(&line["adjudication"]),
            if line["blocking"] == true {
                "blocking at merge"
            } else {
                "not blocking at merge"
            },
        ),
        Some("review_audit_pull_request") => format!(
            "{} ({}): {} findings; evidence {}.",
            hs(&line["pull_request"]),
            hs(&line["outcome"]),
            hs(&line["findings"]),
            if line["evidence_complete"] == true {
                "complete"
            } else {
                "incomplete"
            },
        ),
        _ => format!(
            "Review audit of {} ({}): {} pull requests, {} findings ({} adjudicated, {} unadjudicated, {} unknown); {}.",
            hs(&line["repository"]),
            hs(&line["source"]),
            hs(&line["pull_requests"]["read"]),
            hs(&line["findings"]["total"]),
            hs(&line["findings"]["adjudicated"]),
            hs(&line["findings"]["unadjudicated"]),
            hs(&line["findings"]["unknown"]),
            if line["complete"] == true {
                "complete"
            } else {
                "incomplete: some evidence was not read"
            },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "3333333333333333333333333333333333333333";

    fn read(object: &Value) -> Option<Disposition> {
        let Value::Object(object) = object else {
            panic!("an object");
        };
        disposition(object, &IssueRef::parse("o/r#5").expect("a reference"))
    }

    fn base(kind: &str, evidence: &str) -> Value {
        json!({
            "_schema": {"id": DISPOSITION, "version": "1.0.0"},
            "pull_request": "O/R#5", "finding": "PRRT_1",
            "disposition": kind, "evidence": evidence,
        })
    }

    #[test]
    fn a_well_formed_disposition_is_read() {
        let found = read(&base("fixed", SHA)).expect("a disposition");
        assert_eq!(
            (
                found.finding.as_str(),
                found.kind.as_str(),
                found.evidence.as_str()
            ),
            ("PRRT_1", "fixed", SHA)
        );
        assert!(read(&base("exception", "accepted, see o/r#9")).is_some());
    }

    /// Anything but exactly the schema's object is no disposition: an extra
    /// or missing member, another version or pull request, an unknown kind,
    /// empty evidence, or `fixed` evidence that is not a full commit SHA.
    #[test]
    fn a_disposition_must_be_exactly_its_object() {
        let mut extra = base("fixed", SHA);
        extra["note"] = json!("x");
        let mut missing = base("fixed", SHA);
        missing
            .as_object_mut()
            .expect("an object")
            .remove("evidence");
        let mut version = base("fixed", SHA);
        version["_schema"]["version"] = json!("2.0.0");
        let mut other = base("fixed", SHA);
        other["pull_request"] = json!("o/r#6");
        for object in [
            extra,
            missing,
            version,
            other,
            base("wontfix", "x"),
            base("superseded", " "),
            base("fixed", "abc"),
            base("fixed", &"ab".repeat(20).to_ascii_uppercase()),
        ] {
            assert!(read(&object).is_none(), "{object}");
        }
    }
}
