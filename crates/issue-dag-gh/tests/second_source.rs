//! Test-only experiment for RFC 0003. The two inputs are independent fixtures.
#![cfg(unix)]

mod fake;

use std::collections::BTreeMap;

use fake::Fake;
use issue_dag_core::{
    Observations, Outcome, Parameters, ReadScope, RecordedForge, Repo, TRUST_POLICY,
    TrustParameters, plan, rank,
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
    assert!(input["issues"].is_array());
    Observations::default()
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
