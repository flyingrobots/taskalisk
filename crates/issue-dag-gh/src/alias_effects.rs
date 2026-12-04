//! Live destination policy checks for effects planned using a repository alias.

use issue_dag_core::{IssueRef, Parameters, ReadScope, RepositoryAliasInputs};

use crate::{GhError, GhForge, LiveAliasError, LiveAliasPlan};

/// The current operator settings for an effect.
pub struct AliasEffectSettings<'a> {
    /// Planning roots, issue read scope and trust policy.
    pub parameters: &'a Parameters,
    /// Scope approved for GitHub repository identity lookups.
    pub metadata_scope: &'a ReadScope,
    /// Current operator alias approvals and historical evidence.
    pub aliases: &'a RepositoryAliasInputs,
    /// Repositories explicitly allowed for the protected operation.
    pub effect_scope: &'a ReadScope,
}

/// The operation whose live authority must be confirmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AliasEffectKind {
    /// A Taskalisk issue-body edit checked by the edit planner.
    IssueEdit,
    /// Admission to start a task, also subject to the claim protocol.
    Dispatch,
}

/// The reason the current authority check refused an effect.
#[derive(Debug)]
pub enum AliasEffectError {
    /// The previous plan's identity or settings no longer match.
    Aliases(LiveAliasError),
    /// The target is outside independently granted effect scope.
    OutsideEffectScope,
    /// The current operator effect scope differs from the planned one.
    EffectScopeChanged,
    /// The request is not a canonical eligible task in the live plan.
    IneligibleTarget,
    /// A required live GitHub observation was unavailable or invalid.
    Observation(GhError),
    /// The authenticated account is not admitted to the destination.
    ActorNotAdmitted,
    /// The effective main branch rules do not meet C14.
    BranchPolicyInsufficient,
    /// The effective actor, issue identity, permissions or branch rules changed.
    AuthorityChanged,
}

/// The authority observed for a specific intended operation.
#[derive(Debug)]
pub struct AliasEffectCheck {
    // The implementation retains a private snapshot for comparison.
    _private: (),
}

impl GhForge {
    /// Observes initial authority at the canonical effect destination.
    ///
    /// # Errors
    /// Refuses ineligible, out-of-scope or unverifiable authority.
    pub fn check_alias_effect(
        &self,
        _plan: &LiveAliasPlan,
        _settings: &AliasEffectSettings<'_>,
        _target: &IssueRef,
        _kind: AliasEffectKind,
    ) -> Result<AliasEffectCheck, AliasEffectError> {
        Err(AliasEffectError::IneligibleTarget)
    }

    /// Rechecks current destination authority from live observations.
    ///
    /// # Errors
    /// Refuses changed or unavailable authority.
    pub fn recheck_alias_effect(
        &self,
        _plan: &LiveAliasPlan,
        _settings: &AliasEffectSettings<'_>,
        _check: &AliasEffectCheck,
    ) -> Result<(), AliasEffectError> {
        Err(AliasEffectError::AuthorityChanged)
    }
}
