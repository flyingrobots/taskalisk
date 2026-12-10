//! The offline preflight before a moved repository's frontmatter rewrite
//! (flyingrobots/taskalisk#214).
//!
//! `compare-repo-moves` can only compare a rewritten graph with a capture
//! taken before the rewrite, under an approved alias, while the frontmatter
//! still spells the moved repository by its historical name. Each side must
//! also enrol every repository the graph reaches, or the comparison refuses
//! for want of a verified identity. On 2026-12-05 both were found only after
//! the issues had been written. This preflight checks both before any write,
//! from files alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use issue_dag_bundle::{AliasOperatorSettings, alias_refusal};
use issue_dag_core::{IssueRef, Outcome, Repo, RepositoryAlias, verified_alias_home};
use serde_json::{Value, json};

use super::{Compared, captured, identity_map, projection};
use crate::cli;
use crate::parley::Run;
use crate::{replay, sha256};

pub const FLAG: &str = "--rewrite-preflight";
pub const SETTINGS_FLAG: &str = "--alias-settings";
pub const RESULT: (&str, &str) = ("taskalisk.repository_rewrite_preflight", "1.0.0");
pub const SCHEMA: &str = include_str!(
    "../../../../skills/taskalisk/schemas/taskalisk.repository_rewrite_preflight.schema.json"
);

const PHASE: &str = "rewrite_preflight";
const NOT_ALIAS_INTACT: &str = "repository_move.baseline_not_alias_intact";
const ENROLMENT_MISSING: &str = "repository_move.enrolment_missing";
const REFUSED: &str = "repository_move.rewrite_preflight_refused";

pub fn check(run: &mut Run<'_>, cwd: &Path, baseline: &str, settings: &str) {
    let Some(baseline_text) = replay::read_input(
        run,
        "--baseline",
        "repository_move",
        &cwd.join(baseline),
        Some(0),
    ) else {
        return;
    };
    let Some(settings_text) = replay::read_input(
        run,
        SETTINGS_FLAG,
        "repository_alias.settings",
        &cwd.join(settings),
        Some(1),
    ) else {
        return;
    };
    let settings = match AliasOperatorSettings::read(&settings_text) {
        Ok(settings) => settings,
        Err(error) => {
            run.error(
                "repository_alias.settings_invalid",
                &cli::one_sentence(&error.to_string()),
                Some("give the alias settings the rewritten frontmatter will be planned with"),
                Some(false),
                Some(json!({"phase": PHASE})),
            );
            return;
        }
    };
    let baseline = match captured(&baseline_text) {
        Ok(baseline) => baseline,
        Err(error) => {
            refuse(
                run,
                &format!("the baseline cannot be replayed: {error}"),
                "give the alias capture or evaluation record that the plan of step 7 wrote after the move",
                json!({"reason": "baseline_invalid"}),
            );
            return;
        }
    };
    let moved = moved(&baseline, &settings, run);
    let ids = identity_map(&baseline);
    let reached = reached(&baseline);
    let unenrolled = unenrolled(&reached, &ids, &baseline, &settings);
    if !unenrolled.is_empty() {
        report_unenrolled(run, &unenrolled);
        return;
    }
    let Some(moved) = moved else {
        return;
    };
    if !matches!(projection(&baseline), Ok((true, _))) {
        refuse(
            run,
            "the baseline did not compile a complete plan, so a comparison could only report it unverifiable",
            "capture the baseline again once its plan compiles with a rank and a batch",
            json!({"reason": "baseline_incomplete"}),
        );
        return;
    }
    if !settings_match(run, &baseline, &settings) {
        return;
    }
    run.result(json!({
        "event": "repository_rewrite_preflight",
        "_schema": {"id": RESULT.0, "version": RESULT.1},
        "verdict": "ready",
        "rewrite_may_proceed": true,
        "comparison_would_accept": true,
        "baseline": baseline.evidence,
        "settings_sha256": sha256::hex(settings_text.as_bytes()),
        "moved": moved,
        "repositories": reached.iter().map(|repository| json!({
            "repository": repository.to_string(), "id": ids[repository],
        })).collect::<Vec<_>>(),
    }));
}

fn refuse(run: &mut Run<'_>, problem: &str, remedy: &str, mut detail: Value) {
    detail["phase"] = json!(PHASE);
    run.error(
        REFUSED,
        &cli::one_sentence(problem),
        Some(remedy),
        Some(false),
        Some(detail),
    );
}

/// The moved repositories with their reference counts, or `None` after
/// reporting why the baseline is not alias-intact.
///
/// A moved repository is one that the baseline or the planned settings
/// approve an alias for. Each must be approved in the baseline, exactly as
/// planned, and the baseline's frontmatter must still name it by its
/// historical name and never by its canonical one.
fn moved(
    baseline: &Compared,
    settings: &AliasOperatorSettings,
    run: &mut Run<'_>,
) -> Option<Value> {
    let approved = &baseline.capture.inputs.approvals;
    let mut unapproved: Vec<String> = settings
        .inputs
        .approvals
        .iter()
        .filter(|alias| !approved.contains(alias))
        .map(|alias| alias.historical.to_string())
        .collect();
    unapproved.sort();
    unapproved.dedup();
    if approved.is_empty() || !unapproved.is_empty() {
        not_alias_intact(
            run,
            "no_approved_alias",
            &unapproved,
            "the baseline approves no alias for the moved repository, so it was not captured after the move under an approved alias",
            "after the move, approve the alias and capture the baseline with plan --alias-settings FILE --capture-bundle before rewriting any frontmatter",
        );
        return None;
    }
    let counts: Vec<_> = approved
        .iter()
        .map(|alias| (alias, spellings(baseline, alias)))
        .collect();
    let named = |test: fn(&(usize, usize)) -> bool| -> Vec<String> {
        let mut names: Vec<_> = counts
            .iter()
            .filter(|(_, count)| test(count))
            .map(|(alias, _)| alias.historical.to_string())
            .collect();
        names.sort();
        names
    };
    let canonical = named(|(_, canonical)| *canonical > 0);
    if !canonical.is_empty() {
        not_alias_intact(
            run,
            "references_already_canonical",
            &canonical,
            &format!(
                "the baseline's frontmatter already names {} by its canonical name, so the rewrite has begun and the baseline cannot show the graph before it",
                canonical.join(", ")
            ),
            "capture the baseline from the unchanged frontmatter; if issues were already rewritten, restore their historical references first or compare against a capture taken before the rewrite",
        );
        return None;
    }
    let unreferenced = named(|(historical, _)| *historical == 0);
    if !unreferenced.is_empty() {
        not_alias_intact(
            run,
            "no_historical_reference",
            &unreferenced,
            &format!(
                "the baseline's frontmatter never names {}, so it shows no reference for a rewrite to change",
                unreferenced.join(", ")
            ),
            "capture the baseline from roots that reach the moved repository's issues",
        );
        return None;
    }
    Some(
        json!(counts.iter().map(|(alias, (historical, canonical))| json!({
        "historical": alias.historical.to_string(), "canonical": alias.canonical.to_string(),
        "id": alias.id, "historical_references": historical, "canonical_references": canonical,
    })).collect::<Vec<_>>()),
    )
}

fn not_alias_intact(
    run: &mut Run<'_>,
    reason: &str,
    repositories: &[String],
    problem: &str,
    remedy: &str,
) {
    let problem = if reason == "no_approved_alias" && !repositories.is_empty() {
        format!(
            "the baseline approves no alias for {}, so it was not captured after the move under an approved alias",
            repositories.join(", ")
        )
    } else {
        problem.to_owned()
    };
    run.error(
        NOT_ALIAS_INTACT,
        &cli::one_sentence(&problem),
        Some(remedy),
        Some(false),
        Some(json!({"phase": PHASE, "reason": reason, "repositories": repositories})),
    );
}

/// How many authored references in the baseline name `alias`'s historical
/// repository and how many its canonical one.
fn spellings(baseline: &Compared, alias: &RepositoryAlias) -> (usize, usize) {
    let authored: Vec<_> = baseline
        .plan
        .references
        .iter()
        .filter_map(|reference| IssueRef::parse(&reference.authored))
        .map(|reference| Repo::of(&reference))
        .collect();
    let count = |repository: &Repo| authored.iter().filter(|seen| *seen == repository).count();
    (count(&alias.historical), count(&alias.canonical))
}

/// Every repository the baseline's plan reaches, by its canonical name.
fn reached(baseline: &Compared) -> BTreeSet<Repo> {
    let plan = &baseline.plan;
    let mut repositories = BTreeSet::from([plan.canonical_home.clone()]);
    let mut issues = |references: &mut dyn Iterator<Item = &IssueRef>| {
        repositories.extend(references.map(Repo::of));
    };
    issues(&mut plan.roots.iter().map(|(_, root)| root));
    issues(
        &mut plan
            .references
            .iter()
            .flat_map(|reference| [&reference.subject, &reference.canonical]),
    );
    let graph = match &plan.outcome {
        Outcome::Planned { graph, .. } => Some(graph),
        Outcome::Invalid {
            graph,
            unknown,
            discovered,
            ..
        } => {
            issues(&mut unknown.iter().flat_map(|edge| [&edge.from, &edge.to]));
            issues(&mut discovered.visit_order.iter());
            graph.as_ref()
        }
        Outcome::Incomplete { .. } | Outcome::Rejected(_) => None,
    };
    if let Some(graph) = graph {
        issues(&mut graph.nodes.keys());
        for (container, children) in &graph.containers {
            issues(&mut std::iter::once(container).chain(children));
        }
        for edges in [
            &graph.edges,
            &graph.satisfied,
            &graph.closed_unsatisfied,
            &graph.not_planned,
            &graph.redundant,
        ] {
            issues(&mut edges.iter().flat_map(|edge| [&edge.from, &edge.to]));
        }
    }
    repositories
}

/// One reached repository that a side does not fully enrol.
struct Unenrolled {
    repository: String,
    side: &'static str,
    missing: Vec<&'static str>,
}

/// The reached repositories that the baseline or the planned settings do not
/// enrol. The baseline must hold each one's identity. The settings must hold
/// the same identity, as an enrolment or an approval's canonical name, an
/// `ordering` entry for that ID under the baseline's anchor name, and the
/// `historical_ids` entry that anchor names. An entry with another ID, or an
/// ordering entry with another anchor, counts as missing: another anchor
/// breaks rank ties by another name, so the comparison would differ.
fn unenrolled(
    reached: &BTreeSet<Repo>,
    ids: &BTreeMap<Repo, u64>,
    baseline: &Compared,
    settings: &AliasOperatorSettings,
) -> Vec<Unenrolled> {
    let anchored = |id: u64| {
        baseline
            .capture
            .inputs
            .ordering
            .iter()
            .find(|(key, _)| key.get() == id)
            .map(|(_, name)| name)
    };
    let inputs = &settings.inputs;
    let planned: BTreeMap<&Repo, u64> = inputs
        .enrolled_repositories
        .iter()
        .map(|(repository, id)| (repository, id.get()))
        .chain(
            inputs
                .approvals
                .iter()
                .map(|alias| (&alias.canonical, alias.id.get())),
        )
        .collect();
    let mut found = Vec::new();
    for repository in reached {
        let Some(&id) = ids.get(repository) else {
            found.push(Unenrolled {
                repository: repository.to_string(),
                side: "baseline",
                missing: vec!["enrolled_repositories"],
            });
            continue;
        };
        let mut missing = Vec::new();
        if planned.get(repository) != Some(&id) {
            missing.push("enrolled_repositories");
        }
        let anchor = inputs
            .ordering
            .iter()
            .find(|(key, _)| key.get() == id)
            .map(|(_, name)| name);
        if anchor.is_none() || anchor != anchored(id) {
            missing.push("ordering");
        }
        let recorded = |name: &Repo| inputs.historical_ids.get(name).map(|id| id.get());
        let historical = anchor.map_or_else(
            || inputs.historical_ids.values().any(|seen| seen.get() == id),
            |name| recorded(name) == Some(id),
        );
        if !historical {
            missing.push("historical_ids");
        }
        if !missing.is_empty() {
            found.push(Unenrolled {
                repository: repository.to_string(),
                side: "settings",
                missing,
            });
        }
    }
    found
}

fn report_unenrolled(run: &mut Run<'_>, unenrolled: &[Unenrolled]) {
    let named: Vec<_> = unenrolled
        .iter()
        .map(|entry| {
            let side = if entry.side == "baseline" {
                "the baseline capture"
            } else {
                "the planned alias settings"
            };
            format!(
                "{} in {side} ({})",
                entry.repository,
                entry.missing.join(", ")
            )
        })
        .collect();
    run.error(
        ENROLMENT_MISSING,
        &cli::one_sentence(&format!(
            "compare-repo-moves would refuse, because a reached repository is not enrolled: {}",
            named.join("; ")
        )),
        Some("enrol each named repository on the named side: its name and ID in enrolled_repositories (or an approved alias), its ID and baseline name in ordering, and that name and ID in historical_ids; a baseline that lacks one must be captured again with settings that enrol it"),
        Some(false),
        Some(json!({
            "phase": PHASE,
            "repositories": unenrolled.iter().map(|entry| json!({
                "repository": entry.repository, "side": entry.side, "missing": entry.missing,
            })).collect::<Vec<_>>(),
        })),
    );
}

/// The prose for a ready result.
pub fn prose(line: &Value) -> String {
    let moved: Vec<_> = line["moved"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| {
            format!(
                "{} to {}",
                crate::human::hs(&entry["historical"]),
                crate::human::hs(&entry["canonical"])
            )
        })
        .collect();
    let count = line["repositories"].as_array().map_or(0, Vec::len);
    format!(
        "The frontmatter rewrite of {} may proceed: the baseline is alias-intact and the planned settings enrol all {count} reached repositories.",
        moved.join(", ")
    )
}

/// The planned settings' roots, with each root in an approved historical
/// repository respelt with its canonical name. A root that is no issue
/// reference is kept as written, so it never matches a baseline root.
fn canonical_roots(settings: &AliasOperatorSettings) -> BTreeSet<String> {
    settings
        .parameters
        .roots
        .iter()
        .map(|root| {
            IssueRef::parse(root).map_or_else(
                || root.clone(),
                |reference| {
                    settings
                        .inputs
                        .approvals
                        .iter()
                        .find(|alias| alias.historical == Repo::of(&reference))
                        .map_or_else(
                            || reference.clone(),
                            |alias| reference.in_repository(&alias.canonical),
                        )
                        .to_string()
                },
            )
        })
        .collect()
}

/// Whether the planned settings verify against the baseline's bindings and
/// plan the same graph: the same canonical home and the same canonical
/// roots. A home or root respelt with its canonical name still matches. Any
/// other difference would let the rewritten capture reach repositories the
/// baseline does not, which the enrolment check never saw.
fn settings_match(
    run: &mut Run<'_>,
    baseline: &Compared,
    settings: &AliasOperatorSettings,
) -> bool {
    let mut inputs = settings.inputs.clone();
    inputs
        .bindings
        .clone_from(&baseline.capture.inputs.bindings);
    let home = match verified_alias_home(&settings.parameters, &inputs) {
        Ok(home) => home,
        Err(refusal) => {
            refuse(
                run,
                "the planned alias settings do not verify against the baseline's repository bindings",
                "correct the planned alias settings so that plan --alias-settings would accept them",
                json!({"reason": "settings_refused", "refusal": alias_refusal(&refusal)}),
            );
            return false;
        }
    };
    if home != baseline.plan.canonical_home {
        refuse(
            run,
            &format!(
                "the planned alias settings resolve the home to {home}, but the baseline was planned at {}, so the rewritten capture would reach repositories the baseline does not",
                baseline.plan.canonical_home
            ),
            "keep the baseline's home in the planned settings; it may be respelt with its canonical name",
            json!({
                "reason": "settings_home_differs",
                "baseline": baseline.plan.canonical_home.to_string(),
                "settings": home.to_string(),
            }),
        );
        return false;
    }
    let planned_roots = canonical_roots(settings);
    let baseline_roots: BTreeSet<String> = baseline
        .plan
        .roots
        .iter()
        .map(|(_, root)| root.to_string())
        .collect();
    if planned_roots != baseline_roots {
        refuse(
            run,
            "the planned alias settings name other roots than the baseline, so the rewritten capture would reach repositories the baseline does not",
            "keep the baseline's roots in the planned settings; each may be respelt with its canonical name",
            json!({
                "reason": "settings_roots_differ",
                "baseline": baseline_roots,
                "settings": planned_roots,
            }),
        );
        return false;
    }
    true
}
