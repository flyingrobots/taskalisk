//! Agent-side progress publication over an admitted local broker.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::cli::{SECRETS, TOOL, VERSION, usage};
use crate::parley::{self, Run, Start, schemas};
use crate::runner::{ProgressSubmissionError, post_broker_progress, valid_commit};

const COMMAND: &str = "progress";
const INTENT: &str = "Submit the current approved draft head with progress COMMIT.";

fn effects() -> Value {
    json!({
        "reads": ["agent session broker", "GitHub draft identity and head"],
        "writes": ["GitHub progress comment on the approved draft"],
        "network": true,
        "idempotent": false,
    })
}

pub fn describe(run: &mut Run<'_>) {
    let mut effects = effects();
    effects["bookkeeping"] = run.bookkeeping();
    let emits = [schemas::STEP, schemas::ERROR, schemas::STARTUP_FAILED]
        .map(|(id, version)| json!({"id": id, "version": version}));
    run.describe(
        json!({
            "event": "command",
            "name": COMMAND,
            "intent": INTENT,
            "effects": effects,
            "secrets": SECRETS,
            "emits": emits,
        }),
        schemas::COMMAND,
    );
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
    let arguments: Vec<_> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| !matches!(*arg, "--human" | "--humanize" | "--json"))
        .collect();
    let commit = match arguments.as_slice() {
        ["--help" | "-h"] => None,
        [commit] if valid_commit(commit) => Some(*commit),
        _ => {
            return parley::startup_failed(
                TOOL,
                VERSION,
                &usage("give one full commit SHA"),
                human,
                secrets,
                stderr,
            );
        }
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
        resolved: commit.map_or_else(
            || json!({"discovery": "help", "command": COMMAND}),
            |sha| json!({"command": COMMAND, "question": {"commit": sha}}),
        ),
        inputs: Vec::new(),
        effects: if commit.is_some() {
            effects()
        } else {
            json!({"reads": [], "writes": [], "network": false, "idempotent": true})
        },
        secrets: secrets.to_vec(),
        secret_names,
        human: human.then_some(crate::human::render as parley::Human),
        retention: 50,
    };
    let mut run = match Run::start(start, stdout, stderr) {
        Ok(run) => run,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human, secrets, stderr);
        }
    };
    if let Some(commit) = commit {
        publish(&mut run, commit);
    } else {
        describe(&mut run);
    }
    run.end()
}

fn publish(run: &mut Run<'_>, commit: &str) {
    let Some(socket) = std::env::var_os("TASKALISK_BROKER_SOCKET").map(PathBuf::from) else {
        run.error(
            "progress.no_grant",
            "the runner did not provide an agent broker",
            Some("run inside an approved progress session"),
            Some(false),
            None,
        );
        return;
    };
    match post_broker_progress(&socket, commit) {
        Ok(()) => run.step(
            "progress recorded",
            "the scoped broker confirmed the comment for the draft head",
            Some(json!({"commit": commit})),
        ),
        Err(ProgressSubmissionError::Refused) => run.error(
            "progress.refused",
            "the agent broker refused the progress request",
            Some("check that the grant covers the current approved draft head"),
            Some(false),
            None,
        ),
        Err(ProgressSubmissionError::NotSent) => run.error(
            "progress.not_sent",
            "the progress request did not reach the broker",
            Some("check the runner's progress session"),
            Some(false),
            None,
        ),
        Err(ProgressSubmissionError::Unconfirmed) => run.error(
            "progress.unconfirmed",
            "the agent broker did not confirm the progress comment",
            Some("check the approved draft before repeating the request"),
            Some(false),
            None,
        ),
    }
}
