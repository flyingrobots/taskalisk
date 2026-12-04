//! Explicit GitHub repository aliases for the internal planning preview.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;
use std::ops::Range;

use crate::{Batch, Forge, IssueRef, Missing, Outcome, Parameters, Ranking, Repo};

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

/// Plans the alias-capable profile against scoped canonical observations.
///
/// # Errors
/// Returns an explicit refusal when an approved alias or its evidence cannot
/// be verified, or a required graph observation is missing.
pub fn plan_with_repository_aliases<F: Forge + ?Sized>(
    _parameters: &Parameters,
    _forge: &F,
    _inputs: &RepositoryAliasInputs,
) -> Result<AliasedPlan, AliasRefusal> {
    unimplemented!("verified repository alias planning")
}
