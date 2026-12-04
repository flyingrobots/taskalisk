//! Diagnose historical repository names without adopting them into planning.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;
use std::path::Path;

use issue_dag_core::{
    Admission, Bundle, IssueRef, Observed, Outcome, Parameters, Parse, PlanningProfile,
    RecordedForge, Repo, Slot, Value as Field, plan_with_profile,
};
use issue_dag_gh::GhForge;
use serde_json::{Value, json};

use crate::parley::{Run, schema_ref};
use crate::{human, replay};

mod guard;

use guard::GuardedForge;

pub(super) const RESULT: (&str, &str) = ("taskalisk.doctor.repositories", "1.0.0");
pub(super) const INPUT: &str = "github:repository identities";
pub(super) const BASELINE_FLAG: &str = "--repository-baseline";

type Baseline = BTreeMap<Repo, NonZeroU64>;

fn read_baseline(run: &mut Run<'_>, path: Option<&Path>) -> Option<Baseline> {
    let Some(path) = path else {
        return Some(Baseline::new());
    };
    let text = replay::read_input(
        run,
        BASELINE_FLAG,
        "doctor.repository_baseline",
        path,
        Some(2),
    )?;
    let baseline = parse_baseline(&text);
    if baseline.is_none() {
        run.error(
            "doctor.repository_baseline_invalid",
            "expected one supported GitHub repository report with unique repository names and valid recorded identities",
            Some("use the JSON Lines written by doctor --repository-moves before the move"),
            Some(false),
            None,
        );
    }
    baseline
}

fn parse_baseline(text: &str) -> Option<Baseline> {
    let mut report = None;
    let schema = schema_ref(RESULT);
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let value: Value = serde_json::from_str(line).ok()?;
        if value["event"] != "doctor.repositories" {
            continue;
        }
        if value["_schema"] != schema
            || value["provider"] != "github"
            || report.replace(value).is_some()
        {
            return None;
        }
    }
    let report = report?;
    let mut baseline = Baseline::new();
    let mut seen = BTreeSet::new();
    for row in report["repositories"].as_array()? {
        let requested = Repo::parse(row["requested"].as_str()?)?;
        if !seen.insert(requested.clone()) {
            return None;
        }
        if row["status"] == "unchanged" {
            let canonical = Repo::parse(row["canonical"].as_str()?)?;
            let id = NonZeroU64::new(row["observed_id"].as_u64()?)?;
            if canonical != requested {
                return None;
            }
            baseline.insert(requested, id);
        }
    }
    Some(baseline)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Location {
    issue: IssueRef,
    field: &'static str,
    reference: String,
}

type Locations = BTreeMap<Repo, BTreeSet<Location>>;

fn note_fields(locations: &mut Locations, issue: &IssueRef, body: &str) {
    let Parse::Block(block) = issue_dag_core::parse(body) else {
        return;
    };
    for field in [".id", ".blocked_by", ".children"] {
        let values = match block.slot(field) {
            Slot::One(Field::String(value)) if field == ".id" => std::slice::from_ref(value),
            Slot::One(Field::List(values)) if field != ".id" => values,
            _ => continue,
        };
        for reference in values {
            if let Some(address) = IssueRef::parse(reference) {
                locations
                    .entry(Repo::of(&address))
                    .or_default()
                    .insert(Location {
                        issue: issue.clone(),
                        field,
                        reference: reference.clone(),
                    });
            }
        }
    }
}

fn inventory(bundle: &Bundle, baseline: &Baseline) -> Locations {
    let parameters = &bundle.parameters;
    let observations = &bundle.observations;
    let mut locations = Locations::new();
    locations.entry(parameters.home.clone()).or_default();
    for repo in baseline.keys().cloned().chain(
        parameters
            .roots
            .iter()
            .filter_map(|root| IssueRef::parse(root))
            .map(|root| Repo::of(&root)),
    ) {
        locations.entry(repo).or_default();
    }
    for issue in observations.issues.keys() {
        locations.entry(Repo::of(issue)).or_default();
    }

    // Discovery may stop at a changed repository. Keep locations from the
    // bodies already read, rechecking both author and editors offline.
    let recorded = RecordedForge::new(observations);
    let mut admission = Admission::new(
        &recorded,
        &parameters.read_scope,
        &parameters.trust.logins,
        parameters.trust.codeowners,
    );
    for (reference, slot) in &observations.bodies {
        let (Observed::Value(body), Some(Observed::Value(issue))) =
            (slot, observations.issues.get(reference))
        else {
            continue;
        };
        let repo = Repo::of(reference);
        if issue.address != *reference || issue.pull_request {
            continue;
        }
        let author = issue.author.as_ref();
        if matches!(
            admission.trusted(author, &repo, issue.author_association.as_deref()),
            Ok(true)
        ) && admission
            .untrusted_editors(author, body, &repo)
            .is_ok_and(|editors| editors.is_empty())
        {
            note_fields(&mut locations, reference, &body.text);
        }
    }
    locations
}

pub(super) fn diagnose(
    run: &mut Run<'_>,
    forge: &GhForge,
    parameters: &Parameters,
    profile: PlanningProfile,
    baseline_path: Option<&Path>,
) -> u8 {
    let Some(baseline) = read_baseline(run, baseline_path) else {
        return 2;
    };
    run.step(
        "discover repository references",
        "check repository identities before traversing the trusted graph closure",
        None,
    );
    let guarded = GuardedForge::new(forge, parameters, &baseline);
    let outcome = plan_with_profile(parameters, &guarded, profile);
    let bundle = Bundle {
        parameters: parameters.clone(),
        observations: forge.observations(),
    };
    if !super::record_observation_digest(run, &bundle, profile) {
        return 2;
    }
    report(run, &guarded, &bundle, outcome.as_ref().ok(), &baseline)
}

fn report(
    run: &mut Run<'_>,
    forge: &GuardedForge<'_>,
    bundle: &Bundle,
    outcome: Option<&Outcome>,
    baseline: &Baseline,
) -> u8 {
    let inventory = inventory(bundle, baseline);
    let repositories: Vec<Value> = inventory
        .into_iter()
        .map(|(requested, locations)| {
            let expected = baseline.get(&requested).copied();
            let probe = forge.probe(&requested);
            let status = probe.status(&requested, expected);
            let observation = probe.identity();
            json!({
                "requested": requested.to_string(),
                "status": status,
                "expected_id": expected.map(NonZeroU64::get),
                "canonical": observation.map(|identity| identity.canonical.to_string()),
                "observed_id": observation.map(|identity| identity.id.get()),
                "locations": locations.into_iter().map(|location| json!({
                    "issue": location.issue.to_string(),
                    "field": location.field,
                    "reference": location.reference,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    run.input_at(
        1,
        &json!(
            repositories
                .iter()
                .map(|row| json!({
                    "requested": row["requested"],
                    "canonical": row["canonical"],
                    "observed_id": row["observed_id"],
                    "status": row["status"],
                }))
                .collect::<Vec<_>>()
        )
        .to_string(),
    );
    run.result(json!({
        "event": "doctor.repositories",
        "_schema": schema_ref(RESULT),
        "provider": "github",
        "home": bundle.parameters.home.to_string(),
        "discovery_complete": matches!(outcome, Some(Outcome::Planned { .. } | Outcome::Invalid { .. })),
        "repositories": repositories,
    }));
    0
}

pub(super) fn prose(line: &Value) -> String {
    let mut lines = vec![format!(
        "Repository identity report for {}",
        human::hs(&line["home"])
    )];
    if line["discovery_complete"] == false {
        lines
            .push("Graph discovery was incomplete and listed locations may be partial.".to_owned());
    }
    for row in line["repositories"].as_array().into_iter().flatten() {
        lines.push(format!(
            "{}: {}",
            human::hs(&row["requested"]),
            human::hs(&row["status"])
        ));
        if !row["canonical"].is_null() {
            lines.push(format!(
                "  observed {} (ID {})",
                human::hs(&row["canonical"]),
                row["observed_id"]
            ));
        }
        if !row["expected_id"].is_null() {
            lines.push(format!("  expected ID {}", row["expected_id"]));
        }
    }
    lines.join("\n")
}
