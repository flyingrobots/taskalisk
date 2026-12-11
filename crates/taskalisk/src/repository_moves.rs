//! Offline repository-move evidence comparison.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;

use issue_dag_bundle::{
    AliasCapture, Evaluator, Replay, parse_strict_json, replay as replay_record,
};
use issue_dag_core::{
    AliasedPlan, Cause, Graph, IssueRef, Observed, Outcome, Repo, Rule, Severity, Skip, meter_needs,
};
use serde_json::{Value, json};

use crate::cli::{self, TOOL, VERSION};
use crate::parley::{self, Run, Start, schemas};
use crate::{human, replay, sha256};

pub const COMMAND: &str = "compare-repo-moves";
const RESULT: (&str, &str) = ("taskalisk.repository_move_comparison", "1.0.0");
const SCHEMA: &str = include_str!(
    "../../../skills/taskalisk/schemas/taskalisk.repository_move_comparison.schema.json"
);

mod rewrite_preflight;

pub use rewrite_preflight::prose as preflight_prose;

/// What one run of the command checks.
enum Request<'a> {
    /// Compare a baseline capture with a candidate capture.
    Compare {
        baseline: &'a str,
        candidate: &'a str,
        scope: Option<&'a str>,
    },
    /// Check, before a frontmatter rewrite, that a baseline is alias-intact
    /// and that the planned settings enrol every reached repository.
    RewritePreflight {
        baseline: &'a str,
        settings: &'a str,
    },
}

impl Request<'_> {
    /// The named files with their receipt roles, in input order.
    fn files(&self) -> Vec<(&str, &'static str)> {
        match self {
            Self::Compare {
                baseline,
                candidate,
                scope,
            } => [
                Some((*baseline, "baseline")),
                Some((*candidate, "candidate")),
                scope.map(|scope| (scope, "execution_scope")),
            ]
            .into_iter()
            .flatten()
            .collect(),
            Self::RewritePreflight { baseline, settings } => {
                vec![(*baseline, "baseline"), (*settings, "alias_settings")]
            }
        }
    }
}

fn parse(args: &[String]) -> Result<Option<Request<'_>>, parley::StartupFailure> {
    let (mut baseline, mut candidate, mut scope, mut settings) = (None, None, None, None);
    let mut preflight = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = cli::split(arg);
        let slot = match flag {
            "--help" | "--schema" | "-h" if inline.is_none() => return Ok(None),
            "--human" | "--humanize" if inline.is_none() => continue,
            rewrite_preflight::FLAG if inline.is_none() => {
                if preflight {
                    return Err(cli::usage(format!("give {flag} once")));
                }
                preflight = true;
                continue;
            }
            "--baseline" => &mut baseline,
            "--candidate" => &mut candidate,
            "--execution-scope" => &mut scope,
            rewrite_preflight::SETTINGS_FLAG => &mut settings,
            _ => return Err(cli::usage(format!("unknown {COMMAND} option {flag}"))),
        };
        if slot.is_some() {
            return Err(cli::usage(format!("give {flag} once")));
        }
        let value = inline
            .or_else(|| args.next().map(String::as_str))
            .filter(|value| !value.is_empty() && !value.starts_with("--"));
        *slot = Some(value.ok_or_else(|| cli::usage(format!("give a file for {flag}")))?);
    }
    if preflight {
        return match (baseline, settings, candidate, scope) {
            (Some(baseline), Some(settings), None, None) => {
                Ok(Some(Request::RewritePreflight { baseline, settings }))
            }
            (_, _, None, None) => Err(cli::usage(format!(
                "give {} with --baseline FILE and {} FILE",
                rewrite_preflight::FLAG,
                rewrite_preflight::SETTINGS_FLAG
            ))),
            _ => Err(cli::usage(format!(
                "{} compares no candidate: drop --candidate and --execution-scope",
                rewrite_preflight::FLAG
            ))),
        };
    }
    if settings.is_some() {
        return Err(cli::usage(format!(
            "{} is read only with {}",
            rewrite_preflight::SETTINGS_FLAG,
            rewrite_preflight::FLAG
        )));
    }
    match (baseline, candidate) {
        (Some(baseline), Some(candidate)) => Ok(Some(Request::Compare {
            baseline,
            candidate,
            scope,
        })),
        _ => Err(cli::usage("give --baseline FILE and --candidate FILE")),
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
        Err(error) => {
            return parley::startup_failed(TOOL, VERSION, &error, human_asked, secrets, stderr);
        }
    };
    let named = request.as_ref().map_or_else(Vec::new, Request::files);
    let files: Vec<_> = named.iter().map(|(name, _)| cwd.join(name)).collect();
    let paths: Vec<_> = files.iter().map(|path| cli::relative(path, cwd)).collect();
    let roles: Vec<_> = named.iter().map(|(_, role)| *role).collect();
    let question = match &request {
        Some(Request::RewritePreflight { .. }) => json!({
            "mode": "rewrite_preflight", "baseline": paths.first(), "alias_settings": paths.get(1),
        }),
        _ => json!({
            "baseline": paths.first(), "candidate": paths.get(1), "execution_scope": paths.get(2),
        }),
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
        resolved: json!({"command": COMMAND, "question": question}),
        inputs: paths
            .iter()
            .zip(roles)
            .map(|(path, role)| json!({"path": path, "role": role}))
            .collect(),
        effects: json!({"reads":paths,"writes":[],"network":false,"idempotent":true}),
        secrets: secrets.to_vec(),
        secret_names,
        human: human_asked.then_some(human::render as parley::Human),
        retention: 50,
    };
    let protected: Vec<_> = files.iter().map(std::path::PathBuf::as_path).collect();
    let mut run = match Run::start_with_inputs(start, stdout, stderr, &protected) {
        Ok(run) => run,
        Err(error) => {
            return parley::startup_failed(TOOL, VERSION, &error, human_asked, secrets, stderr);
        }
    };
    match request {
        Some(Request::Compare {
            baseline,
            candidate,
            scope,
        }) => compare(&mut run, cwd, baseline, candidate, scope),
        Some(Request::RewritePreflight { baseline, settings }) => {
            rewrite_preflight::check(&mut run, cwd, baseline, settings);
        }
        None => describe(&mut run, true),
    }
    run.end()
}

pub fn describe(run: &mut Run<'_>, errors: bool) {
    let emits = [
        RESULT,
        rewrite_preflight::RESULT,
        schemas::ERROR,
        schemas::STARTUP_FAILED,
    ]
    .map(|(id, version)| json!({"id": id, "version": version}));
    run.describe(json!({
        "event":"command", "name":COMMAND,
        "intent":"Compare verified repository move captures or records offline. Give --baseline FILE and --candidate FILE and optionally --execution-scope FILE. Before rewriting a moved repository's frontmatter, give --rewrite-preflight --baseline FILE --alias-settings FILE to check that the baseline is alias-intact and that the planned settings enrol every reached repository.",
        "effects":{"reads":["baseline", "candidate", "execution scope", "alias settings"],"writes":[],"network":false,"idempotent":true,"bookkeeping":run.bookkeeping()},
        "secrets":[],
        "emits":emits,
    }), schemas::COMMAND);
    for ((id, version), text) in [
        (RESULT, SCHEMA),
        (rewrite_preflight::RESULT, rewrite_preflight::SCHEMA),
        (
            schemas::ERROR,
            include_str!("../schemas/parley.error.schema.json"),
        ),
        (
            schemas::STARTUP_FAILED,
            include_str!("../schemas/parley.startup.failed.schema.json"),
        ),
    ]
    .into_iter()
    .take(if errors { 4 } else { 2 })
    {
        let schema: Value = serde_json::from_str(text).expect("checked-in output schema");
        run.describe(
            json!({"event":"schema", "id":id, "version":version, "schema":schema}),
            schemas::SCHEMA,
        );
    }
}

fn compare(run: &mut Run<'_>, cwd: &Path, baseline: &str, candidate: &str, scope: Option<&str>) {
    let Some(baseline) = replay::read_input(
        run,
        "--baseline",
        "repository_move",
        &cwd.join(baseline),
        Some(0),
    ) else {
        return;
    };
    let Some(candidate) = replay::read_input(
        run,
        "--candidate",
        "repository_move",
        &cwd.join(candidate),
        Some(1),
    ) else {
        return;
    };
    let scope = scope.map(|path| replay::read_limited(&cwd.join(path)));
    if let Some(Ok(text)) = &scope {
        run.input_at(2, text);
    }
    match receipt(&baseline, &candidate, scope.as_ref().map(Result::as_deref)) {
        Ok(result) => run.result(result),
        Err(error) => run.error("repository_move.comparison_refused",
            &cli::one_sentence(&error),
            Some("provide verified alias captures with complete repository identity and supported planning evidence"),
            Some(false), Some(json!({"phase": "comparison"}))),
    }
}

struct Compared {
    capture: AliasCapture,
    plan: AliasedPlan,
    evidence: Value,
}

fn captured(text: &str) -> Result<Compared, String> {
    let mut value = parse_strict_json(text, "input").map_err(|error| error.to_string())?;
    let input_sha256 = sha256::hex(text.as_bytes());
    if value["record"] == issue_dag_bundle::ALIAS_RECORD_VERSION {
        let evaluator = Evaluator {
            name: TOOL.to_owned(),
            version: VERSION.to_owned(),
        };
        if !matches!(
            replay_record(text, &evaluator),
            Ok(Replay::Reproduced { .. })
        ) {
            return Err("the retained evaluation could not be reproduced".to_owned());
        }
        value = value["observations"]["value"].take();
    }
    let capture_text = parley::canonical(&value);
    let capture = AliasCapture::read(&capture_text).map_err(|error| error.to_string())?;
    let plan = capture
        .plan()
        .map_err(|error| format!("the alias evidence was refused: {error:?}"))?;
    let evidence = json!({
        "capture_sha256":sha256::hex(capture_text.as_bytes()), "input_sha256":input_sha256,
        "canonical_home":plan.canonical_home.to_string(), "profile":plan.profile,
        "alias_approvals":value["alias_evidence"]["approvals"],
    });
    Ok(Compared {
        capture,
        plan,
        evidence,
    })
}

fn identity_map(compared: &Compared) -> BTreeMap<Repo, u64> {
    let inputs = &compared.capture.inputs;
    inputs
        .enrolled_repositories
        .iter()
        .map(|(repo, id)| (repo.clone(), id.get()))
        .chain(
            inputs
                .approvals
                .iter()
                .map(|alias| (alias.canonical.clone(), alias.id.get())),
        )
        .collect()
}

fn key(ids: &BTreeMap<Repo, u64>, reference: &IssueRef) -> Result<String, String> {
    ids.get(&Repo::of(reference))
        .map(|id| format!("github:{id}#{}", reference.number()))
        .ok_or_else(|| format!("no verified repository identity was enrolled for {reference}"))
}

fn projection(compared: &Compared) -> Result<(bool, Value), String> {
    let ids = identity_map(compared);
    let home = ids.get(&compared.plan.canonical_home).ok_or_else(|| {
        "the canonical home was not enrolled with a verified repository ID".to_owned()
    })?;
    let key = |reference: &IssueRef| key(&ids, reference);
    // A partial digest describes available diagnostics, including references
    // whose repositories have no verified identity.
    let diagnostic_key =
        |issue: &IssueRef| key(issue).unwrap_or_else(|_| format!("unverified:{issue}"));
    let (graph, findings, unknown) = match &compared.plan.outcome {
        Outcome::Planned { graph, findings } => (Some(graph), findings, None),
        Outcome::Invalid {
            graph,
            findings,
            unknown,
            discovered,
        } => (graph.as_ref(), findings, Some((unknown, discovered))),
        Outcome::Incomplete { unavailable, cause } => {
            let diagnostics = unavailable_diagnostics(unavailable, cause.as_ref(), diagnostic_key);
            return Ok((
                false,
                json!({"home":home,"cycles":[],"diagnostics":diagnostics}),
            ));
        }
        Outcome::Rejected(_) => return Err("a capture has no evaluated graph".to_owned()),
    };
    let cycles = findings
        .iter()
        .filter(|finding| finding.code() == Rule::G4.code())
        .map(|finding| diagnostic_key(&finding.subject))
        .collect::<BTreeSet<_>>();
    let diagnostics = unknown.map(|(unknown, discovered)| {
        let issues = discovered.visit_order.iter()
            .filter(|issue| matches!(
                compared.capture.bundle.observations.issues.get(*issue),
                Some(Observed::Value(value)) if &value.address == *issue && !value.pull_request
            ))
            .map(diagnostic_key).collect::<BTreeSet<_>>();
        let unknown = unknown.iter().map(|edge| (diagnostic_key(&edge.from), diagnostic_key(&edge.to)))
            .collect::<BTreeSet<_>>();
        let failures = findings.iter().filter(|finding| finding.severity() == Severity::Error)
            .map(|finding| (
                finding.code().as_str(),
                diagnostic_key(&finding.subject),
                finding.concerns.as_ref().map(diagnostic_key),
            )).collect::<BTreeSet<_>>();
        let declared = compared.plan.references.iter()
            .filter(|reference| reference.field != ".id")
            .map(|reference| (
                reference.field,
                diagnostic_key(&reference.subject),
                diagnostic_key(&reference.canonical),
            )).collect::<BTreeSet<_>>();
        json!({
            "discovered_issues":issues,
            "unknown_prerequisites":unknown.into_iter().map(|(from,to)| json!({"from":from,"to":to})).collect::<Vec<_>>(),
            "findings":failures.into_iter().map(|(code,subject,concerns)| json!({"code":code,"subject":subject,"concerns":concerns})).collect::<Vec<_>>(),
            "declared_relationships":declared.into_iter().map(|(field,subject,reference)| json!({"field":field,"subject":subject,"reference":reference})).collect::<Vec<_>>(),
        })
    });
    let Some(graph) = graph else {
        return Ok((
            false,
            json!({"home":home,"cycles":cycles,"diagnostics":diagnostics}),
        ));
    };
    let mut value = graph_fields(graph, |issue| {
        if diagnostics.is_some() {
            Ok(diagnostic_key(issue))
        } else {
            key(issue)
        }
    })?;
    value["home"] = json!(home);
    value["cycles"] = json!(cycles);
    if let Some(diagnostics) = diagnostics {
        value["diagnostics"] = diagnostics;
    }
    let (Some(rank), Some(batch)) = (&compared.plan.ranking, &compared.plan.batch) else {
        return Ok((false, value));
    };
    let ordered = |values: &[IssueRef]| values.iter().map(key).collect::<Result<Vec<_>, _>>();
    value["rank"] = json!(
        rank.order
            .iter()
            .map(|issue| Ok(json!([key(issue)?, rank.scores.get(issue)])))
            .collect::<Result<Vec<_>, String>>()?
    );
    value["frontier"] = json!(ordered(&rank.ready)?);
    value["batch"] = json!({
        "selected":ordered(&batch.selected)?,
        "skipped":batch.skipped.iter().map(|(issue, why)| Ok(json!([key(issue)?, why.reason(),
            match why { Skip::HoldsConflict => None, Skip::SemaphoreFull(names) => Some(names) }]))).collect::<Result<Vec<_>, String>>()?,
        "unknown_capacity":batch.unknown_capacity,
    });
    Ok((true, value))
}

fn unavailable_diagnostics(
    reason: &str,
    cause: Option<&Cause>,
    key: impl Fn(&IssueRef) -> String,
) -> Value {
    let cause = cause.map(
        |cause| json!({"code":cause.not_found.code().as_str(),"reference":key(&cause.reference)}),
    );
    json!({
        "discovered_issues":[],"unknown_prerequisites":[],
        "findings":[],"declared_relationships":[],
        "unavailable_observation":{"reason":reason,"cause":cause},
    })
}

fn graph_fields(
    graph: &Graph,
    key: impl Fn(&IssueRef) -> Result<String, String> + Copy,
) -> Result<Value, String> {
    let nodes = graph.nodes.iter().map(|(issue,node)| {
        let meters: Vec<_> = meter_needs(&node.meters).into_iter().collect();
        Ok((key(issue)?,json!({"complete":node.complete,"opaque":node.opaque,"untrusted":node.untrusted,
            "status":node.status.map(issue_dag_core::NodeStatus::as_str), "declared_status":node.declared_status.map(issue_dag_core::Status::as_str),
            "holds":node.holds,"meters":meters,"task_type":node.task_type.map(issue_dag_core::TaskType::as_str),
            "size_hours":node.size_hours})))
    }).collect::<Result<BTreeMap<_,_>, String>>()?;
    let containers = graph
        .containers
        .iter()
        .map(|(container, children)| {
            Ok((
                key(container)?,
                json!({"closed":graph.closed_containers.contains(container),
            "children":children.iter().map(key).collect::<Result<BTreeSet<_>,_>>()?}),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    let edges = [
        &graph.edges,
        &graph.satisfied,
        &graph.closed_unsatisfied,
        &graph.not_planned,
        &graph.redundant,
    ];
    let dependencies = [
        "prerequisite",
        "satisfied",
        "closed_unsatisfied",
        "not_planned",
        "redundant",
    ]
    .into_iter()
    .zip(edges)
    .map(|(kind, edges)| {
        Ok((
            kind,
            edges
                .iter()
                .map(|edge| Ok((key(&edge.from)?, key(&edge.to)?)))
                .collect::<Result<BTreeSet<_>, String>>()?,
        ))
    })
    .collect::<Result<BTreeMap<_, _>, String>>()?;
    Ok(
        json!({"nodes":nodes, "containers":containers, "dependencies":dependencies,
        "ready":graph.ready.iter().map(key).collect::<Result<BTreeSet<_>, _>>()?,
        "dispatchable":graph.dispatchable().iter().map(key).collect::<Result<BTreeSet<_>, _>>()?}),
    )
}

fn execution_scope(text: &str) -> Option<(BTreeSet<String>, BTreeSet<Repo>)> {
    let value = parse_strict_json(text, "execution_scope").ok()?;
    if value.as_object()?.len() != 2 {
        return None;
    }
    let owners = value["owners"]
        .as_array()?
        .iter()
        .map(|owner| {
            owner
                .as_str()
                .filter(|name| issue_dag_core::is_name(name))
                .map(str::to_ascii_lowercase)
        })
        .collect::<Option<BTreeSet<_>>>()?;
    let repositories = value["repositories"]
        .as_array()?
        .iter()
        .map(|repository| repository.as_str().and_then(Repo::parse))
        .collect::<Option<BTreeSet<_>>>()?;
    Some((owners, repositories))
}

type ScopeInput<'a> = Option<Result<&'a str, &'a std::io::Error>>;

fn scope_verdict(candidate: &Compared, scope: ScopeInput<'_>) -> Value {
    let scope = match scope {
        Some(Ok(scope)) => scope,
        Some(Err(_)) => {
            return json!({"verdict":"unverified","reason":"execution_scope_unreadable"});
        }
        None => return json!({"verdict":"unverified","reason":"preflight_not_observed"}),
    };
    let scope_sha256 = sha256::hex(scope.as_bytes());
    let Some((owners, repositories)) = execution_scope(scope) else {
        return json!({"verdict":"unverified","reason":"execution_scope_invalid","scope_sha256":scope_sha256});
    };
    let outside: Vec<_> = identity_map(candidate)
        .keys()
        .filter(|repo| !owners.contains(repo.owner()) && !repositories.contains(*repo))
        .map(ToString::to_string)
        .collect();
    if outside.is_empty() {
        json!({"verdict":"unverified", "reason":"remaining_live_preflight_not_observed", "scope_sha256":scope_sha256})
    } else {
        json!({"verdict":"refused", "reason":"outside_execution_scope", "repositories":outside, "scope_sha256":scope_sha256})
    }
}

fn receipt(baseline: &str, candidate: &str, scope: ScopeInput<'_>) -> Result<Value, String> {
    let baseline = captured(baseline)?;
    let candidate = captured(candidate)?;
    let (baseline_valid, old) = projection(&baseline)?;
    let (candidate_valid, new) = projection(&candidate)?;
    let checked: BTreeSet<_> = old
        .as_object()
        .expect("projection object")
        .keys()
        .chain(new.as_object().expect("projection object").keys())
        .collect();
    let changes: Vec<_> = checked
        .iter()
        .filter(|field| old.get(*field) != new.get(*field))
        .collect();
    let verdict = if !baseline_valid || !candidate_valid {
        "unverifiable"
    } else if changes.is_empty() {
        "equivalent"
    } else {
        "different"
    };
    Ok(json!({
        "event":"repository_move_comparison", "_schema":{"id":RESULT.0,"version":RESULT.1},
        "baseline":baseline.evidence,"candidate":candidate.evidence,
        "graph":{"verdict":verdict, "compared_fields":checked, "changed_fields":changes,
            "baseline_sha256":sha256::hex(parley::canonical(&old).as_bytes()),
            "candidate_sha256":sha256::hex(parley::canonical(&new).as_bytes()),
            "baseline_cycle_findings":old["cycles"], "candidate_cycle_findings":new["cycles"],
            "baseline_projection":if baseline_valid { "complete" } else { "partial" },
            "candidate_projection":if candidate_valid { "complete" } else { "partial" },
            "baseline_diagnostics":old["diagnostics"], "candidate_diagnostics":new["diagnostics"]},
        "destination_preflight":scope_verdict(&candidate, scope),
    }))
}
