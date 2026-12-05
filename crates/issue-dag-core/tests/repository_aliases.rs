use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;

use issue_dag_core::{
    Actor, AliasRefusal, AliasedPlan, Body, CodeownersFile, Edge, Forge, Graph, Issue, IssueRef,
    IssueState, Lookup, Observations, Observed, Outcome, Parameters, PullRequest, ReadScope,
    RecordedForge, Repo, RepositoryAlias, RepositoryAliasForge, RepositoryAliasInputs,
    RepositoryBinding, TRUST_POLICY, TrustParameters, VERIFIED_REPOSITORY_ALIASES_PROFILE,
    plan_with_repository_aliases,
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

const fn id(number: u64) -> NonZeroU64 {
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
        enrolled_repositories: BTreeMap::new(),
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

struct BoundForge<'a> {
    home: Repo,
    home_id: Option<NonZeroU64>,
    inner: RecordedForge<'a>,
    calls: Cell<usize>,
}

impl<'a> BoundForge<'a> {
    fn new(observations: &'a Observations, home: &str, home_id: Option<NonZeroU64>) -> Self {
        Self {
            home: repo(home),
            home_id,
            inner: RecordedForge::new(observations),
            calls: Cell::new(0),
        }
    }

    fn count(&self) {
        self.calls.set(self.calls.get() + 1);
    }
}

impl RepositoryAliasForge for BoundForge<'_> {
    fn home_binding(&self) -> (&Repo, Option<NonZeroU64>) {
        (&self.home, self.home_id)
    }
}

impl Forge for BoundForge<'_> {
    fn home_open_issues(&self) -> Lookup<Vec<IssueRef>> {
        self.count();
        self.inner.home_open_issues()
    }

    fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>> {
        self.count();
        self.inner.home_open_pull_requests()
    }

    fn issue(&self, reference: &IssueRef) -> Lookup<Issue> {
        self.count();
        self.inner.issue(reference)
    }

    fn body(&self, reference: &IssueRef) -> Lookup<Body> {
        self.count();
        self.inner.body(reference)
    }

    fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>> {
        self.count();
        self.inner.permission(repo, login)
    }

    fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>> {
        self.count();
        self.inner.codeowners(repo)
    }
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

fn assert_equivalent_graph(before: &Graph, after: &Graph) {
    let structure = |g: &Graph| {
        let refs = |collection: Vec<&IssueRef>| {
            collection
                .into_iter()
                .map(old_spelling)
                .collect::<BTreeSet<_>>()
        };
        let edges = |edges: &BTreeSet<Edge>| {
            edges
                .iter()
                .map(|edge| (old_spelling(&edge.from), old_spelling(&edge.to)))
                .collect::<BTreeSet<_>>()
        };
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
            edges(&g.edges),
            edges(&g.satisfied),
            membership,
        )
    };
    assert_eq!(structure(before), structure(after));
}

#[test]
fn verified_move_keeps_graph_rank_and_ordered_batch_with_mixed_spelling() {
    let before_obs = observations(OLD, OLD, false);
    let before = plan_with_repository_aliases(
        &parameters(&[format!("{OLD}#10")]),
        &BoundForge::new(&before_obs, OLD, Some(id(23))),
        &RepositoryAliasInputs {
            historical_ids: BTreeMap::from([(repo(OLD), id(23))]),
            bindings: BTreeMap::from([(repo(OLD), bound(OLD, 23))]),
            enrolled_repositories: BTreeMap::from([(repo(OLD), id(23))]),
            ordering: BTreeMap::from([(id(23), repo(OLD))]),
            ..RepositoryAliasInputs::default()
        },
    )
    .expect("enrolled baseline plan");
    let after_obs = observations(NEW, "Legacy/Alpha", true);
    let after = plan_with_repository_aliases(
        &parameters(&[format!("{OLD}#10"), format!("{NEW}#10")]),
        &BoundForge::new(&after_obs, NEW, Some(id(23))),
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
    assert_equivalent_graph(graph(&before), after_graph);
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
            ranking
                .scores
                .iter()
                .map(|(reference, score)| (old_spelling(reference), *score))
                .collect::<BTreeMap<_, _>>(),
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
    let forge = BoundForge::new(&observed, NEW, Some(id(23)));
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
            });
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
        let plan = plan_with_repository_aliases(
            &parameters(&[]),
            &BoundForge::new(&obs, NEW, Some(id(23))),
            &inputs(),
        )
        .expect("evaluate the canonical graph");
        let Outcome::Invalid { findings, .. } = plan.outcome else {
            panic!("invalid issue observation should hold dependents");
        };
        let code = if is_pr { "profile.D4" } else { "profile.D5" };
        assert!(findings.iter().any(|finding| finding.code() == code));
        assert_eq!(plan.batch, None);
    }
}

#[test]
fn cycle_findings_and_aliased_self_references_keep_their_semantics() {
    let cycle = |canonical: &str, authored: &str| {
        let mut observed = observations(canonical, authored, canonical == NEW);
        record(
            &mut observed,
            &format!("{canonical}#3"),
            &task(&format!("{authored}#3"), &format!("{authored}#4"), false),
            false,
        );
        observed
    };
    let before_obs = cycle(OLD, OLD);
    let before = plan_with_repository_aliases(
        &parameters(&[]),
        &BoundForge::new(&before_obs, OLD, None),
        &RepositoryAliasInputs::default(),
    )
    .expect("baseline");
    let after_obs = cycle(NEW, OLD);
    let after = plan_with_repository_aliases(
        &parameters(&[]),
        &BoundForge::new(&after_obs, NEW, Some(id(23))),
        &inputs(),
    )
    .expect("moved graph");
    let findings = |plan: AliasedPlan| {
        let Outcome::Invalid { findings, .. } = plan.outcome else {
            panic!("the plan must refuse a cycle");
        };
        assert!(plan.batch.is_none());
        findings
            .into_iter()
            .map(|finding| {
                (
                    old_spelling(&finding.subject),
                    finding.code().to_string(),
                    finding.concerns.as_ref().map(old_spelling),
                )
            })
            .collect::<BTreeSet<_>>()
    };
    let before = findings(before);
    let after = findings(after);
    assert!(before.iter().any(|(_, code, _)| code == "profile.G4"));
    assert_eq!(before, after);

    let mut self_reference = observations(NEW, OLD, true);
    record(
        &mut self_reference,
        &format!("{NEW}#3"),
        &task(&format!("{OLD}#3"), &format!("{NEW}#3"), false),
        false,
    );
    let plan = plan_with_repository_aliases(
        &parameters(&[]),
        &BoundForge::new(&self_reference, NEW, Some(id(23))),
        &inputs(),
    )
    .expect("self-reference test");
    assert!(
        findings(plan)
            .iter()
            .any(|(_, code, _)| code == "format.V7")
    );
}

#[test]
fn moving_the_home_does_not_authorize_another_repository_at_the_destination_owner() {
    let mut observed = observations(NEW, OLD, true);
    let unexpected = "moved/unapproved#3";
    record(
        &mut observed,
        &format!("{NEW}#3"),
        &task(&format!("{OLD}#3"), unexpected, false),
        false,
    );
    let plan = plan_with_repository_aliases(
        &parameters(&[]),
        &BoundForge::new(&observed, NEW, Some(id(23))),
        &inputs(),
    )
    .expect("the out-of-scope issue needs no observation");
    let Outcome::Invalid { findings, .. } = plan.outcome else {
        panic!("a move cannot widen the destination scope");
    };
    assert!(findings.iter().any(|finding| {
        finding.code() == "profile.D3" && finding.concerns.as_ref() == Some(&issue(unexpected))
    }));
    assert_eq!(plan.batch, None);
}

#[test]
fn a_definitive_absence_is_usable_with_direct_destination_and_historical_identity() {
    let observed = observations(NEW, OLD, true);
    let mut evidence = inputs();
    evidence
        .bindings
        .insert(repo(OLD), RepositoryBinding::Absent);
    let plan = plan_with_repository_aliases(
        &parameters(&[]),
        &BoundForge::new(&observed, NEW, Some(id(23))),
        &evidence,
    )
    .expect("verified destination");
    assert_eq!(plan.canonical_home, repo(NEW));
    assert!(graph(&plan).nodes.contains_key(&issue(&format!("{NEW}#1"))));
}

#[test]
fn pull_attribution_uses_the_verified_current_repository() {
    let mut observed = observations(NEW, OLD, true);
    let request = |number: u64, repository: &str, head: &str| PullRequest {
        number,
        repository: repo(repository),
        head_repository: Some(repo(head)),
        cross_repository: Some(false),
        author: Some(Actor {
            login: "maintainer".to_owned(),
            actor_type: "User".to_owned(),
        }),
        draft: Observed::Value(true),
        closes: vec![issue(&format!("{OLD}#1")), issue(&format!("{NEW}#1"))],
    };
    observed.home_open_pull_requests = Some(Observed::Value(vec![
        request(1, OLD, OLD),
        request(2, NEW, OLD),
        request(3, NEW, NEW),
    ]));
    observed.permissions.insert(
        repo(NEW),
        BTreeMap::from([(
            "maintainer".to_owned(),
            Observed::Value(Some("write".to_owned())),
        )]),
    );
    let plan = plan_with_repository_aliases(
        &parameters(&[]),
        &BoundForge::new(&observed, NEW, Some(id(23))),
        &inputs(),
    )
    .expect("plan");
    let graph = graph(&plan);
    assert_eq!(graph.untrusted_pull_requests, BTreeSet::from([1, 2]));
    let node = &graph.nodes[&issue(&format!("{NEW}#1"))];
    assert_eq!(node.pull_requests.len(), 1);
    assert_eq!(node.pull_requests[0].repository, repo(NEW));
    assert_eq!(node.pull_requests[0].number, 3);
}

#[test]
fn an_enrolled_ordering_name_is_used_before_any_alias_is_needed() {
    let observed = observations(NEW, NEW, false);
    let mut parameters = parameters(&[]);
    parameters.home = repo(NEW);
    let evidence = RepositoryAliasInputs {
        historical_ids: BTreeMap::from([(repo(OLD), id(23))]),
        bindings: BTreeMap::from([(repo(NEW), bound(NEW, 23))]),
        enrolled_repositories: BTreeMap::from([(repo(NEW), id(23))]),
        ordering: BTreeMap::from([(id(23), repo(OLD))]),
        ..RepositoryAliasInputs::default()
    };
    let before = plan_with_repository_aliases(
        &parameters,
        &BoundForge::new(&observed, NEW, Some(id(23))),
        &evidence,
    )
    .expect("enrolled baseline");
    let selected = before.batch.expect("ordered batch").selected;
    assert!(selected.contains(&issue(&format!("{NEW}#1"))));
    assert!(!selected.contains(&issue(&format!("{PEER}#1"))));
}

#[test]
fn a_recycled_name_refuses_a_matching_issue_number_before_reading_either_repository() {
    let mut observed = observations(NEW, OLD, true);
    let root = format!("{OLD}#1");
    record(&mut observed, &root, &task(&root, "", false), false);
    let forge = BoundForge::new(&observed, OLD, Some(id(23)));
    let mut evidence = inputs();
    evidence.bindings.insert(repo(OLD), bound(OLD, 24));

    assert_eq!(
        plan_with_repository_aliases(&parameters(&[root]), &forge, &evidence)
            .expect_err("a matching issue number cannot establish repository identity"),
        AliasRefusal::HistoricalNameReused(repo(OLD))
    );
    assert_eq!(forge.calls.get(), 0);
}

#[test]
fn an_editor_with_write_access_only_at_the_historical_name_is_untrusted() {
    let mut observed = observations(NEW, OLD, true);
    let reference = issue(&format!("{NEW}#1"));
    let Some(Observed::Value(body)) = observed.bodies.get_mut(&reference) else {
        panic!("fixture body is absent");
    };
    let editor = "editor";
    body.editors.push(Some(Actor {
        login: editor.to_owned(),
        actor_type: "User".to_owned(),
    }));
    for (name, permission) in [(OLD, "write"), (NEW, "read")] {
        observed.permissions.insert(
            repo(name),
            BTreeMap::from([(
                editor.to_owned(),
                Observed::Value(Some(permission.to_owned())),
            )]),
        );
    }

    let plan = plan_with_repository_aliases(
        &parameters(&[]),
        &BoundForge::new(&observed, NEW, Some(id(23))),
        &inputs(),
    )
    .expect("plan with an untrusted editor");
    assert_eq!(graph(&plan).untrusted, BTreeSet::from([reference.clone()]));
    assert!(graph(&plan).nodes[&reference].opaque);
    assert!(
        !plan
            .batch
            .expect("ordered batch")
            .selected
            .contains(&reference)
    );
}

#[test]
fn enrolled_ordering_refuses_incomplete_or_conflicting_evidence_before_forge_reads() {
    let mut params = parameters(&[]);
    params.home = repo(NEW);
    let observed = Observations::default();
    let forge = BoundForge::new(&observed, NEW, Some(id(23)));
    let baseline = RepositoryAliasInputs {
        historical_ids: BTreeMap::from([(repo(OLD), id(23))]),
        bindings: BTreeMap::from([(repo(NEW), bound(NEW, 23))]),
        enrolled_repositories: BTreeMap::from([(repo(NEW), id(23))]),
        ordering: BTreeMap::from([(id(23), repo(OLD))]),
        ..RepositoryAliasInputs::default()
    };
    for binding in [
        None,
        Some(RepositoryBinding::Unavailable),
        Some(RepositoryBinding::Absent),
        Some(bound(NEW, 24)),
        Some(bound(OLD, 23)),
    ] {
        let mut candidate = baseline.clone();
        candidate.bindings.remove(&repo(NEW));
        candidate
            .bindings
            .extend(binding.map(|value| (repo(NEW), value)));
        assert_eq!(
            plan_with_repository_aliases(&params, &forge, &candidate)
                .expect_err("binding required"),
            AliasRefusal::OrderingUnverified(repo(NEW))
        );
    }
    let mut missing_anchor = baseline.clone();
    missing_anchor.ordering.clear();
    assert_eq!(
        plan_with_repository_aliases(&params, &forge, &missing_anchor)
            .expect_err("anchor required"),
        AliasRefusal::OrderingUnverified(repo(NEW))
    );
    let mut missing_enrollment = baseline;
    missing_enrollment.enrolled_repositories.clear();
    assert_eq!(
        plan_with_repository_aliases(&params, &forge, &missing_enrollment)
            .expect_err("enrollment required"),
        AliasRefusal::OrderingNotEnrolled(id(23))
    );
}

#[test]
fn alias_free_home_outside_scope_is_refused_without_inventory_observations() {
    let mut params = parameters(&[]);
    params.read_scope.owners.clear();
    let observed = Observations::default();
    let forge = BoundForge::new(&observed, OLD, Some(id(23)));
    assert_eq!(
        plan_with_repository_aliases(&params, &forge, &RepositoryAliasInputs::default())
            .expect_err("home scope required"),
        AliasRefusal::HomeOutsideScope(repo(OLD))
    );
    assert_eq!(forge.calls.get(), 0);
}

#[test]
fn a_forge_bound_to_the_wrong_home_or_identity_is_refused_before_inventory_reads() {
    let observed = observations(NEW, OLD, true);
    let params = parameters(&[]);
    for (home, home_id) in [(OLD, Some(id(23))), (NEW, None), (NEW, Some(id(24)))] {
        let forge = BoundForge::new(&observed, home, home_id);
        assert_eq!(
            plan_with_repository_aliases(&params, &forge, &inputs()).err(),
            Some(AliasRefusal::HomeInventoryUnverified(repo(NEW)))
        );
        assert_eq!(forge.calls.get(), 0);
    }
}
