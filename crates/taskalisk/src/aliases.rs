//! Live planning and checked edge edits using explicit operator alias settings.

use std::path::Path;

use issue_dag_bundle::{AliasCapture, AliasOperatorSettings, HomeInventory};
use issue_dag_core::{Bundle, EdgeEdit, PlanningProfile, Repo};
use issue_dag_gh::{
    AliasEffectSettings, GhForge, LiveAliasEditError, LiveAliasError, LiveAliasPlan,
};
use serde_json::json;

use crate::cli;
use crate::edit::Request;
use crate::parley::Run;
use crate::render::AliasPreview;
use crate::replay;
use crate::views::View;

const FLAG: &str = "--alias-settings";

pub fn execute(
    run: &mut Run<'_>,
    path: &Path,
    repo_dir: &Path,
    request: Option<&Request>,
    emit: Option<View>,
    capture: bool,
) {
    let Some(text) = replay::read_input(run, FLAG, "repository_alias.settings", path, Some(1))
    else {
        return;
    };
    let Some(settings) = parse(run, &text) else {
        return;
    };
    let forge = GhForge::new(settings.parameters.home.clone()).current_dir(repo_dir);
    let Some(mut plan) = live_plan(run, &forge, &settings, false) else {
        return;
    };
    if let Some(request) = request {
        let Some(changed) = edit(run, &forge, &settings, &plan, path, request) else {
            return;
        };
        if changed {
            let Some(updated) = live_plan(run, &forge, &settings, true) else {
                let mut parameters = settings.parameters.clone();
                parameters.home = plan.plan().canonical_home.clone();
                let display = cli::display(plan.shown.clone(), plan.observed(), &parameters, &[]);
                run.step(
                    "retained the pre-write issue observations",
                    "the write was confirmed and the GitHub refresh failed",
                    None,
                );
                cli::observed(run, plan.observed(), &display);
                return;
            };
            plan = updated;
        }
    }
    if capture {
        let bundle = AliasCapture {
            bundle: Bundle {
                parameters: settings.parameters.clone(),
                observations: plan.observed().clone(),
            },
            home_inventory: HomeInventory {
                repository: plan.plan().canonical_home.clone(),
                id: Some(plan.home_id()),
            },
            inputs: plan.inputs().clone(),
        };
        replay::capture_envelope(run, bundle.envelope());
    }
    let mut parameters = settings.parameters;
    let evaluated = plan.plan();
    parameters.home = evaluated.canonical_home.clone();
    let mut display = cli::display(plan.shown.clone(), plan.observed(), &parameters, &[]);
    display.profile = PlanningProfile::V4;
    display.alias_preview = Some(AliasPreview {
        ranked: evaluated
            .ranking
            .clone()
            .zip(evaluated.batch.clone())
            .map(Box::new),
        input_flag: FLAG,
    });
    display.body_findings = crate::task_body::for_plan(
        plan.observed(),
        &evaluated.outcome,
        Some(&display.titles),
        PlanningProfile::V4.latest_format(),
    );
    cli::observed(run, plan.observed(), &display);
    cli::conclude(run, &parameters, &evaluated.outcome, &[], &display, emit);
}

fn parse(run: &mut Run<'_>, text: &str) -> Option<AliasOperatorSettings> {
    match AliasOperatorSettings::read(text) {
        Ok(settings) => Some(settings),
        Err(error) => {
            run.error(
                "repository_alias.settings_invalid",
                &cli::one_sentence(&error.to_string()),
                Some("provide an operator-approved alias settings file"),
                Some(false),
                Some(json!({"phase": "discovery"})),
            );
            None
        }
    }
}

fn live_plan(
    run: &mut Run<'_>,
    forge: &GhForge,
    settings: &AliasOperatorSettings,
    confirmed_edit: bool,
) -> Option<LiveAliasPlan> {
    match forge.plan_verified_aliases(
        &settings.parameters,
        &settings.metadata_scope,
        &settings.inputs,
    ) {
        Ok(plan) => {
            run.step(
                "compiled a live plan with verified repository aliases",
                "GitHub metadata was checked against the approved aliases and historical repository IDs",
                Some(json!({
                    "profile": plan.plan().profile,
                    "home": plan.plan().canonical_home.to_string(),
                    "repository_id": plan.home_id(),
                })),
            );
            Some(plan)
        }
        Err(error) if confirmed_edit => {
            run.error(
                "repository_alias.refresh_failed",
                "the issue edit was confirmed, but the follow-up plan could not be refreshed",
                Some("run taskalisk plan --alias-settings FILE to refresh without another edit"),
                Some(false),
                Some(json!({"phase": "after_edit", "reason": format!("{error:?}")})),
            );
            None
        }
        Err(LiveAliasError::Adapter(error)) => {
            cli::Failure::gh(&error).report_in(run, "discovery");
            None
        }
        Err(error) => {
            run.error(
                "repository_alias.refused",
                "the live evidence did not verify the approved repository interpretation",
                Some("inspect the configured metadata scope, approvals and live GitHub identity"),
                Some(false),
                Some(match error {
                    LiveAliasError::Plan(refusal) => issue_dag_bundle::alias_refusal(&refusal),
                    other => json!({"phase": "discovery", "reason": format!("{other:?}")}),
                }),
            );
            None
        }
    }
}

const fn effect_settings(settings: &AliasOperatorSettings) -> AliasEffectSettings<'_> {
    AliasEffectSettings {
        parameters: &settings.parameters,
        metadata_scope: &settings.metadata_scope,
        aliases: &settings.inputs,
        effect_scope: &settings.effect_scope,
    }
}

fn edit(
    run: &mut Run<'_>,
    forge: &GhForge,
    settings: &AliasOperatorSettings,
    plan: &LiveAliasPlan,
    path: &Path,
    request: &Request,
) -> Option<bool> {
    let edge = request.edit();
    let prepared =
        match forge.prepare_alias_edit(plan, &effect_settings(settings), request.child(), &edge) {
            Ok(prepared) => prepared,
            Err(error) => return refuse_edit(run, error),
        };
    let child = prepared.checked().child.clone();
    let changed = prepared.checked().rewrite.changed;
    if changed {
        let fresh = match replay::read_limited(path) {
            Ok(text) => parse(run, &text)?,
            Err(error) => {
                run.error(
                    "repository_alias.settings_unreadable",
                    "could not reread the operator approval file before writing",
                    Some("restore current, readable operator settings and plan again"),
                    Some(false),
                    Some(json!({"phase": "edge_edit", "error": error.kind().to_string()})),
                );
                return None;
            }
        };
        if let Err(error) = forge.apply_alias_edit(plan, &effect_settings(&fresh), prepared, || {
            replay::read_limited(path)
                .ok()
                .and_then(|text| AliasOperatorSettings::read(&text).ok())
                .is_some_and(|latest| latest == fresh)
        }) {
            return refuse_edit(run, error);
        }
    }
    let (EdgeEdit::Add(parent) | EdgeEdit::Remove(parent)) = edge;
    let canonical = plan
        .inputs()
        .approvals
        .iter()
        .find(|alias| alias.historical == Repo::of(&parent))
        .map_or_else(
            || parent.clone(),
            |alias| parent.in_repository(&alias.canonical),
        );
    request.report_edit(run, &canonical, &child, changed);
    Some(changed)
}

fn refuse_edit(run: &mut Run<'_>, error: LiveAliasEditError) -> Option<bool> {
    match error {
        LiveAliasEditError::Mutation(error) => run.error(
            issue_dag_gh::WriteFailure::CODE,
            &cli::one_sentence(&error.to_string()),
            Some("inspect the issue and its edit history before any further write"),
            Some(false),
            Some(json!({"phase": "edge_edit", "source": error.source, "error": error.detail})),
        ),
        error => run.error(
            "repository_alias.effect_refused",
            "destination authority or the candidate dependency graph could not be verified",
            Some("inspect the current scope and issue graph, then prepare a fresh edit"),
            Some(false),
            Some(json!({"phase": "edge_edit", "reason": format!("{error:?}")})),
        ),
    }
    None
}
