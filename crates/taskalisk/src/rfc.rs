//! `taskalisk rfc`: drafts one task issue for each row of an RFC's task table
//! (flyingrobots/taskalisk#142). It reads one local file and writes nothing
//! to GitHub; filing a draft is `taskalisk create`, a separate approved step.
//! With `--issues FILE` it instead reports each row against the issues
//! drafted from it (flyingrobots/taskalisk#239), reading that file as well.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use issue_dag_core::{IssueRef, Repo};
use serde_json::{Value, json};

use crate::cli::{self, SECRETS, TOOL, VERSION, usage};
use crate::parley::{self, Run, Start, StartupFailure, schemas};
use crate::{human, render, replay};

mod draft;
mod drift;

pub const COMMAND: &str = "rfc";
const RESULT: (&str, &str) = ("taskalisk.rfc_draft", "1.0.0");
const DRIFT: (&str, &str) = ("taskalisk.rfc_drift", "1.0.0");
const DESCRIBED: [((&str, &str), &str); 4] = [
    (
        RESULT,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.rfc_draft.schema.json"),
    ),
    (
        DRIFT,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.rfc_drift.schema.json"),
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
const INTENT: &str = "Draft one task issue for each row of an RFC's task table with --rfc FILE --repo OWNER/REPO; --filed ROW=OWNER/REPO#N names a row already filed. With --issues FILE (a JSON array of {number, body}, as gh issue list --json number,body prints) report each row as current, drifted from its issue, or unfiled, and each issue whose row was removed. Nothing is written to GitHub.";

struct Request {
    file: String,
    repo: Repo,
    filed: BTreeMap<String, IssueRef>,
    issues: Option<String>,
}

fn parse(args: &[String]) -> Result<(Option<Request>, bool), StartupFailure> {
    let (mut help, mut human) = (false, false);
    let (mut file, mut repo, mut issues) = (None, None, None);
    let mut filed = BTreeMap::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = cli::split(arg);
        match flag {
            "--help" | "-h" if inline.is_none() => help = true,
            "--human" | "--humanize" if inline.is_none() => human = true,
            "--rfc" | "--repo" | "--filed" | "--issues" => {
                let value = inline
                    .or_else(|| args.next().map(String::as_str))
                    .filter(|value| !value.is_empty() && !value.starts_with("--"))
                    .ok_or_else(|| usage(format!("{flag} expects a value")))?;
                match flag {
                    "--rfc" if file.replace(value.to_owned()).is_some() => {
                        return Err(usage("give --rfc once"));
                    }
                    "--repo" if repo.replace(value).is_some() => {
                        return Err(usage("give --repo once"));
                    }
                    "--issues" if issues.replace(value.to_owned()).is_some() => {
                        return Err(usage("give --issues once"));
                    }
                    "--filed" => {
                        let (row, issue) = value
                            .split_once('=')
                            .and_then(|(row, issue)| Some((row.trim(), IssueRef::parse(issue)?)))
                            .filter(|(row, _)| !row.is_empty())
                            .ok_or_else(|| usage("--filed expects ROW=OWNER/REPO#N"))?;
                        if filed.insert(row.to_owned(), issue).is_some() {
                            return Err(usage(format!("--filed names row {row} twice")));
                        }
                    }
                    _ => {}
                }
            }
            _ => return Err(usage(format!("unrecognized argument {arg} for rfc"))),
        }
    }
    if help {
        return Ok((None, human));
    }
    let file = file.ok_or_else(|| usage("rfc requires --rfc FILE"))?;
    let repo = repo
        .and_then(Repo::parse)
        .ok_or_else(|| usage("rfc requires --repo OWNER/REPO"))?;
    if issues.is_some() && !filed.is_empty() {
        return Err(usage(
            "--issues reports drift and --filed drafts; give one of them",
        ));
    }
    Ok((
        Some(Request {
            file,
            repo,
            filed,
            issues,
        }),
        human,
    ))
}

fn effects(inputs: &[&str]) -> Value {
    json!({"reads": inputs, "writes": [], "network": false, "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, schemas_requested: bool) {
    let mut effects = effects(&["<rfc>", "<issues>"]);
    effects["bookkeeping"] = run.bookkeeping();
    run.describe(
        json!({
            "event": "command", "name": COMMAND, "intent": INTENT, "effects": effects,
            "secrets": SECRETS,
            "emits": DESCRIBED.iter().map(|((id, version), _)| {
                json!({"id": id, "version": version})
            }).collect::<Vec<_>>()
        }),
        schemas::COMMAND,
    );
    if schemas_requested {
        for ((id, version), schema) in DESCRIBED {
            run.describe(
                json!({
                    "event": "schema", "id": id, "version": version,
                    "schema": serde_json::from_str::<Value>(schema).expect("embedded schema")
                }),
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
    let (request, render_human) = match parse(args) {
        Ok(parsed) => parsed,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human_asked, secrets, stderr);
        }
    };
    let file = request.as_ref().map(|r| cwd.join(&r.file));
    let shown = file.as_ref().map(|path| cli::relative(path, cwd));
    let issues_file = request
        .as_ref()
        .and_then(|r| r.issues.as_ref())
        .map(|issues| cwd.join(issues));
    let issues_shown = issues_file.as_ref().map(|path| cli::relative(path, cwd));
    if shown
        .iter()
        .chain(issues_shown.iter())
        .any(|path| secrets.iter().any(|secret| path.contains(secret)))
    {
        return parley::startup_failed(
            TOOL,
            VERSION,
            &StartupFailure {
                code: "startup.secret_in_path",
                problem: "the RFC or issues path contains a declared secret".to_owned(),
                remedy: "use input names without credentials".to_owned(),
            },
            human_asked,
            secrets,
            stderr,
        );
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
        resolved: match (request.as_ref(), shown.as_deref()) {
            (Some(r), Some(path)) => {
                let mut question = json!({
                    "rfc": path, "repo": r.repo.to_string(),
                    "filed": r.filed.iter().map(|(row, issue)| (row.clone(), json!(issue.to_string()))).collect::<serde_json::Map<_, _>>()
                });
                if let Some(issues) = issues_shown.as_deref() {
                    question["issues"] = json!(issues);
                }
                json!({"command": COMMAND, "question": question})
            }
            _ => json!({"discovery": "help", "command": COMMAND}),
        },
        inputs: shown
            .iter()
            .map(|path| json!({"path": path, "role": "rfc"}))
            .chain(
                issues_shown
                    .iter()
                    .map(|path| json!({"path": path, "role": "issues"})),
            )
            .collect(),
        effects: effects(&match (shown.as_deref(), issues_shown.as_deref()) {
            (Some(rfc), Some(issues)) => vec![rfc, issues],
            (Some(rfc), None) => vec![rfc],
            _ => vec!["<rfc>"],
        }),
        secrets: secrets.to_vec(),
        secret_names,
        human: render_human.then_some(prose as parley::Human),
        retention: 50,
    };
    let protected: Vec<&Path> = file
        .as_deref()
        .into_iter()
        .chain(issues_file.as_deref())
        .collect();
    let mut run = match Run::start_with_inputs(start, stdout, stderr, &protected) {
        Ok(run) => run,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human_asked, secrets, stderr);
        }
    };
    match (request, file, shown) {
        (Some(request), Some(file), Some(shown)) => match (issues_file, issues_shown) {
            (Some(issues_file), Some(issues_shown)) => drift_report(
                &mut run,
                &request,
                (&file, &shown),
                (&issues_file, &issues_shown),
            ),
            _ => execute(&mut run, &request, &file, &shown),
        },
        _ => describe(&mut run, true),
    }
    run.end()
}

/// Reports each row of the RFC against the issues drafted from it.
fn drift_report(
    run: &mut Run<'_>,
    request: &Request,
    (file, shown): (&Path, &str),
    (issues_file, issues_shown): (&Path, &str),
) {
    let Some(text) = replay::read_input(run, "--rfc", COMMAND, file, Some(0)) else {
        return;
    };
    let Some(listed) = replay::read_input(run, "--issues", COMMAND, issues_file, Some(1)) else {
        return;
    };
    let parsed = drift::issues(&listed)
        .and_then(|issues| Ok((issues, draft::marks(&text, shown, &request.repo)?)));
    let (issues, marks) = match parsed {
        Ok(parsed) => parsed,
        Err(failure) => {
            return run.error(
                failure.code,
                &failure.problem,
                Some("correct the RFC's task table or the issues file, then report again"),
                Some(false),
                failure.detail,
            );
        }
    };
    run.step(
        &format!(
            "compared {} rows with {} issues from {issues_shown}",
            marks.len(),
            issues.len()
        ),
        "an issue is matched to the row its rfc note names; its rfc_row_sha256 note is compared with the row's hash",
        None,
    );
    for report in drift::reports(&marks, &issues, shown, &request.repo) {
        run.result(render::message_at(
            "rfc_drift",
            DRIFT.1,
            report.line(shown, &request.repo),
        ));
    }
}

fn execute(run: &mut Run<'_>, request: &Request, file: &Path, shown: &str) {
    let Some(text) = replay::read(run, "--rfc", COMMAND, file) else {
        return;
    };
    let drafted = draft::drafts(&draft::Request {
        text: &text,
        path: shown,
        repo: &request.repo,
        filed: &request.filed,
    });
    let drafts = match drafted {
        Ok(drafts) => drafts,
        Err(failure) => {
            return run.error(
                failure.code,
                &failure.problem,
                Some("correct the RFC's task table or the arguments, then draft again"),
                Some(false),
                failure.detail,
            );
        }
    };
    for draft in &drafts {
        if let Err(problem) =
            issue_dag_core::TaskDraft::new(&request.repo, &draft.title, &draft.body)
        {
            return run.error(
                "rfc.draft_invalid",
                &format!(
                    "the draft for row {} is not a valid task: {problem}",
                    draft.row
                ),
                Some("give the row a one-line Task cell"),
                Some(false),
                Some(json!({"row": draft.row})),
            );
        }
    }
    for draft in &drafts {
        run.preview(render::message_at(
            "rfc_draft",
            RESULT.1,
            draft.line(shown, &request.repo),
        ));
    }
}

fn drift_prose(line: &Value) -> String {
    let row = human::hs(&line["row"]);
    let issue = human::hs(&line["issue"]);
    let marker = human::hs(&line["marker"]);
    match line["code"].as_str() {
        Some("rfc.row_current") => format!("Row {row} is current in {issue} ({marker})"),
        Some("rfc.row_drifted") => {
            format!(
                "Row {row} drifted from {issue} ({marker}): the row changed after the issue was drafted"
            )
        }
        Some("rfc.row_unfiled") => format!("Row {row} has no filed issue ({marker})"),
        _ => format!("{issue} names a row the task table no longer has ({marker})"),
    }
}

fn prose(line: &Value) -> Option<String> {
    if line["event"] == "rfc_drift" {
        return Some(drift_prose(line));
    }
    if line["event"] != "rfc_draft" {
        return human::render(line);
    }
    let quoted = |value: &Value| human::hs(&Value::String(value.to_string()));
    let list = |value: &Value| human::texts(value).join(", ");
    let mut text = format!(
        "Draft row {}: {} ({})\n",
        human::hs(&line["row"]),
        quoted(&line["title"]),
        human::hs(&line["marker"]),
    );
    for (label, key) in [
        ("blocked by ", "blocked_by"),
        ("waits on rows ", "waits_on_rows"),
        ("unresolved: ", "unresolved"),
    ] {
        let items = list(&line[key]);
        if !items.is_empty() {
            text.push_str(label);
            text.push_str(&items);
            text.push('\n');
        }
    }
    if line["ready"] == true {
        text.push_str("ready to preview with taskalisk create\n");
    }
    text.push_str("Draft body (one JSON string per line)\n");
    for part in line["body"]
        .as_str()
        .unwrap_or_default()
        .split_inclusive('\n')
    {
        text.push_str(&quoted(&Value::from(part)));
        text.push('\n');
    }
    Some(text.trim_end().to_owned())
}
