//! Live planning and checked edge edits using explicit operator alias settings.

use std::path::Path;

use issue_dag_bundle::{AliasCapture, AliasOperatorSettings, HomeInventory};
use issue_dag_core::{
    AliasRefusal, Bundle, EdgeEdit, IssueRef, PlanningProfile, Repo, RepositoryBinding,
};
use issue_dag_gh::{
    AliasEffectError, AliasEffectKind, AliasEffectSettings, GhForge, LiveAliasEditError,
    LiveAliasError, LiveAliasPlan,
};
use serde_json::json;

use crate::cli;
use crate::edit::Request;
use crate::parley::Run;
use crate::render::AliasPreview;
use crate::replay;
use crate::views::View;

const FLAG: &str = "--alias-settings";

pub const DESTINATION_SCHEMA: (&str, &str) = (
    "taskalisk.repository_alias_destination",
    include_str!(
        "../../../skills/taskalisk/schemas/taskalisk.repository_alias_destination.schema.json"
    ),
);

pub fn execute(
    run: &mut Run<'_>,
    path: &Path,
    repo_dir: &Path,
    request: Option<&Request>,
    destination: Option<&IssueRef>,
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
        if let Some(target) = destination {
            report_destination(run, target, None, Some("plan_unavailable"));
        }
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
    let mut parameters = settings.parameters.clone();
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
    // A live alias edit writes no build artifact; a live alias plan does.
    let artifacts = if request.is_some() {
        cli::Artifacts::Skip
    } else {
        cli::Artifacts::Write
    };
    cli::conclude(
        run,
        &parameters,
        &evaluated.outcome,
        &[],
        &display,
        emit,
        artifacts,
    );
    if let Some(target) = destination {
        check_destination(run, &forge, &settings, &plan, path, target);
    }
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
            let remedy = match &error {
                LiveAliasError::Plan(refusal) => scope_remedy(settings, refusal),
                _ => None,
            };
            run.error(
                "repository_alias.refused",
                "the live evidence did not verify the approved repository interpretation",
                Some(remedy.as_deref().unwrap_or(
                    "inspect the configured metadata scope, approvals and live GitHub identity",
                )),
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

/// The remedy for an approved alias whose destination is outside the read
/// scope (flyingrobots/taskalisk#282): the aliases that point there and the
/// settings member that grants it. An alias never extends trust (ADR 0016),
/// so the run still refuses; this only says what the operator can pass.
/// `None` for any other refusal, including a destination that is in the
/// scope but not approved.
fn scope_remedy(settings: &AliasOperatorSettings, refusal: &AliasRefusal) -> Option<String> {
    let AliasRefusal::DestinationOutsideScope(destination) = refusal else {
        return None;
    };
    if settings.parameters.read_scope.contains(destination) {
        return None;
    }
    let mut aliases: Vec<String> = settings
        .inputs
        .approvals
        .iter()
        .filter(|alias| &alias.canonical == destination)
        .map(|alias| format!("{} -> {}", alias.historical, alias.canonical))
        .collect();
    aliases.sort();
    aliases.dedup();
    let (named, verb) = match aliases.as_slice() {
        [] => return None,
        [one] => (format!("the approved alias {one}"), "points"),
        [rest @ .., last] => (
            format!("the approved aliases {} and {last}", rest.join(", ")),
            "point",
        ),
    };
    let owner = destination.owner();
    Some(format!(
        "{named} {verb} outside the read scope, and an alias never extends trust: in the alias \
         settings file, add \"{destination}\" to parameters.read_scope.repositories (as \
         --trust-repo {destination} does for a plain plan) or \"{owner}\" to \
         parameters.read_scope.owners (as --trust-owner {owner} does)"
    ))
}

const fn effect_settings(settings: &AliasOperatorSettings) -> AliasEffectSettings<'_> {
    AliasEffectSettings {
        parameters: &settings.parameters,
        metadata_scope: &settings.metadata_scope,
        aliases: &settings.inputs,
        effect_scope: &settings.effect_scope,
    }
}

fn settings_are_current(path: &Path, expected: &AliasOperatorSettings) -> bool {
    replay::read_limited(path)
        .ok()
        .and_then(|text| AliasOperatorSettings::read(&text).ok())
        .is_some_and(|latest| &latest == expected)
}

fn check_destination(
    run: &mut Run<'_>,
    forge: &GhForge,
    settings: &AliasOperatorSettings,
    plan: &LiveAliasPlan,
    path: &Path,
    target: &IssueRef,
) {
    let effect = effect_settings(settings);
    let result = forge
        .check_alias_effect(plan, &effect, target, AliasEffectKind::Dispatch)
        .and_then(|check| forge.recheck_alias_effect(plan, &effect, &check))
        .and_then(|()| {
            if settings_are_current(path, settings) {
                Ok(())
            } else {
                Err(AliasEffectError::OperatorSettingsChanged)
            }
        });
    let repository_id = match plan.inputs().bindings.get(&Repo::of(target)) {
        Some(RepositoryBinding::Bound { id, canonical }) if *canonical == Repo::of(target) => {
            Some(id.get())
        }
        _ => None,
    };
    if let Err(error) = result {
        let reason = match error {
            AliasEffectError::Aliases(_) => "repository_identity_unverified",
            AliasEffectError::OutsideEffectScope => "outside_effect_scope",
            AliasEffectError::EffectScopeChanged => "effect_scope_changed",
            AliasEffectError::IneligibleTarget => "ineligible_target",
            AliasEffectError::Observation(_) => "observation_unavailable",
            AliasEffectError::ActorNotAdmitted => "actor_not_admitted",
            AliasEffectError::BranchPolicyInsufficient => "branch_policy_insufficient",
            AliasEffectError::OperatorSettingsChanged => "operator_settings_changed",
            AliasEffectError::AuthorityChanged => "authority_changed",
        };
        report_destination(run, target, repository_id, Some(reason));
        run.error(
            "repository_alias.destination_refused",
            "could not verify the current destination policy for the requested issue",
            Some("use a canonical issue in the proposed batch and inspect the live destination policy"),
            Some(false),
            Some(json!({"phase": "destination_check", "reason": reason, "target": target.to_string()})),
        );
    } else {
        report_destination(run, target, repository_id, None);
    }
}

fn report_destination(
    run: &mut Run<'_>,
    target: &IssueRef,
    repository_id: Option<u64>,
    reason: Option<&str>,
) {
    run.result(json!({
        "event": "repository_alias_destination",
        "_schema": {"id": DESTINATION_SCHEMA.0, "version": "1.0.0"},
        "target": target.to_string(),
        "repository_id": repository_id,
        "verdict": if reason.is_some() { "refused" } else { "verified" },
        "reason": reason,
        "launch_authorized": false,
    }));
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
            settings_are_current(path, &fresh)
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
