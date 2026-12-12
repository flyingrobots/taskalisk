//! Public lifecycle audit entry point and the contracts it advertises.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, os::unix::fs::PermissionsExt};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

#[test]
fn skill_claim_audit_lines() {
    help_declares_the_read_only_lifecycle_audit_and_finding_schema();
}

#[test]
fn help_declares_the_read_only_lifecycle_audit_and_finding_schema() {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "taskalisk-audit-help-{}-{}",
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
        .args(["audit", "--help"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let command = lines.iter().find(|r| r["name"] == "audit").unwrap();
    assert_eq!(command["effects"]["writes"], serde_json::json!([]));
    assert!(
        lines
            .iter()
            .any(|r| r["event"] == "schema" && r["id"] == "taskalisk.lifecycle_finding")
    );
}

#[test]
fn replay_withholds_committed_work_until_a_trusted_pull_is_visible() {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "taskalisk-audit-replay-{}-{}",
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let mut bundle: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/issue-dag/corpus/cases/graph/s2-ready-pull-request/bundle.json"
    ))
    .unwrap();
    let o = &mut bundle["observations"];
    let body = &mut o["issues"]["o/r#1"]["value"]["body"]["value"]["text"];
    *body = serde_json::json!(body.as_str().unwrap().replace(".status: blocked\n", ""));
    let pulls = o["home_open_pull_requests"]["value"].clone();
    o["lifecycle_local"] = serde_json::json!({"value":{"default_branch":"main","base":"a".repeat(40),"branches":[{"name":"task/1-work","head":"b".repeat(40),"ahead":1,"behind":0}]}});
    o["repository_open_pull_requests"] = serde_json::json!({});
    bundle["format"] = serde_json::json!("issue-dag/4");
    bundle["profile"] = serde_json::json!("taskalisk/lifecycle-audit/1");
    bundle["bundle"] = serde_json::json!("taskalisk-lifecycle-observations/1");
    for (inventory, selected) in [
        (serde_json::json!({"value":[]}), false),
        (
            serde_json::json!({"unavailable":"inventory unreadable"}),
            false,
        ),
        (serde_json::json!({"value":pulls}), true),
    ] {
        bundle["observations"]["home_open_pull_requests"] = inventory;
        fs::write(dir.join("bundle.json"), bundle.to_string()).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
            .args(["plan", "--from-bundle", "bundle.json", "--offline"])
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<Value> = String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let plan = lines.iter().find(|r| r["event"] == "plan").unwrap();
        assert_eq!(plan["frontier"], serde_json::json!(["o/r#1"]));
        assert_eq!(
            plan["batch"].as_array().unwrap().len(),
            usize::from(selected)
        );
        assert_eq!(lines.iter().any(|row| row["rule"] == "L2"), !selected);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// `--repo PATH` must audit that checkout, not the process working directory.
#[test]
#[cfg(unix)]
fn audit_honors_repo_path_from_another_working_directory() {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let base =
        std::env::temp_dir().join(format!("taskalisk-audit-repo-{}-{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("bin")).unwrap();
    let base = base.canonicalize().unwrap();
    let gh = base.join("bin/gh");
    fs::write(
        &gh,
        format!(
            "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
            root().join("tests/fake_gh.py").display()
        ),
    )
    .unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(
        base.join("state.json"),
        r#"{"home":"flyingrobots/taskalisk","issues":{},"blocked_by":{},"prs":[]}"#,
    )
    .unwrap();
    fs::write(base.join("log"), "").unwrap();

    let target = base.join("target");
    fs::create_dir_all(&target).unwrap();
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
        ][..],
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(&target)
                .env("GIT_AUTHOR_NAME", "Fixture")
                .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
                .env("GIT_COMMITTER_NAME", "Fixture")
                .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
                .status()
                .unwrap()
                .success()
        );
    }
    let foreign = base.join("foreign");
    fs::create_dir_all(&foreign).unwrap();

    let mut path = base.join("bin").into_os_string();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let out = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
        .args(["audit", "--repo", target.to_str().unwrap()])
        .current_dir(&foreign)
        .env("PATH", path)
        .env("FAKE_GH_STATE", base.join("state.json"))
        .env("FAKE_GH_LOG", base.join("log"))
        .env("XDG_STATE_HOME", base.join("state"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    // Before the fix, audit opened the foreign cwd as a Git repo and failed
    // before any GitHub read. After it, live_home selects --repo and the run
    // reaches the forge (fake_gh may still refuse a lifecycle page).
    assert!(
        stderr.contains("audit.observation_unavailable")
            || stdout.contains("lifecycle_finding")
            || stdout.contains("flyingrobots/taskalisk"),
        "expected audit to honor --repo and reach GitHub; status={} stdout={stdout} stderr={stderr}",
        out.status
    );
    assert!(
        !stderr.to_lowercase().contains("not a git repository"),
        "must not treat the foreign cwd as the audit checkout: {stderr}"
    );
    let receipt = base.join("foreign/.parley/receipts");
    if receipt.is_dir() {
        let text = fs::read_dir(&receipt)
            .unwrap()
            .filter_map(Result::ok)
            .find(|e| e.path().extension().is_some_and(|ext| ext == "jsonl"))
            .map_or_default(|e| fs::read_to_string(e.path()).unwrap());
        assert!(
            text.contains("flyingrobots/taskalisk") || text.contains("the home repository"),
            "receipt should name the --repo home: {text}"
        );
    }
    let _ = fs::remove_dir_all(&base);
}
