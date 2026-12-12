//! Live alias discovery through the GitHub adapter, with the forge process logged.
#![cfg(unix)]

mod fake;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use fake::Fake;
use issue_dag_core::{
    AliasRefusal, EdgeEdit, IssueRef, Outcome, Parameters, ReadScope, Repo, RepositoryAlias,
    RepositoryAliasInputs, RepositoryBinding, TRUST_POLICY, TrustParameters,
};
use issue_dag_gh::{
    AliasEffectError, AliasEffectKind, AliasEffectSettings, LiveAliasEditError, LiveAliasError,
    LiveAliasPlan, PreparedAliasEdit,
};
use serde_json::{Value, json};

const OLD: &str = "legacy/alpha";
const CURRENT: &str = "moved/zeta";
const MAIN_OLD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const MAIN_NEW: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn repo(value: &str) -> Repo {
    Repo::parse(value).expect("repository")
}

const fn id(number: u64) -> NonZeroU64 {
    NonZeroU64::new(number).expect("repository ID")
}

fn parameters() -> Parameters {
    Parameters {
        home: repo(OLD),
        roots: Vec::new(),
        read_scope: ReadScope {
            owners: BTreeSet::new(),
            repositories: BTreeSet::from([repo(CURRENT)]),
        },
        trust: TrustParameters {
            policy: TRUST_POLICY.to_owned(),
            logins: Vec::new(),
            codeowners: false,
        },
        capacities: BTreeMap::new(),
    }
}

fn metadata_scope() -> ReadScope {
    ReadScope {
        owners: BTreeSet::new(),
        repositories: BTreeSet::from([repo(OLD), repo(CURRENT)]),
    }
}

fn approvals() -> RepositoryAliasInputs {
    let binding = RepositoryBinding::Bound {
        canonical: repo(CURRENT),
        id: id(17),
    };
    RepositoryAliasInputs {
        approvals: vec![RepositoryAlias {
            historical: repo(OLD),
            canonical: repo(CURRENT),
            id: id(17),
        }],
        historical_ids: BTreeMap::from([(repo(OLD), id(17))]),
        bindings: BTreeMap::from([(repo(OLD), binding.clone()), (repo(CURRENT), binding)]),
        approved_destinations: BTreeSet::from([repo(CURRENT)]),
        ordering: BTreeMap::from([(id(17), repo(OLD))]),
        ..RepositoryAliasInputs::default()
    }
}

fn state() -> Value {
    let body = "```yaml\n.dag: issue-dag/2\n.id: legacy/alpha#1\n.kind: task\n.type: feature\n.blocked_by: []\n```\n";
    json!({
        "home": OLD,
        "repository_identities": {
            OLD: {"full_name": CURRENT, "id": 17},
            CURRENT: {"full_name": CURRENT, "id": 17},
        },
        "issues": {
            "legacy/alpha#1": {"id": 101, "title": "Decoy", "state": "open", "author": "legacy", "association": "OWNER", "body": "decoy"},
            "moved/zeta#1": {"id": 102, "title": "Moved issue", "state": "open", "author": "moved", "association": "OWNER", "body": body},
        },
        "prs_by_repo": {
            CURRENT: [{
                "id": "PR_verified21",
                "number": 21,
                "isDraft": true,
                "isCrossRepository": false,
                "url": "https://github.com/moved/zeta/pull/21",
                "author": {"login": "maintainer", "is_bot": false},
                "closingIssuesReferences": [{"number": 1, "repository": {"name": "alpha", "owner": {"login": "legacy"}}}]
            }]
        },
        "pull_details": {"moved/zeta#21": {
            "node_id": "PR_verified21",
            "base": {"repo": {"id": 17, "full_name": CURRENT}},
            "head": {"repo": {"id": 17, "full_name": CURRENT}}
        }},
        "collaborators": {CURRENT: {"maintainer": "write"}}
    })
}

#[test]
fn verified_live_planning_reads_only_canonical_inventories_and_links_the_current_pr() {
    let fake = Fake::new(&state());
    let live = fake
        .forge(OLD)
        .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals())
        .expect("verified live alias plan");
    assert_eq!(live.plan().canonical_home, repo(CURRENT));
    assert_eq!(live.home_id(), id(17));
    let Outcome::Planned { graph, .. } = &live.plan().outcome else {
        panic!("expected a compiled alias graph");
    };
    let issue = IssueRef::parse("moved/zeta#1").expect("issue");
    assert_eq!(graph.nodes.len(), 1);
    let pulls = &graph.nodes[&issue].pull_requests;
    assert_eq!(pulls.len(), 1);
    assert_eq!(pulls[0].number, 21);
    assert_eq!(pulls[0].repository, repo(CURRENT));
    assert!(
        fake.calls()
            .iter()
            .any(|call| call.starts_with(&["pr".into(), "list".into()])
                && call.iter().any(|arg| arg == CURRENT))
    );
    assert!(
        fake.calls()
            .iter()
            .flatten()
            .all(|arg| !arg.starts_with("repos/legacy/alpha/issues"))
    );
}

#[test]
fn changed_and_unavailable_bindings_never_use_the_planned_values() {
    for (changed, observation, expected) in [
        (
            CURRENT,
            Some(json!({"full_name":CURRENT, "id":18})),
            AliasRefusal::DestinationUnverified(repo(CURRENT)),
        ),
        (
            CURRENT,
            Some(json!({"full_name":"moved/other", "id":17})),
            AliasRefusal::DestinationUnverified(repo(CURRENT)),
        ),
        (
            OLD,
            Some(json!({"full_name":OLD, "id":18})),
            AliasRefusal::HistoricalNameReused(repo(OLD)),
        ),
        (
            OLD,
            None,
            AliasRefusal::HistoricalBindingUnverified(repo(OLD)),
        ),
    ] {
        let mut state = state();
        if let Some(observation) = observation {
            state["repository_identities"][changed] = observation;
        } else {
            state["fail_paths"][format!("repos/{changed}")] = json!("gh: Not Found (HTTP 404)");
        }
        let fake = Fake::new(&state);
        assert!(
            matches!(
                fake.forge(OLD).plan_verified_aliases(&parameters(), &metadata_scope(), &approvals()),
                Err(LiveAliasError::Plan(actual)) if actual == expected
            ),
            "wrong refusal for {changed}: {expected:?}"
        );
        assert!(
            fake.calls()
                .iter()
                .all(|call| call == &["api", "repos/legacy/alpha"]
                    || call == &["api", "repos/moved/zeta"]),
            "read beyond metadata"
        );
    }
}

#[test]
fn an_unapproved_metadata_address_stops_the_entire_plan_before_a_request() {
    let fake = Fake::new(&state());
    let mut metadata = metadata_scope();
    metadata.repositories.remove(&repo(OLD));
    assert!(matches!(
        fake.forge(OLD).plan_verified_aliases(&parameters(), &metadata, &approvals()),
        Err(LiveAliasError::MetadataOutsideScope(repository)) if repository == repo(OLD)
    ));
    assert_eq!(fake.calls(), Vec::<Vec<String>>::new());
}

#[test]
fn partial_pr_inventory_cannot_contribute_to_a_live_alias_plan() {
    for (field, observation) in [
        ("headRepository", Value::Null),
        ("url", json!("https://github.com/legacy/alpha/pull/21")),
    ] {
        let mut state = state();
        if field == "headRepository" {
            state["pull_details"]["moved/zeta#21"]["head"]["repo"] = observation;
        } else {
            state["prs_by_repo"][CURRENT][0][field] = observation;
        }
        let fake = Fake::new(&state);
        assert!(
            matches!(
                fake.forge(OLD).plan_verified_aliases(
                    &parameters(),
                    &metadata_scope(),
                    &approvals()
                ),
                Err(LiveAliasError::Adapter(_))
            ),
            "the result must refuse when the PR {field} does not verify"
        );
    }
}

#[test]
fn a_move_during_pr_listing_discards_the_observation_and_publishes_no_plan() {
    let mut state = state();
    state["repository_identity_after_pr_list"][CURRENT] = json!({"full_name":"moved/zeta","id":18});
    let fake = Fake::new(&state);
    assert!(matches!(
        fake.forge(OLD)
            .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals()),
        Err(LiveAliasError::Adapter(_))
    ));
    let calls = fake.calls();
    let listing = calls
        .iter()
        .position(|call| call.starts_with(&["pr".into(), "list".into()]))
        .expect("GitHub returned a PR inventory before the binding changed");
    assert_eq!(&calls[listing + 1..], &[vec!["api", "repos/moved/zeta"]]);
}

#[test]
fn live_recheck_detects_identity_changes_after_a_successful_plan() {
    let initial = state();
    let fake = Fake::new(&initial);
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let plan = fake
        .forge(OLD)
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("the original plan compiles");

    let stable = Fake::new(&initial);
    stable
        .forge(OLD)
        .recheck_live_aliases(&plan, &parameters, &scope, &approvals)
        .expect("unchanged bindings pass");
    assert_eq!(
        stable.calls(),
        [["api", "repos/legacy/alpha"], ["api", "repos/moved/zeta"]]
    );

    let mut drifted = initial;
    drifted["repository_identities"][CURRENT]["id"] = json!(18);
    let moved = Fake::new(&drifted);
    assert!(matches!(
        moved.forge(OLD).recheck_live_aliases(&plan, &parameters, &scope, &approvals),
        Err(LiveAliasError::Plan(AliasRefusal::DestinationUnverified(address))) if address == repo(CURRENT)
    ));
    assert_eq!(
        moved.calls(),
        [["api", "repos/legacy/alpha"], ["api", "repos/moved/zeta"]]
    );
}

#[test]
fn live_recheck_does_not_read_after_approval_or_scope_is_revoked() {
    let initial = state();
    let fake = Fake::new(&initial);
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let plan = fake
        .forge(OLD)
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("the original plan compiles");
    let revoked = Fake::new(&initial);

    let mut removed_approval = approvals.clone();
    removed_approval.approved_destinations.clear();
    assert!(matches!(
        revoked
            .forge(OLD)
            .recheck_live_aliases(&plan, &parameters, &scope, &removed_approval),
        Err(LiveAliasError::SettingsChanged)
    ));
    let mut removed_scope = parameters;
    removed_scope.read_scope.repositories.clear();
    assert!(matches!(
        revoked
            .forge(OLD)
            .recheck_live_aliases(&plan, &removed_scope, &scope, &approvals),
        Err(LiveAliasError::SettingsChanged)
    ));
    assert_eq!(revoked.calls(), Vec::<Vec<String>>::new());
}

#[test]
fn an_unenrolled_home_cannot_pass_recheck_after_a_same_name_identity_change() {
    let mut current = parameters();
    current.home = repo(CURRENT);
    let scope = metadata_scope();
    let settings = RepositoryAliasInputs::default();
    let initial = state();
    let fake = Fake::new(&initial);
    let plan = fake
        .forge(CURRENT)
        .plan_verified_aliases(&current, &scope, &settings)
        .expect("direct home plan");
    let mut exported = plan.inputs().clone();
    exported.bindings.clear();
    let mut changed = initial;
    changed["repository_identities"][CURRENT]["id"] = json!(18);
    let fake = Fake::new(&changed);
    assert!(matches!(
        fake.forge(CURRENT).recheck_live_aliases(&plan, &current, &scope, &exported),
        Err(LiveAliasError::BindingChanged(name)) if name == repo(CURRENT)
    ));
}

#[test]
fn a_pull_request_display_url_cannot_prove_its_base_repository() {
    let mut input = state();
    input["pull_details"]["moved/zeta#21"]["base"]["repo"]["id"] = json!(99);
    let fake = Fake::new(&input);
    assert!(matches!(
        fake.forge(OLD)
            .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals()),
        Err(LiveAliasError::Adapter(_))
    ));
}

#[test]
fn live_alias_metadata_and_inventory_stay_on_github_dot_com() {
    let mut input = state();
    input["record_env"] = json!(["GH_HOST"]);
    let fake = Fake::new(&input);
    fake.forge(OLD)
        .env("GH_HOST", "forge.example")
        .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals())
        .expect("the alias profile uses the supported GitHub instance");
    let hosts = fake.environments();
    assert_eq!(hosts.len(), fake.calls().len());
    assert!(hosts.iter().all(|env| env["GH_HOST"] == "github.com"));
}

#[test]
fn linked_pr_detail_must_match_the_listed_node_and_verified_head() {
    let mut wrong_node = state();
    wrong_node["pull_details"]["moved/zeta#21"]["node_id"] = json!("PR_other21");
    let mut wrong_head = state();
    wrong_head["pull_details"]["moved/zeta#21"]["head"]["repo"]["id"] = json!(99);
    for input in [wrong_node, wrong_head] {
        let fake = Fake::new(&input);
        assert!(matches!(
            fake.forge(OLD)
                .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals()),
            Err(LiveAliasError::Adapter(_))
        ));
    }
}

#[test]
fn a_bound_home_rejects_mixed_repository_issue_pages() {
    let mut input = state();
    input["issues"]["legacy/alpha#2"] = json!({
        "id": 103, "title": "Foreign seed", "state": "open", "body": ""
    });
    input["issues_list_pages"] = json!([["moved/zeta#1", "legacy/alpha#2"]]);
    let fake = Fake::new(&input);
    assert!(matches!(
        fake.forge(OLD)
            .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals()),
        Err(LiveAliasError::Adapter(_))
    ));
    assert!(fake.calls().iter().all(|call| {
        !call
            .iter()
            .any(|arg| arg.contains("TaskaliskEditHistories"))
    }));
}

#[test]
fn a_cross_repository_pr_without_head_identity_refuses_live_alias_planning() {
    let mut input = state();
    input["prs_by_repo"][CURRENT][0]["isCrossRepository"] = json!(true);
    input["pull_details"]["moved/zeta#21"]["head"]["repo"] = Value::Null;
    let fake = Fake::new(&input);
    assert!(matches!(
        fake.forge(OLD)
            .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals()),
        Err(LiveAliasError::Adapter(_))
    ));
}

#[test]
fn an_unknown_cross_repository_flag_never_changes_task_status() {
    let mut input = state();
    input["prs_by_repo"][CURRENT][0]["isCrossRepository"] = Value::Null;
    let fake = Fake::new(&input);
    let live = fake
        .forge(OLD)
        .plan_verified_aliases(&parameters(), &metadata_scope(), &approvals())
        .expect("the untrusted PR should not invalidate the graph");
    let Outcome::Planned { graph, .. } = &live.plan().outcome else {
        panic!("expected a compiled alias graph");
    };
    let root = IssueRef::parse("moved/zeta#1").expect("issue");
    assert_eq!(graph.nodes[&root].pull_requests.as_slice(), []);
    assert_eq!(graph.untrusted_pull_requests, BTreeSet::from([21]));
}

fn effect_state() -> Value {
    let mut input = state();
    input["prs_by_repo"][CURRENT] = json!([]);
    input["writer"] = json!({"login": "maintainer", "type": "User", "id": 65});
    input["repository_identities"][CURRENT]["default_branch"] = json!("main");
    input["branch_rules"][CURRENT] = json!([
        {"type":"required_signatures", "ruleset_id":8},
        {"type":"pull_request", "ruleset_id":8, "parameters":{"require_code_owner_review":true}},
        {"type":"deletion","ruleset_id":8},
    ]);
    input["ruleset_details"][CURRENT] = json!({
        "8": {"id":8, "target":"branch", "enforcement":"active", "bypass_actors":[],"rules":[
            {"type":"required_signatures"},
            {"type":"pull_request","parameters":{"require_code_owner_review":true}},
            {"type":"deletion"}
        ]},
        "9": {"id":9, "target":"branch", "enforcement":"active", "bypass_actors":[],"rules":[
            {"type":"required_signatures"}
        ]}
    });
    input["main_revision"][CURRENT] = json!(MAIN_OLD);
    input["contents_main"][CURRENT] = json!([{"name":"README.md", "type":"file"}]);
    input["issues"]["moved/zeta#1"]["node_id"] = json!("I_ready_1");
    input
}

#[test]
fn live_write_authority_refuses_a_downgraded_or_changed_actor() {
    let initial = effect_state();
    let fake = Fake::new(&initial);
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let settings = AliasEffectSettings {
        parameters: &parameters,
        metadata_scope: &scope,
        aliases: &approvals,
        effect_scope: &parameters.read_scope,
    };
    let target = IssueRef::parse("moved/zeta#1").expect("target");
    let forge = fake.forge(OLD);
    let plan = forge
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("plan");
    let check = forge
        .check_alias_effect(&plan, &settings, &target, AliasEffectKind::IssueEdit)
        .expect("the current actor is admitted");
    forge
        .recheck_alias_effect(&plan, &settings, &check)
        .expect("unchanged actor and authority");

    let excluded = ReadScope {
        owners: BTreeSet::new(),
        repositories: BTreeSet::new(),
    };
    let unauthorized = AliasEffectSettings {
        effect_scope: &excluded,
        ..settings
    };
    let fake = Fake::new(&initial);
    assert!(matches!(
        fake.forge(OLD).check_alias_effect(
            &plan,
            &unauthorized,
            &target,
            AliasEffectKind::IssueEdit
        ),
        Err(AliasEffectError::OutsideEffectScope)
    ));
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &unauthorized, &check),
        Err(AliasEffectError::EffectScopeChanged)
    ));
    assert_eq!(fake.calls(), Vec::<Vec<String>>::new());

    let mut replacement_parameters = parameters.clone();
    replacement_parameters
        .trust
        .logins
        .push("another-maintainer".to_owned());
    let fresh = fake.forge(OLD);
    let replacement = fresh
        .plan_verified_aliases(&replacement_parameters, &scope, &approvals)
        .expect("replacement plan");
    let replacement_settings = AliasEffectSettings {
        parameters: &replacement_parameters,
        ..settings
    };
    assert!(matches!(
        fresh.recheck_alias_effect(&replacement, &replacement_settings, &check),
        Err(AliasEffectError::Aliases(LiveAliasError::SettingsChanged))
    ));

    let mut edit = initial.clone();
    edit["issues"]["moved/zeta#1"]["body"] = json!("a different body");
    let fake = Fake::new(&edit);
    assert!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check)
            .is_err()
    );
    assert!(
        fake.calls()
            .iter()
            .all(|call| call.iter().all(|arg| arg != "PATCH"))
    );

    let mut downgraded = initial.clone();
    downgraded["collaborators"][CURRENT]["maintainer"] = json!("read");
    let fake = Fake::new(&downgraded);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::ActorNotAdmitted)
    ));

    let mut replaced = initial;
    replaced["writer"]["id"] = json!(66);
    let fake = Fake::new(&replaced);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::AuthorityChanged)
    ));
}

#[test]
fn dispatch_refuses_changed_or_incomplete_active_main_rules() {
    let initial = effect_state();
    let fake = Fake::new(&initial);
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let settings = AliasEffectSettings {
        parameters: &parameters,
        metadata_scope: &scope,
        aliases: &approvals,
        effect_scope: &parameters.read_scope,
    };
    let target = IssueRef::parse("moved/zeta#1").expect("target");
    let forge = fake.forge(OLD);
    let plan = forge
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("plan");
    let check = forge
        .check_alias_effect(&plan, &settings, &target, AliasEffectKind::Dispatch)
        .expect("the destination meets C14");
    forge
        .recheck_alias_effect(&plan, &settings, &check)
        .expect("unchanged active rules");

    refuse_contradictory_dispatch_rules(&initial, &settings, &plan, &target, &check);

    let mut closed = initial.clone();
    closed["issues"]["moved/zeta#1"]["state"] = json!("closed");
    let fake = Fake::new(&closed);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::IneligibleTarget)
    ));

    let mut advanced = initial.clone();
    advanced["main_revision"][CURRENT] = json!(MAIN_NEW);
    let fake = Fake::new(&advanced);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::AuthorityChanged)
    ));

    let mut changed = initial.clone();
    changed["branch_rules"][CURRENT][0]["ruleset_id"] = json!(9);
    changed["ruleset_details"][CURRENT]["8"]["rules"]
        .as_array_mut()
        .expect("ruleset")
        .remove(0);
    let fake = Fake::new(&changed);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::AuthorityChanged)
    ));

    let mut bypass_changed = initial.clone();
    bypass_changed["ruleset_details"][CURRENT]["8"]["bypass_actors"] =
        json!([{"actor_type":"User","actor_id":65,"bypass_mode":"always"}]);
    let fake = Fake::new(&bypass_changed);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::BranchPolicyInsufficient)
    ));

    assert!(matches!(
        fake.forge(OLD)
            .check_alias_effect(&plan, &settings, &target, AliasEffectKind::Dispatch),
        Err(AliasEffectError::BranchPolicyInsufficient)
    ));

    let mut redacted = initial.clone();
    redacted["ruleset_details"][CURRENT]["8"]
        .as_object_mut()
        .expect("ruleset")
        .remove("bypass_actors");
    let fake = Fake::new(&redacted);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::Observation(_))
    ));
    let mut insufficient = initial;
    insufficient["branch_rules"][CURRENT]
        .as_array_mut()
        .expect("destination rules")
        .remove(0);
    insufficient["ruleset_details"][CURRENT]["8"]["rules"]
        .as_array_mut()
        .expect("ruleset")
        .remove(0);
    let fake = Fake::new(&insufficient);
    assert!(matches!(
        fake.forge(OLD)
            .recheck_alias_effect(&plan, &settings, &check),
        Err(AliasEffectError::BranchPolicyInsufficient)
    ));
}

fn refuse_contradictory_dispatch_rules(
    initial: &Value,
    settings: &AliasEffectSettings<'_>,
    plan: &LiveAliasPlan,
    target: &IssueRef,
    check: &issue_dag_gh::AliasEffectCheck,
) {
    for detail_rules in [
        json!([
            {"type":"pull_request","parameters":{"require_code_owner_review":true}},
            {"type":"deletion"}
        ]),
        json!([
            {"type":"required_signatures"},
            {"type":"pull_request","parameters":{"require_code_owner_review":false}},
            {"type":"deletion"}
        ]),
    ] {
        let mut contradictory = initial.clone();
        contradictory["ruleset_details"][CURRENT]["8"]["rules"] = detail_rules;
        let fake = Fake::new(&contradictory);
        let changed = fake.forge(OLD);
        assert!(matches!(
            changed.check_alias_effect(plan, settings, target, AliasEffectKind::Dispatch),
            Err(AliasEffectError::Observation(_))
        ));
        assert!(matches!(
            changed.recheck_alias_effect(plan, settings, check),
            Err(AliasEffectError::Observation(_))
        ));
        assert_eq!(mutation_count(&fake), 0);
    }
}

#[test]
fn dispatch_recheck_rejects_a_replacement_plan_with_the_same_settings() {
    let initial = effect_state();
    let fake = Fake::new(&initial);
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let settings = AliasEffectSettings {
        parameters: &parameters,
        metadata_scope: &scope,
        aliases: &approvals,
        effect_scope: &parameters.read_scope,
    };
    let target = IssueRef::parse("moved/zeta#1").expect("target");
    let forge = fake.forge(OLD);
    let plan = forge
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("plan");
    let check = forge
        .check_alias_effect(&plan, &settings, &target, AliasEffectKind::Dispatch)
        .expect("the destination meets C14");
    let mut batch_changed = initial.clone();
    batch_changed["issues"]["moved/zeta#2"] = json!({
        "id": 103, "title": "Another ready task", "state":"open",
        "author":"moved", "association":"OWNER",
        "body": initial["issues"]["moved/zeta#1"]["body"].as_str().expect("fixture")
            .replace("legacy/alpha#1", "legacy/alpha#2"),
    });
    let fake = Fake::new(&batch_changed);
    let forge = fake.forge(OLD);
    let replacement = forge
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("new plan");
    let replacement_batch = &replacement
        .plan()
        .batch
        .as_ref()
        .expect("new batch")
        .selected;
    assert!(replacement_batch.contains(&target));
    assert_ne!(
        *replacement_batch,
        plan.plan().batch.as_ref().expect("old batch").selected
    );
    assert!(matches!(
        forge.recheck_alias_effect(&replacement, &settings, &check),
        Err(AliasEffectError::Aliases(LiveAliasError::SettingsChanged))
    ));
    assert!(
        matches!(
            forge.recheck_alias_effect(&plan, &settings, &check),
            Err(AliasEffectError::AuthorityChanged)
        ),
        "the original plan cannot admit dispatch after a different batch is observed"
    );
}

#[test]
fn dispatch_requires_contents_access_at_one_main_revision() {
    let initial = effect_state();
    let fake = Fake::new(&initial);
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let settings = AliasEffectSettings {
        parameters: &parameters,
        metadata_scope: &scope,
        aliases: &approvals,
        effect_scope: &parameters.read_scope,
    };
    let target = IssueRef::parse("moved/zeta#1").expect("target");
    let forge = fake.forge(OLD);
    let plan = forge
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("plan");
    let mut hidden_contents = initial.clone();
    hidden_contents["branch_rules"][CURRENT][1]["parameters"]["require_code_owner_review"] =
        json!(false);
    hidden_contents["fail_paths"] = json!({
        format!("repos/{CURRENT}/contents?ref={MAIN_OLD}"): "gh: Not Found (HTTP 404)",
    });
    let fake = Fake::new(&hidden_contents);
    assert!(matches!(
        fake.forge(OLD)
            .check_alias_effect(&plan, &settings, &target, AliasEffectKind::Dispatch),
        Err(AliasEffectError::Observation(_))
    ));

    let mut advanced_main = initial;
    advanced_main["advance_main_on_codeowners_read"][CURRENT] = json!(MAIN_NEW);
    let fake = Fake::new(&advanced_main);
    assert!(matches!(
        fake.forge(OLD)
            .check_alias_effect(&plan, &settings, &target, AliasEffectKind::Dispatch),
        Err(AliasEffectError::AuthorityChanged)
    ));
    assert!(
        fake.calls()
            .iter()
            .flatten()
            .any(|arg| arg.ends_with(&format!("contents?ref={MAIN_OLD}")))
    );
}

#[test]
fn alias_edge_write_preserves_authored_identity_and_uses_one_bound_mutation() {
    let mut initial = effect_state();
    let original = initial["issues"]["moved/zeta#1"]["body"]
        .as_str()
        .expect("original body")
        .to_owned();
    let parent_body = original.replace("legacy/alpha#1", "legacy/alpha#2");
    initial["issues"]["moved/zeta#2"] = json!({
        "id": 103, "node_id": "I_parent_2", "state":"open", "title":"Parent",
        "author":"moved", "association":"OWNER", "body":parent_body,
    });
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let settings = AliasEffectSettings {
        parameters: &parameters,
        metadata_scope: &scope,
        aliases: &approvals,
        effect_scope: &parameters.read_scope,
    };
    let fake = Fake::new(&initial);
    let forge = fake.forge(OLD);
    let plan = forge
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("plan");
    let child = IssueRef::parse("legacy/alpha#1").expect("child");
    let parent = IssueRef::parse("legacy/alpha#2").expect("parent");
    let edit = EdgeEdit::Add(parent.clone());
    let prepare = || {
        forge
            .prepare_alias_edit(&plan, &settings, &child, &edit)
            .expect("prepared edit")
    };
    let prepared = prepare();
    assert_eq!(prepared.checked().child.to_string(), "moved/zeta#1");
    assert_eq!(
        prepared.checked().rewrite.body,
        original.replace(".blocked_by: []", ".blocked_by: [moved/zeta#2]")
    );

    let mut reassigned = initial.clone();
    reassigned["issues"]["moved/zeta#1"]["node_id"] = json!("I_substitute_1");
    let changed = Fake::new(&reassigned);
    assert!(matches!(
        changed
            .forge(OLD)
            .apply_alias_edit(&plan, &settings, prepare(), || true),
        Err(LiveAliasEditError::Authority(
            AliasEffectError::AuthorityChanged
        ))
    ));
    assert_eq!(mutation_count(&changed), 0);

    refuse_changed_or_unavailable_issue_edit_rules(&initial, &settings, &plan, &prepare);

    let mut cycle = initial.clone();
    cycle["edit_on_get"] = json!({
        "issue": "moved/zeta#1", "read": 1,
        "related": {"issue": "moved/zeta#2", "set": {
            "body": parent_body.replace(".blocked_by: []", ".blocked_by: [legacy/alpha#1]"),
        }},
    });
    let changed = Fake::new(&cycle);
    assert!(matches!(
        changed
            .forge(OLD)
            .apply_alias_edit(&plan, &settings, prepare(), || true),
        Err(LiveAliasEditError::Graph(_))
    ));
    assert_eq!(mutation_count(&changed), 0);

    refuse_late_issue_changes(&initial, &settings, &plan, &prepare);

    let mut lost = initial.clone();
    lost["patch_lost"] = json!(true);
    let changed = Fake::new(&lost);
    assert!(matches!(
        changed
            .forge(OLD)
            .apply_alias_edit(&plan, &settings, prepare(), || true),
        Err(LiveAliasEditError::Mutation(_))
    ));
    assert_eq!(mutation_count(&changed), 1);

    let expected_body = prepared.checked().rewrite.body.clone();
    forge
        .apply_alias_edit(&plan, &settings, prepared, || true)
        .expect("bound edit");
    assert_eq!(mutation_count(&fake), 1);
    assert!(fake.calls().iter().flatten().all(|arg| arg != "PATCH"));
    let resulting = fake.state();
    assert_eq!(resulting["issues"]["moved/zeta#1"]["body"], expected_body);
    assert_eq!(resulting["issues"]["legacy/alpha#1"]["body"], "decoy");

    let updated = forge
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("updated plan");
    let remove = EdgeEdit::Remove(parent);
    let prepared = forge
        .prepare_alias_edit(&updated, &settings, &child, &remove)
        .expect("prepared removal");
    assert_eq!(prepared.checked().rewrite.body, original);
}

fn refuse_changed_or_unavailable_issue_edit_rules(
    initial: &Value,
    settings: &AliasEffectSettings<'_>,
    plan: &LiveAliasPlan,
    prepare: &impl Fn() -> PreparedAliasEdit,
) {
    let mut changed_rules = initial.clone();
    changed_rules["branch_rules"][CURRENT]
        .as_array_mut()
        .expect("destination rules")
        .push(json!({"type": "non_fast_forward", "ruleset_id": 8}));
    changed_rules["ruleset_details"][CURRENT]["8"]["rules"]
        .as_array_mut()
        .expect("ruleset")
        .push(json!({"type":"non_fast_forward"}));
    let changed = Fake::new(&changed_rules);
    assert!(matches!(
        changed
            .forge(OLD)
            .apply_alias_edit(plan, settings, prepare(), || true),
        Err(LiveAliasEditError::Authority(
            AliasEffectError::AuthorityChanged
        ))
    ));
    assert_eq!(mutation_count(&changed), 0);

    let mut contradictory = initial.clone();
    contradictory["ruleset_details"][CURRENT]["8"]["rules"]
        .as_array_mut()
        .expect("ruleset")
        .retain(|rule| rule["type"] != "deletion");
    let fake = Fake::new(&contradictory);
    assert!(matches!(
        fake.forge(OLD)
            .apply_alias_edit(plan, settings, prepare(), || true),
        Err(LiveAliasEditError::Authority(
            AliasEffectError::Observation(_)
        ))
    ));
    assert_eq!(mutation_count(&fake), 0);

    let mut unavailable_rules = initial.clone();
    unavailable_rules["fail_paths"] = json!({
        format!("repos/{CURRENT}/rules/branches/main"): "gh: Forbidden (HTTP 403)",
    });
    let unavailable = Fake::new(&unavailable_rules);
    assert!(matches!(
        unavailable
            .forge(OLD)
            .apply_alias_edit(plan, settings, prepare(), || true),
        Err(LiveAliasEditError::Authority(
            AliasEffectError::Observation(_)
        ))
    ));
    assert_eq!(mutation_count(&unavailable), 0);
}

fn refuse_late_issue_changes(
    initial: &Value,
    settings: &AliasEffectSettings<'_>,
    plan: &LiveAliasPlan,
    prepare: &impl Fn() -> PreparedAliasEdit,
) {
    for late_change in [
        json!({"state": "closed"}),
        json!({"editors": [{"login":"stranger", "type":"User"}]}),
    ] {
        let mut changed = initial.clone();
        changed["edit_on_get"] = json!({
            "issue": "moved/zeta#1", "read": 4, "set": late_change,
        });
        let fake = Fake::new(&changed);
        assert!(matches!(
            fake.forge(OLD)
                .apply_alias_edit(plan, settings, prepare(), || true),
            Err(LiveAliasEditError::Authority(
                AliasEffectError::AuthorityChanged
            ))
        ));
        assert_eq!(fake.state()["issue_gets"]["moved/zeta#1"], 4);
        assert_eq!(mutation_count(&fake), 0);
    }
}

fn mutation_count(fake: &Fake) -> usize {
    fake.calls()
        .iter()
        .filter(|call| call.iter().any(|arg| arg == "--input"))
        .count()
}

fn plan_for(input: &Value, parameters: &Parameters) -> LiveAliasPlan {
    Fake::new(input)
        .forge(OLD)
        .plan_verified_aliases(parameters, &metadata_scope(), &approvals())
        .expect("the original plan compiles")
}

/// The destination is replaced under its name at the last read of the task,
/// after every other destination observation. Only the trailing alias
/// recheck (`alias_effects.rs`, `observe_destination_authority`) sees it.
#[test]
fn a_binding_change_after_the_final_issue_read_refuses_the_effect() {
    let initial = effect_state();
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let settings = AliasEffectSettings {
        parameters: &parameters,
        metadata_scope: &scope,
        aliases: &approvals,
        effect_scope: &parameters.read_scope,
    };
    let plan = plan_for(&initial, &parameters);
    let target = IssueRef::parse("moved/zeta#1").expect("target");
    let mut replaced = initial;
    replaced["edit_on_get"] = json!({
        "issue": "moved/zeta#1", "read": 2,
        "repository_identities": {CURRENT: {"full_name": CURRENT, "id": 18, "default_branch": "main"}},
    });
    let fake = Fake::new(&replaced);
    let refused =
        fake.forge(OLD)
            .check_alias_effect(&plan, &settings, &target, AliasEffectKind::IssueEdit);
    assert!(
        matches!(
            refused,
            Err(AliasEffectError::Aliases(LiveAliasError::Plan(
                AliasRefusal::DestinationUnverified(ref address)
            ))) if *address == repo(CURRENT)
        ),
        "{refused:?}"
    );
    assert_eq!(
        fake.state()["issue_gets"]["moved/zeta#1"],
        2,
        "the change must land at the final issue read"
    );
    let calls = fake.calls();
    let last_get = calls
        .iter()
        .rposition(|call| call == &["api", "repos/moved/zeta/issues/1"])
        .expect("the final issue read");
    assert!(
        calls[..last_get]
            .iter()
            .any(|call| call == &["api", "repos/moved/zeta"]),
        "earlier identity reads saw the planned binding"
    );
    assert!(
        calls[last_get..]
            .iter()
            .any(|call| call == &["api", "repos/moved/zeta"]),
        "only the trailing recheck reads the binding after the change"
    );
    assert_eq!(mutation_count(&fake), 0);
}

fn codeowners_parameters() -> Parameters {
    let mut parameters = parameters();
    // The issue author is allowlisted, so planning and the issue reread
    // decide trust without CODEOWNERS; only the writer's admission reads it.
    parameters.trust.logins = vec!["moved".to_owned()];
    parameters.trust.codeowners = true;
    parameters
}

/// With CODEOWNERS trust on, the writer's admission reads the destination's
/// CODEOWNERS. A read that fails only after planning leaves admission
/// undecided, and an undecided admission refuses the effect.
#[test]
fn an_undecidable_writer_admission_refuses_the_effect() {
    let mut initial = effect_state();
    initial["codeowners"][CURRENT] = json!({".github/CODEOWNERS": "* @maintainer\n"});
    let parameters = codeowners_parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let settings = AliasEffectSettings {
        parameters: &parameters,
        metadata_scope: &scope,
        aliases: &approvals,
        effect_scope: &parameters.read_scope,
    };
    let plan_fake = Fake::new(&initial);
    let plan = plan_fake
        .forge(OLD)
        .plan_verified_aliases(&parameters, &scope, &approvals)
        .expect("the original plan compiles");
    assert!(
        plan_fake
            .calls()
            .iter()
            .flatten()
            .all(|arg| !arg.contains("CODEOWNERS")),
        "planning decides trust without CODEOWNERS"
    );
    let target = IssueRef::parse("moved/zeta#1").expect("target");
    let readable = Fake::new(&initial);
    readable
        .forge(OLD)
        .check_alias_effect(&plan, &settings, &target, AliasEffectKind::IssueEdit)
        .expect("a readable CODEOWNERS file admits the writer");

    let admission_path = format!("repos/{CURRENT}/contents/.github/CODEOWNERS");
    let mut failing = initial;
    failing["fail_paths"] = json!({admission_path.clone(): "gh: Internal Server Error (HTTP 500)"});
    let fake = Fake::new(&failing);
    let refused =
        fake.forge(OLD)
            .check_alias_effect(&plan, &settings, &target, AliasEffectKind::IssueEdit);
    assert!(
        matches!(refused, Err(AliasEffectError::Observation(_))),
        "{refused:?}"
    );
    assert!(
        fake.calls()
            .iter()
            .any(|call| call.first().is_some_and(|arg| arg == "api")
                && call.get(1) == Some(&admission_path)),
        "the writer's admission read CODEOWNERS"
    );
    assert_eq!(mutation_count(&fake), 0);
}

/// A non-home binding that GitHub no longer resolves after planning is a
/// changed binding: the recheck never reuses the planned observation.
#[test]
fn a_binding_unavailable_after_planning_fails_the_live_recheck() {
    let initial = state();
    let parameters = parameters();
    let scope = metadata_scope();
    let approvals = approvals();
    let plan = plan_for(&initial, &parameters);
    let mut gone = initial;
    gone["fail_paths"] = json!({format!("repos/{OLD}"): "gh: Not Found (HTTP 404)"});
    let fake = Fake::new(&gone);
    let refused = fake
        .forge(OLD)
        .recheck_live_aliases(&plan, &parameters, &scope, &approvals);
    assert!(
        matches!(
            refused,
            Err(LiveAliasError::Plan(AliasRefusal::HistoricalBindingUnverified(ref address)))
                if *address == repo(OLD)
        ),
        "{refused:?}"
    );
}
