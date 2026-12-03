//! Read-only cumulative merge budgets over retained planning observations.

use std::io::Write;
use std::path::Path;

use issue_dag_core::{IssueRef, Outcome, rank_with_profile};
use serde_json::{Value, json};

use crate::cli::{self, SECRETS, TOOL, VERSION};
use crate::parley::{self, Run, Start, StartupFailure, schemas};
use crate::{human, replay, sha256};

mod input;
mod order;

const COMMAND: &str = "budget-plan";
const RESULT: (&str, &str) = ("taskalisk.budget_plan", "1.0.0");
const INTENT: &str =
    "Evaluate cumulative merge budgets against a retained plan and a measured catalog";

struct Request<'a> {
    bundle: &'a str,
    catalog: &'a str,
    order: Option<Vec<IssueRef>>,
}

fn parse(args: &[String]) -> Result<Option<Request<'_>>, StartupFailure> {
    let usage = |problem: String| StartupFailure {
        code: "startup.arguments_invalid",
        problem,
        remedy: "use taskalisk budget-plan --from-bundle FILE --catalog FILE [--order ISSUE,ISSUE]"
            .into(),
    };
    let (mut bundle, mut catalog, mut order) = (None, None, None);
    let (mut help, mut json, mut human) = (false, false, false);
    let mut args = args.iter();
    while let Some(argument) = args.next() {
        let (flag, inline) = cli::split(argument);
        let slot = match flag {
            "--from-bundle" => &mut bundle,
            "--catalog" => &mut catalog,
            "--order" => &mut order,
            "--help" | "-h" | "--json" | "--human" | "--humanize" if inline.is_none() => {
                help |= matches!(flag, "--help" | "-h");
                json |= flag == "--json";
                human |= matches!(flag, "--human" | "--humanize");
                continue;
            }
            _ => {
                return Err(usage(format!(
                    "unrecognized budget-plan argument {argument}"
                )));
            }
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
    let order = order
        .map(|refs| {
            refs.split(',')
                .map(|text| {
                    IssueRef::parse(text).ok_or_else(|| {
                        usage(format!("invalid issue reference in --order: {text:?}"))
                    })
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;
    Ok(Some(Request {
        bundle: bundle.ok_or_else(|| usage("give --from-bundle FILE".into()))?,
        catalog: catalog.ok_or_else(|| usage("give --catalog FILE".into()))?,
        order,
    }))
}

fn effects(bundle: &str, catalog: &str) -> Value {
    json!({"reads": [bundle, catalog], "writes": [], "network": false, "idempotent": true})
}

pub fn describe(run: &mut Run<'_>, errors: bool) {
    let description = [
        (
            RESULT.0,
            include_str!("../../../skills/taskalisk/schemas/taskalisk.budget_plan.schema.json"),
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
    let described = if errors {
        &description[..]
    } else {
        &description[..1]
    };
    let emits: Vec<_> = described
        .iter()
        .map(|(id, text)| json!({"id": id, "version": cli::schema_version(text)}))
        .collect();
    let mut effects = effects("<bundle>", "<catalog>");
    effects["bookkeeping"] = run.bookkeeping();
    run.describe(
        json!({"event": "command", "name": COMMAND, "intent": INTENT,
        "effects": effects, "secrets": SECRETS, "emits": emits}),
        schemas::COMMAND,
    );
    for (id, text) in described {
        let schema: Value = serde_json::from_str(text).unwrap_or_default();
        run.describe(json!({"event": "schema", "id": id, "version": cli::schema_version(text), "schema": schema}), schemas::SCHEMA);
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
    let files = request
        .as_ref()
        .map(|request| (cwd.join(request.bundle), cwd.join(request.catalog)));
    let paths = files
        .as_ref()
        .map(|(bundle, catalog)| (cli::relative(bundle, cwd), cli::relative(catalog, cwd)));
    if paths.as_ref().is_some_and(|(bundle, catalog)| {
        secrets
            .iter()
            .any(|secret| bundle.contains(secret) || catalog.contains(secret))
    }) {
        return parley::startup_failed(
            TOOL,
            VERSION,
            &StartupFailure {
                code: "startup.secret_in_path",
                problem: "a selected budget input path contains a declared secret".to_owned(),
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
        resolved: match (&paths, &request) {
            (Some((bundle, catalog)), Some(request)) => json!({"command": COMMAND, "question": {
                "bundle": bundle, "catalog": catalog,
                "order": request.order.as_ref().map(|refs| refs.iter().map(ToString::to_string).collect::<Vec<_>>())
            }}),
            _ => json!({"discovery": "help", "command": COMMAND}),
        },
        inputs: paths.as_ref().map_or_else(Vec::new, |(bundle, catalog)| {
            vec![
                json!({"path": bundle, "role": "observations"}),
                json!({"path": catalog, "role": "budget catalog"}),
            ]
        }),
        effects: paths.as_ref().map_or_else(
            || effects("<bundle>", "<catalog>"),
            |(bundle, catalog)| effects(bundle, catalog),
        ),
        secrets: secrets.to_vec(),
        secret_names,
        human: human_asked.then_some(human::render as parley::Human),
        retention: 50,
    };
    let inputs = files
        .as_ref()
        .map(|(bundle, catalog)| [bundle.as_path(), catalog.as_path()]);
    let input_paths = inputs.as_ref().map_or(&[][..], |paths| paths.as_slice());
    let mut run = match Run::start_with_inputs(start, stdout, stderr, input_paths) {
        Ok(run) => run,
        Err(failure) => {
            return parley::startup_failed(TOOL, VERSION, &failure, human_asked, secrets, stderr);
        }
    };
    match (request, files) {
        (Some(request), Some((bundle, catalog))) => {
            evaluate(&mut run, &bundle, &catalog, request.order.as_deref());
        }
        _ => describe(&mut run, true),
    }
    run.end()
}

fn evaluate(
    run: &mut Run<'_>,
    bundle_path: &Path,
    catalog_path: &Path,
    requested: Option<&[IssueRef]>,
) {
    let bundle_text = replay::read_input(run, "--from-bundle", "bundle", bundle_path, Some(0));
    let catalog_text =
        replay::read_input(run, "--catalog", "budget.catalog", catalog_path, Some(1));
    let (Some(bundle_text), Some(catalog_text)) = (bundle_text, catalog_text) else {
        return;
    };
    let Some((bundle, outcome, profile)) = replay::planned(run, "--from-bundle", &bundle_text)
    else {
        return;
    };
    let Outcome::Planned { graph, .. } = outcome else {
        run.error(
            "budget.plan_invalid",
            "the retained observations did not produce a valid plan",
            Some("run taskalisk plan against the retained bundle to inspect the findings"),
            Some(false),
            None,
        );
        return;
    };
    let ranking = rank_with_profile(&graph, profile.dispatch_ranking_profile())
        .expect("a planned graph is acyclic");
    let inputs = input::catalog(&catalog_text).and_then(|catalog| {
        input::claims(&graph, &bundle.observations, &catalog).map(|claims| (catalog, claims))
    });
    let (catalog, claims) = match inputs {
        Ok(inputs) => inputs,
        Err(error) => {
            run.error(
                error.code,
                &cli::one_sentence(&error.problem),
                Some("correct the budget catalog or the admitted issue declaration and rerun"),
                Some(false),
                Some(error.detail),
            );
            return;
        }
    };
    if catalog.keys().any(|key| run.contains_declared_secret(key))
        || claims
            .keys()
            .any(|issue| run.contains_declared_secret(&issue.to_string()))
    {
        run.error(
            "budget.secret_in_key",
            "a budget report object key would contain a declared secret",
            Some("use budget names and issue references that do not contain credentials"),
            Some(false),
            None,
        );
        return;
    }
    let mut report = order::report(
        &graph,
        &ranking,
        &bundle.parameters.capacities,
        &catalog,
        &claims,
        requested,
    );
    report["bundle_sha256"] = json!(sha256::hex(bundle_text.as_bytes()));
    report["catalog_sha256"] = json!(sha256::hex(catalog_text.as_bytes()));
    run.result(report);
}
