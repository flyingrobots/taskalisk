//! `taskalisk admit OWNER/REPO#N --head SHA`: merge admission for the exact
//! full candidate head (flyingrobots/taskalisk#313).
//!
//! A trusted required check runs this command for the candidate head it
//! publishes on, and fails unless the review evidence covers the complete
//! candidate. It reads what `taskalisk gate` reads
//! (flyingrobots/taskalisk#256) and binds it to three things:
//!
//! - the expected head: the pull request's head must be `--head`, and must
//!   not move before the last read;
//! - the required-review roster: each `--require-reviewer` must have their
//!   own trusted receipt for the head, `READY`, scope `full`, with no open
//!   finding;
//! - the declared scope: the latest trusted receipt for the head must be a
//!   `taskalisk.review_receipt` 1.1.0 with scope `full` and no open finding.
//!   A delta review, or a 1.0.0 receipt that declares no scope, never
//!   admits.
//!
//! The command exits 0 when admitted and 1 when refused, with every refusal
//! in the result. It reads GitHub only, and never merges.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

use issue_dag_core::{Identity, IssueRef, Repo};
use issue_dag_gh::{GhForge, PullRequestGate};
use serde_json::{Value, json};

use crate::axio_shadow;
use crate::cli::{self, SECRETS, TOOL, VERSION};
use crate::gate::{self, Request, Review};
use crate::human;
use crate::parley::{self, Run, Start, StartupFailure, schema_ref, schemas};

pub const COMMAND: &str = "admit";
const RESULT: (&str, &str) = ("taskalisk.merge_admission", "1.0.0");
const SCHEMA: &str =
    include_str!("../../../skills/taskalisk/schemas/taskalisk.merge_admission.schema.json");
const ERROR_SCHEMA: &str = include_str!("../schemas/parley.error.schema.json");
const STARTUP_SCHEMA: &str = include_str!("../schemas/parley.startup.failed.schema.json");
const INTENT: &str = "Decide merge admission for one pull request at the exact expected head: a full-scope READY review receipt with every finding adjudicated, each required reviewer's own such receipt, and passing trusted CI, all for that head. Exits 1 when refused; never merges";
const USAGE: &str = "use taskalisk admit OWNER/REPO#N --head SHA [--require-reviewer LOGIN]... [--check NAME]... [--trust LOGIN]...";

struct Arguments {
    request: Request,
    head: String,
    roster: Vec<String>,
    ignored: BTreeSet<String>,
}

fn is_sha(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn parse(args: &[String]) -> Result<Option<Arguments>, StartupFailure> {
    let usage = |problem: String| StartupFailure {
        code: "startup.arguments_invalid",
        problem,
        remedy: USAGE.into(),
    };
    let (mut reference, mut head) = (None, None);
    let (mut trust, mut roster, mut ignored) = (Vec::new(), Vec::new(), BTreeSet::new());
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
            "--head" | "--trust" | "--require-reviewer" | "--check" => {
                let value = inline
                    .or_else(|| args.next().map(String::as_str))
                    .filter(|value| !value.is_empty() && !value.starts_with("--"))
                    .ok_or_else(|| usage(format!("{flag} expects a value")))?;
                match flag {
                    "--head" => {
                        if head.replace(value.to_owned()).is_some() {
                            return Err(usage("give one --head".into()));
                        }
                    }
                    "--trust" => trust.push(value.to_ascii_lowercase()),
                    "--require-reviewer" => roster.push(value.to_owned()),
                    _ => {
                        ignored.insert(value.to_owned());
                    }
                }
            }
            _ if !arg.starts_with('-') => {
                if reference.replace(arg.as_str()).is_some() {
                    return Err(usage("give one pull request".into()));
                }
            }
            _ => return Err(usage(format!("unrecognized admit argument {arg}"))),
        }
    }
    if json && human {
        return Err(usage("--json and --human contradict each other".into()));
    }
    if help {
        return Ok(None);
    }
    let text = reference.ok_or_else(|| usage("give the pull request as OWNER/REPO#N".into()))?;
    let pull_request = IssueRef::parse(text)
        .ok_or_else(|| usage(format!("{text} is not an OWNER/REPO#N pull request")))?;
    let head = head.ok_or_else(|| {
        usage(
            "give the candidate head with --head SHA, the commit the check is published on".into(),
        )
    })?;
    if !is_sha(&head) {
        return Err(usage(format!(
            "--head {head} is not a full lowercase 40-character commit SHA"
        )));
    }
    Ok(Some(Arguments {
        request: Request {
            pull_request,
            trust,
        },
        head,
        roster,
        ignored,
    }))
}

fn effects() -> Value {
    json!({"reads": ["GitHub"], "writes": [], "network": true, "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, include_errors: bool) {
    let mut effect = effects();
    effect["bookkeeping"] = run.bookkeeping();
    let emits = [RESULT, schemas::ERROR, schemas::STARTUP_FAILED];
    run.describe(
        json!({
            "event": "command", "name": COMMAND, "intent": INTENT, "effects": effect,
            "secrets": SECRETS,
            "emits": emits.map(|(id, version)| json!({"id": id, "version": version})),
        }),
        schemas::COMMAND,
    );
    let receipt = "taskalisk.review_receipt";
    let mut output = vec![(RESULT, SCHEMA)];
    if include_errors {
        output.extend([
            ((receipt, "1.0.0"), gate::RECEIPT_SCHEMA),
            ((receipt, "1.1.0"), gate::RECEIPT_SCHEMA_1_1),
            (schemas::ERROR, ERROR_SCHEMA),
            (schemas::STARTUP_FAILED, STARTUP_SCHEMA),
        ]);
    }
    for ((id, version), text) in output {
        let schema = serde_json::from_str::<Value>(text).unwrap_or_default();
        run.describe(
            json!({"event": "schema", "id": id, "version": version, "schema": schema}),
            schemas::SCHEMA,
        );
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
    let human = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--human" | "--humanize"));
    let arguments = match parse(args) {
        Ok(arguments) => arguments,
        Err(error) => return parley::startup_failed(TOOL, VERSION, &error, human, secrets, stderr),
    };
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
        resolved: arguments.as_ref().map_or_else(
            || json!({"discovery": "help", "command": COMMAND}),
            |a| {
                json!({"command": COMMAND, "question": {
                    "pull_request": a.request.pull_request.to_string(),
                    "head": a.head,
                    "require_reviewer": a.roster,
                    "check": a.ignored,
                    "trust": a.request.trust,
                }})
            },
        ),
        inputs: Vec::new(),
        effects: effects(),
        secrets: secrets.to_vec(),
        secret_names,
        human: human.then_some(human::render as parley::Human),
        retention: 50,
    };
    let mut run = match Run::start(start, stdout, stderr) {
        Ok(run) => run,
        Err(error) => return parley::startup_failed(TOOL, VERSION, &error, human, secrets, stderr),
    };
    let status = if let Some(arguments) = arguments {
        admit(&mut run, &arguments)
    } else {
        describe(&mut run, true);
        0
    };
    run.end_with(status)
}

/// The review fields the result reports, of the whole review or of one
/// roster member.
fn review_fields(review: &Review) -> Value {
    let found = review.receipt.as_ref();
    json!({
        "status": review.status,
        "decision": found.map(|(r, _, _)| &r.decision),
        "receipt_head": found.map(|(r, _, _)| &r.head),
        "reviewer": found.map(|(_, login, _)| login),
        "scope": found.and_then(|(r, _, _)| r.scope.as_ref()),
        "open_findings": found.and_then(|(r, _, _)| r.open_findings),
    })
}

/// Whether a review admits the head: its latest trusted receipt is for
/// this head, `READY`, of the full candidate, with no open finding.
fn complete(review: &Review) -> bool {
    review.status == "current"
        && review.receipt.as_ref().is_some_and(|(r, _, _)| {
            r.decision == "READY"
                && r.scope.as_deref() == Some("full")
                && r.open_findings == Some(0)
        })
}

/// The pull request as read, without the checks named with `--check`:
/// the admission check's own run is in progress while it reads, so it
/// must not gate itself.
fn without(observed: &PullRequestGate, ignored: &BTreeSet<String>) -> PullRequestGate {
    let mut observed = observed.clone();
    observed
        .checks
        .retain(|check| !ignored.contains(&check.name));
    observed
        .required
        .retain(|(name, _)| !ignored.contains(name));
    observed
}

fn admit(run: &mut Run<'_>, arguments: &Arguments) -> u8 {
    let reference = &arguments.request.pull_request;
    let forge = GhForge::new(Repo::of(reference));
    let number = u64::from(reference.number());
    run.step(
        "read the pull request's merge-gate inputs",
        "the reads of taskalisk gate: the head, author, threads, review requests, comments page by page, the head commit's checks by SHA and the base branch's required checks",
        Some(json!({"pull_request": reference.to_string(), "expected_head": arguments.head})),
    );
    let observed = match forge.pull_request_gate(number) {
        Ok(observed) => without(&observed, &arguments.ignored),
        Err(error) => {
            gate::failed(run, &error);
            return 2;
        }
    };
    let review = match gate::review(&forge, &arguments.request, &observed, None) {
        Ok(review) => review,
        Err(error) => {
            gate::failed(run, &error);
            return 2;
        }
    };
    let mut roster = Vec::new();
    for login in &arguments.roster {
        let who = Identity::of_entry(login);
        match gate::review(&forge, &arguments.request, &observed, Some(&who)) {
            Ok(member) => roster.push((login.clone(), member)),
            Err(error) => {
                gate::failed(run, &error);
                return 2;
            }
        }
    }
    run.step(
        "read the head again",
        "the evidence must belong to the head the check is published on; a head that moved after the reads is refused",
        Some(json!({"head": observed.head})),
    );
    let head_now = match forge.pull_request_head(number) {
        Ok(head) => head,
        Err(error) => {
            gate::failed(run, &error);
            return 2;
        }
    };
    let shadow_evidence = axio_shadow::is_enabled().then(|| {
        let shadow_review = axio_shadow::ReviewEvidence {
            status: review.status,
            receipt: review.receipt.clone(),
        };
        let shadow_roster: Vec<(String, axio_shadow::ReviewEvidence)> = roster
            .iter()
            .map(|(login, member)| {
                (
                    login.clone(),
                    axio_shadow::ReviewEvidence {
                        status: member.status,
                        receipt: member.receipt.clone(),
                    },
                )
            })
            .collect();
        (shadow_review, shadow_roster)
    });
    let line = line(arguments, &observed, review, roster, &head_now);
    let admitted = line["admitted"] == true;
    if let Some((shadow_review, shadow_roster)) = shadow_evidence {
        let legacy_refusals: Vec<String> = line["refusals"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|value| value.as_str().map(str::to_owned))
            .collect();
        axio_shadow::maybe_run(&axio_shadow::ShadowInput {
            reference,
            expected_head: &arguments.head,
            head_now: &head_now,
            observed: &observed,
            ignored_checks: &arguments.ignored,
            review: &shadow_review,
            roster: &shadow_roster,
            trust: &arguments.request.trust,
            legacy_eligible: admitted,
            legacy_refusals: &legacy_refusals,
        });
    }
    run.result(line);
    u8::from(!admitted)
}

fn line(
    arguments: &Arguments,
    observed: &PullRequestGate,
    review: Review,
    roster: Vec<(String, Review)>,
    head_now: &str,
) -> Value {
    let reference = &arguments.request.pull_request;
    let fields = review_fields(&review);
    let receipt = review.receipt.as_ref().map(|(r, _, _)| r.clone());
    let roster: Vec<Value> = roster
        .into_iter()
        .map(|(login, member)| {
            let mut entry = review_fields(&member);
            entry["reviewer"] = json!(login);
            entry["satisfied"] = json!(complete(&member));
            entry
        })
        .collect();
    let gate = gate::line(reference, observed, review);
    let mut refusals = Vec::new();
    let mut refuse = |code: &'static str, when: bool| {
        if when {
            refusals.push(code);
        }
    };
    refuse("head_mismatch", observed.head != arguments.head);
    refuse("head_moved", head_now != observed.head);
    refuse("not_open", gate["state"] != "open");
    refuse("draft", observed.draft);
    let current = gate["review"]["status"] == "current";
    refuse("review_not_current", !current);
    if let (true, Some(found)) = (current, receipt.as_ref()) {
        refuse("review_not_ready", found.decision != "READY");
        refuse("review_scope_undeclared", found.scope.is_none());
        refuse("review_delta_only", found.scope.as_deref() == Some("delta"));
        refuse(
            "review_findings_open",
            found.open_findings.is_some_and(|open| open > 0),
        );
    }
    refuse(
        "required_review_pending",
        roster.iter().any(|entry| entry["satisfied"] != true),
    );
    refuse("ci_untrusted", gate["ci_trusted"] != true);
    refuse("ci_not_passed", gate["ci"] != "passed");
    refuse("unresolved_threads", observed.unresolved_threads > 0);
    refuse("open_review_requests", observed.open_review_requests > 0);
    refuse("conflicting", gate["mergeable"] == "conflicting");
    json!({
        "event": "merge_admission",
        "pull_request": reference.to_string(),
        "expected_head": arguments.head,
        "head": observed.head,
        "head_now": head_now,
        "admitted": refusals.is_empty(),
        "refusals": refusals,
        "state": gate["state"],
        "draft": observed.draft,
        "ci_trusted": gate["ci_trusted"],
        "review": fields,
        "roster": roster,
        "unresolved_threads": observed.unresolved_threads,
        "open_review_requests": observed.open_review_requests,
        "mergeable": gate["mergeable"],
        "ci": gate["ci"],
        "required_missing": gate["required_missing"],
        "ignored_checks": arguments.ignored,
        "_schema": schema_ref(RESULT),
    })
}

/// The result line as prose.
pub fn prose(line: &Value) -> String {
    let hs = human::hs;
    let refusals: Vec<String> = line["refusals"]
        .as_array()
        .into_iter()
        .flatten()
        .map(hs)
        .collect();
    let verdict = if refusals.is_empty() {
        "admitted".to_owned()
    } else {
        format!("refused ({})", refusals.join(", "))
    };
    format!(
        "Merge admission of {} at {}: {verdict}; review {} {} scope {} with {} open findings; ci {}.",
        hs(&line["pull_request"]),
        hs(&line["expected_head"]),
        hs(&line["review"]["status"]),
        hs(&line["review"]["decision"]),
        hs(&line["review"]["scope"]),
        hs(&line["review"]["open_findings"]),
        hs(&line["ci"]),
    )
}
