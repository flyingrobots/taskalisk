use std::collections::BTreeSet;
use std::num::NonZeroU64;

use issue_dag_core::{
    AliasRefusal, AliasedPlan, Observations, Parameters, ReadScope, Repo, RepositoryAliasForge,
    RepositoryAliasInputs, RepositoryBinding, plan_with_repository_aliases, verified_alias_home,
};

use crate::{GhError, GhForge, Shown, read, run::Runner};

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
    plan: AliasedPlan,
    /// The freshly observed ID of the canonical home.
    home_id: NonZeroU64,
    /// The alias inputs including the live bindings.
    inputs: RepositoryAliasInputs,
    /// The issue and permission observations read for the plan.
    observed: Observations,
    /// Display metadata read for the plan.
    pub shown: Shown,
    parameters: Parameters,
    metadata_scope: ReadScope,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AliasPlanBasis {
    home_id: NonZeroU64,
    parameters: Parameters,
    metadata_scope: ReadScope,
    inputs: RepositoryAliasInputs,
}

impl LiveAliasPlan {
    pub(crate) fn effect_basis(&self) -> AliasPlanBasis {
        AliasPlanBasis {
            home_id: self.home_id,
            parameters: self.parameters.clone(),
            metadata_scope: self.metadata_scope.clone(),
            inputs: self.inputs.clone(),
        }
    }

    /// The resulting canonical graph and alias provenance.
    #[must_use]
    pub const fn plan(&self) -> &AliasedPlan {
        &self.plan
    }

    /// The immutable observations used to compute the plan.
    #[must_use]
    pub const fn observed(&self) -> &Observations {
        &self.observed
    }

    /// The directly observed identity of the canonical home.
    #[must_use]
    pub const fn home_id(&self) -> NonZeroU64 {
        self.home_id
    }

    /// The retained alias inputs, including live bindings.
    #[must_use]
    pub const fn inputs(&self) -> &RepositoryAliasInputs {
        &self.inputs
    }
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
        fresh.runner = self.alias_runner();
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
            parameters: parameters.clone(),
            metadata_scope: metadata_scope.clone(),
        })
    }

    /// Rechecks the live alias bindings against the plan and current approvals.
    ///
    /// Read the settings from current operator policy. This checks scope and
    /// identity continuity only. The affected operation still needs its own
    /// current authorization and task eligibility checks.
    ///
    /// # Errors
    /// Returns the changed settings or the failed identity check.
    pub fn recheck_live_aliases(
        &self,
        planned: &LiveAliasPlan,
        parameters: &Parameters,
        metadata_scope: &ReadScope,
        approvals: &RepositoryAliasInputs,
    ) -> Result<(), LiveAliasError> {
        let mut previous_settings = planned.inputs.clone();
        let previous_bindings = std::mem::take(&mut previous_settings.bindings);
        let mut current_settings = approvals.clone();
        current_settings.bindings.clear();
        if parameters != &planned.parameters
            || metadata_scope != &planned.metadata_scope
            || current_settings != previous_settings
        {
            return Err(LiveAliasError::SettingsChanged);
        }
        let observed =
            self.refresh_alias_bindings(parameters, metadata_scope, &current_settings)?;
        let home = verified_alias_home(parameters, &observed).map_err(LiveAliasError::Plan)?;
        let expected_home = RepositoryBinding::Bound {
            canonical: home.clone(),
            id: planned.home_id,
        };
        if observed.bindings.get(&home) != Some(&expected_home) {
            return Err(LiveAliasError::BindingChanged(home));
        }
        if let Some(name) = previous_bindings
            .keys()
            .chain(observed.bindings.keys())
            .find(|name| previous_bindings.get(*name) != observed.bindings.get(*name))
        {
            return Err(LiveAliasError::BindingChanged(name.clone()));
        }
        Ok(())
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
        let runner = self.alias_runner();
        for name in names {
            let fresh =
                read::repository_identity(&runner, name).map_err(LiveAliasError::Adapter)?;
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

    pub(crate) fn alias_runner(&self) -> Runner {
        let mut runner = self.runner.clone();
        // Numeric repository IDs are scoped to one GitHub installation.
        runner.env.push(("GH_HOST".into(), "github.com".into()));
        runner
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

    pub(crate) fn recheck_home(&self, id: NonZeroU64) -> Result<(), GhError> {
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
