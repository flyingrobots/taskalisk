use std::num::NonZeroU64;

use issue_dag_core::{
    AliasRefusal, AliasedPlan, Observations, Parameters, ReadScope, Repo, RepositoryAliasInputs,
};

use crate::{GhError, GhForge, Shown};

/// Failure to make a live plan using repository aliases.
#[derive(Debug)]
pub enum LiveAliasError {
    /// A requested repository address is outside authorized metadata scope.
    MetadataOutsideScope(Repo),
    /// The live GitHub adapter failed to observe required data.
    Adapter(GhError),
    /// The alias planner refused the identity or lacked graph input.
    Plan(AliasRefusal),
}

/// A live alias plan and the observations used to evaluate it.
#[derive(Debug)]
pub struct LiveAliasPlan {
    /// The alias planner's result.
    pub plan: AliasedPlan,
    /// The freshly observed ID of the canonical home.
    pub home_id: NonZeroU64,
    /// The alias inputs including the live bindings.
    pub inputs: RepositoryAliasInputs,
    /// The issue and permission observations read for the plan.
    pub observed: Observations,
    /// Display metadata read for the plan.
    pub shown: Shown,
}

impl GhForge {
    /// Plans against fresh canonical GitHub observations.
    ///
    /// # Errors
    /// Refuses unavailable, contradictory or out-of-scope observations.
    pub fn plan_verified_aliases(
        &self,
        parameters: &Parameters,
        _metadata_scope: &ReadScope,
        _approvals: &RepositoryAliasInputs,
    ) -> Result<LiveAliasPlan, LiveAliasError> {
        Err(LiveAliasError::Plan(AliasRefusal::HomeInventoryUnverified(
            parameters.home.clone(),
        )))
    }
}
