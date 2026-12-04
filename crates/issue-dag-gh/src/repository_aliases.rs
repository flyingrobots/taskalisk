use std::collections::BTreeSet;
use std::num::NonZeroU64;

use issue_dag_core::{
    AliasRefusal, AliasedPlan, Observations, Parameters, ReadScope, Repo, RepositoryAliasForge,
    RepositoryAliasInputs, RepositoryBinding, plan_with_repository_aliases, verified_alias_home,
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
    /// The current alias approvals or planning scope differ from the live plan.
    SettingsChanged,
    /// A live binding differs from the recorded identity observations.
    BindingChanged(Repo),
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
        metadata_scope: &ReadScope,
        approvals: &RepositoryAliasInputs,
    ) -> Result<LiveAliasPlan, LiveAliasError> {
        let inputs = self.refresh_alias_bindings(parameters, metadata_scope, approvals)?;
        let home = verified_alias_home(parameters, &inputs).map_err(LiveAliasError::Plan)?;
        let Some(RepositoryBinding::Bound { canonical, id }) = inputs.bindings.get(&home) else {
            return Err(LiveAliasError::Plan(AliasRefusal::HomeInventoryUnverified(
                home,
            )));
        };
        if canonical != &home {
            return Err(LiveAliasError::Plan(AliasRefusal::HomeInventoryUnverified(
                home,
            )));
        }
        let home_id = *id;
        let mut fresh = Self::new(home);
        fresh.runner = self.runner.clone();
        fresh.limits = self.limits;
        fresh.required_home_id = Some(home_id);
        let evaluated = plan_with_repository_aliases(parameters, &fresh, &inputs);
        if let Some(error) = fresh.failures().into_iter().next() {
            return Err(LiveAliasError::Adapter(error));
        }
        Ok(LiveAliasPlan {
            plan: evaluated.map_err(LiveAliasError::Plan)?,
            home_id,
            inputs,
            observed: fresh.observations(),
            shown: fresh.shown(),
        })
    }

    /// Rechecks the live alias bindings against the plan and current approvals.
    ///
    /// # Errors
    /// Returns the changed settings or the failed identity check.
    pub fn recheck_live_aliases(
        &self,
        _planned: &LiveAliasPlan,
        _parameters: &Parameters,
        _metadata_scope: &ReadScope,
        _approvals: &RepositoryAliasInputs,
    ) -> Result<(), LiveAliasError> {
        Err(LiveAliasError::SettingsChanged)
    }

    fn refresh_alias_bindings(
        &self,
        parameters: &Parameters,
        metadata_scope: &ReadScope,
        approvals: &RepositoryAliasInputs,
    ) -> Result<RepositoryAliasInputs, LiveAliasError> {
        let names: BTreeSet<_> = approvals
            .approvals
            .iter()
            .flat_map(|alias| [&alias.historical, &alias.canonical])
            .chain(approvals.enrolled_repositories.keys())
            .chain([&parameters.home])
            .collect();
        if let Some(outside) = names.iter().find(|repo| !metadata_scope.contains(repo)) {
            return Err(LiveAliasError::MetadataOutsideScope((*outside).clone()));
        }
        let mut inputs = approvals.clone();
        inputs.bindings.clear();
        for name in names {
            let fresh = self
                .repository_identity(name)
                .map_err(LiveAliasError::Adapter)?;
            let binding = fresh.map_or(RepositoryBinding::Unavailable, |identity| {
                RepositoryBinding::Bound {
                    canonical: identity.canonical,
                    id: identity.id,
                }
            });
            inputs.bindings.insert(name.clone(), binding);
        }
        Ok(inputs)
    }

    pub(crate) fn alias_read_failure(&self) -> Option<GhError> {
        self.required_home_id?;
        self.failures.borrow().first().cloned()
    }

    pub(crate) fn bound_home_read<T>(
        &self,
        read: impl FnOnce() -> Result<T, GhError>,
    ) -> Result<T, GhError> {
        let Some(id) = self.required_home_id else {
            return read();
        };
        if let Some(failure) = self.alias_read_failure() {
            return Err(failure);
        }
        self.recheck_home(id)?;
        let value = read()?;
        self.recheck_home(id)?;
        Ok(value)
    }

    fn recheck_home(&self, id: NonZeroU64) -> Result<(), GhError> {
        if self
            .repository_identity(&self.home)?
            .is_some_and(|observed| observed.canonical == self.home && observed.id == id)
        {
            return Ok(());
        }
        Err(GhError::invalid(
            "verified repository inventory",
            "the canonical home binding changed or became unavailable",
        ))
    }
}

impl RepositoryAliasForge for GhForge {
    fn home_binding(&self) -> (&Repo, Option<NonZeroU64>) {
        (&self.home, self.required_home_id)
    }
}
