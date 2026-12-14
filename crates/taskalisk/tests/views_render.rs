//! `taskalisk views render` against the fake `gh` (`tests/fake_gh.py`,
//! found as `gh` on `PATH`) and a temporary git repository
//! (flyingrobots/taskalisk#277). The command compiles the live plan as
//! `plan` does and renders the generated comment of the named ROADMAP and of
//! each of its milestones, as `docs/views.md` specifies. It makes no GitHub
//! write.
//!
//! The golden comments are `tests/fixtures/render/views/comments/<n>.md`,
//! and the Mermaid block of each milestone with members is also
//! `<n>.mmd` there, which the CI Mermaid job parses with the pinned
//! mermaid-cli (`scripts/check_mermaid.py`). `TASKALISK_BLESS=1` rewrites
//! them.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

mod fixture_executable;
mod github_reads;
use github_reads::is_github_read;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A title with what a Markdown cell, a code span, an HTML comment and a
/// Mermaid label must each contain: quotes, brackets, backticks, markup, a
/// comment delimiter, a directive brace, pipes, a mention and a bare link.
const HOSTILE: &str =
    "Fix \"quoted\" [bracket] `tick` <b>x</b> --> <!-- end {init} |pipe| @user www.example.com";
/// The title of the untrusted member, which no output may show (C3).
const UNTRUSTED_TITLE: &str = "Stranger title must not appear";
/// The milestone title with a backtick and a pipe.
const MILESTONE_A: &str = "Milestone `A` | first";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn goldens() -> PathBuf {
    root().join("tests/fixtures/render/views/comments")
}

/// A task document of `id` waiting on `blocked_by`, with `extra` keys.
fn task(id: &str, blocked_by: &[&str], extra: &str) -> String {
    format!(
        "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: task\n.type: feature\n.blocked_by: [{}]\n{extra}```\n\n## Outcome\n\nText.\n",
        blocked_by.join(", ")
    )
}

/// A container document of `id` holding `children`.
fn container(id: &str, children: &[&str]) -> String {
    format!(
        "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: container\n.type: feature\n.children: [{}]\n```\n\n## Outcome\n\nText.\n",
        children.join(", ")
    )
}

fn issue(id: u64, body: &str) -> Value {
    json!({"id": id, "title": format!("Issue {id}"), "state": "open", "labels": [], "body": body,
           "author": "owner", "association": "OWNER"})
}

fn closed(id: u64, body: &str, reason: &str) -> Value {
    let mut it = issue(id, body);
    it["state"] = json!("closed");
    it["state_reason"] = json!(reason);
    it
}

fn pr(number: u64, draft: bool, closes: u64) -> Value {
    json!({
        "number": number, "isDraft": draft,
        "url": format!("https://github.com/o/r/pull/{number}"),
        "author": {"login": "owner"}, "isCrossRepository": false,
        "closingIssuesReferences": [{"number": closes, "repository": {"name": "r", "owner": {"login": "o"}}}],
    })
}

const MILESTONE_A_MEMBERS: [&str; 13] = [
    "o/r#11", "o/r#12", "o/r#13", "o/r#14", "o/r#15", "o/r#16", "o/r#17", "o/r#18", "o/r#19",
    "o/r#21", "o/r#22", "o/r#23", "o/r#24",
];

/// The backlog of `o/r`: the ROADMAP `o/r#1` holds three milestones.
///
/// Milestone `o/r#10` has a member for every board overlap in
/// `docs/views.md`:
///
/// - 11: closed as completed, with an open pull request: Done.
/// - 12: closed as not planned: Not planned.
/// - 13: `.status: blocked` and a pull request ready for review: In review.
/// - 14: a draft pull request: Active.
/// - 15: a draft and a ready pull request: In review, once.
/// - 16: `.status: active`: Active.
/// - 17: `.status: parked`, in the frontier and dispatchable: Parked.
/// - 18: `.status: blocked` with no open prerequisite, in the frontier and
///   not dispatchable: Blocked.
/// - 19: open and ready, with the hostile title: Ready.
/// - 21: waits on 19: Waiting.
/// - 22: `.status: parked`, waiting on 18: Parked.
/// - 23: written by an untrusted stranger: Blocked, title never shown.
/// - 24: waits on 50 (open) and 51 (closed), both outside the ROADMAP.
///
/// Milestone `o/r#20` holds 25 (no estimate) and 26, which waits on 19 of
/// the other milestone. Milestone `o/r#30` is empty.
fn backlog() -> Value {
    let parked = ".status: parked\n";
    let blocked = ".status: blocked\n";
    let size = |h: u32| format!(".size_hours: {h}\n");
    let mut hostile = issue(19, &task("o/r#19", &[], &size(3)));
    hostile["title"] = json!(HOSTILE);
    let mut stranger = issue(23, &task("o/r#23", &[], ""));
    stranger["author"] = json!("stranger");
    stranger["association"] = json!("NONE");
    stranger["title"] = json!(UNTRUSTED_TITLE);
    let mut a = issue(10, &container("o/r#10", &MILESTONE_A_MEMBERS));
    a["title"] = json!(MILESTONE_A);
    let mut roadmap = issue(1, &container("o/r#1", &["o/r#10", "o/r#20", "o/r#30"]));
    roadmap["title"] = json!("ROADMAP");
    json!({
        "home": "o/r",
        "blocked_by": {},
        "collaborators": {"o/r": ["owner"]},
        "prs": [pr(111, false, 11), pr(113, false, 13), pr(114, true, 14), pr(115, true, 15), pr(116, false, 15)],
        "issues": {
            "o/r#1": roadmap,
            "o/r#10": a,
            "o/r#11": closed(11, &task("o/r#11", &[], &size(2)), "completed"),
            "o/r#12": closed(12, &task("o/r#12", &[], ""), "not_planned"),
            "o/r#13": issue(13, &task("o/r#13", &[], &format!("{blocked}{}", size(4)))),
            "o/r#14": issue(14, &task("o/r#14", &[], "")),
            "o/r#15": issue(15, &task("o/r#15", &[], "")),
            "o/r#16": issue(16, &task("o/r#16", &[], &format!(".status: active\n{}", size(1)))),
            "o/r#17": issue(17, &task("o/r#17", &[], parked)),
            "o/r#18": issue(18, &task("o/r#18", &[], blocked)),
            "o/r#19": hostile,
            "o/r#21": issue(21, &task("o/r#21", &["o/r#19"], &size(2))),
            "o/r#22": issue(22, &task("o/r#22", &["o/r#18"], parked)),
            "o/r#23": stranger,
            "o/r#24": issue(24, &task("o/r#24", &["o/r#50", "o/r#51"], "")),
            "o/r#20": issue(20, &container("o/r#20", &["o/r#25", "o/r#26"])),
            "o/r#25": issue(25, &task("o/r#25", &[], "")),
            "o/r#26": issue(26, &task("o/r#26", &["o/r#19"], &size(5))),
            "o/r#30": issue(30, &container("o/r#30", &[])),
            "o/r#50": issue(50, &task("o/r#50", &[], "")),
            "o/r#51": closed(51, &task("o/r#51", &[], ""), "completed"),
        }
    })
}

/// `backlog` with `change` applied.
fn changed(change: impl FnOnce(&mut Value)) -> Value {
    let mut state = backlog();
    change(&mut state);
    state
}

/// A fake `gh` on `PATH`, its state and call log, and a git repository with
/// one commit.
struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(state: &Value) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-views-render-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).expect("a temporary directory");
        let dir = dir.canonicalize().expect("a canonical directory");
        let gh = dir.join("bin/gh");
        fixture_executable::write(
            &gh,
            format!(
                "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
                root().join("tests/fake_gh.py").display()
            ),
            0o755,
        );
        fs::write(dir.join("state.json"), state.to_string()).expect("the state");
        fs::write(dir.join("log"), "").expect("the log");
        let repo = dir.join("repo");
        fs::create_dir_all(&repo).expect("the repository");
        for args in [
            &["init", "-q", "-b", "main"][..],
            &[
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "base",
            ],
        ] {
            let status = Command::new("git")
                .args(args)
                .current_dir(&repo)
                .env("GIT_AUTHOR_NAME", "Fixture")
                .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
                .env("GIT_COMMITTER_NAME", "Fixture")
                .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
                .status()
                .expect("git runs");
            assert!(status.success(), "git {args:?}");
        }
        Self { dir }
    }

    /// `taskalisk views render --repo <repo>` with `args`.
    fn render(&self, args: &[&str]) -> Run {
        self.command(&["views", "render"], args)
    }

    /// `taskalisk <words> --repo <the fixture's repository>` with `args`.
    fn command(&self, words: &[&str], args: &[&str]) -> Run {
        let mut line: Vec<OsString> = words.iter().map(OsString::from).collect();
        line.push("--repo".into());
        line.push(self.dir.join("repo").into_os_string());
        line.extend(args.iter().map(OsString::from));
        self.invoke(&line, &[])
    }

    /// `taskalisk` with exactly `argv`, and `env` set.
    fn invoke(&self, argv: &[OsString], env: &[(&str, &str)]) -> Run {
        let cwd = self.dir.join("cwd");
        fs::create_dir_all(&cwd).expect("the working directory");
        let mut path = self.dir.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&cwd)
            .env("PATH", path)
            .env("FAKE_GH_STATE", self.dir.join("state.json"))
            .env("FAKE_GH_LOG", self.dir.join("log"))
            .env("XDG_STATE_HOME", self.dir.join("state"))
            .stdin(Stdio::null());
        for name in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ] {
            command.env_remove(name);
        }
        command.envs(env.iter().copied());
        let output = command.args(argv).output().expect("the binary runs");
        Run { output }
    }

    /// The repository's path, as an argument.
    fn repo(&self) -> OsString {
        self.dir.join("repo").into_os_string()
    }

    /// Fail unless every logged `gh` call is a read (the shared allow list).
    fn assert_only_github_reads(&self) {
        let log = fs::read_to_string(self.dir.join("log")).expect("the log");
        assert!(!log.is_empty(), "the run read GitHub");
        for call in log.lines() {
            let invocation: Vec<String> = serde_json::from_str(call).expect("a logged call");
            assert!(
                is_github_read(&invocation),
                "views render made a GitHub call outside the read allow list: {invocation:?}"
            );
        }
    }

    /// Every receipt line the runs of this fixture wrote, as text.
    fn receipts(&self) -> String {
        let mut out = String::new();
        let dir = self.dir.join("cwd/.parley/receipts");
        let mut stack = vec![dir];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    out.push_str(&fs::read_to_string(&path).unwrap_or_default());
                }
            }
        }
        out
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct Run {
    output: Output,
}

impl Run {
    fn status(&self) -> i32 {
        self.output.status.code().expect("an exit status")
    }

    fn stdout(&self) -> Vec<Value> {
        lines(&self.output.stdout)
    }

    fn stderr(&self) -> Vec<Value> {
        lines(&self.output.stderr)
    }

    fn text(&self) -> String {
        String::from_utf8(self.output.stdout.clone()).expect("UTF-8")
    }

    fn explain(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.output.status.code(),
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }

    /// The `taskalisk.view` result lines, in order.
    fn views(&self) -> Vec<Value> {
        self.stdout()
            .into_iter()
            .filter(|l| l["_schema"]["id"] == "taskalisk.view")
            .collect()
    }

    /// The view of `container`.
    fn view(&self, container: &str) -> Value {
        self.views()
            .into_iter()
            .find(|v| v["container"] == container)
            .unwrap_or_else(|| panic!("no view of {container}: {}", self.explain()))
    }

    /// The codes of the errors on stderr.
    fn error_codes(&self) -> Vec<String> {
        self.stderr()
            .iter()
            .filter(|l| l["event"] == "error")
            .map(|l| l["code"].as_str().unwrap_or_default().to_owned())
            .collect()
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

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

fn text(view: &Value) -> &str {
    view["text"].as_str().expect("the comment text")
}

/// The Mermaid source of a comment: the lines between its `mermaid` fence
/// and the fence that closes it.
fn mermaid(comment: &str) -> Option<String> {
    let (_, rest) = comment.split_once("```mermaid\n")?;
    let (source, _) = rest.split_once("\n```")?;
    Some(format!("{source}\n"))
}

/// Compares `actual` with the golden file `name`, or writes it under
/// `TASKALISK_BLESS=1`.
fn golden(name: &str, actual: &str) {
    let path = goldens().join(name);
    if std::env::var_os("TASKALISK_BLESS").is_some() {
        fs::create_dir_all(goldens()).expect("the golden directory");
        fs::write(&path, actual).expect("the golden file");
        return;
    }
    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}; run with TASKALISK_BLESS=1", path.display()));
    assert_eq!(
        actual,
        expected,
        "{} differs; rerun with TASKALISK_BLESS=1 if the change is intended",
        path.display()
    );
}

/// The file name of a container's golden comment.
fn stem(container: &str) -> String {
    container.replace(['/', '#'], "-")
}

/// Acceptance 1 (golden): the ROADMAP and its three milestones render as
/// the golden comments, in the ROADMAP's written order, and each milestone
/// with members carries a Mermaid block that is also a golden `.mmd`.
#[test]
fn the_roadmap_and_its_milestones_render_as_the_golden_comments() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_valid(&run.stdout());
    fixture.assert_only_github_reads();
    let views = run.views();
    let containers: Vec<&str> = views
        .iter()
        .map(|v| v["container"].as_str().expect("a container"))
        .collect();
    assert_eq!(containers, ["o/r#1", "o/r#10", "o/r#20", "o/r#30"]);
    let kinds: Vec<&str> = views
        .iter()
        .map(|v| v["kind"].as_str().expect("a kind"))
        .collect();
    assert_eq!(kinds, ["roadmap", "milestone", "milestone", "milestone"]);
    let mut diagrams = 0;
    for view in &views {
        let container = view["container"].as_str().expect("a container");
        golden(&format!("{}.md", stem(container)), text(view));
        if let Some(source) = mermaid(text(view)) {
            golden(&format!("{}.mmd", stem(container)), &source);
            diagrams += 1;
        }
    }
    assert_eq!(
        diagrams, 2,
        "milestones 10 and 20 draw a graph; 30 is empty"
    );
}

/// Every board overlap of `docs/views.md`, each member in one column, in
/// the order of the columns and then of `.children`.
#[test]
fn each_member_is_in_exactly_one_column_by_the_first_rule_that_applies() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let board: Vec<(String, String)> = run.view("o/r#10")["board"]
        .as_array()
        .expect("a board")
        .iter()
        .map(|m| {
            (
                m["id"].as_str().expect("an id").to_owned(),
                m["column"].as_str().expect("a column").to_owned(),
            )
        })
        .collect();
    let expected = [
        ("o/r#11", "done"),
        ("o/r#12", "not_planned"),
        ("o/r#13", "in_review"),
        ("o/r#15", "in_review"),
        ("o/r#14", "active"),
        ("o/r#16", "active"),
        ("o/r#17", "parked"),
        ("o/r#22", "parked"),
        ("o/r#18", "blocked"),
        ("o/r#23", "blocked"),
        ("o/r#19", "ready"),
        ("o/r#21", "waiting"),
        ("o/r#24", "waiting"),
    ];
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect();
    assert_eq!(board, expected);
}

/// The summary arithmetic: members = done + not planned + open, and open is
/// the sum of the six open columns; the estimate counts open members only,
/// and the ROADMAP's row of a milestone equals the milestone's own counts.
#[test]
fn the_counts_add_up_and_the_roadmap_rolls_up_each_milestone() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let a = run.view("o/r#10");
    let counts = &a["counts"];
    let n = |k: &str| {
        counts[k]
            .as_u64()
            .unwrap_or_else(|| panic!("{k}: {counts}"))
    };
    assert_eq!(
        (n("members"), n("done"), n("not_planned"), n("open")),
        (13, 1, 1, 11)
    );
    assert_eq!(
        n("open"),
        n("in_review") + n("active") + n("parked") + n("blocked") + n("ready") + n("waiting")
    );
    // Open members with an estimate: 13 (4), 16 (1), 19 (3), 21 (2); the
    // closed 11 (2) and the external prerequisites count for nothing.
    assert_eq!(
        a["estimate"],
        json!({"hours": 10, "open_without_estimate": 7})
    );
    let roadmap = run.view("o/r#1");
    let rows = roadmap["milestones"].as_array().expect("milestones");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["id"], "o/r#10");
    assert_eq!(rows[0]["counts"], a["counts"]);
    assert_eq!(rows[0]["estimate"], a["estimate"]);
    assert_eq!(rows[2]["counts"]["members"], 0, "the empty milestone");
    assert_eq!(roadmap["counts"]["members"], 15);
    assert_eq!(
        roadmap["estimate"],
        json!({"hours": 15, "open_without_estimate": 8})
    );
    assert_eq!(run.view("o/r#30")["counts"]["members"], 0);
}

/// The record is the comment's first line and exact; its `text` hash covers
/// every byte after that line, its digest is the one the line reports and
/// the footer shows its first 16 characters; no other line holds a comment
/// delimiter, and every link is built from owner, repository and number.
#[test]
fn the_record_is_exact_and_no_interpolated_text_carries_a_comment_delimiter() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    for view in run.views() {
        let comment = text(&view);
        let (record, rest) = comment.split_once('\n').expect("a record line");
        let digest = view["digest"].as_str().expect("a digest");
        assert_eq!(
            record,
            format!(
                "<!-- taskalisk:view v1 container={} kind={} renderer=1 profile={} digest={digest} text={} -->",
                view["container"].as_str().expect("container"),
                view["kind"].as_str().expect("kind"),
                view["profile"].as_str().expect("profile"),
                hex(rest.as_bytes()),
            )
        );
        assert_eq!(view["text_sha256"], hex(rest.as_bytes()));
        assert_eq!(view["renderer"], 1);
        assert_eq!(
            view["profile"],
            "taskalisk/cross-repository-pull-requests/1"
        );
        assert!(rest.contains(&digest[..16]), "the footer shows the digest");
        assert!(!rest.contains("<!--"), "{rest}");
        for line in rest.lines().filter(|l| l.contains("-->")) {
            assert!(
                line.trim_start().starts_with("N_"),
                "only an edge has an arrow: {line}"
            );
        }
        for link in rest.split("](").skip(1) {
            let url = link.split(')').next().expect("a link");
            assert!(
                url.starts_with("https://github.com/o/r/issues/")
                    || url == "https://github.com/o/r/actions",
                "{url}"
            );
        }
        assert_eq!(view["characters"], comment.chars().count());
        assert_eq!(view["degraded"], json!([]));
    }
}

/// C3: the untrusted member's title appears nowhere, not in a line, the
/// prose or the receipt; it shows its identifier and the marker.
#[test]
fn an_untrusted_members_title_never_appears() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let human = fixture.render(&["--roadmap", "o/r#1", "--human"]);
    assert_eq!(human.status(), 0, "{}", human.explain());
    for (what, text) in [
        ("stdout", run.explain()),
        ("prose", human.explain()),
        ("receipts", fixture.receipts()),
    ] {
        assert!(
            !text.contains(UNTRUSTED_TITLE),
            "{what} shows the untrusted title"
        );
    }
    let comment = run.view("o/r#10")["text"]
        .as_str()
        .expect("text")
        .to_owned();
    assert!(
        comment.contains(
            "| Blocked | [o/r#23](https://github.com/o/r/issues/23) | (untrusted issue) |"
        ),
        "{comment}"
    );
}

/// C5: the hostile title stays inside its Markdown cell and its Mermaid
/// label: no raw markup, pipe, bracket, backtick, brace or quote escapes.
#[test]
fn a_hostile_title_stays_inside_its_cell_and_its_label() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let comment = run.view("o/r#10")["text"]
        .as_str()
        .expect("text")
        .to_owned();
    let row = comment
        .lines()
        .find(|l| l.starts_with("| Ready |"))
        .expect("the Ready row");
    assert_eq!(
        row,
        "| Ready | [o/r#19](https://github.com/o/r/issues/19) | Fix \"quoted\" \\[bracket\\] \\`tick\\` &lt;b&gt;x&lt;/b&gt; --&gt; &lt;!-- end {init} \\|pipe\\| @\u{200b}user www\u{200b}.example.com | 3 h |"
    );
    let source = mermaid(&comment).expect("a graph");
    let label = source
        .lines()
        .find(|l| l.contains("o/r#19:"))
        .expect("the node of 19");
    assert_eq!(
        label,
        "    N_o_2fr_2319[\"o/r#19: Fix 'quoted' (bracket) `tick` (b)x(/b) --) (!-- end (init) |pipe| @user www.example.com\"]:::open"
    );
    let roadmap = run.view("o/r#1")["text"].as_str().expect("text").to_owned();
    assert!(
        roadmap
            .contains("[o/r#10](https://github.com/o/r/issues/10) Milestone \\`A\\` \\| first |"),
        "{roadmap}"
    );
}

/// `--human` prints each rendered comment as written.
#[test]
fn human_prints_the_rendered_comment_text() {
    let fixture = Fixture::new(&backlog());
    let json = fixture.render(&["--roadmap", "o/r#1"]);
    let human = fixture.render(&["--roadmap", "o/r#1", "--human"]);
    assert_eq!(human.status(), 0, "{}", human.explain());
    let prose = human.text();
    for view in json.views() {
        assert!(prose.contains(text(&view)), "{prose}");
    }
}

/// Acceptance 2: moving a task between milestones, with no dependency
/// change, changes both milestones' views and the ROADMAP's, leaves the
/// third milestone's view as it was, and leaves the plan's frontier, ranking
/// and batch unchanged.
#[test]
fn a_membership_change_changes_the_affected_views_and_not_the_plan() {
    let before = Fixture::new(&backlog());
    let after = Fixture::new(&changed(|state| {
        let members: Vec<&str> = MILESTONE_A_MEMBERS
            .iter()
            .copied()
            .filter(|m| *m != "o/r#24")
            .collect();
        state["issues"]["o/r#10"]["body"] = json!(container("o/r#10", &members));
        state["issues"]["o/r#20"]["body"] =
            json!(container("o/r#20", &["o/r#25", "o/r#26", "o/r#24"]));
    }));
    let (b, a) = (
        before.render(&["--roadmap", "o/r#1"]),
        after.render(&["--roadmap", "o/r#1"]),
    );
    assert_eq!(b.status(), 0, "{}", b.explain());
    assert_eq!(a.status(), 0, "{}", a.explain());
    let digest = |run: &Run, c: &str| run.view(c)["digest"].as_str().expect("digest").to_owned();
    for changed in ["o/r#1", "o/r#10", "o/r#20"] {
        assert_ne!(digest(&b, changed), digest(&a, changed), "{changed}");
        assert_ne!(
            b.view(changed)["text"],
            a.view(changed)["text"],
            "{changed}"
        );
    }
    assert_eq!(digest(&b, "o/r#30"), digest(&a, "o/r#30"));
    assert_eq!(b.view("o/r#30")["text"], a.view("o/r#30")["text"]);
    let planning = |fixture: &Fixture| -> Vec<Value> {
        let run = fixture.command(&["plan"], &[]);
        assert_eq!(run.status(), 0, "{}", run.explain());
        run.stdout()
            .into_iter()
            .filter(|l| matches!(l["event"].as_str(), Some("frontier_node" | "batch")))
            .map(|mut l| {
                for k in ["t", "seq", "run"] {
                    l.as_object_mut().expect("an object").remove(k);
                }
                l
            })
            .collect()
    };
    let (pb, pa) = (planning(&before), planning(&after));
    assert_ne!(pb.len(), 0, "the plan has a frontier");
    assert_eq!(
        pb, pa,
        "the frontier, the ranking and the batch are unchanged"
    );
}

/// A run refused for its topology or its classification writes no view.
fn refused(state: &Value, args: &[&str], code: &str) {
    let fixture = Fixture::new(state);
    let run = fixture.render(args);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert!(run.views().is_empty(), "{}", run.explain());
    assert!(
        run.error_codes().iter().any(|c| c == code),
        "{code} expected: {}",
        run.explain()
    );
    assert_valid(&run.stderr());
}

#[test]
fn a_task_in_two_milestones_is_refused() {
    refused(
        &changed(|s| {
            s["issues"]["o/r#30"]["body"] = json!(container("o/r#30", &["o/r#19"]));
        }),
        &["--roadmap", "o/r#1"],
        "milestone.multi_membership",
    );
}

#[test]
fn a_root_holding_a_task_directly_is_refused() {
    refused(
        &changed(|s| {
            s["issues"]["o/r#1"]["body"] = json!(container(
                "o/r#1",
                &["o/r#10", "o/r#20", "o/r#30", "o/r#50"]
            ));
        }),
        &["--roadmap", "o/r#1"],
        "view.topology",
    );
}

#[test]
fn a_milestone_holding_a_container_is_refused() {
    refused(
        &changed(|s| {
            s["issues"]["o/r#30"]["body"] = json!(container("o/r#30", &["o/r#20"]));
        }),
        &["--roadmap", "o/r#1"],
        "milestone.mixed_children",
    );
}

#[test]
fn an_external_prerequisite_does_not_make_an_external_child_local() {
    let size = |hours: u8| format!(".size_hours: {hours}\n");
    let mut state = changed(|s| {
        s["issues"]["o/r#30"]["body"] = json!(container("o/r#30", &["o/r#31"]));
        s["issues"]["o/r#31"] = issue(31, &task("o/r#31", &["o/x#6"], &size(2)));
        s["issues"]["o/x#6"] = issue(6, &task("o/x#6", &[], &size(7)));
        s["collaborators"]["o/x"] = json!(["owner"]);
    });
    let args = ["--roadmap", "o/r#1"];
    let fixture = Fixture::new(&state);
    let run = fixture.render(&args);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let milestone = run.view("o/r#30");
    assert_eq!(milestone["counts"]["members"], 1);
    assert_eq!(milestone["estimate"]["hours"], 2);

    // Keep the prerequisite and add a different, explicitly named member.
    state["issues"]["o/r#30"]["body"] = json!(container("o/r#30", &["o/r#31", "o/x#5"]));
    state["issues"]["o/x#5"] = issue(5, &task("o/x#5", &[], &size(3)));
    refused(&state, &args, "view.cross_repo");
}

#[test]
fn a_member_in_another_repository_is_refused() {
    refused(
        &changed(|s| {
            s["issues"]["o/r#30"]["body"] = json!(container("o/r#30", &["o/x#5"]));
            s["issues"]["o/x#5"] = json!({"id": 5, "title": "Elsewhere", "state": "open", "labels": [],
                "body": task("o/x#5", &[], ""), "author": "owner", "association": "OWNER"});
            s["collaborators"]["o/x"] = json!(["owner"]);
        }),
        &["--roadmap", "o/r#1"],
        "view.cross_repo",
    );
}

#[test]
fn a_member_closed_for_an_unrecognised_reason_is_refused() {
    refused(
        &changed(|s| {
            s["issues"]["o/r#12"]["state_reason"] = json!("duplicate");
        }),
        &["--roadmap", "o/r#1"],
        "view.unclassified",
    );
}

#[test]
fn no_roadmap_or_a_root_that_is_not_a_container_is_refused() {
    refused(&backlog(), &[], "roadmap.none");
    refused(&backlog(), &["--roadmap", "o/r#19"], "roadmap.none");
}

#[test]
fn two_roadmaps_are_refused() {
    refused(
        &backlog(),
        &["--roadmap", "o/r#1", "--roadmap", "o/r#10"],
        "roadmap.multiple",
    );
}

/// The command declares its result schema, and the schema file it names is
/// the one shipped under `skills/taskalisk/schemas/`.
#[test]
fn views_help_declares_the_view_schema() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.command(&["views"], &["--help"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let emits: BTreeMap<String, String> = run
        .stdout()
        .iter()
        .filter(|l| l["event"] == "command")
        .flat_map(|l| l["emits"].as_array().cloned().unwrap_or_default())
        .map(|e| {
            (
                e["id"].as_str().expect("an id").to_owned(),
                e["version"].as_str().expect("a version").to_owned(),
            )
        })
        .collect();
    assert_eq!(
        emits.get("taskalisk.view").map(String::as_str),
        Some("1.0.0"),
        "{emits:?}"
    );
}

/// Options may come before the command, as `command()` allows for every
/// other command: `taskalisk --repo DIR views render --roadmap ...` renders
/// the same views as `views render --repo DIR --roadmap ...`.
#[test]
fn options_before_the_command_still_select_views_render() {
    let fixture = Fixture::new(&backlog());
    let usual = fixture.render(&["--roadmap", "o/r#1"]);
    let argv: Vec<OsString> = vec![
        "--repo".into(),
        fixture.repo(),
        "views".into(),
        "render".into(),
        "--roadmap".into(),
        "o/r#1".into(),
    ];
    let leading = fixture.invoke(&argv, &[]);
    assert_eq!(leading.status(), 0, "{}", leading.explain());
    let texts =
        |run: &Run| -> Vec<Value> { run.views().iter().map(|v| v["text"].clone()).collect() };
    assert_eq!(texts(&leading), texts(&usual));
    assert_eq!(texts(&leading).len(), 4);
}

/// A declared secret in a title is redacted before the comment is rendered
/// and hashed, so the emitted text still matches its record, `text_sha256`
/// and `characters`, and never holds the secret.
#[test]
fn a_secret_in_a_title_is_redacted_before_the_comment_is_hashed() {
    const SECRET: &str = "ghp_viewsrendersecret0123456789";
    let fixture = Fixture::new(&changed(|s| {
        s["issues"]["o/r#16"]["title"] = json!(format!("Rotate {SECRET} now"));
        s["issues"]["o/r#20"]["title"] = json!(format!("Milestone {SECRET}"));
    }));
    let mut argv: Vec<OsString> = vec![
        "views".into(),
        "render".into(),
        "--repo".into(),
        fixture.repo(),
    ];
    argv.extend(["--roadmap", "o/r#1"].map(OsString::from));
    let run = fixture.invoke(&argv, &[("GH_TOKEN", SECRET)]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert!(!run.explain().contains(SECRET));
    for view in run.views() {
        let comment = text(&view);
        let (record, rest) = comment.split_once('\n').expect("a record line");
        assert!(
            record.ends_with(&format!("text={} -->", hex(rest.as_bytes()))),
            "{record}"
        );
        assert_eq!(view["text_sha256"], hex(rest.as_bytes()));
        assert_eq!(view["characters"], comment.chars().count());
    }
    assert!(
        text(&run.view("o/r#10"))
            .contains("| Active | [o/r#16](https://github.com/o/r/issues/16) | Rotate")
    );
}

/// `docs/views.md` witness: a prerequisite edge moves between two members,
/// every other input unchanged. The milestone's digest and its graph change;
/// its board does not, and the other views do not change.
#[test]
fn an_edge_moving_between_members_changes_the_digest_and_the_graph() {
    let before = Fixture::new(&backlog());
    let after = Fixture::new(&changed(|s| {
        let parked = ".status: parked\n";
        s["issues"]["o/r#21"]["body"] = json!(task("o/r#21", &["o/r#18"], ".size_hours: 2\n"));
        s["issues"]["o/r#22"]["body"] = json!(task("o/r#22", &["o/r#19"], parked));
    }));
    let (b, a) = (
        before.render(&["--roadmap", "o/r#1"]),
        after.render(&["--roadmap", "o/r#1"]),
    );
    assert_eq!(a.status(), 0, "{}", a.explain());
    let (vb, va) = (b.view("o/r#10"), a.view("o/r#10"));
    assert_ne!(vb["digest"], va["digest"]);
    assert_ne!(mermaid(text(&vb)), mermaid(text(&va)));
    assert_eq!(vb["board"], va["board"]);
    assert_eq!(vb["counts"], va["counts"]);
    for other in ["o/r#1", "o/r#20", "o/r#30"] {
        assert_eq!(b.view(other)["digest"], a.view(other)["digest"], "{other}");
    }
}

/// `docs/views.md` witness: a task's estimate changes. Its milestone's view
/// and the ROADMAP's row both change; the other milestones' do not.
#[test]
fn an_estimate_change_changes_the_milestone_and_the_roadmap_row() {
    let before = Fixture::new(&backlog());
    let after = Fixture::new(&changed(|s| {
        s["issues"]["o/r#19"]["body"] = json!(task("o/r#19", &[], ".size_hours: 4\n"));
    }));
    let (b, a) = (
        before.render(&["--roadmap", "o/r#1"]),
        after.render(&["--roadmap", "o/r#1"]),
    );
    assert_eq!(a.status(), 0, "{}", a.explain());
    assert_ne!(b.view("o/r#10")["digest"], a.view("o/r#10")["digest"]);
    assert_eq!(a.view("o/r#10")["estimate"]["hours"], 11);
    assert_ne!(b.view("o/r#1")["digest"], a.view("o/r#1")["digest"]);
    assert_eq!(a.view("o/r#1")["milestones"][0]["estimate"]["hours"], 11);
    for other in ["o/r#20", "o/r#30"] {
        assert_eq!(b.view(other)["digest"], a.view(other)["digest"], "{other}");
    }
}

/// `docs/views.md` witness: an open member closes as not planned. `open`
/// falls by one and `not_planned` rises by one; `done` is unchanged.
#[test]
fn a_member_closing_as_not_planned_moves_one_count_and_not_done() {
    let before = Fixture::new(&backlog());
    let after = Fixture::new(&changed(|s| {
        s["issues"]["o/r#16"]["state"] = json!("closed");
        s["issues"]["o/r#16"]["state_reason"] = json!("not_planned");
    }));
    let (b, a) = (
        before.render(&["--roadmap", "o/r#1"]),
        after.render(&["--roadmap", "o/r#1"]),
    );
    assert_eq!(a.status(), 0, "{}", a.explain());
    for container in ["o/r#10", "o/r#1"] {
        let (cb, ca) = (&b.view(container)["counts"], &a.view(container)["counts"]);
        let n = |c: &Value, k: &str| c[k].as_i64().unwrap_or_else(|| panic!("{k}: {c}"));
        assert_eq!(n(ca, "open"), n(cb, "open") - 1, "{container}");
        assert_eq!(
            n(ca, "not_planned"),
            n(cb, "not_planned") + 1,
            "{container}"
        );
        assert_eq!(n(ca, "done"), n(cb, "done"), "{container}");
        assert_eq!(n(ca, "members"), n(cb, "members"), "{container}");
    }
}

/// A declared secret whose value only the rendered text spells, here the
/// milestone heading, cannot be redacted without breaking the comment's
/// hashes: each such comment is refused (`view.secret`), never printed.
#[test]
fn a_comment_that_spells_a_secret_only_once_rendered_is_refused() {
    let fixture = Fixture::new(&backlog());
    let mut argv: Vec<OsString> = vec![
        "views".into(),
        "render".into(),
        "--repo".into(),
        fixture.repo(),
    ];
    argv.extend(["--roadmap", "o/r#1"].map(OsString::from));
    let run = fixture.invoke(&argv, &[("GH_TOKEN", "## Milestone view")]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    let containers: Vec<Value> = run.views().iter().map(|v| v["container"].clone()).collect();
    assert_eq!(containers, [json!("o/r#1")]);
    assert_eq!(
        run.error_codes(),
        ["view.secret", "view.secret", "view.secret"]
    );
}

/// The skill's result lines for `views render`: `taskalisk.view`, one
/// generated comment per container, the ROADMAP's then each milestone's,
/// with `container`, `kind`, `digest`, `text_sha256`, `text`, `counts`,
/// `estimate`, `board` or `milestones`, and `degraded`; it writes nothing to
/// GitHub.
#[test]
fn skill_claim_views_render_lines() {
    let fixture = Fixture::new(&backlog());
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    fixture.assert_only_github_reads();
    let results: Vec<Value> = run
        .stdout()
        .into_iter()
        .filter(|l| {
            l["_schema"]["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("taskalisk."))
        })
        .collect();
    assert_eq!(results, run.views(), "only views: {}", run.explain());
    let kinds: Vec<&str> = results
        .iter()
        .map(|v| v["kind"].as_str().expect("a kind"))
        .collect();
    assert_eq!(kinds, ["roadmap", "milestone", "milestone", "milestone"]);
    for view in &results {
        for field in [
            "container",
            "kind",
            "digest",
            "text_sha256",
            "text",
            "counts",
            "estimate",
            "degraded",
        ] {
            assert!(view.get(field).is_some(), "no {field}: {view}");
        }
        let detail = if view["kind"] == "roadmap" {
            "milestones"
        } else {
            "board"
        };
        assert!(view.get(detail).is_some(), "no {detail}: {view}");
        let (_, rest) = text(view).split_once(" -->\n").expect("the record line");
        assert_eq!(view["text_sha256"], hex(rest.as_bytes()), "{view}");
    }
}

/// A receipt line over 65,536 bytes is stored in `.parley/receipts/<run>/`
/// and a `sidecar` record stands in its place; a shorter line stays inline.
/// A milestone's view carries its members' titles, so one long title makes
/// that view line long.
#[test]
fn skill_claim_receipt_sidecar() {
    let long = format!("Long {}", "x".repeat(70_000));
    let fixture = Fixture::new(&changed(|state| {
        state["issues"]["o/r#25"]["title"] = json!(long);
    }));
    let run = fixture.render(&["--roadmap", "o/r#1"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let printed = run.text();
    let boot = &run.stdout()[0];
    let id = boot["run"].as_str().expect("a run id");
    let receipt_path = PathBuf::from(boot["paths"]["receipt"].as_str().expect("a receipt"));
    let receipt_dir = receipt_path.parent().expect("the receipt directory");
    let receipt = fs::read_to_string(&receipt_path).expect("the receipt");
    for line in receipt.lines() {
        assert!(
            line.len() <= 65_536,
            "an inline line of {} bytes",
            line.len()
        );
    }
    let records = lines(receipt.as_bytes());
    let sidecars: Vec<&Value> = records
        .iter()
        .filter(|l| l["_schema"]["id"] == "parley.sidecar")
        .collect();
    assert_eq!(sidecars.len(), 1, "{receipt}");
    let sidecar = sidecars[0];
    let path = sidecar["path"].as_str().expect("a path");
    assert!(path.starts_with(&format!("{id}/")), "{sidecar}");
    let stored = fs::read_to_string(receipt_dir.join(path)).expect("the stored line");
    assert!(stored.len() > 65_536, "{} bytes", stored.len());
    assert_eq!(sidecar["bytes"], stored.len(), "{sidecar}");
    let line: Value = serde_json::from_str(&stored).expect("JSON");
    assert_eq!(line["_schema"]["id"], "taskalisk.view");
    assert_eq!(line["container"], "o/r#20");
    assert_eq!(sidecar["source"], line["seq"], "{sidecar}");
    assert!(
        printed.lines().any(|p| p == stored),
        "the stored line is the printed one"
    );
    // The other views are short and stay inline.
    let inline = records
        .iter()
        .filter(|l| l["_schema"]["id"] == "taskalisk.view")
        .count();
    assert_eq!(inline, 3, "{receipt}");
}
