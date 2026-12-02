//! Test-only experiment for RFC 0003. The two inputs are independent fixtures.
#![cfg(unix)]

mod fake;

use std::collections::BTreeMap;

use fake::Fake;
use issue_dag_core::{
    Actor, Body, Issue, IssueRef, IssueState, Observations, Observed, Outcome, Parameters,
    ReadScope, RecordedForge, Repo, TRUST_POLICY, TrustParameters, plan, rank,
};
use serde_json::Value;

const GITHUB: &str = include_str!("fixtures/second-source/github.json");
const LOCAL: &str = include_str!("fixtures/second-source/local.json");

fn parameters() -> Parameters {
    Parameters {
        home: Repo::parse("o/a").expect("home"),
        roots: Vec::new(),
        read_scope: ReadScope {
            owners: ["o".to_owned()].into(),
            repositories: Default::default(),
        },
        trust: TrustParameters {
            policy: TRUST_POLICY.to_owned(),
            logins: Vec::new(),
            codeowners: false,
        },
        capacities: BTreeMap::new(),
    }
}

fn local_observations(input: &Value) -> Observations {
    // Explicit projection for the experiment. The planner accepts only
    // owner/repository#number, so the file's immutable IDs need aliases.
    let aliases = BTreeMap::from([
        ("lc-1", "o/a#1"),
        ("lc-2", "o/a#2"),
        ("lc-3", "o/a#3"),
        ("lc-4", "o/a#4"),
        ("ln-1", "o/b#1"),
        ("ln-2", "o/b#2"),
    ]);
    let actor = Actor {
        login: input["actor"]
            .as_str()
            .expect("fixture custodian")
            .to_owned(),
        actor_type: "User".to_owned(),
    };
    let mut observations = Observations::default();
    let mut home_issues = Vec::new();
    for issue in input["issues"].as_array().expect("issue records") {
        let id = aliases[issue["uid"].as_str().expect("native identity")];
        let address = IssueRef::parse(id).expect("projected identity");
        let (state, state_reason) = match issue["state"].as_str().expect("native state") {
            "queued" => (IssueState::Open, None),
            "accepted" => (IssueState::Closed, Some("completed".to_owned())),
            state => panic!("unsupported fixture state {state}"),
        };
        if state == IssueState::Open && issue["project"] == input["home"] {
            home_issues.push(address.clone());
        }
        let needs: Vec<_> = issue["needs"]
            .as_array()
            .expect("native dependencies")
            .iter()
            .map(|uid| aliases[uid.as_str().expect("dependency identity")])
            .collect();
        let text = format!(
            "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: task\n.type: task\n.blocked_by: [{}]\n.size_hours: 1\n```\n",
            needs.join(", "),
        );
        let body = Body {
            text,
            editors: vec![Some(actor.clone())],
        };
        observations
            .bodies
            .insert(address.clone(), Observed::Value(body));
        let item = Issue {
            address: address.clone(),
            pull_request: false,
            state,
            state_reason,
            author: Some(actor.clone()),
            author_association: Some("OWNER".to_owned()),
        };
        assert!(
            observations
                .issues
                .insert(address, Observed::Value(item))
                .is_none()
        );
    }
    home_issues.sort();
    observations.home_open_issues = Some(Observed::Value(home_issues));
    observations.home_open_pull_requests = input.get("review_links").map(|links| {
        assert!(links.as_array().is_some_and(Vec::is_empty));
        Observed::Value(Vec::new())
    });
    observations
}

#[test]
fn file_source_and_github_produce_the_same_precedence_and_rank() {
    let parameters = parameters();
    let github = Fake::new(&serde_json::from_str(GITHUB).expect("GitHub fixture"));
    let github_forge = github.forge("o/a");
    let baseline = plan(&parameters, &github_forge).expect("GitHub observations");
    let Outcome::Planned {
        graph: baseline, ..
    } = baseline
    else {
        panic!("GitHub fixture must plan: {baseline:?}");
    };

    assert!(
        github
            .calls()
            .iter()
            .any(|args| args.iter().any(|arg| { arg == "repos/o/b/issues/1" })),
        "the GitHub adapter resolved the dependency in the second namespace"
    );
    let file = serde_json::from_str(LOCAL).expect("local fixture");
    let observations = local_observations(&file);
    let actual = plan(&parameters, &RecordedForge::new(&observations)).expect("local observations");
    let Outcome::Planned { graph: actual, .. } = actual else {
        panic!("file fixture must plan: {actual:?}");
    };
    assert!(actual.nodes.keys().eq(baseline.nodes.keys()));
    assert_eq!(actual.edges, baseline.edges);
    assert_eq!(actual.satisfied, baseline.satisfied);
    assert_eq!(actual.ready, baseline.ready);
    assert_eq!(rank(&actual), rank(&baseline));
}
