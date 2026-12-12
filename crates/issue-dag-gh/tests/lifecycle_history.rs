use issue_dag_core::Repo;
use issue_dag_gh::parse_lifecycle_pull_page;
use serde_json::{Value, json};

fn page() -> Value {
    json!({"data":{"repository":{"nameWithOwner":"team/tool","pullRequests":{
        "pageInfo":{"hasNextPage":false,"endCursor":null},
        "nodes":[{"number":16,"state":"MERGED","mergedAt":"2026-11-09T03:00:00Z",
            "isDraft":false,"author":{"login":"maintainer","__typename":"User"},
            "headRepository":{"nameWithOwner":"team/tool"},
            "headRefName":"task/15-work","headRefOid":"a".repeat(40),
            "closingIssuesReferences":{"totalCount":0,"nodes":[]}
        }]
    }}}})
}

#[test]
fn history_reports_absent_closing_relationship_and_preserves_foreign_issue_identity() {
    let repo = Repo::parse("team/tool").unwrap();
    let mut data = page();
    let parsed = parse_lifecycle_pull_page(&repo, &data).unwrap();
    assert_eq!(parsed.pulls[0].pull.number, 16);
    assert_eq!(parsed.pulls[0].pull.closes, []);
    assert_eq!(parsed.pulls[0].pull.cross_repository, Some(false));
    let row = &mut data["data"]["repository"]["pullRequests"]["nodes"][0];
    row["closingIssuesReferences"] = json!({"totalCount":1,"nodes":[
        {"number":35,"repository":{"nameWithOwner":"other/spec"}}]});
    row["headRepository"] = Value::Null;
    let parsed = parse_lifecycle_pull_page(&repo, &data).unwrap();
    assert_eq!(parsed.pulls[0].pull.closes[0].to_string(), "other/spec#35");
    assert_eq!(parsed.pulls[0].pull.cross_repository, None);
}

#[test]
fn incomplete_refs_and_wrong_repository_fail_instead_of_becoming_missing_links() {
    let repo = Repo::parse("team/tool").unwrap();
    let mut data = page();
    data["data"]["repository"]["pullRequests"]["nodes"][0]["closingIssuesReferences"]["totalCount"] =
        json!(1);
    assert!(parse_lifecycle_pull_page(&repo, &data).is_err());
    assert!(parse_lifecycle_pull_page(&Repo::parse("team/other").unwrap(), &page()).is_err());
}

#[test]
fn issue_history_preserves_the_commit_that_closed_the_current_issue() {
    let repo = Repo::parse("team/tool").unwrap();
    let data = json!({"data":{"repository":{"nameWithOwner":"team/tool","defaultBranchRef":{"name":"main","target":{"oid":"a".repeat(40)}},"issues":{
    "pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[
        {"number":33,"closedAt":"2026-11-10T12:00:00Z","closedByPullRequestsReferences":{"totalCount":1,"nodes":[{"number":5,"state":"MERGED","mergedAt":"2026-11-10T12:00:00Z","isDraft":false,"repository":{"nameWithOwner":"team/spec"},"headRepository":{"nameWithOwner":"team/spec"},"headRefName":"task/33","headRefOid":"c".repeat(40),"author":{"login":"maintainer","__typename":"User"}}]},"timelineItems":{"nodes":[
            {"__typename":"ClosedEvent","createdAt":"2026-11-10T12:00:01Z","closer":{"__typename":"Commit","oid":"b".repeat(40)},"actor":{"login":"maintainer","__typename":"User"}}
        ]}}]}}}});
    let parsed = issue_dag_gh::parse_lifecycle_issue_page(&repo, &data).unwrap();
    assert_eq!(parsed.issues[0].id.to_string(), "team/tool#33");
    let closer = &parsed.issues[0].linked_pulls[0];
    assert_eq!(closer.pull.repository.to_string(), "team/spec");
    assert_eq!(closer.pull.closes[0], parsed.issues[0].id);
    assert_eq!(
        parsed.issues[0].commit_closer.as_deref(),
        Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
    );
    let mut stale = data;
    stale["data"]["repository"]["issues"]["nodes"][0]["timelineItems"]["nodes"][0]["__typename"] =
        json!("ReopenedEvent");
    assert!(issue_dag_gh::parse_lifecycle_issue_page(&repo, &stale).is_err());
}
