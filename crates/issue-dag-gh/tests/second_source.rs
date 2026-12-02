//! Test-only experiment for RFC 0003. The two inputs are independent fixtures.
#![cfg(unix)]

mod fake;

use std::collections::{BTreeMap, BTreeSet};

use fake::Fake;
use issue_dag_bundle::{Evaluator, Replay, dump, evaluate, replay};
use issue_dag_core::{
    Actor, Body, Bundle, Issue, IssueRef, IssueState, Observations, Observed, Outcome, Parameters,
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
            repositories: BTreeSet::new(),
        },
        trust: TrustParameters {
            policy: TRUST_POLICY.to_owned(),
            logins: Vec::new(),
            codeowners: false,
        },
        capacities: BTreeMap::new(),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum FixtureRefusal {
    AmbiguousIssueAuthority,
    UnverifiedReviewLink,
}

fn local_observations(input: &Value) -> Result<Observations, FixtureRefusal> {
    let authorities = input["issue_authorities"]
        .as_array()
        .expect("issue authority");
    if authorities.len() != 1 {
        return Err(FixtureRefusal::AmbiguousIssueAuthority);
    }
    let review_links = input
        .get("review_links")
        .map(|links| links.as_array().expect("review links"));
    if review_links.is_some_and(|links| !links.is_empty()) {
        return Err(FixtureRefusal::UnverifiedReviewLink);
    }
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
        let native_id = issue["uid"].as_str().expect("native identity");
        let id = aliases[native_id];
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
        let history = if issue["history"] == "unavailable" {
            Observed::Unavailable(format!("history unavailable for {native_id}"))
        } else {
            Observed::Value(body)
        };
        observations.bodies.insert(address.clone(), history);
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
    observations.home_open_pull_requests = review_links.map(|_| Observed::Value(Vec::new()));
    Ok(observations)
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
        github.calls().iter().any(|args| {
            args.iter()
                .any(|arg| arg.starts_with("query=query TaskaliskIssueMetadata("))
                && args.iter().any(|arg| {
                    let index = arg
                        .strip_prefix("name")
                        .and_then(|rest| rest.strip_suffix("=b"));
                    index.is_some_and(|index| args.contains(&format!("number{index}=1")))
                })
        }),
        "the cross-repository issue was included in a metadata batch"
    );
    let remote = IssueRef::parse("o/b#1").expect("remote issue");
    assert!(
        matches!(
            github_forge.observations().issues.get(&remote),
            Some(Observed::Value(issue)) if issue.address == remote
        ),
        "the GitHub adapter resolved the dependency in the second namespace"
    );
    let file = serde_json::from_str(LOCAL).expect("local fixture");
    let observations = local_observations(&file).expect("configured fixture source");
    let actual = plan(&parameters, &RecordedForge::new(&observations)).expect("local observations");
    let Outcome::Planned { graph: actual, .. } = actual else {
        panic!("file fixture must plan: {actual:?}");
    };
    assert!(actual.nodes.keys().eq(baseline.nodes.keys()));
    assert_eq!(actual.edges, baseline.edges);
    assert_eq!(actual.satisfied, baseline.satisfied);
    assert_eq!(actual.ready, baseline.ready);
    let actual_rank = rank(&actual).expect("acyclic plan");
    assert_eq!(Some(&actual_rank), rank(&baseline).as_ref());
    let ranked: Vec<_> = actual_rank.ready.iter().map(ToString::to_string).collect();
    assert_eq!(ranked, ["o/a#1", "o/b#1", "o/a#3"]);
    let native_ones: Vec<_> = file["issues"]
        .as_array()
        .expect("native issues")
        .iter()
        .filter(|issue| issue["display"] == "1")
        .map(|issue| issue["project"].as_str().expect("namespace"))
        .collect();
    assert_eq!(native_ones, ["client", "inventory"]);
}

#[test]
fn both_sources_report_the_same_cycle() {
    let parameters = parameters();
    let mut github_input: Value = serde_json::from_str(GITHUB).expect("GitHub fixture");
    let body = github_input["issues"]["o/a#1"]["body"]
        .as_str()
        .expect("GitHub issue body")
        .replace("[o/b#2]", "[o/b#2, o/a#4]");
    github_input["issues"]["o/a#1"]["body"] = Value::String(body);
    let github = Fake::new(&github_input);
    let github_outcome = plan(&parameters, &github.forge("o/a")).expect("GitHub cycle");

    let mut file: Value = serde_json::from_str(LOCAL).expect("local fixture");
    file["issues"][0]["needs"] = serde_json::json!(["ln-2", "lc-4"]);
    let observations = local_observations(&file).expect("configured fixture source");
    let actual = plan(&parameters, &RecordedForge::new(&observations)).expect("local cycle");

    let Outcome::Invalid {
        findings: baseline,
        graph: None,
        ..
    } = github_outcome
    else {
        panic!("GitHub must refuse the cycle: {github_outcome:?}");
    };
    let Outcome::Invalid {
        findings,
        graph: None,
        ..
    } = actual
    else {
        panic!("file must refuse the cycle: {actual:?}");
    };
    assert!(
        findings
            .iter()
            .any(|finding| finding.code().as_str() == "profile.G4")
    );
    assert_eq!(findings, baseline);
}

#[test]
fn a_required_history_observation_can_be_unavailable_in_both_sources() {
    let parameters = parameters();
    let mut github_input: Value = serde_json::from_str(GITHUB).expect("GitHub fixture");
    github_input["fail_graphql_for"] = serde_json::json!(["o/a#1"]);
    let github = Fake::new(&github_input);
    let baseline = plan(&parameters, &github.forge("o/a")).expect("GitHub observations");
    assert!(matches!(baseline, Outcome::Incomplete { cause: None, .. }));

    let mut file: Value = serde_json::from_str(LOCAL).expect("local fixture");
    file["issues"][0]["history"] = serde_json::json!("unavailable");
    let observations = local_observations(&file).expect("configured fixture source");
    let actual = plan(&parameters, &RecordedForge::new(&observations)).expect("local observations");
    assert_eq!(
        actual,
        Outcome::Incomplete {
            unavailable: "history unavailable for lc-1".to_owned(),
            cause: None,
        },
    );
}

#[test]
fn a_missing_review_observation_is_not_an_observed_empty_list() {
    let mut file: Value = serde_json::from_str(LOCAL).expect("local fixture");
    file.as_object_mut()
        .expect("fixture object")
        .remove("review_links");
    let observations = local_observations(&file).expect("configured fixture source");
    let result = plan(&parameters(), &RecordedForge::new(&observations));
    let missing = result.expect_err("the current profile needs observed reviews");
    assert_eq!(missing.path, ["home_open_pull_requests"]);
}

#[test]
fn a_duplicate_authority_or_unverified_review_link_is_refused_before_planning() {
    let mut file: Value = serde_json::from_str(LOCAL).expect("local fixture");
    file["issue_authorities"] = serde_json::json!(["local-file", "other-issues"]);
    assert_eq!(
        local_observations(&file),
        Err(FixtureRefusal::AmbiguousIssueAuthority)
    );

    let mut file: Value = serde_json::from_str(LOCAL).expect("local fixture");
    file["review_links"] = serde_json::json!([{"issue": "lc-1", "review": "github/o/a#77"}]);
    assert_eq!(
        local_observations(&file),
        Err(FixtureRefusal::UnverifiedReviewLink)
    );
}

#[test]
fn the_projected_file_plan_replays_offline() {
    let file = serde_json::from_str(LOCAL).expect("local fixture");
    let bundle = Bundle {
        parameters: parameters(),
        observations: local_observations(&file).expect("configured fixture source"),
    };
    let evaluator = Evaluator {
        name: "taskalisk".to_owned(),
        version: "second-source-probe".to_owned(),
    };
    let record = evaluate(&dump(&bundle), &evaluator).expect("retained file observations");
    let Replay::Reproduced { result, .. } =
        replay(&record.to_json(), &evaluator).expect("replay from the saved record")
    else {
        panic!("the file result must reproduce offline");
    };
    let result: Value = serde_json::from_str(&result).expect("reproduced JSON plan");
    assert_eq!(&result, record.result());
}
