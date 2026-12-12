//! `taskalisk review-audit OWNER/REPO` inventories the review findings of
//! closed pull requests and the evidence that adjudicated each one
//! (flyingrobots/taskalisk#316).
//!
//! These tests replay recorded GitHub observations with
//! `--observations FILE`: the same GraphQL pages the live read fetches, built
//! here as synthetic data. A `gh` on `PATH` logs every call and fails, so a
//! replay must leave its log empty: the audit makes no forge write, and in
//! replay no forge call at all.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

mod fixture_executable;

static NEXT: AtomicUsize = AtomicUsize::new(0);

const REPO: &str = "o/r";
const HEAD: &str = "1111111111111111111111111111111111111111";
const EARLIER: &str = "2222222222222222222222222222222222222222";
const FIX: &str = "3333333333333333333333333333333333333333";
const MERGED_AT: &str = "2026-11-01T12:00:00Z";
const BEFORE: &str = "2026-11-01T11:00:00Z";
const AFTER: &str = "2026-11-01T12:05:00Z";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn user(login: &str) -> Value {
    json!({"login": login, "__typename": "User"})
}

fn bot(login: &str) -> Value {
    json!({"login": login, "__typename": "Bot"})
}

fn connection(nodes: &[Value], more: bool) -> Value {
    json!({"pageInfo": {"hasNextPage": more, "endCursor": if more { json!("next") } else { Value::Null }}, "nodes": nodes})
}

fn review(id: &str, author: &Value, state: &str, at: &str, commit: &str) -> Value {
    json!({
        "id": id, "author": author, "state": state, "body": "Please change this.",
        "submittedAt": at, "commit": {"oid": commit},
        "url": format!("https://github.com/o/r/pull/5#pullrequestreview-{id}"),
    })
}

fn thread_comment(id: &str, author: &Value, at: &str, commit: &str, body: &str) -> Value {
    json!({
        "id": id, "author": author, "body": body, "createdAt": at,
        "lastEditedAt": null, "isMinimized": false,
        "originalCommit": {"oid": commit},
        "url": format!("https://github.com/o/r/pull/5#discussion_{id}"),
    })
}

fn thread(id: &str, resolved: bool, comments: &[Value]) -> Value {
    json!({
        "id": id, "isResolved": resolved, "isOutdated": false,
        "resolvedBy": if resolved { user("owner") } else { Value::Null },
        "comments": connection(comments, false),
    })
}

fn comment(author: &Value, at: &str, body: &str) -> Value {
    json!({
        "id": format!("IC_{at}"), "author": author, "body": body, "createdAt": at,
        "lastEditedAt": null, "isMinimized": false,
    })
}

/// A `taskalisk.finding_disposition` 1.0.0 comment body.
fn disposition(pull: u64, finding: &str, kind: &str, evidence: &str) -> String {
    let object = json!({
        "_schema": {"id": "taskalisk.finding_disposition", "version": "1.0.0"},
        "pull_request": format!("{REPO}#{pull}"),
        "finding": finding,
        "disposition": kind,
        "evidence": evidence,
    });
    format!("<!-- taskalisk.finding_disposition -->\n```json\n{object}\n```\n\nAdjudicated.")
}

/// A `taskalisk.review_receipt` 1.1.0 comment body.
fn receipt(pull: u64, head: &str, open_findings: u64) -> String {
    let object = json!({
        "_schema": {"id": "taskalisk.review_receipt", "version": "1.1.0"},
        "pull_request": format!("{REPO}#{pull}"),
        "head": head, "decision": "READY", "scope": "full", "open_findings": open_findings,
    });
    format!("<!-- taskalisk.review_receipt -->\n```json\n{object}\n```\n")
}

/// A merged pull request with no review activity yet.
fn merged(number: u64) -> Value {
    json!({
        "number": number, "state": "MERGED", "mergedAt": MERGED_AT, "closedAt": MERGED_AT,
        "headRefOid": HEAD, "author": user("dev"),
        "reviews": connection(&[], false),
        "reviewThreads": connection(&[], false),
        "comments": connection(&[], false),
    })
}

/// A pull request closed without a merge.
fn unmerged(number: u64) -> Value {
    with(merged(number), |pull| {
        pull["state"] = json!("CLOSED");
        pull["mergedAt"] = Value::Null;
    })
}

fn with(mut value: Value, change: impl FnOnce(&mut Value)) -> Value {
    change(&mut value);
    value
}

fn page(pulls: &[Value], more: bool) -> Value {
    json!({"data": {"repository": {"pullRequests": connection(pulls, more)}}})
}

/// The recorded observations: the pages in order, and each collaborator's
/// permission (`owner` maintains, `stranger` only reads).
fn observations(pages: &[Value]) -> Value {
    json!({
        "pages": pages,
        "collaborators": {"owner": "admin", "maintainer": "write", "stranger": "read"},
    })
}

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(observed: &Value) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-review-audit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("bin")).expect("a temporary directory");
        let dir = dir.canonicalize().expect("a canonical directory");
        fixture_executable::write(
            &dir.join("bin/gh"),
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexit 1\n",
                dir.join("gh.log").display()
            ),
            0o755,
        );
        fs::write(dir.join("observed.json"), observed.to_string()).expect("the observations");
        Self { dir }
    }

    fn run(&self, args: &[&str]) -> Run {
        let mut path = self.dir.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let output = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
            .arg("review-audit")
            .args(args)
            .current_dir(&self.dir)
            .env("PATH", path)
            .env("XDG_STATE_HOME", self.dir.join("state"))
            .stdin(Stdio::null())
            .output()
            .expect("the binary runs");
        Run(output)
    }

    fn audit(&self, extra: &[&str]) -> Run {
        let mut args = vec![REPO, "--observations", "observed.json"];
        args.extend_from_slice(extra);
        let run = self.run(&args);
        assert_eq!(run.status(), 0, "{}", run.explain());
        assert_eq!(self.gh_calls(), "", "a replay makes no forge call");
        assert_valid(&run.stdout());
        run
    }

    fn gh_calls(&self) -> String {
        fs::read_to_string(self.dir.join("gh.log")).unwrap_or_default()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct Run(Output);

impl Run {
    fn status(&self) -> i32 {
        self.0.status.code().expect("an exit status")
    }

    fn stdout(&self) -> Vec<Value> {
        lines(&self.0.stdout)
    }

    fn stderr(&self) -> Vec<Value> {
        lines(&self.0.stderr)
    }

    fn of(&self, id: &str) -> Vec<Value> {
        self.stdout()
            .into_iter()
            .filter(|line| line["_schema"]["id"] == id)
            .collect()
    }

    fn findings(&self) -> Vec<Value> {
        self.of("taskalisk.review_finding")
    }

    fn finding(&self, id: &str) -> Value {
        self.findings()
            .into_iter()
            .find(|line| line["finding"] == id)
            .unwrap_or_else(|| panic!("no finding {id}: {}", self.explain()))
    }

    fn pull(&self, number: u64) -> Value {
        self.of("taskalisk.review_audit_pull_request")
            .into_iter()
            .find(|line| line["pull_request"] == format!("{REPO}#{number}"))
            .unwrap_or_else(|| panic!("no pull request {number}: {}", self.explain()))
    }

    fn summary(&self) -> Value {
        let summaries = self.of("taskalisk.review_audit");
        assert_eq!(summaries.len(), 1, "{}", self.explain());
        summaries.into_iter().next().expect("one summary")
    }

    fn explain(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.0.status.code(),
            String::from_utf8_lossy(&self.0.stdout),
            String::from_utf8_lossy(&self.0.stderr)
        )
    }
}

fn lines(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .expect("UTF-8")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
}

/// Every line validates against the exact schema it names, by the vendored
/// writer's checker (`tests/validate_lines.py`).
fn assert_valid(lines: &[Value]) {
    let mut child = Command::new("python3")
        .current_dir(root().join("tests"))
        .arg("validate_lines.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 runs");
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    std::io::Write::write_all(child.stdin.as_mut().expect("stdin"), text.as_bytes())
        .expect("the lines are written");
    let out = child.wait_with_output().expect("the validator ends");
    assert!(
        out.status.success(),
        "lines do not validate:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// PR #161's shape: the review asking for changes arrived after the merge.
/// The finding is post-merge, not blocking at merge, and unadjudicated.
#[test]
fn a_review_after_the_merge_is_a_post_merge_finding() {
    let pull = with(merged(161), |pull| {
        pull["reviews"] = connection(
            &[review(
                "PRR_late",
                &bot("coderabbitai"),
                "CHANGES_REQUESTED",
                AFTER,
                HEAD,
            )],
            false,
        );
    });
    let fixture = Fixture::new(&observations(&[page(&[pull], false)]));
    let run = fixture.audit(&[]);
    let finding = run.finding("PRR_late");
    assert_eq!(finding["pull_request"], "o/r#161");
    assert_eq!(finding["outcome"], "merged");
    assert_eq!(finding["merged_at"], MERGED_AT);
    assert_eq!(finding["closed_at"], MERGED_AT);
    assert_eq!(finding["kind"], "review");
    assert_eq!(finding["review_state"], "CHANGES_REQUESTED");
    assert_eq!(finding["author"], "coderabbitai[bot]");
    assert_eq!(finding["reviewed_sha"], HEAD);
    assert_eq!(finding["observed_at"], AFTER);
    assert_eq!(finding["timing"], "post_merge");
    assert_eq!(finding["blocking"], false);
    assert_eq!(finding["adjudication"], "unadjudicated");
    assert_eq!(finding["disposition"], Value::Null);
    let summary = run.summary();
    assert_eq!(summary["complete"], true);
    assert_eq!(summary["forge_writes"], 0);
    assert_eq!(summary["findings"]["post_merge"], 1);
    assert_eq!(summary["findings"]["unadjudicated"], 1);
}

/// An unresolved thread and a standing change request already visible at
/// the merge are blocking pre-merge findings; an ordinary COMMENTED review
/// is captured as well, with the SHA it reviewed.
#[test]
fn findings_visible_at_the_merge_are_pre_merge_and_blocking() {
    let pull = with(merged(5), |pull| {
        pull["reviews"] = connection(
            &[
                review(
                    "PRR_ask",
                    &user("owner"),
                    "CHANGES_REQUESTED",
                    BEFORE,
                    EARLIER,
                ),
                review("PRR_note", &user("stranger"), "COMMENTED", BEFORE, EARLIER),
                review("PRR_ok", &user("owner"), "APPROVED", BEFORE, HEAD),
            ],
            false,
        );
        pull["reviewThreads"] = connection(
            &[thread(
                "PRRT_open",
                false,
                &[thread_comment(
                    "C1",
                    &bot("coderabbitai"),
                    BEFORE,
                    EARLIER,
                    "Bug here.",
                )],
            )],
            false,
        );
    });
    let fixture = Fixture::new(&observations(&[page(&[pull], false)]));
    let run = fixture.audit(&[]);
    let ask = run.finding("PRR_ask");
    assert_eq!(
        (&ask["timing"], &ask["blocking"], &ask["resolution"]),
        (&json!("pre_merge"), &json!(true), &json!("standing"))
    );
    assert_eq!(ask["reviewed_sha"], EARLIER);
    let note = run.finding("PRR_note");
    assert_eq!(note["review_state"], "COMMENTED");
    assert_eq!(note["blocking"], false);
    assert_eq!(note["timing"], "pre_merge");
    let open = run.finding("PRRT_open");
    assert_eq!(open["kind"], "thread");
    assert_eq!(open["resolution"], "unresolved");
    assert_eq!(open["reviewed_sha"], EARLIER);
    assert_eq!(open["blocking"], true);
    assert_eq!(open["adjudication"], "unadjudicated");
    assert!(
        run.findings().iter().all(|f| f["finding"] != "PRR_ok"),
        "an approval is no finding"
    );
    assert_eq!(run.summary()["findings"]["blocking_pre_merge"], 2);
}

/// A pull request closed without a merge: its findings are `unmerged`, and
/// it has no merge time.
#[test]
fn a_closed_unmerged_pull_request_reports_unmerged_findings() {
    let pull = with(unmerged(7), |pull| {
        pull["reviews"] = connection(
            &[review(
                "PRR_x",
                &user("owner"),
                "CHANGES_REQUESTED",
                BEFORE,
                HEAD,
            )],
            false,
        );
    });
    let fixture = Fixture::new(&observations(&[page(&[pull], false)]));
    let run = fixture.audit(&[]);
    let finding = run.finding("PRR_x");
    assert_eq!(finding["outcome"], "closed_unmerged");
    assert_eq!(finding["merged_at"], Value::Null);
    assert_eq!(finding["timing"], "unmerged");
    assert_eq!(finding["blocking"], false);
    assert_eq!(run.pull(7)["outcome"], "closed_unmerged");
    assert_eq!(run.summary()["pull_requests"]["closed_unmerged"], 1);
}

/// Resolving a thread is not evidence that it was fixed: without a
/// disposition it stays unadjudicated.
#[test]
fn a_resolved_thread_without_fix_evidence_is_unadjudicated() {
    let pull = with(merged(8), |pull| {
        pull["reviewThreads"] = connection(
            &[thread(
                "PRRT_done",
                true,
                &[thread_comment(
                    "C2",
                    &bot("coderabbitai"),
                    BEFORE,
                    HEAD,
                    "Nit.",
                )],
            )],
            false,
        );
    });
    let fixture = Fixture::new(&observations(&[page(&[pull], false)]));
    let run = fixture.audit(&[]);
    let finding = run.finding("PRRT_done");
    assert_eq!(finding["resolution"], "resolved");
    assert_eq!(finding["resolved_by"], "owner");
    assert_eq!(finding["blocking"], false);
    assert_eq!(finding["adjudication"], "unadjudicated");
    assert_eq!(finding["disposition"], Value::Null);
}

/// A trusted maintainer's disposition adjudicates a finding: superseded
/// with evidence, or fixed by a commit, posted as a thread reply or as a
/// pull request comment.
#[test]
fn a_superseded_or_fixed_finding_with_evidence_is_adjudicated() {
    let pull = with(merged(9), |pull| {
        pull["reviewThreads"] = connection(
            &[
                thread(
                    "PRRT_old",
                    true,
                    &[
                        thread_comment("C3", &bot("coderabbitai"), BEFORE, EARLIER, "Rename."),
                        thread_comment(
                            "C4",
                            &user("maintainer"),
                            BEFORE,
                            EARLIER,
                            &disposition(9, "PRRT_old", "superseded", "flyingrobots/taskalisk#200"),
                        ),
                    ],
                ),
                thread(
                    "PRRT_bug",
                    true,
                    &[thread_comment(
                        "C5",
                        &bot("coderabbitai"),
                        BEFORE,
                        EARLIER,
                        "Bug.",
                    )],
                ),
            ],
            false,
        );
        pull["comments"] = connection(
            &[comment(
                &user("owner"),
                BEFORE,
                &disposition(9, "PRRT_bug", "fixed", FIX),
            )],
            false,
        );
    });
    let fixture = Fixture::new(&observations(&[page(&[pull], false)]));
    let run = fixture.audit(&[]);
    let old = run.finding("PRRT_old");
    assert_eq!(old["adjudication"], "adjudicated");
    assert_eq!(old["disposition"]["kind"], "superseded");
    assert_eq!(old["disposition"]["evidence"], "flyingrobots/taskalisk#200");
    assert_eq!(old["disposition"]["author"], "maintainer");
    let bug = run.finding("PRRT_bug");
    assert_eq!(bug["adjudication"], "adjudicated");
    assert_eq!(bug["disposition"]["kind"], "fixed");
    assert_eq!(bug["disposition"]["evidence"], FIX);
    assert_eq!(run.summary()["findings"]["adjudicated"], 2);
}

/// An exception counts only when an authorized person declares it: a
/// collaborator with write permission, or a login named with `--trust`. A
/// reader's declaration is counted and changes nothing.
#[test]
fn only_an_authorized_exception_adjudicates() {
    let pull = with(merged(10), |pull| {
        pull["reviews"] = connection(
            &[
                review(
                    "PRR_a",
                    &bot("coderabbitai"),
                    "CHANGES_REQUESTED",
                    BEFORE,
                    HEAD,
                ),
                review(
                    "PRR_b",
                    &bot("coderabbitai"),
                    "CHANGES_REQUESTED",
                    BEFORE,
                    HEAD,
                ),
            ],
            false,
        );
        pull["comments"] = connection(
            &[
                comment(
                    &user("owner"),
                    AFTER,
                    &disposition(10, "PRR_a", "exception", "accepted risk, see #263"),
                ),
                comment(
                    &user("stranger"),
                    AFTER,
                    &disposition(10, "PRR_b", "exception", "I say so"),
                ),
            ],
            false,
        );
    });
    let fixture = Fixture::new(&observations(&[page(&[pull], false)]));
    let run = fixture.audit(&[]);
    let a = run.finding("PRR_a");
    assert_eq!(a["adjudication"], "adjudicated");
    assert_eq!(a["disposition"]["kind"], "exception");
    assert_eq!(a["disposition"]["author"], "owner");
    let b = run.finding("PRR_b");
    assert_eq!(b["adjudication"], "unadjudicated");
    assert_eq!(b["untrusted_dispositions"], 1);
    let trusted = fixture.audit(&["--trust", "stranger"]);
    assert_eq!(trusted.finding("PRR_b")["adjudication"], "adjudicated");
}

/// Evidence the audit could not read in full is an explicit `unknown`,
/// never a guess: a thread whose comments run past one page, and a
/// disposition from a trusted author that cannot be read.
#[test]
fn incomplete_or_unreadable_evidence_is_unknown() {
    let long = with(merged(11), |pull| {
        let mut open = thread(
            "PRRT_long",
            false,
            &[thread_comment(
                "C6",
                &bot("coderabbitai"),
                BEFORE,
                HEAD,
                "Many.",
            )],
        );
        open["comments"]["pageInfo"]["hasNextPage"] = json!(true);
        pull["reviewThreads"] = connection(&[open], false);
    });
    let unreadable = with(merged(12), |pull| {
        pull["reviews"] = connection(
            &[review(
                "PRR_c",
                &bot("coderabbitai"),
                "COMMENTED",
                BEFORE,
                HEAD,
            )],
            false,
        );
        pull["comments"] = connection(
            &[comment(
                &user("owner"),
                AFTER,
                &disposition(12, "PRR_c", "fixed", "not a commit"),
            )],
            false,
        );
    });
    let many = with(merged(13), |pull| {
        pull["comments"]["pageInfo"]["hasNextPage"] = json!(true);
    });
    let fixture = Fixture::new(&observations(&[page(&[long, unreadable, many], false)]));
    let run = fixture.audit(&[]);
    let long = run.finding("PRRT_long");
    assert_eq!(long["adjudication"], "unknown");
    assert_eq!(
        long["unknown_because"],
        json!(["thread_comments_incomplete"])
    );
    let c = run.finding("PRR_c");
    assert_eq!(c["adjudication"], "unknown");
    assert_eq!(c["unknown_because"], json!(["unreadable_disposition"]));
    assert_eq!(run.pull(11)["evidence_complete"], false);
    assert_eq!(run.pull(12)["unreadable_dispositions"], 1);
    let many = run.pull(13);
    assert_eq!(many["evidence_complete"], false);
    assert_eq!(many["incomplete"], json!(["comments"]));
    let summary = run.summary();
    assert_eq!(summary["complete"], false);
    assert_eq!(summary["pull_requests_complete"], true);
    assert_eq!(summary["findings"]["unknown"], 2);
    assert_eq!(
        summary["incomplete_pull_requests"],
        json!(["o/r#11", "o/r#13"])
    );
}

/// A list of pull requests that the recording, or `--limit`, ends before
/// its last page leaves the audit explicitly incomplete.
#[test]
fn incomplete_pull_request_pagination_is_reported() {
    let pages = vec![page(&[merged(1)], true), page(&[merged(2)], true)];
    let fixture = Fixture::new(&observations(&pages));
    let run = fixture.audit(&[]);
    let summary = run.summary();
    assert_eq!(summary["pull_requests"]["read"], 2);
    assert_eq!(summary["pull_requests_complete"], false);
    assert_eq!(summary["complete"], false);
    let limited = fixture.audit(&["--limit", "1"]);
    let summary = limited.summary();
    assert_eq!(summary["pull_requests"]["read"], 1);
    assert_eq!(summary["pull_request_limit"], 1);
    assert_eq!(summary["pull_requests_complete"], false);
}

/// The per-pull-request line carries the latest trusted review receipt
/// (`taskalisk.review_receipt`, flyingrobots/taskalisk#313), so a merge
/// whose own receipt declared open findings is visible.
#[test]
fn the_latest_trusted_receipt_and_its_open_findings_are_reported() {
    let pull = with(merged(14), |pull| {
        pull["comments"] = connection(
            &[
                comment(&user("stranger"), AFTER, &receipt(14, HEAD, 0)),
                comment(&user("maintainer"), BEFORE, &receipt(14, HEAD, 2)),
            ],
            false,
        );
    });
    let fixture = Fixture::new(&observations(&[page(&[pull, merged(15)], false)]));
    let run = fixture.audit(&[]);
    let line = run.pull(14);
    assert_eq!(line["head"], HEAD);
    assert_eq!(line["receipt"]["decision"], "READY");
    assert_eq!(line["receipt"]["open_findings"], 2);
    assert_eq!(line["receipt"]["reviewer"], "maintainer");
    assert_eq!(line["receipt"]["at_head"], true);
    assert_eq!(run.pull(15)["receipt"], Value::Null);
}

/// The live read asks GitHub only: with a `gh` that fails, the run reports
/// the failed read and every call it made is a GraphQL read.
#[test]
fn the_live_read_only_reads() {
    let fixture = Fixture::new(&json!({}));
    let run = fixture.run(&[REPO]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert!(
        run.stderr().iter().any(|line| line["event"] == "error"),
        "{}",
        run.explain()
    );
    let calls = fixture.gh_calls();
    assert_ne!(calls, "");
    assert!(
        calls.lines().all(|call| call.starts_with("api graphql")),
        "{calls}"
    );
}

/// Arguments that name no repository, or an observations file that is not
/// recorded pages, are refused.
#[test]
fn bad_arguments_and_bad_observations_are_refused() {
    let fixture = Fixture::new(&json!({"pages": "no"}));
    let run = fixture.run(&[]);
    assert_eq!(run.status(), 3, "{}", run.explain());
    let run = fixture.run(&[REPO, "--limit", "0"]);
    assert_eq!(run.status(), 3, "{}", run.explain());
    let run = fixture.run(&[REPO, "--observations", "observed.json"]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert_eq!(fixture.gh_calls(), "");
}

/// The skill's result lines for `review-audit OWNER/REPO`: for each closed
/// pull request a `taskalisk.review_audit_pull_request`, then its
/// `taskalisk.review_finding` lines, then one `taskalisk.review_audit`. Each
/// finding has its `reviewed_sha`, `timing` (`pre_merge`, `post_merge`,
/// `unmerged`), `resolution`, `blocking` and `adjudication`, which is
/// `adjudicated` only by a trusted, unedited `taskalisk.finding_disposition`
/// comment and `unknown` when evidence was not read in full;
/// `--observations FILE` replays recorded pages, and nothing is written to
/// GitHub (the fixture's `gh` logs every call and fails).
#[test]
fn skill_claim_review_audit_lines() {
    let fixture = Fixture::new(&observations(&[page(&claim_pulls(), false)]));
    let run = fixture.audit(&[]);
    let lines = run.stdout();
    let shape: Vec<(String, String)> = lines
        .iter()
        .filter(|l| {
            l["_schema"]["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("taskalisk."))
        })
        .map(|l| {
            (
                l["_schema"]["id"].as_str().expect("an id").to_owned(),
                l["finding"]
                    .as_str()
                    .or_else(|| l["pull_request"].as_str())
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect();
    let line = |id: &str, of: &str| (id.to_owned(), of.to_owned());
    assert_eq!(
        shape,
        [
            line("taskalisk.review_audit_pull_request", "o/r#5"),
            line("taskalisk.review_finding", "PRR_pre"),
            line("taskalisk.review_finding", "PRR_post"),
            line("taskalisk.review_finding", "PRR_edited"),
            line("taskalisk.review_finding", "PRR_stranger"),
            line("taskalisk.review_audit_pull_request", "o/r#7"),
            line("taskalisk.review_finding", "PRRT_long"),
            line("taskalisk.review_audit", ""),
        ],
        "{}",
        run.explain()
    );
    for finding in run.findings() {
        for field in [
            "reviewed_sha",
            "timing",
            "resolution",
            "blocking",
            "adjudication",
        ] {
            assert!(finding.get(field).is_some(), "no {field}: {finding}");
        }
    }
    let at = |id: &str| run.finding(id);
    assert_eq!(at("PRR_pre")["timing"], "pre_merge");
    assert_eq!(at("PRR_pre")["reviewed_sha"], EARLIER);
    assert_eq!(at("PRR_post")["timing"], "post_merge");
    assert_eq!(at("PRRT_long")["timing"], "unmerged");
    assert_eq!(at("PRR_post")["adjudication"], "adjudicated");
    assert_ne!(
        at("PRR_edited")["adjudication"],
        "adjudicated",
        "an edited disposition"
    );
    assert_ne!(
        at("PRR_stranger")["adjudication"],
        "adjudicated",
        "a reader's disposition"
    );
    assert_eq!(at("PRRT_long")["adjudication"], "unknown");
    assert_eq!(run.summary()["forge_writes"], 0);
    assert_eq!(fixture.gh_calls(), "", "a replay makes no forge call");
}

/// The closed pull requests of `skill_claim_review_audit_lines`: #5, merged,
/// with a pre-merge change request and three post-merge reviews whose
/// fixes are declared by a maintainer, by a maintainer in an edited
/// comment, and by a reader; and #7, closed unmerged, with a thread whose
/// comments were not read in full.
fn claim_pulls() -> [Value; 2] {
    let fixed = |id: &str, author: &Value, edited: bool| {
        let mut c = comment(author, AFTER, &disposition(5, id, "fixed", FIX));
        c["id"] = json!(format!("IC_{id}"));
        if edited {
            c["lastEditedAt"] = json!(AFTER);
        }
        c
    };
    let first = with(merged(5), |pull| {
        pull["reviews"] = connection(
            &[
                review(
                    "PRR_pre",
                    &user("owner"),
                    "CHANGES_REQUESTED",
                    BEFORE,
                    EARLIER,
                ),
                review("PRR_post", &bot("coderabbitai"), "COMMENTED", AFTER, HEAD),
                review("PRR_edited", &bot("coderabbitai"), "COMMENTED", AFTER, HEAD),
                review(
                    "PRR_stranger",
                    &bot("coderabbitai"),
                    "COMMENTED",
                    AFTER,
                    HEAD,
                ),
            ],
            false,
        );
        pull["comments"] = connection(
            &[
                fixed("PRR_post", &user("maintainer"), false),
                fixed("PRR_edited", &user("maintainer"), true),
                fixed("PRR_stranger", &user("stranger"), false),
            ],
            false,
        );
    });
    let second = with(unmerged(7), |pull| {
        let mut open = thread(
            "PRRT_long",
            false,
            &[thread_comment(
                "C9",
                &bot("coderabbitai"),
                BEFORE,
                HEAD,
                "Many.",
            )],
        );
        open["comments"]["pageInfo"]["hasNextPage"] = json!(true);
        pull["reviewThreads"] = connection(&[open], false);
    });
    [first, second]
}
