//! This module owns the offline neighborhood command and its Parley envelope.

use std::io::Write;
use std::path::Path;

use issue_dag_core::IssueRef;
use serde_json::{Value, json};

use crate::cli::{self, SECRETS, TOOL, VERSION};
use crate::parley::{self, Run, Start, StartupFailure, schema_ref, schemas};
use crate::{human, replay};

mod graph;

pub const COMMAND: &str = "neighborhood";
const RESULT: (&str, &str) = ("taskalisk.neighborhood", "1.0.0");
const USAGE: &str = "taskalisk neighborhood --from-dag FILE --focus OWNER/REPO#N [--limit N]";
const DEFAULT_LIMIT: usize = 20;
const MAX_LIMIT: usize = 50;

struct Request<'a> {
    file: &'a str,
    focus: IssueRef,
    limit: usize,
}

fn usage(problem: impl Into<String>) -> StartupFailure {
    StartupFailure {
        code: "startup.arguments_invalid",
        problem: problem.into(),
        remedy: format!("use {USAGE}"),
    }
}

fn parse(args: &[String]) -> Result<Option<Request<'_>>, StartupFailure> {
    let (mut file, mut focus, mut limit) = (None, None, None);
    let (mut help, mut json, mut human) = (false, false, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = cli::split(arg);
        let slot = match flag {
            "--from-dag" => &mut file,
            "--focus" => &mut focus,
            "--limit" => &mut limit,
            "--help" | "-h" | "--json" | "--human" | "--humanize" if inline.is_none() => {
                help |= matches!(flag, "--help" | "-h");
                json |= flag == "--json";
                human |= matches!(flag, "--human" | "--humanize");
                continue;
            }
            _ => return Err(usage(format!("unrecognized neighborhood argument {arg}"))),
        };
        if slot.is_some() {
            return Err(usage(format!("give {flag} once")));
        }
        *slot = Some(
            inline
                .or_else(|| args.next().map(String::as_str))
                .filter(|s| !s.is_empty() && !s.starts_with("--"))
                .ok_or_else(|| usage(format!("{flag} expects a value")))?,
        );
    }
    if json && human {
        return Err(usage("--json and --human contradict each other"));
    }
    if help {
        return Ok(None);
    }
    let limit = limit
        .map_or(Some(DEFAULT_LIMIT), |s| s.parse().ok())
        .filter(|n| (1..=MAX_LIMIT).contains(n))
        .ok_or_else(|| usage(format!("--limit must be between 1 and {MAX_LIMIT}")))?;
    Ok(Some(Request {
        file: file.ok_or_else(|| usage("give --from-dag FILE"))?,
        focus: focus
            .and_then(IssueRef::parse)
            .ok_or_else(|| usage("give --focus OWNER/REPO#N"))?,
        limit,
    }))
}

fn effects(path: &str) -> Value {
    json!({"reads": [path], "writes": [], "network": false, "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, errors: bool) {
    let descriptions = [
        (
            RESULT,
            include_str!("../../../skills/taskalisk/schemas/taskalisk.neighborhood.schema.json"),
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
    let mut effects = effects("<dag.json>");
    effects["bookkeeping"] = run.bookkeeping();
    let intent = format!(
        "{USAGE} shows declared predecessors and the effect of completing the focus on direct successors in a saved dag.json, offline. Each list defaults to {DEFAULT_LIMIT} entries (1 to {MAX_LIMIT})."
    );
    run.describe(
        json!({
            "event": "command", "name": COMMAND, "intent": intent, "effects": effects,
            "secrets": SECRETS, "emits": descriptions.map(|(schema, _)| schema_ref(schema)),
        }),
        schemas::COMMAND,
    );
    for ((id, version), text) in descriptions.into_iter().take(if errors { 3 } else { 1 }) {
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
    let request = match parse(args) {
        Ok(request) => request,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human, secrets, stderr);
        }
    };
    let file = request.as_ref().map(|r| cwd.join(r.file));
    let shown = file.as_ref().map(|path| cli::relative(path, cwd));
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
                    "dag": shown, "focus": r.focus.to_string(), "limit": r.limit
                }})
            },
        ),
        inputs: shown
            .iter()
            .map(|path| json!({"path": path, "role": "graph"}))
            .collect(),
        effects: effects(shown.as_deref().unwrap_or("<dag.json>")),
        secrets: secrets.to_vec(),
        secret_names,
        human: human.then_some(human::render as parley::Human),
        retention: 50,
    };
    let mut run = match Run::start_with_input(start, stdout, stderr, file.as_deref()) {
        Ok(run) => run,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human, secrets, stderr);
        }
    };
    match (request, file) {
        (Some(request), Some(file)) => query(&mut run, &request, &file),
        _ => describe(&mut run, true),
    }
    run.end()
}

fn query(run: &mut Run<'_>, request: &Request<'_>, file: &Path) {
    let Some(text) = replay::read(run, "--from-dag", "dag", file) else {
        return;
    };
    match graph::report(&text, &request.focus, request.limit) {
        Ok(line) => run.result(line),
        Err(graph::Error::Invalid(reason)) => run.error(
            "dag.invalid",
            reason,
            Some("use an intact taskalisk.dag 1.0.0 file from a successful plan"),
            Some(false),
            None,
        ),
        Err(graph::Error::Missing) => run.error(
            "neighborhood.focus_missing",
            "the graph does not contain the requested open issue",
            Some("choose an open issue in this capture"),
            Some(false),
            Some(json!({"focus": request.focus.to_string()})),
        ),
    }
}
