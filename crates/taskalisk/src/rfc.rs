//! `taskalisk rfc`: drafts one task issue for each row of an RFC's task table
//! (flyingrobots/taskalisk#142). It reads one local file and writes nothing
//! to GitHub; filing a draft is `taskalisk create`, a separate approved step.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use issue_dag_core::{IssueRef, Repo};
use serde_json::{Value, json};

use crate::cli::{self, SECRETS, TOOL, VERSION, usage};
use crate::parley::{self, Run, Start, StartupFailure, schemas};
use crate::{human, render, replay};

mod draft;

pub const COMMAND: &str = "rfc";
const RESULT: (&str, &str) = ("taskalisk.rfc_draft", "1.0.0");
const DESCRIBED: [((&str, &str), &str); 3] = [
    (
        RESULT,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.rfc_draft.schema.json"),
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
const INTENT: &str = "Draft one task issue for each row of an RFC's task table with --rfc FILE --repo OWNER/REPO; --filed ROW=OWNER/REPO#N names a row already filed. Nothing is written to GitHub.";

struct Request {
    file: String,
    repo: Repo,
    filed: BTreeMap<String, IssueRef>,
}

fn parse(args: &[String]) -> Result<(Option<Request>, bool), StartupFailure> {
    let (mut help, mut human) = (false, false);
    let (mut file, mut repo) = (None, None);
    let mut filed = BTreeMap::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = cli::split(arg);
        match flag {
            "--help" | "-h" if inline.is_none() => help = true,
            "--human" | "--humanize" if inline.is_none() => human = true,
            "--rfc" | "--repo" | "--filed" => {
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
    Ok((Some(Request { file, repo, filed }), human))
}

fn effects(input: &str) -> Value {
    json!({"reads": [input], "writes": [], "network": false, "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, schemas_requested: bool) {
    let mut effects = effects("<rfc>");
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
    if shown
        .as_deref()
        .is_some_and(|path| secrets.iter().any(|secret| path.contains(secret)))
    {
        return parley::startup_failed(
            TOOL,
            VERSION,
            &StartupFailure {
                code: "startup.secret_in_path",
                problem: "the RFC path contains a declared secret".to_owned(),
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
            (Some(r), Some(path)) => json!({"command": COMMAND, "question": {
                "rfc": path, "repo": r.repo.to_string(),
                "filed": r.filed.iter().map(|(row, issue)| (row.clone(), json!(issue.to_string()))).collect::<serde_json::Map<_, _>>()
            }}),
            _ => json!({"discovery": "help", "command": COMMAND}),
        },
        inputs: shown
            .iter()
            .map(|path| json!({"path": path, "role": "rfc"}))
            .collect(),
        effects: effects(shown.as_deref().unwrap_or("<rfc>")),
        secrets: secrets.to_vec(),
        secret_names,
        human: render_human.then_some(prose as parley::Human),
        retention: 50,
    };
    let mut run = match Run::start_with_input(start, stdout, stderr, file.as_deref()) {
        Ok(run) => run,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human_asked, secrets, stderr);
        }
    };
    match (request, file, shown) {
        (Some(request), Some(file), Some(shown)) => execute(&mut run, &request, &file, &shown),
        _ => describe(&mut run, true),
    }
    run.end()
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

fn prose(line: &Value) -> Option<String> {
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
