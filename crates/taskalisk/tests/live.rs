//! The binary against GitHub itself, read-only. Ignored by default because
//! it needs the network and an authenticated `gh`; run it on a checkout of
//! a repository whose issues carry `issue-dag/2` frontmatter:
//!
//! ```sh
//! TASKALISK_LIVE_CHECKOUT=~/git/taskalisk \
//!   TASKALISK_LIVE_TRUST_OWNERS=flyingrobots \
//!   cargo test --locked -p taskalisk --test live -- --ignored
//! ```
//!
//! Pass `TASKALISK_LIVE_TRUST_OWNERS` (comma-separated owners) while any issue
//! reached from open home issues references repositories under those owners.
//! The live run compiles the backlog and admits the maintainers' issues.
//! Its receipt belongs to a temporary directory.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn checkout() -> PathBuf {
    PathBuf::from(
        std::env::var_os("TASKALISK_LIVE_CHECKOUT")
            .expect("set TASKALISK_LIVE_CHECKOUT to a checkout"),
    )
}

fn live_plan_command(repo: &Path, _trust_owners: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
    command.args(["plan", "--repo"]).arg(repo);
    command
}

/// The plan line and the findings of a run's stdout.
fn plan_of(program: &mut Command) -> (i32, Value, Vec<Value>) {
    let dir = std::env::temp_dir().join(format!(
        "taskalisk-live-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("a temporary directory");
    let out = program.current_dir(&dir).output().expect("it runs");
    let _ = fs::remove_dir_all(&dir);
    let lines: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"))
        .collect();
    let id = |l: &Value| l["_schema"]["id"].as_str().unwrap_or_default().to_owned();
    let plan = lines
        .iter()
        .find(|l| id(l) == "taskalisk.plan")
        .cloned()
        .unwrap_or_else(|| panic!("no plan: {}", String::from_utf8_lossy(&out.stderr)));
    let findings = lines
        .into_iter()
        .filter(|l| id(l) == "taskalisk.finding")
        .collect();
    (out.status.code().unwrap_or(-1), plan, findings)
}

#[test]
#[ignore = "needs the network and an authenticated gh"]
fn a_live_backlog_compiles_without_untrusted_issues() {
    let repo = checkout();
    let trust_owners = std::env::var("TASKALISK_LIVE_TRUST_OWNERS").ok();
    let mut command = live_plan_command(&repo, trust_owners.as_deref());
    let (status, rust, findings) = plan_of(&mut command);
    assert_eq!(status, 0, "{rust}");
    assert_eq!(rust["ok"], true, "{rust}");
    let untrusted: Vec<&Value> = findings
        .iter()
        .filter(|f| f["code"] == "issue.untrusted")
        .map(|f| &f["subject"])
        .collect();
    assert_eq!(untrusted, Vec::<&Value>::new(), "untrusted issues");
}

#[test]
fn cross_owner_prerequisites_require_and_honor_live_trust_owners() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    let dir = std::env::temp_dir().join(format!(
        "taskalisk-live-fake-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("bin")).expect("scratch bin");
    let gh = dir.join("bin/gh");
    fs::write(
        &gh,
        format!(
            "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
            root.join("tests/fake_gh.py").display()
        ),
    )
    .expect("fake gh wrapper");
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).expect("executable fake gh");

    let state = json!({
        "home": "taskalisk/taskalisk",
        "default_author": "flyingrobots",
        "collaborators": {
            "taskalisk/taskalisk": ["flyingrobots"],
            "flyingrobots/baker-street": ["flyingrobots"]
        },
        "issues": {
            "taskalisk/taskalisk#523": {
                "id": 523,
                "title": "Consume peer prerequisite",
                "state": "open",
                "author": "flyingrobots",
                "association": "MEMBER",
                "editors": ["flyingrobots"],
                "body": "```yaml\n.dag: issue-dag/2\n.id: taskalisk/taskalisk#523\n.kind: task\n.type: task\n.blocked_by: [flyingrobots/baker-street#46]\n.size_hours: 2\n```\n\n## Outcome\nPeer prerequisite compiles cleanly.\n"
            },
            "flyingrobots/baker-street#46": {
                "id": 46,
                "title": "Peer prerequisite",
                "state": "open",
                "author": "flyingrobots",
                "association": "OWNER",
                "editors": ["flyingrobots"],
                "body": "```yaml\n.dag: issue-dag/2\n.id: flyingrobots/baker-street#46\n.kind: task\n.type: task\n.blocked_by: []\n.size_hours: 2\n```\n\n## Outcome\nPeer prerequisite exists.\n"
            }
        },
        "prs": []
    });
    let state_path = dir.join("state.json");
    let log_path = dir.join("gh.log");
    fs::write(&state_path, state.to_string()).expect("state.json");
    fs::write(&log_path, "").expect("gh.log");

    let repo = dir.join("repo");
    fs::create_dir_all(&repo).expect("repo dir");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &[
            "remote",
            "add",
            "origin",
            "git@github.com:taskalisk/taskalisk.git",
        ],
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
        let ok = Command::new("git")
            .args(args)
            .current_dir(&repo)
            .env("GIT_AUTHOR_NAME", "Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .status()
            .expect("git runs");
        assert!(ok.success(), "git {args:?}");
    }

    let configure = |command: &mut Command| {
        let mut path = dir.join("bin").into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        command
            .env("PATH", path)
            .env("FAKE_GH_STATE", &state_path)
            .env("FAKE_GH_LOG", &log_path)
            .env("XDG_STATE_HOME", dir.join("xdg-state"))
            .env_remove("GIT_LOCKS_STORE")
            .stdin(Stdio::null());
        for token in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ] {
            command.env_remove(token);
        }
    };

    let mut without_trust = live_plan_command(&repo, None);
    configure(&mut without_trust);
    let (refused_status, refused_plan, _) = plan_of(&mut without_trust);
    assert_eq!(
        refused_status, 2,
        "unscoped cross-owner run must refuse under C2: {refused_plan}"
    );
    assert_eq!(refused_plan["ok"], false, "{refused_plan}");

    let mut with_trust = live_plan_command(&repo, Some(" flyingrobots , "));
    configure(&mut with_trust);
    let (ok_status, ok_plan, findings) = plan_of(&mut with_trust);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        ok_status, 0,
        "trusted cross-owner run must compile: {ok_plan}"
    );
    assert_eq!(ok_plan["ok"], true, "{ok_plan}");
    let untrusted: Vec<&Value> = findings
        .iter()
        .filter(|f| f["code"] == "issue.untrusted")
        .collect();
    assert!(
        untrusted.is_empty(),
        "unexpected untrusted findings: {untrusted:?}"
    );
}
