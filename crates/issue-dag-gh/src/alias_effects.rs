//! Live destination policy checks for effects planned using a repository alias.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;
use std::sync::Arc;

use issue_dag_core::{
    Actor, AliasEditRefusal, Body, Checked, CodeownersFile, EdgeEdit, Forge, IssueRef, IssueState,
    Observed, Outcome, Parameters, ReadScope, Repo, RepositoryAliasInputs, RepositoryBinding,
    check_alias_edit, reread_edit_body, writer_admitted_in,
};
use serde_json::{Value, json};

use crate::{GhError, GhForge, LiveAliasError, LiveAliasPlan, WriteFailure, read, run::Runner};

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
    /// The caller could not confirm that live operator settings still authorize the effect.
    OperatorSettingsChanged,
    /// The effective actor, issue identity, permissions or branch rules changed.
    AuthorityChanged,
}

/// The authority observed for a specific intended operation.
#[derive(Debug)]
pub struct AliasEffectCheck {
    target: IssueRef,
    kind: AliasEffectKind,
    plan_identity: Arc<()>,
    effect_scope: ReadScope,
    authority: EffectAuthority,
}

/// The sealed result of checking an issue edge edit under the alias profile.
#[derive(Debug)]
pub struct PreparedAliasEdit {
    child: IssueRef,
    edit: EdgeEdit,
    checked: Checked,
    authority: Option<AliasEffectCheck>,
}

impl PreparedAliasEdit {
    /// The checked canonical child, original body, and proposed rewrite.
    #[must_use]
    pub const fn checked(&self) -> &Checked {
        &self.checked
    }
}

/// An alias edge edit refused before a write or an uncertain mutation result.
#[derive(Debug)]
pub enum LiveAliasEditError {
    /// Fresh destination observations could not establish authority.
    Authority(AliasEffectError),
    /// The existing or proposed graph does not support the edit.
    Graph(AliasEditRefusal),
    /// The attempt was sent, but its result could not be verified.
    Mutation(WriteFailure),
}

#[derive(Debug, PartialEq, Eq)]
struct EffectAuthority {
    repository_id: NonZeroU64,
    issue_node_id: String,
    actor: Actor,
    actor_id: NonZeroU64,
    permission: String,
    prerequisites: Body,
    branch_policy: BranchPolicy,
}

#[derive(Debug, PartialEq, Eq)]
struct BranchPolicy {
    revision: String,
    rules: Vec<Value>,
    bypasses: BTreeMap<NonZeroU64, Vec<Value>>,
    codeowners: Option<CodeownersFile>,
}

impl GhForge {
    /// Observes initial authority at the canonical effect destination.
    ///
    /// All checks include the active rules for the destination's main
    /// branch. Dispatch also requires the executor's branch protections.
    /// The executor still has to verify the scoped credential and actual
    /// claim at launch. This method does not grant a claim.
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
            plan_identity: Arc::clone(plan.effect_identity()),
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
        if !Arc::ptr_eq(plan.effect_identity(), &check.plan_identity) {
            return Err(AliasEffectError::Aliases(LiveAliasError::SettingsChanged));
        }
        let now = self.observe_alias_effect(plan, settings, &check.target, check.kind)?;
        if now != check.authority {
            return Err(AliasEffectError::AuthorityChanged);
        }
        Ok(())
    }

    /// Prepares a single issue edge edit against the verified destination graph.
    ///
    /// # Errors
    /// Refuses changes to identity or planning settings, an invalid candidate
    /// graph, or missing write authority for an edit that changes the body.
    pub fn prepare_alias_edit(
        &self,
        plan: &LiveAliasPlan,
        settings: &AliasEffectSettings<'_>,
        child: &IssueRef,
        edit: &EdgeEdit,
    ) -> Result<PreparedAliasEdit, LiveAliasEditError> {
        let checked = self.alias_edit_candidate(plan, settings, child, edit)?;
        let authority = checked
            .rewrite
            .changed
            .then(|| {
                self.check_alias_effect(plan, settings, &checked.child, AliasEffectKind::IssueEdit)
                    .map_err(LiveAliasEditError::Authority)
            })
            .transpose()?;
        Ok(PreparedAliasEdit {
            child: child.clone(),
            edit: edit.clone(),
            checked,
            authority,
        })
    }

    /// Revalidates and applies the single prepared edit by immutable issue ID.
    ///
    /// The caller's `settings_current` check runs after the last GitHub read.
    /// It must reload mutable operator settings and confirm their continuity.
    /// The mutation is optimistic, as GitHub provides no compare-and-set
    /// for issue bodies. A lost or mismatched response is never retried.
    ///
    /// # Errors
    /// Refuses a changed candidate or changed authority before writing.
    /// Returns an uncertain mutation result if the response cannot be verified.
    pub fn apply_alias_edit(
        &self,
        plan: &LiveAliasPlan,
        settings: &AliasEffectSettings<'_>,
        prepared: PreparedAliasEdit,
        settings_current: impl FnOnce() -> bool,
    ) -> Result<(), LiveAliasEditError> {
        let PreparedAliasEdit {
            child,
            edit,
            checked,
            authority,
        } = prepared;
        let Some(authority) = authority else {
            return Ok(());
        };
        self.recheck_alias_effect(plan, settings, &authority)
            .map_err(LiveAliasEditError::Authority)?;
        let current = self.alias_edit_candidate(plan, settings, &child, &edit)?;
        if current != checked {
            return Err(LiveAliasEditError::Authority(
                AliasEffectError::AuthorityChanged,
            ));
        }
        let final_authority = self
            .observe_destination_authority(
                plan,
                settings,
                &authority.target,
                &current.body,
                authority.kind,
            )
            .map_err(LiveAliasEditError::Authority)?;
        if final_authority != authority.authority {
            return Err(LiveAliasEditError::Authority(
                AliasEffectError::AuthorityChanged,
            ));
        }
        if !settings_current() {
            return Err(LiveAliasEditError::Authority(
                AliasEffectError::OperatorSettingsChanged,
            ));
        }
        apply_issue_edit(&self.alias_runner(), &authority, &current.rewrite.body)
            .map_err(LiveAliasEditError::Mutation)
    }

    fn alias_edit_candidate(
        &self,
        plan: &LiveAliasPlan,
        settings: &AliasEffectSettings<'_>,
        child: &IssueRef,
        edit: &EdgeEdit,
    ) -> Result<Checked, LiveAliasEditError> {
        let source = |cause| LiveAliasEditError::Authority(AliasEffectError::Aliases(cause));
        self.recheck_live_aliases(
            plan,
            settings.parameters,
            settings.metadata_scope,
            settings.aliases,
        )
        .map_err(source)?;
        let mut fresh = Self::new(plan.plan().canonical_home.clone());
        fresh.runner = self.alias_runner();
        fresh.limits = self.limits;
        fresh.required_home_id = Some(plan.home_id());
        let checked = check_alias_edit(settings.parameters, &fresh, plan.inputs(), child, edit);
        if let Some(error) = fresh.failures().into_iter().next() {
            return Err(source(LiveAliasError::Adapter(error)));
        }
        checked.map_err(LiveAliasEditError::Graph)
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

        if kind == AliasEffectKind::Dispatch
            && (plan.plan().outcome != current.plan().outcome
                || plan.plan().ranking != current.plan().ranking
                || plan.plan().batch != current.plan().batch)
        {
            return Err(AliasEffectError::AuthorityChanged);
        }
        self.observe_destination_authority(plan, settings, target, body, kind)
    }

    fn observe_destination_authority(
        &self,
        plan: &LiveAliasPlan,
        settings: &AliasEffectSettings<'_>,
        target: &IssueRef,
        body: &Body,
        kind: AliasEffectKind,
    ) -> Result<EffectAuthority, AliasEffectError> {
        let repository = Repo::of(target);
        let Some(RepositoryBinding::Bound { canonical, id }) =
            plan.inputs().bindings.get(&repository)
        else {
            return Err(AliasEffectError::IneligibleTarget);
        };
        if canonical != &repository {
            return Err(AliasEffectError::IneligibleTarget);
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
        let branch_policy = main_branch_policy(&fresh.runner, &repository, *id, kind)?;
        let issue_node_id = current_issue_identity(&fresh.runner, target, body)
            .map_err(AliasEffectError::Observation)?;
        let (issue, reread_body) =
            reread_edit_body(settings.parameters, &fresh, target).map_err(|_| {
                fresh.failures().into_iter().next().map_or(
                    AliasEffectError::AuthorityChanged,
                    AliasEffectError::Observation,
                )
            })?;
        if issue.state != IssueState::Open || &reread_body != body {
            return Err(AliasEffectError::AuthorityChanged);
        }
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

fn apply_issue_edit(
    runner: &Runner,
    check: &AliasEffectCheck,
    body: &str,
) -> Result<(), WriteFailure> {
    let source = "GitHub updateIssue with the verified issue ID";
    let query = "mutation TaskaliskAliasEdit($id: ID!, $body: String!) {
        updateIssue(input: {id: $id, body: $body}) {
            issue { id number body repository { nameWithOwner fullDatabaseId } }
        }
    }";
    let input = json!({
        "query": query,
        "variables": {"id": check.authority.issue_node_id, "body": body}
    });
    let args = ["api", "graphql", "--method", "POST", "--input", "-"].map(str::to_owned);
    let output = crate::write::response(
        runner.run_with(source, &args, Some(input.to_string().as_bytes())),
        source,
    )?;
    let invalid = || WriteFailure {
        source: source.to_owned(),
        detail: "GitHub did not confirm the expected issue, repository and body".to_owned(),
    };
    let result: Value = serde_json::from_slice(&output).map_err(|_| invalid())?;
    let issue = &result["data"]["updateIssue"]["issue"];
    let repository = &issue["repository"];
    let id = &repository["fullDatabaseId"];
    let id = id.as_u64().or_else(|| id.as_str()?.parse().ok());
    if result.get("errors").is_some()
        || issue["id"] != check.authority.issue_node_id
        || issue["number"].as_u64() != Some(u64::from(check.target.number()))
        || issue["body"] != body
        || repository["nameWithOwner"].as_str().and_then(Repo::parse)
            != Some(Repo::of(&check.target))
        || id != Some(check.authority.repository_id.get())
    {
        return Err(invalid());
    }
    Ok(())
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
        || issue.state != IssueState::Open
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
    kind: AliasEffectKind,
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
    let revision = main_revision(runner, repository)?;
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
    let codeowners_ref = format!("?ref={revision}");
    let codeowners = read::codeowners_on(runner, repository, &codeowners_ref)
        .map_err(AliasEffectError::Observation)?;
    if codeowners.is_none() {
        let path = format!("repos/{repository}/contents{codeowners_ref}");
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
    if kind == AliasEffectKind::Dispatch && (!signed_commits || !pull_request_rule) {
        return Err(AliasEffectError::BranchPolicyInsufficient);
    }
    if main_revision(runner, repository)? != revision {
        return Err(AliasEffectError::AuthorityChanged);
    }
    rules.sort_by_cached_key(Value::to_string);
    Ok(BranchPolicy {
        revision,
        rules,
        bypasses,
        codeowners,
    })
}

fn main_revision(runner: &Runner, repository: &Repo) -> Result<String, AliasEffectError> {
    let source = "GitHub main branch commit";
    let path = format!("repos/{repository}/git/ref/heads/main");
    let response =
        json_read(runner, source, &["api", &path]).map_err(AliasEffectError::Observation)?;
    let object = &response["object"];
    if response["ref"] == "refs/heads/main"
        && object["type"] == "commit"
        && let Some(sha) = object["sha"]
            .as_str()
            .filter(|sha| sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))
    {
        return Ok(sha.to_ascii_lowercase());
    }
    Err(AliasEffectError::Observation(GhError::invalid(
        source,
        "missing main branch commit identity",
    )))
}

fn ruleset_bypasses(
    runner: &Runner,
    repository: &Repo,
    rules: &[Value],
) -> Result<BTreeMap<NonZeroU64, Vec<Value>>, GhError> {
    let source = "GitHub active branch ruleset authority";
    let ids = rules
        .iter()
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
            let current_rules = result["rules"]
                .as_array()
                .ok_or_else(|| GhError::invalid(source, "ruleset details omit its rules"))?;
            let listed = rules
                .iter()
                .filter(|rule| rule["ruleset_id"].as_u64() == Some(id.get()));
            if !listed.clone().all(|rule| {
                current_rules
                    .iter()
                    .any(|current| same_branch_rule(current, rule))
            }) || !current_rules
                .iter()
                .all(|current| listed.clone().any(|rule| same_branch_rule(current, rule)))
            {
                return Err(GhError::invalid(
                    source,
                    "active branch rules disagree with their ruleset details",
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

fn same_branch_rule(left: &Value, right: &Value) -> bool {
    left["type"] == right["type"] && left["parameters"] == right["parameters"]
}

fn json_read(runner: &Runner, source: &str, args: &[&str]) -> Result<Value, GhError> {
    let args: Vec<_> = args.iter().map(|part| (*part).to_owned()).collect();
    let out = runner.run_strict(source, &args)?;
    serde_json::from_slice(&out)
        .map_err(|_| GhError::invalid(source, "GitHub did not return valid JSON"))
}
