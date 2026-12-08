//! `taskalisk plan` writes its build artifacts beside its receipt
//! (flyingrobots/taskalisk#234), checked on the binary.
//!
//! Each run replays a saved bundle with reads disabled
//! (`plan --offline --from-bundle`), so it needs neither GitHub nor git: the
//! repository's own backlog, `tests/fixtures/bundles/flyingrobots-taskalisk.bundle.json`,
//! for an `ok` plan, and the corpus case `graph-cycle` for one that is not.
//! The library tests (`tests/artifacts.rs`) check what the files hold; these
//! check where they go, the lines that name them, the manifest, the human
//! output and retention.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use serde_json::Value;

static NEXT: AtomicUsize = AtomicUsize::new(0);

const KINDS: [(&str, &str); 5] = [
    ("graph", "dag.json"),
    ("mermaid", "dag.md"),
    ("dot", "dag.dot"),
    ("html", "dag.html"),
    ("manifest", "manifest.json"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn backlog() -> String {
    root()
        .join("tests/fixtures/bundles/flyingrobots-taskalisk.bundle.json")
        .display()
        .to_string()
}

fn cyclic() -> String {
    root()
        .join("tests/fixtures/issue-dag/corpus/cases/graph/graph-cycle/bundle.json")
        .display()
        .to_string()
}

/// A fresh working directory, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-plan-artifacts-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        let dir = dir.join(name);
        fs::create_dir_all(&dir).expect("a scratch directory");
        Self(dir.canonicalize().expect("canonical"))
    }

    fn plan(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&self.0)
            .arg("plan")
            .args(args)
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::null());
        for name in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ] {
            command.env_remove(name);
        }
        command.output().expect("the binary runs")
    }

    fn receipts(&self) -> PathBuf {
        self.0.join(".parley/receipts")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Some(parent) = self.0.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }
}

fn lines(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .expect("UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

fn explain(output: &Output) -> String {
    format!(
        "exit {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn of<'a>(lines: &'a [Value], id: &str) -> Vec<&'a Value> {
    lines.iter().filter(|l| l["_schema"]["id"] == id).collect()
}

/// Every line, and each JSON artifact, validates against the exact schema
/// it names (`tests/validate_lines.py`).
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
        .expect("written");
    let out = child.wait_with_output().expect("the validator ends");
    assert!(
        out.status.success(),
        "lines do not validate:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// The SHA-256 of a file, as lower-case hexadecimal.
fn sha256(path: &Path) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    let mut out = String::new();
    for byte in Sha256::digest(fs::read(path).expect("the file")) {
        write!(out, "{byte:02x}").expect("a String takes the digits");
    }
    out
}

#[test]
fn an_ok_plan_writes_four_files_a_manifest_and_one_line_each() {
    let scratch = Scratch::new("ok");
    let output = scratch.plan(&["--offline", "--from-bundle", &backlog()]);
    assert_eq!(output.status.code(), Some(0), "{}", explain(&output));
    let out = lines(&output.stdout);
    let run = out[0]["run"].as_str().expect("a run id");
    let receipt = PathBuf::from(out[0]["paths"]["receipt"].as_str().expect("a receipt"));
    let dir = scratch.receipts().join(run);
    let artifacts = of(&out, "taskalisk.artifact");
    let kinds: Vec<(&str, &str)> = artifacts
        .iter()
        .map(|a| {
            let path = Path::new(a["path"].as_str().expect("a path"));
            assert_eq!(path.parent(), Some(dir.as_path()), "{a}");
            (
                a["kind"].as_str().expect("a kind"),
                path.file_name().and_then(|n| n.to_str()).expect("a name"),
            )
        })
        .collect();
    assert_eq!(kinds, KINDS);
    for artifact in &artifacts {
        let path = Path::new(artifact["path"].as_str().expect("a path"));
        let bytes = fs::metadata(path).expect("the file exists").len();
        assert_eq!(artifact["bytes"], bytes, "{artifact}");
        assert_eq!(artifact["sha256"], sha256(path), "{artifact}");
    }
    // The artifact lines follow the plan's other results, before the end.
    let first = out
        .iter()
        .position(|l| l["event"] == "artifact")
        .expect("a line");
    assert!(
        out[first..first + 5]
            .iter()
            .all(|l| l["event"] == "artifact")
    );
    assert_eq!(out[first + 5]["event"], "end");
    let receipt_lines = lines(&fs::read(&receipt).expect("the receipt"));
    for artifact in &artifacts {
        assert!(
            receipt_lines.contains(artifact),
            "the receipt copies {artifact}"
        );
    }

    let manifest: Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).expect("the manifest"))
            .expect("JSON");
    let plan = of(&out, "taskalisk.plan")[0];
    assert_eq!(manifest["artifact_hash"], plan["artifact_hash"]);
    assert_eq!(manifest["run"], run);
    assert_eq!(
        dir.join(manifest["receipt"].as_str().expect("a receipt path"))
            .canonicalize()
            .expect("the receipt resolves"),
        receipt
    );
    let listed: Vec<Value> = artifacts[..4]
        .iter()
        .map(|a| {
            let name = Path::new(a["path"].as_str().expect("a path"))
                .file_name()
                .and_then(|n| n.to_str())
                .expect("a name");
            serde_json::json!({"kind": a["kind"], "path": name, "bytes": a["bytes"], "sha256": a["sha256"]})
        })
        .collect();
    assert_eq!(manifest["artifacts"], Value::Array(listed));
    // The manifest names no machine-local path (doctrine 7).
    assert!(
        !manifest
            .to_string()
            .contains(scratch.0.to_str().expect("UTF-8"))
    );

    let graph: Value =
        serde_json::from_slice(&fs::read(dir.join("dag.json")).expect("dag.json")).expect("JSON");
    let mut all = out.clone();
    all.extend(lines(&output.stderr));
    all.push(manifest);
    all.push(graph);
    assert_valid(&all);
}

#[test]
fn a_plan_that_is_not_ok_writes_no_artifact() {
    let scratch = Scratch::new("cyclic");
    let output = scratch.plan(&["--offline", "--from-bundle", &cyclic()]);
    assert_eq!(output.status.code(), Some(2), "{}", explain(&output));
    let out = lines(&output.stdout);
    assert_eq!(of(&out, "taskalisk.plan")[0]["ok"], false);
    assert!(
        of(&out, "taskalisk.artifact").is_empty(),
        "{}",
        explain(&output)
    );
    let run = out[0]["run"].as_str().expect("a run id");
    assert!(
        !scratch.receipts().join(run).exists(),
        "the run wrote a directory beside its receipt"
    );
}

#[test]
fn the_artifacts_are_written_under_a_path_with_spaces() {
    let scratch = Scratch::new("a path with spaces");
    let output = scratch.plan(&["--offline", "--from-bundle", &backlog()]);
    assert_eq!(output.status.code(), Some(0), "{}", explain(&output));
    let out = lines(&output.stdout);
    let artifacts = of(&out, "taskalisk.artifact");
    assert_eq!(artifacts.len(), KINDS.len(), "{}", explain(&output));
    for artifact in artifacts {
        let path = artifact["path"].as_str().expect("a path");
        assert!(path.contains("a path with spaces"), "{path}");
        assert!(Path::new(path).is_file(), "{path}");
    }
}

#[test]
fn a_successful_human_run_prints_its_run_id_receipt_and_artifact_paths() {
    let scratch = Scratch::new("human");
    let output = scratch.plan(&["--offline", "--from-bundle", &backlog(), "--human"]);
    assert_eq!(output.status.code(), Some(0), "{}", explain(&output));
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    let receipts = fs::read_dir(scratch.receipts())
        .expect("the receipts")
        .map(|e| e.expect("an entry").path())
        .find(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .expect("a receipt");
    let run = receipts
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("a run id")
        .to_owned();
    assert!(text.contains(&format!("run {run}")), "{text}");
    assert!(
        text.contains(&format!("receipt at {}", receipts.display())),
        "{text}"
    );
    for (_, name) in KINDS {
        let path = scratch.receipts().join(&run).join(name);
        assert!(
            text.contains(&path.display().to_string()),
            "{name}:\n{text}"
        );
    }
}

/// Retention deletes a run's artifacts with its receipt: past 50 receipts,
/// the oldest run's directory goes with its `.jsonl`.
#[test]
fn retention_deletes_the_artifacts_with_their_receipt() {
    let scratch = Scratch::new("retention");
    let first = scratch.plan(&["--offline", "--from-bundle", &backlog()]);
    assert_eq!(first.status.code(), Some(0), "{}", explain(&first));
    let run = lines(&first.stdout)[0]["run"]
        .as_str()
        .expect("a run id")
        .to_owned();
    let receipts = scratch.receipts();
    let receipt = receipts.join(format!("{run}.jsonl"));
    let text = fs::read(&receipt).expect("the receipt");
    let old = SystemTime::now() - Duration::from_secs(3600);
    fs::File::options()
        .write(true)
        .open(&receipt)
        .and_then(|f| f.set_modified(old))
        .expect("the first receipt is the oldest");
    for n in 0..50 {
        fs::write(receipts.join(format!("{run}-copy{n:02}.jsonl")), &text).expect("a copy");
    }
    assert!(receipts.join(&run).join("dag.json").is_file());
    let second = scratch.plan(&["--offline", "--from-bundle", &backlog()]);
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));
    assert!(!receipt.exists(), "the oldest receipt was kept");
    assert!(
        !receipts.join(&run).exists(),
        "the oldest receipt's artifacts were kept"
    );
    let latest = lines(&second.stdout)[0]["run"]
        .as_str()
        .expect("a run id")
        .to_owned();
    assert!(receipts.join(latest).join("dag.json").is_file());
}

#[test]
fn plan_help_describes_the_artifact_line_and_both_file_schemas() {
    let scratch = Scratch::new("help");
    let output = scratch.plan(&["--help"]);
    assert_eq!(output.status.code(), Some(0), "{}", explain(&output));
    let out = lines(&output.stdout);
    let command = of(&out, "parley.command")[0];
    let schemas: Vec<(String, String)> = of(&out, "parley.schema")
        .iter()
        .map(|s| {
            (
                s["id"].as_str().expect("id").to_owned(),
                s["version"].as_str().expect("v").to_owned(),
            )
        })
        .collect();
    for (id, version) in [
        ("taskalisk.artifact", "1.0.0"),
        ("taskalisk.dag", "1.0.0"),
        ("taskalisk.artifact_manifest", "1.0.0"),
    ] {
        assert!(
            schemas.contains(&(id.to_owned(), version.to_owned())),
            "{id} {version}"
        );
        assert!(
            command["emits"]
                .as_array()
                .expect("emits")
                .contains(&serde_json::json!({"id": id, "version": version})),
            "{id}"
        );
    }
    let writes = command["effects"]["writes"].as_array().expect("writes");
    for (_, name) in KINDS {
        assert!(
            writes.contains(&Value::from(format!(".parley/receipts/<run>/{name}"))),
            "{name}: {writes:?}"
        );
    }
}

#[test]
fn a_replayed_plan_declares_its_artifact_writes_in_the_receipt() {
    let scratch = Scratch::new("effects");
    let output = scratch.plan(&["--offline", "--from-bundle", &backlog()]);
    assert_eq!(output.status.code(), Some(0), "{}", explain(&output));
    let out = lines(&output.stdout);
    let receipt =
        lines(&fs::read(out[0]["paths"]["receipt"].as_str().expect("path")).expect("receipt"));
    let writes = receipt[0]["effects"]["writes"]
        .as_array()
        .expect("writes")
        .clone();
    let want: Vec<Value> = KINDS
        .iter()
        .map(|(_, name)| Value::from(format!(".parley/receipts/<run>/{name}")))
        .collect();
    assert_eq!(writes, want);
}
