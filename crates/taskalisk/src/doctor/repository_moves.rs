//! Diagnose historical repository names without adopting them into planning.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;
use std::path::Path;

use issue_dag_core::{
    Admission, Bundle, IssueRef, Observed, Outcome, Parse, RecordedForge, Repo, Slot,
    Value as Field, plan_with_profile,
};
use issue_dag_gh::GhForge;
use serde_json::{Value, json};

use crate::parley::{Run, schema_ref};
use crate::{human, replay};

pub(super) const RESULT: (&str, &str) = ("taskalisk.doctor.repositories", "1.0.0");
pub(super) const INPUT: &str = "github:repository identities";
pub(super) const BASELINE_FLAG: &str = "--repository-baseline";

type Baseline = BTreeMap<Repo, NonZeroU64>;

fn read_baseline(
    run: &mut Run<'_>,
    path: Option<&Path>,
    home: &Repo,
    index: usize,
) -> Option<Baseline> {
    let Some(path) = path else {
        return Some(Baseline::new());
    };
    let text = replay::read_input(
        run,
        BASELINE_FLAG,
        "doctor.repository_baseline",
        path,
        Some(index),
    )?;
    let baseline = parse_baseline(&text, home);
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

fn optional_id(value: &Value) -> Result<Option<NonZeroU64>, ()> {
    if value.is_null() {
        Ok(None)
    } else {
        value.as_u64().and_then(NonZeroU64::new).map(Some).ok_or(())
    }
}

fn baseline_row(row: &Value) -> Option<(Repo, Option<NonZeroU64>)> {
    let requested = Repo::parse(row["requested"].as_str()?)?;
    let expected = optional_id(row.get("expected_id")?).ok()?;
    let observed = optional_id(row.get("observed_id")?).ok()?;
    let canonical = match row.get("canonical")? {
        Value::Null => None,
        Value::String(name) => Some(Repo::parse(name)?),
        _ => return None,
    };
    let status = row["status"].as_str()?;
    let valid = match (status, canonical, expected, observed) {
        ("unchanged", Some(repo), expected, Some(actual)) => {
            repo == requested && expected.is_none_or(|id| id == actual)
        }
        ("verified_move", Some(repo), Some(expected), Some(actual)) => {
            repo != requested && expected == actual
        }
        ("old_name_reused", Some(_), Some(expected), Some(actual)) => expected != actual,
        ("missing_baseline", Some(_), None, Some(_))
        | ("ambiguous_absence" | "unavailable" | "out_of_scope", None, _, None) => true,
        _ => false,
    };
    let locations_valid = row["locations"].as_array()?.iter().all(|location| {
        location.as_object().is_some_and(|fields| fields.len() == 3)
            && location["issue"]
                .as_str()
                .and_then(IssueRef::parse)
                .is_some()
            && matches!(
                location["field"].as_str(),
                Some(".id" | ".blocked_by" | ".children")
            )
            && location["reference"]
                .as_str()
                .and_then(IssueRef::parse)
                .is_some_and(|reference| Repo::of(&reference) == requested)
    });
    let identity = if status == "unchanged" {
        observed
    } else {
        expected
    };
    (valid && locations_valid && row.as_object()?.len() == 6).then_some((requested, identity))
}

fn parse_baseline(text: &str, home: &Repo) -> Option<Baseline> {
    let mut report = None;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let value = issue_dag_bundle::parse_strict_json(line, "repository baseline").ok()?;
        if value["event"] != "doctor.repositories" {
            continue;
        }
        if value.as_object()?.len() != 10
            || value["_schema"] != schema_ref(RESULT)
            || value["provider"] != "github"
            || value["run"].as_str()?.is_empty()
            || value["t"].as_u64().is_none()
            || value["seq"].as_u64().is_none_or(|seq| seq == 0)
            || !matches!(
                (
                    value["discovery"].as_str(),
                    value["discovery_complete"].as_bool()
                ),
                (Some("captured"), Some(true))
                    | (Some("capture_incomplete" | "no_capture"), Some(false))
            )
            || Repo::parse(value["home"].as_str()?).as_ref() != Some(home)
            || report.replace(value).is_some()
        {
            return None;
        }
    }
    let report = report?;
    let mut baseline = Baseline::new();
    let mut seen = BTreeSet::new();
    for row in report["repositories"].as_array()? {
        let (name, identity) = baseline_row(row)?;
        if !seen.insert(name.clone())
            || (report["discovery"] == "no_capture" && !row["locations"].as_array()?.is_empty())
        {
            return None;
        }
        if let Some(identity) = identity {
            baseline.insert(name, identity);
        }
    }
    seen.contains(home).then_some(baseline)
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

fn inventory(locations: &mut Locations, bundle: &Bundle, subjects: &[IssueRef]) {
    let parameters = &bundle.parameters;
    let observations = &bundle.observations;
    for issue in subjects {
        locations.entry(Repo::of(issue)).or_default();
    }

    // The capture contains bodies read during discovery. Verify author and
    // editor admission against its recorded observations before using them.
    let recorded = RecordedForge::new(observations);
    let mut admission = Admission::new(
        &recorded,
        &parameters.read_scope,
        &parameters.trust.logins,
        parameters.trust.codeowners,
    );
    for reference in subjects {
        let (Some(Observed::Value(body)), Some(Observed::Value(issue))) = (
            observations.bodies.get(reference),
            observations.issues.get(reference),
        ) else {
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
            note_fields(locations, reference, &body.text);
        }
    }
}

fn captured_inventory(
    run: &mut Run<'_>,
    path: &Path,
    home: &Repo,
    locations: &mut Locations,
) -> Option<bool> {
    let text = replay::read_input(run, "--bundle", "bundle", path, Some(1))?;
    let bundle = issue_dag_bundle::load_for_ranking(&text)
        .ok()
        .filter(|(bundle, _)| bundle.parameters.home == *home);
    let Some((mut bundle, profile)) = bundle else {
        run.error(
            "doctor.repository_bundle_invalid",
            "expected a supported observation bundle for the explicitly selected repository",
            Some("select the historical home with --repo and pass its original plan --capture-bundle bundle"),
            Some(false),
            None,
        );
        return None;
    };
    // Discovery of issue references is independent of PR readiness. Project
    // the compatibility planner's required PR slots to empty observations.
    // The resulting plan is used only to get its issue discovery.
    let observations = &mut bundle.observations;
    observations.home_open_pull_requests = Some(Observed::Value(Vec::new()));
    observations.repository_open_pull_requests = observations
        .issues
        .keys()
        .map(|issue| (Repo::of(issue), Observed::Value(Vec::new())))
        .collect();
    let recorded = RecordedForge::new(observations);
    let outcome = plan_with_profile(&bundle.parameters, &recorded, profile);
    let (subjects, complete) = match outcome {
        Ok(Outcome::Planned { graph, .. }) => (graph.visit_order, true),
        Ok(Outcome::Invalid { discovered, .. }) => (discovered.visit_order, true),
        Ok(Outcome::Rejected(rejection)) => {
            crate::cli::reject(run, &rejection);
            return None;
        }
        Ok(Outcome::Incomplete { .. }) | Err(_) => (
            bundle
                .observations
                .issues
                .keys()
                .filter(|issue| bundle.parameters.read_scope.contains(&Repo::of(issue)))
                .cloned()
                .collect(),
            false,
        ),
    };
    inventory(locations, &bundle, &subjects);
    Some(complete)
}

pub(super) fn diagnose(
    run: &mut Run<'_>,
    home: &Repo,
    trusted_repositories: &BTreeSet<Repo>,
    cwd: &Path,
    bundle_path: Option<&Path>,
    baseline_path: Option<&Path>,
) -> u8 {
    let Some(baseline) = read_baseline(
        run,
        baseline_path,
        home,
        if bundle_path.is_some() { 2 } else { 1 },
    ) else {
        return 2;
    };
    let mut locations = Locations::new();
    locations.entry(home.clone()).or_default();
    for name in baseline.keys().chain(trusted_repositories) {
        locations.entry(name.clone()).or_default();
    }
    let discovery = if let Some(path) = bundle_path {
        match captured_inventory(run, path, home, &mut locations) {
            Some(true) => "captured",
            Some(false) => "capture_incomplete",
            None => return 2,
        }
    } else {
        "no_capture"
    };
    let forge = GhForge::new(home.clone()).current_dir(cwd);
    run.step(
        "read repository identities",
        "read metadata only for names in the explicitly approved scope",
        None,
    );
    let repositories: Vec<Value> = locations
        .into_iter()
        .map(|(requested, locations)| {
            let expected = baseline.get(&requested).copied();
            let (status, observation) =
                if requested.owner() == home.owner() || trusted_repositories.contains(&requested) {
                    match forge.repository_identity(&requested) {
                        Ok(Some(identity)) => {
                            let status = if expected.is_some_and(|id| id != identity.id) {
                                "old_name_reused"
                            } else if baseline_path.is_some() && expected.is_none() {
                                "missing_baseline"
                            } else if identity.canonical == requested {
                                "unchanged"
                            } else if expected.is_some() {
                                "verified_move"
                            } else {
                                "missing_baseline"
                            };
                            (status, Some(identity))
                        }
                        Ok(None) => ("ambiguous_absence", None),
                        Err(_) => ("unavailable", None),
                    }
                } else {
                    ("out_of_scope", None)
                };
            json!({
                "requested": requested.to_string(),
                "status": status,
                "expected_id": expected.map(NonZeroU64::get),
                "canonical": observation.as_ref().map(|identity| identity.canonical.to_string()),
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
        0,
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
        "home": home.to_string(),
        "discovery_complete": discovery == "captured",
        "discovery": discovery,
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
        lines.push(format!(
            "Issue location coverage: {}",
            human::hs(&line["discovery"])
        ));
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
        for location in row["locations"].as_array().into_iter().flatten() {
            lines.push(format!(
                "  {} {} contains {}",
                human::hs(&location["issue"]),
                human::hs(&location["field"]),
                human::hs(&location["reference"])
            ));
        }
    }
    lines.join("\n")
}
