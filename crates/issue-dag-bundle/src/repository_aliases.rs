//! The retained inputs and result of the verified repository aliases profile.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use issue_dag_core::{
    AliasRefusal, AliasedPlan, Body, Bundle, CodeownersFile, Forge, Issue, IssueRef, Lookup,
    NotFound, Outcome, Parameters, PlanningProfile, PullRequest, ReadScope, RecordedForge,
    Rejection, Repo, RepositoryAlias, RepositoryAliasForge, RepositoryAliasInputs,
    RepositoryBinding, VERIFIED_REPOSITORY_ALIASES_PROFILE, plan_with_repository_aliases,
};
use serde_json::{Map, Value, json};

use crate::dump::envelope_for_profile;
use crate::result::{outcome_graph_json, ranking_fields};
use crate::{
    Read, exact, expect_text, fail, list, observations, parameters, read_scope, repo, strict,
};

/// The bundle version that retains the verified aliases profile's inputs.
pub const ALIAS_BUNDLE_VERSION: &str = "taskalisk-repository-alias-observations/1";
/// The evaluation record version that retains a verified aliases result.
pub const ALIAS_RECORD_VERSION: &str = "taskalisk-repository-alias-evaluation/1";

/// The version of the explicit live operator settings input.
pub const ALIAS_SETTINGS_VERSION: &str = "taskalisk-repository-alias-settings/1";

const PROFILE: PlanningProfile = PlanningProfile::V4;
const EVIDENCE_MEMBERS: [&str; 7] = [
    "home_inventory",
    "approvals",
    "historical_ids",
    "bindings",
    "approved_destinations",
    "enrolled_repositories",
    "ordering",
];

const ALIAS_APPROVAL_MEMBERS: [&str; 5] = [
    "approvals",
    "historical_ids",
    "approved_destinations",
    "enrolled_repositories",
    "ordering",
];

/// Operator-approved settings for live alias discovery and protected effects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasOperatorSettings {
    /// The configured home, roots, read scope and trust policy.
    pub parameters: Parameters,
    /// The addresses that may be checked for repository identity.
    pub metadata_scope: ReadScope,
    /// The repositories separately approved for the requested protected effect.
    pub effect_scope: ReadScope,
    /// Operator approvals and prior identity evidence. Live bindings are observed afresh.
    pub inputs: RepositoryAliasInputs,
}

impl AliasOperatorSettings {
    /// Reads the explicitly provided operator file.
    ///
    /// # Errors
    /// Refuses an invalid or unsupported operator file, including captured
    /// observations and results supplied in place of live settings.
    pub fn read(text: &str) -> Read<Self> {
        let value = strict::parse(text, "settings")?;
        let top = exact(
            &value,
            "settings",
            &[
                "settings",
                "profile",
                "parameters",
                "metadata_scope",
                "effect_scope",
                "alias_evidence",
            ],
            &[],
        )?;
        expect_text(&top["settings"], "settings", ALIAS_SETTINGS_VERSION)?;
        expect_text(
            &top["profile"],
            "profile",
            VERIFIED_REPOSITORY_ALIASES_PROFILE,
        )?;
        let evidence = exact(
            &top["alias_evidence"],
            "alias_evidence",
            &ALIAS_APPROVAL_MEMBERS,
            &[],
        )?;
        let inputs = read_inputs(evidence, BTreeMap::new())?;
        Ok(Self {
            parameters: parameters(&top["parameters"], false)?,
            metadata_scope: read_scope(&top["metadata_scope"], "metadata_scope")?,
            effect_scope: read_scope(&top["effect_scope"], "effect_scope")?,
            inputs,
        })
    }
}

/// The independently retained binding for both home inventories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeInventory {
    /// The configured repository served by the inventories.
    pub repository: Repo,
    /// Its directly observed repository ID, if recorded.
    pub id: Option<NonZeroU64>,
}

/// The complete retained inputs to the alias-capable planning profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasCapture {
    /// Authored run parameters and canonical forge observations.
    pub bundle: Bundle,
    /// The binding of the forge which supplied the inventories.
    pub home_inventory: HomeInventory,
    /// Identity observations and approved interpretation.
    pub inputs: RepositoryAliasInputs,
}

impl AliasCapture {
    /// Reads an alias bundle, validating its shape and its profile identity.
    ///
    /// # Errors
    /// Returns the path and reason for invalid or unsupported input.
    pub fn read(text: &str) -> Read<Self> {
        Self::from_value(&strict::parse(text, "bundle")?)
    }

    pub(crate) fn from_value(value: &Value) -> Read<Self> {
        let top = exact(
            value,
            "bundle",
            &[
                "bundle",
                "format",
                "profile",
                "parameters",
                "observations",
                "alias_evidence",
            ],
            &[],
        )?;
        expect_text(&top["bundle"], "bundle", ALIAS_BUNDLE_VERSION)?;
        expect_text(
            &top["profile"],
            "profile",
            VERIFIED_REPOSITORY_ALIASES_PROFILE,
        )?;
        expect_text(&top["format"], "format", PROFILE.latest_format().as_str())?;
        // The alias planner checks scope after it resolves the home.
        let parameters = parameters(&top["parameters"], false)?;
        let evidence = exact(
            &top["alias_evidence"],
            "alias_evidence",
            &EVIDENCE_MEMBERS,
            &[],
        )?;
        let inventory = exact(
            &evidence["home_inventory"],
            "alias_evidence.home_inventory",
            &["repository", "id"],
            &[],
        )?;
        let home_inventory = HomeInventory {
            repository: repo(
                &inventory["repository"],
                "alias_evidence.home_inventory.repository",
            )?,
            id: if inventory["id"].is_null() {
                None
            } else {
                Some(identity(
                    &inventory["id"],
                    "alias_evidence.home_inventory.id",
                )?)
            },
        };
        // Inventory entries belong to the retained forge's home. The planner
        // independently verifies that binding against the resolved run home.
        let mut inventory_parameters = parameters.clone();
        inventory_parameters.home = home_inventory.repository.clone();
        let observations = observations(&top["observations"], &inventory_parameters, PROFILE)?;
        Ok(Self {
            bundle: Bundle {
                parameters,
                observations,
            },
            home_inventory,
            inputs: read_inputs(
                evidence,
                repositories(&evidence["bindings"], "alias_evidence.bindings", binding)?,
            )?,
        })
    }

    /// Writes the versioned alias observation envelope.
    ///
    /// # Errors
    /// Rejects a bundle that cannot be written and read with this profile.
    pub fn envelope(&self) -> Read<Value> {
        let mut value = envelope_for_profile(&self.bundle, PROFILE)?;
        value["bundle"] = json!(ALIAS_BUNDLE_VERSION);
        value["profile"] = json!(VERIFIED_REPOSITORY_ALIASES_PROFILE);
        let inputs = &self.inputs;
        let approvals: Vec<_> = inputs.approvals.iter().map(|a| json!({
            "historical": a.historical.to_string(), "canonical": a.canonical.to_string(), "id": a.id
        })).collect();
        let ordering: Map<String, Value> = inputs
            .ordering
            .iter()
            .map(|(id, name)| (id.to_string(), json!(name.to_string())))
            .collect();
        value["alias_evidence"] = json!({
            "home_inventory": {
                "repository": self.home_inventory.repository.to_string(),
                "id": self.home_inventory.id,
            },
            "approvals": approvals,
            "historical_ids": named_values(&inputs.historical_ids, |id| json!(id)),
            "bindings": named_values(&inputs.bindings, binding_json),
            "approved_destinations": inputs.approved_destinations.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "enrolled_repositories": named_values(&inputs.enrolled_repositories, |id| json!(id)),
            "ordering": ordering,
        });
        if Self::from_value(&value)? != *self {
            return fail("bundle", "the envelope would discard retained observations");
        }
        Ok(value)
    }

    /// Runs the actual planner with only the retained evidence.
    ///
    /// # Errors
    /// Returns the planner's alias refusal or missing observation.
    pub fn plan(&self) -> Result<AliasedPlan, AliasRefusal> {
        plan_with_repository_aliases(
            &self.bundle.parameters,
            &AliasForge {
                inner: RecordedForge::new(&self.bundle.observations),
                home: &self.home_inventory,
            },
            &self.inputs,
        )
    }
}

fn identity(value: &Value, at: &str) -> Read<NonZeroU64> {
    value
        .as_u64()
        .and_then(NonZeroU64::new)
        .map_or_else(|| fail(at, "must be a positive repository ID"), Ok)
}

fn named_values<T>(map: &BTreeMap<Repo, T>, value_of: impl Fn(&T) -> Value) -> Map<String, Value> {
    map.iter()
        .map(|(name, value)| (name.to_string(), value_of(value)))
        .collect()
}

fn repositories<T>(
    value: &Value,
    at: &str,
    parse: impl Fn(&Value, &str) -> Read<T>,
) -> Read<BTreeMap<Repo, T>> {
    let Some(map) = value.as_object() else {
        return fail(at, "not an object");
    };
    map.iter()
        .map(|(name, value)| {
            let at = format!("{at}[{name:?}]");
            Ok((repo(&json!(name), &at)?, parse(value, &at)?))
        })
        .collect()
}

fn read_ordering(value: &Value) -> Read<BTreeMap<NonZeroU64, Repo>> {
    let at = "alias_evidence.ordering";
    let Some(map) = value.as_object() else {
        return fail(at, "not an object");
    };
    map.iter()
        .map(|(key, value)| {
            let path = format!("{at}[{key:?}]");
            let id = key
                .parse::<NonZeroU64>()
                .ok()
                .filter(|id| id.to_string() == *key);
            match id {
                Some(id) => Ok((id, repo(value, &path)?)),
                None => fail(&path, "must use canonical decimal repository ID"),
            }
        })
        .collect()
}

fn approvals(value: &Value) -> Read<Vec<RepositoryAlias>> {
    let at = "alias_evidence.approvals";
    list(value, at)?
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let path = format!("{at}[{i}]");
            let a = exact(item, &path, &["historical", "canonical", "id"], &[])?;
            Ok(RepositoryAlias {
                historical: repo(&a["historical"], &format!("{path}.historical"))?,
                canonical: repo(&a["canonical"], &format!("{path}.canonical"))?,
                id: identity(&a["id"], &format!("{path}.id"))?,
            })
        })
        .collect()
}

fn destinations(value: &Value) -> Read<BTreeSet<Repo>> {
    let at = "alias_evidence.approved_destinations";
    let mut names = BTreeSet::new();
    for (i, v) in list(value, at)?.iter().enumerate() {
        let path = format!("{at}[{i}]");
        if !names.insert(repo(v, &path)?) {
            return fail(&path, "duplicate repository");
        }
    }
    Ok(names)
}

fn read_inputs(
    evidence: &Map<String, Value>,
    bindings: BTreeMap<Repo, RepositoryBinding>,
) -> Read<RepositoryAliasInputs> {
    Ok(RepositoryAliasInputs {
        approvals: approvals(&evidence["approvals"])?,
        historical_ids: repositories(
            &evidence["historical_ids"],
            "alias_evidence.historical_ids",
            identity,
        )?,
        bindings,
        approved_destinations: destinations(&evidence["approved_destinations"])?,
        enrolled_repositories: repositories(
            &evidence["enrolled_repositories"],
            "alias_evidence.enrolled_repositories",
            identity,
        )?,
        ordering: read_ordering(&evidence["ordering"])?,
    })
}

fn binding(value: &Value, at: &str) -> Read<RepositoryBinding> {
    match value.as_str() {
        Some("absent") => Ok(RepositoryBinding::Absent),
        Some("unavailable") => Ok(RepositoryBinding::Unavailable),
        _ => {
            let outer = exact(value, at, &["bound"], &[])?;
            let path = format!("{at}.bound");
            let item = exact(&outer["bound"], &path, &["canonical", "id"], &[])?;
            Ok(RepositoryBinding::Bound {
                canonical: repo(&item["canonical"], &format!("{path}.canonical"))?,
                id: identity(&item["id"], &format!("{path}.id"))?,
            })
        }
    }
}

fn binding_json(binding: &RepositoryBinding) -> Value {
    match binding {
        RepositoryBinding::Bound { canonical, id } => {
            json!({"bound": {"canonical": canonical.to_string(), "id": id}})
        }
        RepositoryBinding::Absent => json!("absent"),
        RepositoryBinding::Unavailable => json!("unavailable"),
    }
}

struct AliasForge<'a> {
    inner: RecordedForge<'a>,
    home: &'a HomeInventory,
}

impl RepositoryAliasForge for AliasForge<'_> {
    fn home_binding(&self) -> (&Repo, Option<NonZeroU64>) {
        (&self.home.repository, self.home.id)
    }
}

impl Forge for AliasForge<'_> {
    fn home_open_issues(&self) -> Lookup<Vec<IssueRef>> {
        self.inner.home_open_issues()
    }

    fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>> {
        self.inner.home_open_pull_requests()
    }

    fn issue(&self, reference: &IssueRef) -> Lookup<Issue> {
        self.inner.issue(reference)
    }

    fn not_found(&self, reference: &IssueRef) -> Option<NotFound> {
        self.inner.not_found(reference)
    }

    fn body(&self, reference: &IssueRef) -> Lookup<Body> {
        self.inner.body(reference)
    }

    fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>> {
        self.inner.permission(repo, login)
    }

    fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>> {
        self.inner.codeowners(repo)
    }
}

/// The stable reason and subject of a refusal under this record version.
#[must_use]
pub fn alias_refusal(refusal: &AliasRefusal) -> Value {
    let (code, repository) = match refusal {
        AliasRefusal::ConflictingAlias(repo) => ("conflicting_alias", repo),
        AliasRefusal::ChainedAlias(repo) => ("chained_alias", repo),
        AliasRefusal::MissingHistoricalIdentity(repo) => ("missing_historical_identity", repo),
        AliasRefusal::DestinationOutsideScope(repo) => ("destination_outside_scope", repo),
        AliasRefusal::DestinationUnverified(repo) => ("destination_unverified", repo),
        AliasRefusal::HistoricalBindingUnverified(repo) => ("historical_binding_unverified", repo),
        AliasRefusal::HistoricalNameReused(repo) => ("historical_name_reused", repo),
        AliasRefusal::ConflictingIdentity(repo) => ("conflicting_identity", repo),
        AliasRefusal::OrderingUnverified(repo) => ("ordering_unverified", repo),
        AliasRefusal::HomeOutsideScope(repo) => ("home_outside_scope", repo),
        AliasRefusal::HomeInventoryUnverified(repo) => ("home_inventory_unverified", repo),
        AliasRefusal::OrderingNotEnrolled(id) => {
            return json!({"code": "ordering_not_enrolled", "id": id});
        }
        AliasRefusal::Missing(missing) => {
            return json!({"code": "missing_observation", "path": missing.path, "what": missing.what});
        }
    };
    json!({"code": code, "repository": repository.to_string()})
}

pub fn plan_result(plan: &AliasedPlan) -> Value {
    let (mut result, graph) = outcome_graph_json(&plan.outcome, PROFILE);
    if let Some(graph) = graph {
        // A task may keep its rank and batch membership while changing the
        // resource claims that the CLI projects as lock arguments.
        let node_attributes: Map<String, Value> = graph
            .nodes
            .iter()
            .map(|(id, node)| {
                let meters: Vec<_> = node
                    .meters
                    .iter()
                    .map(|meter| json!({"name": meter.name, "slots": meter.slots}))
                    .collect();
                (
                    id.to_string(),
                    json!({
                        "holds": node.holds,
                        "meters": meters,
                        "type": node.task_type.map(issue_dag_core::TaskType::as_str),
                        "size_hours": node.size_hours,
                    }),
                )
            })
            .collect();
        result.insert("node_attributes".to_owned(), Value::Object(node_attributes));
    }
    result.insert(
        "canonical_home".to_owned(),
        json!(plan.canonical_home.to_string()),
    );
    result.insert(
        "roots".to_owned(),
        json!(
            plan.roots
                .iter()
                .map(|(authored, canonical)| {
                    json!({"authored": authored, "canonical": canonical.to_string()})
                })
                .collect::<Vec<_>>()
        ),
    );
    result.insert("references".to_owned(), json!(plan.references.iter().map(|r| {
        json!({"authored": r.authored, "canonical": r.canonical.to_string(), "subject": r.subject.to_string(),
            "field": r.field, "line": {"start": r.line.start, "end": r.line.end}})
    }).collect::<Vec<_>>()));
    if let (Some(ranking), Some(batch)) = (&plan.ranking, &plan.batch) {
        ranking_fields(ranking, batch, &mut result);
        result.insert(
            "rank".to_owned(),
            json!(
                ranking
                    .order
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            ),
        );
    }
    let reason = match &plan.outcome {
        Outcome::Incomplete { unavailable, cause } => Some(json!({
            "unavailable": unavailable,
            "not_found": cause.as_ref().map(|c| json!({"reference": c.reference.to_string(), "kind": c.not_found.as_str()})),
        })),
        Outcome::Rejected(rejection) => Some(match rejection {
            Rejection::UnknownPolicy(policy) => {
                json!({"code": "unknown_policy", "subject": policy})
            }
            Rejection::RootNotAReference(root) => json!({"code": "invalid_root", "subject": root}),
            Rejection::RootOutsideScope(root) => {
                json!({"code": "root_outside_scope", "subject": root.to_string()})
            }
        }),
        _ => None,
    };
    if let Some(reason) = reason {
        result.insert("reason".to_owned(), reason);
    }
    Value::Object(result)
}
