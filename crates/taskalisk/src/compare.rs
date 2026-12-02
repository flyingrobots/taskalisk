//! Read-only comparison of one recorded bundle under two planning profiles.

use std::io::Write;
use std::path::Path;

use issue_dag_core::{Outcome, PlanningProfile, RecordedForge, plan_with_profile};
use serde_json::json;

use crate::cli::{self, SECRETS, TOOL, VERSION};
use crate::parley::{self, Run, Start, StartupFailure, schemas};
use crate::{human, replay, sha256};

mod report;

const COMMAND: &str = "compare-plans";
const RESULT: (&str, &str) = ("taskalisk.plan_comparison", "1.0.0");
const RESULT_WITH_EDGES: (&str, &str) = ("taskalisk.plan_comparison", "1.1.0");
const RESULT_WITH_HOLDS: (&str, &str) = ("taskalisk.plan_comparison", "1.2.0");
const INTENT: &str =
    "Compare two named planning profiles against the same recorded bundle (no GitHub or git reads)";
const DESCRIBED: [(&str, &str); 5] = [
    (
        RESULT.0,
        include_str!("../../../skills/taskalisk/schemas/taskalisk.plan_comparison.schema.json"),
    ),
    (
        RESULT_WITH_EDGES.0,
        include_str!(
            "../../../skills/taskalisk/schemas/taskalisk.plan_comparison.v1.1.0.schema.json"
        ),
    ),
    (
        RESULT_WITH_HOLDS.0,
        include_str!(
            "../../../skills/taskalisk/schemas/taskalisk.plan_comparison.v1.2.0.schema.json"
        ),
    ),
    (
        "parley.error",
        include_str!("../schemas/parley.error.schema.json"),
    ),
    (
        "parley.startup.failed",
        include_str!("../schemas/parley.startup.failed.schema.json"),
    ),
];

struct Request<'a> {
    bundle: &'a str,
    before: PlanningProfile,
    after: PlanningProfile,
}

fn parse(args: &[String]) -> Result<Option<Request<'_>>, StartupFailure> {
    let usage = |problem: String| StartupFailure {
        code: "startup.arguments_invalid",
        problem,
        remedy: "use taskalisk compare-plans --from-bundle FILE --before PROFILE --after PROFILE"
            .into(),
    };
    let (mut bundle, mut before, mut after) = (None, None, None);
    let (mut help, mut json, mut human) = (false, false, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = cli::split(arg);
        let slot = match flag {
            "--from-bundle" => &mut bundle,
            "--before" => &mut before,
            "--after" => &mut after,
            "--help" | "-h" | "--json" | "--human" | "--humanize" if inline.is_none() => {
                help |= matches!(flag, "--help" | "-h");
                json |= flag == "--json";
                human |= matches!(flag, "--human" | "--humanize");
                continue;
            }
            _ => return Err(usage(format!("unrecognized comparison argument {arg}"))),
        };
        if slot.is_some() {
            return Err(usage(format!("give {flag} once")));
        }
        *slot = Some(
            inline
                .or_else(|| args.next().map(String::as_str))
                .filter(|value| !value.is_empty() && !value.starts_with("--"))
                .ok_or_else(|| usage(format!("{flag} expects a value")))?,
        );
    }
    if json && human {
        return Err(usage("--json and --human contradict each other".into()));
    }
    if help {
        return Ok(None);
    }
    let profile = |value: Option<&str>, flag: &str| {
        let name = value.ok_or_else(|| usage(format!("give {flag} PROFILE")))?;
        PlanningProfile::named(name)
            .ok_or_else(|| usage(format!("unsupported planning profile {name}")))
    };
    Ok(Some(Request {
        bundle: bundle.ok_or_else(|| usage("give --from-bundle FILE".into()))?,
        before: profile(before, "--before")?,
        after: profile(after, "--after")?,
    }))
}

fn effects(path: &str) -> serde_json::Value {
    json!({"reads": [path], "writes": [], "network": false, "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, errors: bool) {
    let described = if errors {
        &DESCRIBED[..]
    } else {
        &DESCRIBED[..3]
    };
    let emits: Vec<_> = described
        .iter()
        .map(|(id, text)| json!({"id": id, "version": cli::schema_version(text)}))
        .collect();
    let mut effects = effects("<bundle>");
    effects["bookkeeping"] = run.bookkeeping();
    run.describe(
        json!({"event": "command", "name": COMMAND, "intent": INTENT,
               "effects": effects, "secrets": SECRETS, "emits": emits}),
        schemas::COMMAND,
    );
    for (id, text) in described {
        let schema: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        run.describe(
            json!({"event": "schema", "id": id, "version": cli::schema_version(text), "schema": schema}),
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
    let human_asked = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--human" | "--humanize"));
    let request = match parse(args) {
        Ok(request) => request,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human_asked, secrets, stderr);
        }
    };
    let file = request.as_ref().map(|r| cwd.join(r.bundle));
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
        resolved: match (request.as_ref(), shown.as_deref()) {
            (Some(r), Some(path)) => json!({"command": COMMAND, "question": {
                "bundle": path, "before": r.before.id(), "after": r.after.id()
            }}),
            _ => json!({"discovery": "help", "command": COMMAND}),
        },
        inputs: shown
            .iter()
            .map(|path| json!({"path": path, "role": "observations"}))
            .collect(),
        effects: effects(shown.as_deref().unwrap_or("<bundle>")),
        secrets: secrets.to_vec(),
        secret_names,
        human: human_asked.then_some(human::render as parley::Human),
        retention: 50,
    };
    let mut run = match Run::start_with_input(start, stdout, stderr, file.as_deref()) {
        Ok(run) => run,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human_asked, secrets, stderr);
        }
    };
    match (request, file) {
        (Some(request), Some(file)) => compare(&mut run, &request, &file),
        _ => describe(&mut run, true),
    }
    run.end()
}

fn compare(run: &mut Run<'_>, request: &Request<'_>, file: &Path) {
    let Some(text) = replay::read(run, "--from-bundle", "bundle", file) else {
        return;
    };
    let Some(bundle) = replay::load_bundle(run, &text) else {
        return;
    };
    let forge = RecordedForge::new(&bundle.observations);
    let evaluation = |profile| plan_with_profile(&bundle.parameters, &forge, profile);
    let outcomes = evaluation(request.before)
        .and_then(|before| evaluation(request.after).map(|after| (before, after)));
    let (before, after) = match outcomes {
        Ok(outcomes) => outcomes,
        Err(missing) => {
            replay::missing_observation(run, &missing);
            return;
        }
    };
    for outcome in [&before, &after] {
        match outcome {
            Outcome::Incomplete { unavailable, .. } => {
                return replay::unavailable(run, unavailable);
            }
            Outcome::Rejected(reason) => {
                run.error(
                    "compare.rejected",
                    &cli::one_sentence(&format!(
                        "a comparison profile rejected the bundle: {reason:?}"
                    )),
                    Some("check the bundle's recorded planning parameters"),
                    Some(false),
                    None,
                );
                return;
            }
            Outcome::Planned { .. } | Outcome::Invalid { .. } => {}
        }
    }
    run.result(report::comparison(
        request,
        &sha256::hex(text.as_bytes()),
        &bundle.parameters.capacities,
        &before,
        &after,
    ));
}
