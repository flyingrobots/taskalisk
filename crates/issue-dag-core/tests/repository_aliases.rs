use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use issue_dag_core::{
    Actor, AliasRefusal, AliasedPlan, Body, Graph, Issue, IssueRef, IssueState, Observations,
    Observed, Outcome, Parameters, ReadScope, RecordedForge, Repo, RepositoryAlias,
    RepositoryAliasInputs, RepositoryBinding, TRUST_POLICY, TrustParameters,
    VERIFIED_REPOSITORY_ALIASES_PROFILE, plan_with_repository_aliases,
};

const OLD: &str = "legacy/alpha";
const NEW: &str = "moved/zeta";
const PEER: &str = "middle/work";

fn repo(name: &str) -> Repo {
    Repo::parse(name).expect("repository name")
}

fn issue(address: &str) -> IssueRef {
    IssueRef::parse(address).expect("issue address")
}

fn id(number: u64) -> NonZeroU64 {
    NonZeroU64::new(number).expect("repository id")
}

fn parameters(roots: &[String]) -> Parameters {
    Parameters {
        home: repo(OLD),
        roots: roots.to_vec(),
        read_scope: ReadScope {
            owners: BTreeSet::from(["legacy".to_owned()]),
            repositories: BTreeSet::from([repo(NEW), repo(PEER)]),
        },
        trust: TrustParameters {
            policy: TRUST_POLICY.to_owned(),
            logins: Vec::new(),
            codeowners: false,
        },
        capacities: BTreeMap::new(),
    }
}

fn bound(name: &str, number: u64) -> RepositoryBinding {
    RepositoryBinding::Bound {
        canonical: repo(name),
        id: id(number),
    }
}

fn inputs() -> RepositoryAliasInputs {
    RepositoryAliasInputs {
        approvals: vec![RepositoryAlias {
            historical: repo(OLD),
            canonical: repo(NEW),
            id: id(23),
        }],
        historical_ids: BTreeMap::from([(repo(OLD), id(23))]),
        bindings: BTreeMap::from([(repo(OLD), bound(NEW, 23)), (repo(NEW), bound(NEW, 23))]),
        approved_destinations: BTreeSet::from([repo(NEW)]),
        ordering: BTreeMap::from([(id(23), repo(OLD))]),
    }
}

fn record(observations: &mut Observations, address: &str, document: &str, closed: bool) {
    let expected = issue(address);
    let actor = Actor {
        login: expected.owner().to_owned(),
        actor_type: "User".to_owned(),
    };
    observations.issues.insert(
        expected.clone(),
        Observed::Value(Issue {
            address: expected.clone(),
            pull_request: false,
            state: if closed {
                IssueState::Closed
            } else {
                IssueState::Open
            },
            state_reason: closed.then(|| "completed".to_owned()),
            author: Some(actor.clone()),
            author_association: Some("OWNER".to_owned()),
        }),
    );
    observations.bodies.insert(
        expected,
        Observed::Value(Body {
            text: document.to_owned(),
            editors: vec![Some(actor)],
        }),
    );
}

fn task(author_id: &str, prerequisites: &str, hold: bool) -> String {
    let holds = if hold { ".holds: [shared]\n" } else { "" };
    format!(
        "```yaml\n.dag: issue-dag/2\n.id: {author_id}\n.kind: task\n.type: feature\n.blocked_by: [{prerequisites}]\n{holds}```\n"
    )
}

fn observations(canonical: &str, authored: &str, mixed: bool) -> Observations {
    let mut obs = Observations {
        home_open_pull_requests: Some(Observed::Value(Vec::new())),
        home_open_issues: Some(Observed::Value(vec![issue(&format!("{canonical}#10"))])),
        ..Observations::default()
    };
    let alias_child = if mixed {
        format!(", {canonical}#1")
    } else {
        String::new()
    };
    let duplicate_prerequisite = if mixed {
        format!(", {canonical}#3")
    } else {
        String::new()
    };
    record(
        &mut obs,
        &format!("{canonical}#10"),
        &format!(
            "```yaml\n.dag: issue-dag/2\n.id: {authored}#10\n.kind: container\n.children: [{authored}#1{alias_child}, {authored}#4, {PEER}#1]\n```\n"
        ),
        false,
    );
    record(
        &mut obs,
        &format!("{canonical}#1"),
        &task(&format!("{authored}#1"), &format!("{authored}#9"), true),
        false,
    );
    record(
        &mut obs,
        &format!("{canonical}#3"),
        &task(&format!("{authored}#3"), "", false),
        false,
    );
    record(
        &mut obs,
        &format!("{canonical}#4"),
        &task(
            &format!("{authored}#4"),
            &format!("{authored}#3{duplicate_prerequisite}"),
            false,
        ),
        false,
    );
    record(
        &mut obs,
        &format!("{canonical}#9"),
        &task(&format!("{authored}#9"), "", false),
        true,
    );
    record(
        &mut obs,
        &format!("{PEER}#1"),
        &task(&format!("{PEER}#1"), "", true),
        false,
    );
    obs
}

fn graph(plan: &AliasedPlan) -> &Graph {
    let Outcome::Planned { graph, .. } = &plan.outcome else {
        panic!("expected a plan, got {:?}", plan.outcome);
    };
    graph
}

fn old_spelling(reference: &IssueRef) -> String {
    reference.to_string().replace(NEW, OLD)
}

#[test]
fn verified_move_keeps_graph_rank_and_ordered_batch_with_mixed_spelling() {
    let before_obs = observations(OLD, OLD, false);
    let before = plan_with_repository_aliases(
        &parameters(&[format!("{OLD}#10")]),
        &RecordedForge::new(&before_obs),
        &RepositoryAliasInputs::default(),
    )
    .expect("baseline plan");
    let after_obs = observations(NEW, "Legacy/Alpha", true);
    let after = plan_with_repository_aliases(
        &parameters(&[format!("{OLD}#10"), format!("{NEW}#10")]),
        &RecordedForge::new(&after_obs),
        &inputs(),
    )
    .expect("moved plan");
    assert_eq!(after.profile, VERIFIED_REPOSITORY_ALIASES_PROFILE);
    assert_eq!(after.canonical_home, repo(NEW));
    assert_eq!(
        after.roots,
        vec![
            (format!("{OLD}#10"), issue(&format!("{NEW}#10"))),
            (format!("{NEW}#10"), issue(&format!("{NEW}#10")))
        ]
    );
    let after_graph = graph(&after);
    let structure = |g: &Graph| {
        let refs = |collection: Vec<&IssueRef>| {
            collection
                .into_iter()
                .map(old_spelling)
                .collect::<BTreeSet<_>>()
        };
        let edges = g
            .edges
            .iter()
            .chain(&g.satisfied)
            .map(|edge| (old_spelling(&edge.from), old_spelling(&edge.to)))
            .collect::<BTreeSet<_>>();
        let membership = g
            .containers
            .iter()
            .map(|(container, children)| {
                (
                    old_spelling(container),
                    children.iter().map(old_spelling).collect::<Vec<_>>(),
                )
            })
            .collect::<BTreeMap<_, _>>();
        (
            refs(g.nodes.keys().collect()),
            refs(g.ready.iter().collect()),
            edges,
            membership,
        )
    };
    assert_eq!(structure(graph(&before)), structure(after_graph));
    assert_eq!(
        after_graph
            .visit_order
            .iter()
            .filter(|reference| **reference == issue(&format!("{NEW}#10")))
            .count(),
        1
    );
    let rank = |plan: &AliasedPlan| {
        let ranking = plan.ranking.as_ref().expect("ranking");
        (
            ranking.order.iter().map(old_spelling).collect::<Vec<_>>(),
            ranking.ready.iter().map(old_spelling).collect::<Vec<_>>(),
            ranking
                .critical_path
                .iter()
                .map(old_spelling)
                .collect::<Vec<_>>(),
        )
    };
    let batch = |plan: &AliasedPlan| {
        plan.batch
            .as_ref()
            .expect("batch")
            .selected
            .iter()
            .map(old_spelling)
            .collect::<Vec<_>>()
    };
    assert_eq!(rank(&before), rank(&after));
    assert_eq!(batch(&before), batch(&after));
    assert!(batch(&after).contains(&format!("{OLD}#1")));
    assert!(!batch(&after).contains(&format!("{PEER}#1")));
    assert!(
        after
            .references
            .iter()
            .any(|reference| reference.field == ".id"
                && reference.authored == "Legacy/Alpha#1"
                && reference.canonical == issue(&format!("{NEW}#1"))
                && !reference.line.is_empty())
    );
    assert!(
        after
            .references
            .iter()
            .any(|reference| reference.field == ".children"
                && reference.authored == "Legacy/Alpha#1")
    );
    assert!(after.references.iter().any(
        |reference| reference.field == ".blocked_by" && reference.authored == "Legacy/Alpha#3"
    ));
}

#[test]
fn verifies_both_names_baseline_scope_and_direct_mapping_before_issue_reads() {
    let observed = Observations::default();
    let forge = RecordedForge::new(&observed);
    let params = parameters(&[]);
    let check = |alter: fn(&mut RepositoryAliasInputs), expected: AliasRefusal| {
        let mut candidate = inputs();
        alter(&mut candidate);
        assert_eq!(
            plan_with_repository_aliases(&params, &forge, &candidate)
                .expect_err("refuse before requiring issue observations"),
            expected
        );
    };
    check(
        |e| e.approvals.push(e.approvals[0].clone()),
        AliasRefusal::ConflictingAlias(repo(OLD)),
    );
    check(
        |e| {
            e.approvals.push(RepositoryAlias {
                historical: repo(NEW),
                canonical: repo("elsewhere/q"),
                id: id(23),
            })
        },
        AliasRefusal::ChainedAlias(repo(OLD)),
    );
    check(
        |e| e.historical_ids.clear(),
        AliasRefusal::MissingHistoricalIdentity(repo(OLD)),
    );
    check(
        |e| e.approved_destinations.clear(),
        AliasRefusal::DestinationOutsideScope(repo(NEW)),
    );
    check(
        |e| {
            e.bindings.insert(repo(NEW), bound("unexpected/zeta", 23));
        },
        AliasRefusal::DestinationUnverified(repo(NEW)),
    );
    check(
        |e| {
            e.bindings.insert(repo(OLD), RepositoryBinding::Unavailable);
        },
        AliasRefusal::HistoricalBindingUnverified(repo(OLD)),
    );
    check(
        |e| {
            e.bindings.insert(repo(OLD), bound(OLD, 24));
        },
        AliasRefusal::HistoricalNameReused(repo(OLD)),
    );
    check(
        |e| e.ordering.clear(),
        AliasRefusal::OrderingUnverified(repo(NEW)),
    );
    let mut narrow = params;
    narrow.read_scope.repositories.remove(&repo(NEW));
    assert_eq!(
        plan_with_repository_aliases(&narrow, &forge, &inputs()).expect_err("scope is independent"),
        AliasRefusal::DestinationOutsideScope(repo(NEW))
    );
}

#[test]
fn canonical_destination_still_rejects_an_individually_transferred_issue_or_pr() {
    for is_pr in [false, true] {
        let mut obs = observations(NEW, OLD, true);
        let key = issue(&format!("{NEW}#3"));
        let Some(Observed::Value(subject)) = obs.issues.get_mut(&key) else {
            panic!("fixture issue");
        };
        if is_pr {
            subject.pull_request = true;
        } else {
            subject.address = issue("another/repository#3");
        }
        let plan =
            plan_with_repository_aliases(&parameters(&[]), &RecordedForge::new(&obs), &inputs())
                .expect("evaluate the canonical graph");
        let Outcome::Invalid { findings, .. } = plan.outcome else {
            panic!("invalid issue observation should hold dependents");
        };
        let code = if is_pr { "profile.D4" } else { "profile.D5" };
        assert!(
            findings
                .iter()
                .any(|finding| finding.code().to_string() == code)
        );
        assert_eq!(plan.batch, None);
    }
}
