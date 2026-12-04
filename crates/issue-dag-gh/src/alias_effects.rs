//! Live destination policy checks for effects planned using a repository alias.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use issue_dag_core::{
    Actor, Body, CodeownersFile, Forge, IssueRef, IssueState, Observed, Outcome, Parameters,
    ReadScope, Repo, RepositoryAliasInputs, RepositoryBinding, writer_admitted_in,
};
use serde_json::Value;

use crate::{
    GhError, GhForge, LiveAliasError, LiveAliasPlan, read, repository_aliases::AliasPlanBasis,
    run::Runner,
};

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
    target: IssueRef,
    kind: AliasEffectKind,
    basis: AliasPlanBasis,
    effect_scope: ReadScope,
    authority: EffectAuthority,
}

#[derive(Debug, PartialEq, Eq)]
struct EffectAuthority {
    repository_id: NonZeroU64,
    issue_node_id: String,
    actor: Actor,
    actor_id: NonZeroU64,
    permission: String,
    prerequisites: Body,
    branch_policy: Option<BranchPolicy>,
}

#[derive(Debug, PartialEq, Eq)]
struct BranchPolicy {
    rules: Vec<Value>,
    bypasses: BTreeMap<NonZeroU64, Vec<Value>>,
    codeowners: Option<CodeownersFile>,
}

impl GhForge {
    /// Observes initial authority at the canonical effect destination.
    ///
    /// Dispatch checks include the active rules for the destination's main
    /// branch. The executor still has to verify the scoped credential and
    /// the actual claim at launch. This method does not grant a claim.
    ///
    /// # Errors
    /// Refuses ineligible, out-of-scope or unverifiable authority.
    pub fn check_alias_effect(
        &self,
        plan: &LiveAliasPlan,
        settings: &AliasEffectSettings<'_>,
        target: &IssueRef,
        kind: AliasEffectKind,
    ) -> Result<AliasEffectCheck, AliasEffectError> {
        Ok(AliasEffectCheck {
            target: target.clone(),
            kind,
            basis: plan.effect_basis(),
            effect_scope: settings.effect_scope.clone(),
            authority: self.observe_alias_effect(plan, settings, target, kind)?,
        })
    }

    /// Rechecks current destination authority from live observations.
    ///
    /// # Errors
    /// Refuses changed or unavailable authority.
    pub fn recheck_alias_effect(
        &self,
        plan: &LiveAliasPlan,
        settings: &AliasEffectSettings<'_>,
        check: &AliasEffectCheck,
    ) -> Result<(), AliasEffectError> {
        if settings.effect_scope != &check.effect_scope {
            return Err(AliasEffectError::EffectScopeChanged);
        }
        if plan.effect_basis() != check.basis {
            return Err(AliasEffectError::Aliases(LiveAliasError::SettingsChanged));
        }
        let now = self.observe_alias_effect(plan, settings, &check.target, check.kind)?;
        if now != check.authority {
            return Err(AliasEffectError::AuthorityChanged);
        }
        Ok(())
    }

    fn observe_alias_effect(
        &self,
        plan: &LiveAliasPlan,
        settings: &AliasEffectSettings<'_>,
        target: &IssueRef,
        kind: AliasEffectKind,
    ) -> Result<EffectAuthority, AliasEffectError> {
        let repository = Repo::of(target);
        if !settings.effect_scope.contains(&repository) {
            return Err(AliasEffectError::OutsideEffectScope);
        }
        let original_body = eligible(plan, target, kind)?;
        let Some(RepositoryBinding::Bound { canonical, id }) =
            plan.inputs().bindings.get(&repository)
        else {
            return Err(AliasEffectError::IneligibleTarget);
        };
        if canonical != &repository {
            return Err(AliasEffectError::IneligibleTarget);
        }
        self.recheck_live_aliases(
            plan,
            settings.parameters,
            settings.metadata_scope,
            settings.aliases,
        )
        .map_err(AliasEffectError::Aliases)?;
        let current = self
            .plan_verified_aliases(
                settings.parameters,
                settings.metadata_scope,
                settings.aliases,
            )
            .map_err(AliasEffectError::Aliases)?;
        if current.inputs().bindings != plan.inputs().bindings {
            return Err(AliasEffectError::AuthorityChanged);
        }
        let body = eligible(&current, target, kind)?;
        if original_body != body {
            return Err(AliasEffectError::AuthorityChanged);
        }

        let mut fresh = Self::new(repository.clone());
        fresh.runner = self.alias_runner();
        let (actor, actor_id) =
            actor_identity(&fresh.runner).map_err(AliasEffectError::Observation)?;
        let Ok(Observed::Value(Some(permission))) = fresh.permission(&repository, &actor.login)
        else {
            return Err(fresh.authority_failure());
        };
        if !matches!(permission.as_str(), "write" | "maintain" | "admin") {
            return Err(AliasEffectError::ActorNotAdmitted);
        }
        match writer_admitted_in(settings.parameters, &fresh, &repository, &actor) {
            Ok(true) => {}
            _ => return Err(fresh.authority_failure()),
        }
        let branch_policy = match kind {
            AliasEffectKind::IssueEdit => None,
            AliasEffectKind::Dispatch => Some(main_branch_policy(&fresh.runner, &repository, *id)?),
        };
        let issue_node_id = current_issue_identity(&fresh.runner, target, body, kind)
            .map_err(AliasEffectError::Observation)?;
        self.recheck_live_aliases(
            plan,
            settings.parameters,
            settings.metadata_scope,
            settings.aliases,
        )
        .map_err(AliasEffectError::Aliases)?;
        Ok(EffectAuthority {
            repository_id: *id,
            issue_node_id,
            actor,
            actor_id,
            permission,
            prerequisites: body.clone(),
            branch_policy,
        })
    }

    fn authority_failure(&self) -> AliasEffectError {
        self.failures().into_iter().next().map_or(
            AliasEffectError::ActorNotAdmitted,
            AliasEffectError::Observation,
        )
    }
}

fn eligible<'a>(
    plan: &'a LiveAliasPlan,
    target: &IssueRef,
    kind: AliasEffectKind,
) -> Result<&'a Body, AliasEffectError> {
    let Outcome::Planned { graph, .. } = &plan.plan().outcome else {
        return Err(AliasEffectError::IneligibleTarget);
    };
    if !graph
        .nodes
        .get(target)
        .is_some_and(|node| !node.untrusted && !node.opaque)
        || (kind == AliasEffectKind::Dispatch
            && !plan
                .plan()
                .batch
                .as_ref()
                .is_some_and(|batch| batch.selected.contains(target)))
    {
        return Err(AliasEffectError::IneligibleTarget);
    }
    match plan.observed().bodies.get(target) {
        Some(Observed::Value(body)) => Ok(body),
        _ => Err(AliasEffectError::IneligibleTarget),
    }
}

fn actor_identity(runner: &Runner) -> Result<(Actor, NonZeroU64), GhError> {
    let source = "GitHub authenticated actor";
    let response = json_read(runner, source, &["api", "user"])?;
    let login = response["login"]
        .as_str()
        .filter(|login| issue_dag_core::is_name(login));
    let kind = response["type"].as_str().filter(|kind| !kind.is_empty());
    let id = response["id"].as_u64().and_then(NonZeroU64::new);
    match (login, kind, id) {
        (Some(login), Some(kind), Some(id)) => Ok((
            Actor {
                login: login.to_ascii_lowercase(),
                actor_type: kind.to_owned(),
            },
            id,
        )),
        _ => Err(GhError::invalid(
            source,
            "missing authenticated actor identity",
        )),
    }
}

fn current_issue_identity(
    runner: &Runner,
    target: &IssueRef,
    body: &Body,
    kind: AliasEffectKind,
) -> Result<String, GhError> {
    let source = "GitHub canonical effect issue";
    let path = format!("repos/{}/issues/{}", Repo::of(target), target.number());
    let response = json_read(runner, source, &["api", &path])?;
    let row = response
        .as_object()
        .ok_or_else(|| GhError::invalid(source, "invalid issue response"))?;
    let issue = read::rest_issue(source, row)?;
    if &issue.address != target
        || issue.pull_request
        || response["body"].as_str() != Some(&body.text)
        || (kind == AliasEffectKind::Dispatch && issue.state != IssueState::Open)
    {
        return Err(GhError::invalid(
            source,
            "canonical effect issue or its body changed",
        ));
    }
    response["node_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| GhError::invalid(source, "missing issue node identity"))
}

fn main_branch_policy(
    runner: &Runner,
    repository: &Repo,
    id: NonZeroU64,
) -> Result<BranchPolicy, AliasEffectError> {
    let source = "GitHub active main branch rules";
    let path = format!("repos/{repository}");
    let metadata =
        json_read(runner, source, &["api", &path]).map_err(AliasEffectError::Observation)?;
    if metadata["full_name"]
        .as_str()
        .and_then(Repo::parse)
        .as_ref()
        != Some(repository)
        || metadata["id"].as_u64() != Some(id.get())
    {
        return Err(AliasEffectError::AuthorityChanged);
    }
    if metadata["default_branch"] != "main" {
        return Err(AliasEffectError::BranchPolicyInsufficient);
    }
    let path = format!("repos/{repository}/rules/branches/main");
    let response = json_read(runner, source, &["api", "--paginate", "--slurp", &path])
        .map_err(AliasEffectError::Observation)?;
    let Some(pages) = response.as_array().filter(|pages| !pages.is_empty()) else {
        return Err(AliasEffectError::Observation(GhError::invalid(
            source,
            "missing rules pages",
        )));
    };
    let mut rules = Vec::new();
    for page in pages {
        let Some(items) = page.as_array() else {
            return Err(AliasEffectError::Observation(GhError::invalid(
                source,
                "invalid rules page",
            )));
        };
        if items
            .iter()
            .any(|item| item["type"].as_str().is_none_or(str::is_empty))
        {
            return Err(AliasEffectError::Observation(GhError::invalid(
                source,
                "invalid branch rule",
            )));
        }
        rules.extend(items.iter().cloned());
    }
    let codeowners = read::codeowners_on(runner, repository, "?ref=main")
        .map_err(AliasEffectError::Observation)?;
    if codeowners.is_none() {
        let path = format!("repos/{repository}/contents?ref=main");
        let contents =
            json_read(runner, source, &["api", &path]).map_err(AliasEffectError::Observation)?;
        if !contents.is_array() {
            return Err(AliasEffectError::Observation(GhError::invalid(
                source,
                "could not establish access to main branch contents",
            )));
        }
    }
    let bypasses =
        ruleset_bypasses(runner, repository, &rules).map_err(AliasEffectError::Observation)?;
    // The branch rules response does not prove who may act through a role,
    // team or integration. Count only protections whose ruleset has no bypass.
    let enforced = |rule: &Value| {
        rule["ruleset_id"]
            .as_u64()
            .and_then(NonZeroU64::new)
            .and_then(|id| bypasses.get(&id))
            .is_some_and(Vec::is_empty)
    };
    let signed_commits = rules
        .iter()
        .any(|rule| rule["type"] == "required_signatures" && enforced(rule));
    let pull_request_rule = rules.iter().any(|rule| {
        rule["type"] == "pull_request"
            && enforced(rule)
            && (codeowners.is_none() || rule["parameters"]["require_code_owner_review"] == true)
    });
    if !signed_commits || !pull_request_rule {
        return Err(AliasEffectError::BranchPolicyInsufficient);
    }
    rules.sort_by_cached_key(Value::to_string);
    Ok(BranchPolicy {
        rules,
        bypasses,
        codeowners,
    })
}

fn ruleset_bypasses(
    runner: &Runner,
    repository: &Repo,
    rules: &[Value],
) -> Result<BTreeMap<NonZeroU64, Vec<Value>>, GhError> {
    let source = "GitHub active branch ruleset authority";
    let ids = rules
        .iter()
        .filter(|rule| {
            matches!(
                rule["type"].as_str(),
                Some("pull_request" | "required_signatures")
            )
        })
        .map(|rule| {
            rule["ruleset_id"]
                .as_u64()
                .and_then(NonZeroU64::new)
                .ok_or_else(|| GhError::invalid(source, "missing ID of active ruleset"))
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    ids.into_iter()
        .map(|id| {
            let path = format!("repos/{repository}/rulesets/{id}");
            let result = json_read(runner, source, &["api", &path])?;
            if result["id"].as_u64() != Some(id.get())
                || result["enforcement"] != "active"
                || result["target"] != "branch"
            {
                return Err(GhError::invalid(
                    source,
                    "active ruleset identity or enforcement changed",
                ));
            }
            let mut actors = result["bypass_actors"].as_array().cloned().ok_or_else(|| {
                GhError::invalid(source, "GitHub did not disclose ruleset bypass authority")
            })?;
            if actors.iter().any(|entry| {
                entry["actor_type"].as_str().is_none_or(str::is_empty)
                    || !matches!(
                        entry["bypass_mode"].as_str(),
                        Some("always" | "pull_request" | "exempt")
                    )
            }) {
                return Err(GhError::invalid(source, "invalid ruleset bypass authority"));
            }
            actors.sort_by_cached_key(Value::to_string);
            Ok((id, actors))
        })
        .collect()
}

fn json_read(runner: &Runner, source: &str, args: &[&str]) -> Result<Value, GhError> {
    let args: Vec<_> = args.iter().map(|part| (*part).to_owned()).collect();
    let out = runner.run_strict(source, &args)?;
    serde_json::from_slice(&out)
        .map_err(|_| GhError::invalid(source, "GitHub did not return valid JSON"))
}
