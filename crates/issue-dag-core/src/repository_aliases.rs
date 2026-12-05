//! Explicit GitHub repository aliases for the internal planning preview.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;
use std::ops::Range;

use crate::plan::plan_with_alias_evaluation;
use crate::rank::rank_with_ordering;
use crate::{
    Batch, Forge, Graph, IssueRef, Missing, Outcome, Parameters, Parse, PlanningProfile, Ranking,
    ReadScope, Repo, Value, select_with_profile,
};

/// The identity of the alias-capable internal planning profile.
pub const VERIFIED_REPOSITORY_ALIASES_PROFILE: &str =
    "taskalisk/verified-repository-aliases-preview/1";

/// An operator-approved interpretation of one historical repository name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepositoryAlias {
    /// The qualified name that can appear in authored references.
    pub historical: Repo,
    /// The approved current qualified name.
    pub canonical: Repo,
    /// The GitHub repository ID approved for both names.
    pub id: NonZeroU64,
}

/// A fresh observation for a requested GitHub repository name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepositoryBinding {
    /// GitHub returned an address and numeric identity.
    Bound {
        /// The canonical name in that observation.
        canonical: Repo,
        /// GitHub's repository ID.
        id: NonZeroU64,
    },
    /// Authoritative evidence that the historical address is absent.
    Absent,
    /// The address could not be established, including an ambiguous 404.
    Unavailable,
}

/// Trusted inputs to a repository-move evaluation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepositoryAliasInputs {
    /// The alias declarations from the operator.
    pub approvals: Vec<RepositoryAlias>,
    /// Historical identity observations from a trusted baseline.
    pub historical_ids: BTreeMap<Repo, NonZeroU64>,
    /// Fresh observations keyed by the exact name requested.
    pub bindings: BTreeMap<Repo, RepositoryBinding>,
    /// Independently approved canonical destinations.
    pub approved_destinations: BTreeSet<Repo>,
    /// Current repositories explicitly enrolled for stable ordering.
    pub enrolled_repositories: BTreeMap<Repo, NonZeroU64>,
    /// Baseline names used to break ranking ties, keyed by repository ID.
    pub ordering: BTreeMap<NonZeroU64, Repo>,
}

/// Why the profile refused a repository alias or could not plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AliasRefusal {
    /// A historical name was declared more than once.
    ConflictingAlias(Repo),
    /// A mapping targets another historical alias or itself.
    ChainedAlias(Repo),
    /// The approved identity is absent from the trusted historical evidence.
    MissingHistoricalIdentity(Repo),
    /// The target lacks separate operator approval or current read scope.
    DestinationOutsideScope(Repo),
    /// The target's direct observation differs from the approved name or ID.
    DestinationUnverified(Repo),
    /// The old name is not conclusively absent or bound to the approved target.
    HistoricalBindingUnverified(Repo),
    /// The old name now resolves to another repository ID.
    HistoricalNameReused(Repo),
    /// The canonical repo has conflicting identity or ordering inputs.
    ConflictingIdentity(Repo),
    /// The ordering name is missing or unverified.
    OrderingUnverified(Repo),
    /// A baseline ordering key has no enrolled repository.
    OrderingNotEnrolled(NonZeroU64),
    /// The resolved home is outside the current read scope.
    HomeOutsideScope(Repo),
    /// The forge inventories target another home or lack its enrolled identity.
    HomeInventoryUnverified(Repo),
    /// A graph observation required by the evaluator was not recorded.
    Missing(Missing),
}

/// An authored issue reference and the source of its canonical interpretation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceResolution {
    /// The issue that wrote the reference.
    pub subject: IssueRef,
    /// The qualified frontmatter key.
    pub field: &'static str,
    /// The byte range of the entry line in the original issue body.
    pub line: Range<usize>,
    /// The authored reference.
    pub authored: String,
    /// The canonical reference used in the graph.
    pub canonical: IssueRef,
}

/// The output of the internal alias-capable planner.
#[derive(Debug)]
pub struct AliasedPlan {
    /// The exact interpretation identity.
    pub profile: &'static str,
    /// The resolved home repository.
    pub canonical_home: Repo,
    /// Explicit roots, paired with their canonical interpretation in written order.
    pub roots: Vec<(String, IssueRef)>,
    /// The ordinary planner's outcome for the canonical graph.
    pub outcome: Outcome,
    /// Rank and readiness with the baseline ordering keys.
    pub ranking: Option<Ranking>,
    /// The resulting ordered batch.
    pub batch: Option<Batch>,
    /// Source references recorded after author and editor admission.
    pub references: Vec<ReferenceResolution>,
}

/// A forge whose home inventories are bound to an observed repository.
pub trait RepositoryAliasForge: Forge {
    /// The one configured repository served by both home inventories.
    ///
    /// Return its directly observed canonical name and, when recorded, its
    /// numeric identity. This reads the adapter's supplied binding without I/O.
    fn home_binding(&self) -> (&Repo, Option<NonZeroU64>);
}

/// Resolves the authorized home before the live adapter binds its inventories.
///
/// # Errors
/// Refuses invalid aliases, ordering evidence, or current read scope.
pub fn verified_alias_home(
    parameters: &Parameters,
    inputs: &RepositoryAliasInputs,
) -> Result<Repo, AliasRefusal> {
    let aliases = AliasEvaluation::verify(inputs, &parameters.read_scope)?;
    aliases.checked_home(parameters)
}

/// Plans the alias-capable profile against scoped canonical observations.
///
/// The caller must obtain fresh bindings within the approved read scope and
/// configure both home inventories on the forge for the verified canonical
/// home. The planner compares the forge's own home binding to the resolved
/// address and, for an enrolled home, its verified repository ID before
/// reading either inventory.
///
/// The preview inherits V4 semantics, including home-only open pull request
/// inventory. Examine the embedded [`Outcome`] before using
/// [`AliasedPlan::ranking`] or [`AliasedPlan::batch`]. A rejected, incomplete,
/// or invalid outcome can be returned inside `Ok` without either preview.
///
/// # Errors
/// Returns an explicit refusal when an approved alias or its evidence cannot
/// be verified, or a required graph observation is missing.
pub fn plan_with_repository_aliases<F: RepositoryAliasForge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    inputs: &RepositoryAliasInputs,
) -> Result<AliasedPlan, AliasRefusal> {
    let mut aliases = AliasEvaluation::verify(inputs, &parameters.read_scope)?;
    let mut current = parameters.clone();
    current.home = aliases.checked_home(parameters)?;
    let (forge_home, forge_home_id) = forge.home_binding();
    if forge_home != &current.home
        || aliases
            .ordering
            .get(&current.home)
            .is_some_and(|(id, _)| Some(*id) != forge_home_id)
    {
        return Err(AliasRefusal::HomeInventoryUnverified(current.home));
    }
    let mut roots = Vec::new();
    for root in &mut current.roots {
        if let Some(reference) = IssueRef::parse(root) {
            let canonical = aliases.canonical_issue(&reference);
            roots.push((std::mem::replace(root, canonical.to_string()), canonical));
        }
    }
    let profile = PlanningProfile::V4;
    let outcome = plan_with_alias_evaluation(&current, forge, profile, Some(&mut aliases))
        .map_err(AliasRefusal::Missing)?;
    let (ranking, batch) = if let Outcome::Planned { graph, .. } = &outcome {
        aliases.verify_ordering(graph)?;
        let ranking =
            rank_with_ordering(graph, profile, |reference| aliases.ordering_key(reference));
        let batch = ranking
            .as_ref()
            .map(|ranking| select_with_profile(graph, ranking, &current.capacities, profile));
        (ranking, batch)
    } else {
        (None, None)
    };
    Ok(AliasedPlan {
        profile: VERIFIED_REPOSITORY_ALIASES_PROFILE,
        canonical_home: current.home,
        roots,
        outcome,
        ranking,
        batch,
        references: aliases.references,
    })
}

pub struct AliasEvaluation {
    destinations: BTreeMap<Repo, Repo>,
    ordering: BTreeMap<Repo, (NonZeroU64, Repo)>,
    references: Vec<ReferenceResolution>,
}

impl AliasEvaluation {
    pub fn verify(
        inputs: &RepositoryAliasInputs,
        read_scope: &ReadScope,
    ) -> Result<Self, AliasRefusal> {
        let mut declarations = BTreeMap::new();
        for alias in &inputs.approvals {
            if declarations.insert(&alias.historical, alias).is_some() {
                return Err(AliasRefusal::ConflictingAlias(alias.historical.clone()));
            }
        }
        let mut destinations = BTreeMap::new();
        let mut targets = BTreeMap::new();
        for alias in declarations.values() {
            if declarations.contains_key(&alias.canonical) {
                return Err(AliasRefusal::ChainedAlias(alias.historical.clone()));
            }
            verify_alias(alias, inputs, read_scope)?;
            register_ordering_target(&mut targets, alias.id, &alias.canonical)?;
            destinations.insert(alias.historical.clone(), alias.canonical.clone());
        }
        for (repository, id) in &inputs.enrolled_repositories {
            let expected = RepositoryBinding::Bound {
                canonical: repository.clone(),
                id: *id,
            };
            if !read_scope.contains(repository)
                || inputs.bindings.get(repository) != Some(&expected)
            {
                return Err(AliasRefusal::OrderingUnverified(repository.clone()));
            }
            register_ordering_target(&mut targets, *id, repository)?;
        }
        for id in inputs.ordering.keys() {
            if !targets.contains_key(id) {
                return Err(AliasRefusal::OrderingNotEnrolled(*id));
            }
        }
        let mut ordering = BTreeMap::new();
        for (id, repository) in targets {
            let anchor = inputs
                .ordering
                .get(&id)
                .filter(|name| inputs.historical_ids.get(*name) == Some(&id))
                .ok_or_else(|| AliasRefusal::OrderingUnverified(repository.clone()))?;
            ordering.insert(repository.clone(), (id, anchor.clone()));
        }
        Ok(Self {
            destinations,
            ordering,
            references: Vec::new(),
        })
    }

    fn checked_home(&self, parameters: &Parameters) -> Result<Repo, AliasRefusal> {
        let home = self.canonical_repository(&parameters.home).clone();
        if !parameters.read_scope.contains(&home) {
            return Err(AliasRefusal::HomeOutsideScope(home));
        }
        Ok(home)
    }

    fn canonical_repository<'a>(&'a self, repository: &'a Repo) -> &'a Repo {
        self.destinations.get(repository).unwrap_or(repository)
    }

    pub(crate) fn canonical_issue(&self, issue: &IssueRef) -> IssueRef {
        self.destinations.get(&Repo::of(issue)).map_or_else(
            || issue.clone(),
            |repository| issue.in_repository(repository),
        )
    }

    fn ordering_key(&self, issue: &IssueRef) -> String {
        self.ordering.get(&Repo::of(issue)).map_or_else(
            || issue.to_string(),
            |(_, anchor)| issue.in_repository(anchor).to_string(),
        )
    }

    fn verify_ordering(&self, graph: &Graph) -> Result<(), AliasRefusal> {
        let mut repositories_by_key = BTreeMap::new();
        for reference in graph.nodes.keys() {
            let repository = Repo::of(reference);
            let key = self
                .ordering
                .get(&repository)
                .map_or(&repository, |(_, anchor)| anchor);
            if repositories_by_key
                .insert(key.clone(), repository.clone())
                .is_some_and(|previous| previous != repository)
            {
                return Err(AliasRefusal::ConflictingIdentity(key.clone()));
            }
        }
        Ok(())
    }

    pub(crate) fn canonicalize_document(&mut self, subject: &IssueRef, parsed: &mut Parse) {
        let Parse::Block(block) = parsed else {
            return;
        };
        for entry in block.entries_mut() {
            let field = match entry.key.as_str() {
                ".id" => ".id",
                ".blocked_by" => ".blocked_by",
                ".children" => ".children",
                _ => continue,
            };
            match &mut entry.value {
                Some(Value::String(text)) if field == ".id" => {
                    self.canonicalize_field(subject, field, &entry.line, text);
                }
                Some(Value::List(items)) if field != ".id" => {
                    let mut seen = BTreeSet::new();
                    items.retain_mut(|text| {
                        self.canonicalize_field(subject, field, &entry.line, text)
                            .is_none_or(|canonical| seen.insert(canonical))
                    });
                }
                _ => {}
            }
        }
    }

    fn canonicalize_field(
        &mut self,
        subject: &IssueRef,
        field: &'static str,
        line: &Range<usize>,
        text: &mut String,
    ) -> Option<IssueRef> {
        let canonical = self.canonical_issue(&IssueRef::parse(text)?);
        let authored = std::mem::replace(text, canonical.to_string());
        self.references.push(ReferenceResolution {
            subject: subject.clone(),
            field,
            line: line.clone(),
            authored,
            canonical: canonical.clone(),
        });
        Some(canonical)
    }
}

fn register_ordering_target<'a>(
    targets: &mut BTreeMap<NonZeroU64, &'a Repo>,
    id: NonZeroU64,
    repository: &'a Repo,
) -> Result<(), AliasRefusal> {
    if targets
        .insert(id, repository)
        .is_some_and(|previous| previous != repository)
    {
        return Err(AliasRefusal::ConflictingIdentity(repository.clone()));
    }
    Ok(())
}

fn verify_alias(
    alias: &RepositoryAlias,
    inputs: &RepositoryAliasInputs,
    read_scope: &ReadScope,
) -> Result<(), AliasRefusal> {
    if inputs.historical_ids.get(&alias.historical) != Some(&alias.id) {
        return Err(AliasRefusal::MissingHistoricalIdentity(
            alias.historical.clone(),
        ));
    }
    if !inputs.approved_destinations.contains(&alias.canonical)
        || !read_scope.contains(&alias.canonical)
    {
        return Err(AliasRefusal::DestinationOutsideScope(
            alias.canonical.clone(),
        ));
    }
    let expected = RepositoryBinding::Bound {
        canonical: alias.canonical.clone(),
        id: alias.id,
    };
    if inputs.bindings.get(&alias.canonical) != Some(&expected) {
        return Err(AliasRefusal::DestinationUnverified(alias.canonical.clone()));
    }
    match inputs.bindings.get(&alias.historical) {
        Some(RepositoryBinding::Bound { id, .. }) if *id != alias.id => {
            Err(AliasRefusal::HistoricalNameReused(alias.historical.clone()))
        }
        Some(RepositoryBinding::Absent) => Ok(()),
        Some(binding) if *binding == expected => Ok(()),
        _ => Err(AliasRefusal::HistoricalBindingUnverified(
            alias.historical.clone(),
        )),
    }
}
