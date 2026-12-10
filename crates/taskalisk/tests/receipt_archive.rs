//! Receipt retention archives instead of deleting when the operator sets
//! `TASKALISK_RECEIPT_ARCHIVE` (flyingrobots/taskalisk#262), checked on the
//! binary.
//!
//! Each run replays the repository's saved backlog with reads disabled
//! (`plan --offline --from-bundle`), so it needs neither GitHub nor git. The
//! working directory and the archive are temporary directories; nothing here
//! touches the repository's own receipts.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use serde_json::Value;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The operator setting under test.
const ARCHIVE: &str = "TASKALISK_RECEIPT_ARCHIVE";

fn backlog() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/bundles/flyingrobots-taskalisk.bundle.json")
        .canonicalize()
        .expect("the saved backlog")
        .display()
        .to_string()
}

/// A temporary root holding a working directory, `work/`, and room for an
/// archive beside it; removed when dropped.
struct Scratch {
    root: PathBuf,
    work: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "taskalisk-receipt-archive-{}-{}-{name}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let work = root.join("work");
        fs::create_dir_all(&work).expect("a scratch directory");
        let root = root.canonicalize().expect("canonical");
        let work = root.join("work");
        Self { root, work }
    }

    fn plan(&self, archive: Option<&Path>) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&self.work)
            .args(["plan", "--offline", "--from-bundle", &backlog()])
            .env("PATH", "/usr/bin:/bin")
            .env_remove(ARCHIVE)
            .stdin(Stdio::null());
        if let Some(archive) = archive {
            command.env(ARCHIVE, archive);
        }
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
        self.work.join(".parley/receipts")
    }

    /// One completed run, then 50 copies of its receipt, so that the next
    /// run makes 52 receipts of `taskalisk` against a count of 50. The first
    /// run's receipt is the oldest and keeps its artifact directory; the
    /// copy `copy00` is the next oldest. Returns the first run's id.
    fn fill(&self) -> String {
        let first = self.plan(None);
        assert_eq!(first.status.code(), Some(0), "{}", explain(&first));
        let run = run_of(&first);
        let receipt = self.receipts().join(format!("{run}.jsonl"));
        let text = fs::read(&receipt).expect("the receipt");
        let age = |seconds| SystemTime::now() - Duration::from_secs(seconds);
        set_modified(&receipt, age(7200));
        for n in 0..50 {
            let copy = self.receipts().join(format!("{run}-copy{n:02}.jsonl"));
            fs::write(&copy, &text).expect("a copy");
            set_modified(&copy, age(3600 - n));
        }
        assert!(self.receipts().join(&run).join("dag.json").is_file());
        run
    }

    fn retention_step(&self, output: &Output) -> Value {
        let run = run_of(output);
        let text = fs::read_to_string(self.receipts().join(format!("{run}.jsonl")))
            .expect("the latest receipt");
        text.lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("JSON"))
            .find(|line| {
                line["event"] == "receipt.step"
                    && line["decision"]
                        .as_str()
                        .is_some_and(|d| d.starts_with("retention"))
            })
            .expect("a retention step")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn receipt_count(dir: &Path) -> usize {
    fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter(|e| e.path().extension().is_some_and(|x| x == "jsonl"))
            .count()
    })
}

fn set_modified(path: &Path, when: SystemTime) {
    fs::File::options()
        .write(true)
        .open(path)
        .and_then(|f| f.set_modified(when))
        .expect("set the modification time");
}

fn run_of(output: &Output) -> String {
    let first = std::str::from_utf8(&output.stdout)
        .expect("UTF-8")
        .lines()
        .next()
        .expect("a bootstrap line");
    let line: Value = serde_json::from_str(first).expect("JSON");
    line["run"].as_str().expect("a run id").to_owned()
}

fn explain(output: &Output) -> String {
    format!(
        "exit {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Golden: 52 receipts, count 50, archive enabled. The two oldest bundles
/// move, with the artifact directory, and none is deleted.
#[test]
fn a_run_past_the_count_archives_the_oldest_receipts_and_deletes_none() {
    let scratch = Scratch::new("golden");
    let run = scratch.fill();
    let archive = scratch.root.join("archive");
    let second = scratch.plan(Some(&archive));
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));

    let receipts = scratch.receipts();
    assert_eq!(receipt_count(&receipts), 50, "the count is kept");
    assert_eq!(receipt_count(&archive), 2, "two receipts archived");
    assert!(archive.join(format!("{run}.jsonl")).is_file());
    assert!(archive.join(format!("{run}-copy00.jsonl")).is_file());
    assert!(
        archive.join(&run).join("dag.json").is_file(),
        "the artifact directory moves with its receipt"
    );
    assert!(!receipts.join(format!("{run}.jsonl")).exists());
    assert!(!receipts.join(&run).exists());

    let step = scratch.retention_step(&second);
    assert_eq!(step["decision"], "retention: archived 2 receipt bundle(s)");
    assert_eq!(
        step["detail"]["archived"],
        serde_json::json!([format!("{run}.jsonl"), format!("{run}-copy00.jsonl")])
    );
    assert_eq!(step["detail"]["archive"], archive.display().to_string());
    assert_eq!(step["detail"]["kept"], serde_json::json!([]));
    assert!(
        step["because"]
            .as_str()
            .is_some_and(|b| b.contains("archived, not deleted")),
        "{step}"
    );
}

/// An archive that cannot be created leaves every receipt in place, and the
/// retention step says so.
#[test]
fn an_unwritable_archive_leaves_receipts_in_place_and_reports_it() {
    let scratch = Scratch::new("unwritable");
    let run = scratch.fill();
    let blocker = scratch.root.join("not-a-directory");
    fs::write(&blocker, "a file").expect("a file");
    let archive = blocker.join("archive");
    let second = scratch.plan(Some(&archive));
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));

    assert_eq!(receipt_count(&scratch.receipts()), 52, "none moved");
    assert!(scratch.receipts().join(format!("{run}.jsonl")).is_file());
    assert!(scratch.receipts().join(&run).join("dag.json").is_file());

    let step = scratch.retention_step(&second);
    assert_eq!(
        step["decision"],
        "retention: kept every receipt; the archive is not writable"
    );
    assert_eq!(step["detail"]["archive"], archive.display().to_string());
    assert!(step["detail"]["error"].is_string(), "{step}");
}

/// An archive inside the working directory is refused: it is not outside
/// the working tree. Every receipt stays.
#[test]
fn an_archive_inside_the_working_directory_is_refused() {
    let scratch = Scratch::new("inside");
    scratch.fill();
    let archive = scratch.work.join("archive");
    let second = scratch.plan(Some(&archive));
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));

    assert_eq!(receipt_count(&scratch.receipts()), 52, "none moved");
    assert!(!archive.exists(), "no archive inside the working directory");
    let step = scratch.retention_step(&second);
    assert_eq!(
        step["decision"],
        "retention: kept every receipt; the archive is inside the working directory"
    );
}

/// A relative archive path is refused rather than resolved against the
/// working directory.
#[test]
fn a_relative_archive_is_refused() {
    let scratch = Scratch::new("relative");
    scratch.fill();
    let second = scratch.plan(Some(Path::new("../archive")));
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));

    assert_eq!(receipt_count(&scratch.receipts()), 52, "none moved");
    assert!(!scratch.root.join("archive").exists());
    let step = scratch.retention_step(&second);
    assert_eq!(
        step["decision"],
        "retention: kept every receipt; the archive path is not absolute"
    );
}

/// Without the setting, retention deletes as it did before.
#[test]
fn without_the_setting_retention_still_deletes() {
    let scratch = Scratch::new("default");
    let run = scratch.fill();
    let second = scratch.plan(None);
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));

    assert_eq!(receipt_count(&scratch.receipts()), 50);
    assert!(!scratch.receipts().join(format!("{run}.jsonl")).exists());
    assert!(!scratch.root.join("archive").exists());
    let step = scratch.retention_step(&second);
    assert_eq!(step["decision"], "retention: deleted 2 receipt bundle(s)");
}

impl Scratch {
    /// A replay of `bundle` from the working directory, with no archive.
    fn plan_from(&self, bundle: &str) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&self.work)
            .args(["plan", "--offline", "--from-bundle", bundle])
            .env("PATH", "/usr/bin:/bin")
            .env_remove(ARCHIVE)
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

    /// The receipt step whose decision starts with `retention`, if any.
    fn retention_step_of(&self, output: &Output) -> Option<Value> {
        let run = run_of(output);
        fs::read_to_string(self.receipts().join(format!("{run}.jsonl")))
            .expect("the latest receipt")
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("JSON"))
            .find(|line| {
                line["event"] == "receipt.step"
                    && line["decision"]
                        .as_str()
                        .is_some_and(|d| d.starts_with("retention"))
            })
    }
}

/// Retention keeps roughly the newest 50 receipts: the binary deletes the
/// oldest completed ones, with their run directory (sidecars and capture),
/// whenever it runs there; it skips a receipt its selected input needs and
/// one not yet completed, and it defers the pass when it cannot tell which
/// receipts its input needs.
#[test]
fn skill_claim_receipt_retention() {
    // Deletes the oldest completed bundles down to the count.
    let scratch = Scratch::new("claim-delete");
    let run = scratch.fill();
    fs::write(scratch.receipts().join(&run).join("1.json"), "{}").expect("a sidecar");
    let second = scratch.plan(None);
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));
    assert_eq!(receipt_count(&scratch.receipts()), 50);
    assert!(!scratch.receipts().join(format!("{run}.jsonl")).exists());
    assert!(
        !scratch.receipts().join(&run).exists(),
        "the run directory goes with its receipt"
    );
    assert!(
        !scratch
            .receipts()
            .join(format!("{run}-copy00.jsonl"))
            .exists()
    );

    // A receipt that has not ended (no `parley.end`) is not deleted.
    let scratch = Scratch::new("claim-incomplete");
    let run = scratch.fill();
    let copy = scratch.receipts().join(format!("{run}-copy00.jsonl"));
    let text = fs::read_to_string(&copy).expect("a copy");
    let mut unended = String::new();
    for line in text
        .lines()
        .filter(|line| !line.contains("\"event\":\"end\""))
    {
        unended.push_str(line);
        unended.push('\n');
    }
    assert_ne!(unended, text, "the copy had an end line");
    fs::write(&copy, unended).expect("an incomplete receipt");
    let second = scratch.plan(None);
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));
    assert!(copy.exists(), "an incomplete receipt was deleted");
    assert!(
        !scratch
            .receipts()
            .join(format!("{run}-copy01.jsonl"))
            .exists()
    );

    // A receipt whose directory holds the selected input is kept.
    let scratch = Scratch::new("claim-input");
    let run = scratch.fill();
    let input = scratch.receipts().join(&run).join("input.json");
    fs::copy(backlog(), &input).expect("an input in the run directory");
    let second = scratch.plan_from(input.to_str().expect("UTF-8"));
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));
    assert!(scratch.receipts().join(format!("{run}.jsonl")).is_file());
    assert!(input.is_file(), "the selected input was deleted");
    assert_eq!(receipt_count(&scratch.receipts()), 50, "the next oldest go");

    // An input path it cannot trace defers the pass: nothing is deleted.
    let scratch = Scratch::new("claim-defer");
    scratch.fill();
    let second = scratch.plan_from("missing/bundle.json");
    assert_eq!(
        receipt_count(&scratch.receipts()),
        52,
        "{}",
        explain(&second)
    );
    let step = scratch
        .retention_step_of(&second)
        .unwrap_or_else(|| panic!("no retention step: {}", explain(&second)));
    assert_eq!(step["decision"], "retention deferred", "{step}");
}

/// With `TASKALISK_RECEIPT_ARCHIVE` an absolute directory outside the
/// working directory, retention moves the bundles it would delete there and
/// deletes none, and its step says `retention: archived N receipt
/// bundle(s)` with `detail.archived` and `detail.kept`; a relative path, one
/// holding `..`, one inside the working directory, or one that cannot be
/// created keeps every receipt and says `retention: kept every receipt;
/// ...`; an existing archive entry is never overwritten, and the bundle
/// stays; nothing prunes the archive.
#[test]
fn skill_claim_receipt_archive() {
    let scratch = Scratch::new("claim-archive");
    let run = scratch.fill();
    let archive = scratch.root.join("archive");
    fs::create_dir_all(&archive).expect("the archive");
    // An entry already in the archive under the oldest bundle's name.
    let existing = archive.join(format!("{run}.jsonl"));
    fs::write(&existing, "kept as it was\n").expect("an archive entry");
    let second = scratch.plan(Some(&archive));
    assert_eq!(second.status.code(), Some(0), "{}", explain(&second));
    assert_eq!(
        fs::read_to_string(&existing).expect("the entry"),
        "kept as it was\n",
        "an archive entry was overwritten"
    );
    assert!(
        scratch.receipts().join(format!("{run}.jsonl")).is_file(),
        "a bundle that cannot be moved stays in place"
    );
    let step = scratch.retention_step(&second);
    let decision = step["decision"].as_str().expect("a decision");
    assert!(
        decision.starts_with("retention: archived ") && decision.ends_with(" receipt bundle(s)"),
        "{step}"
    );
    assert!(
        step["detail"]["kept"]
            .as_array()
            .is_some_and(|kept| kept.iter().any(|k| k["receipt"] == format!("{run}.jsonl"))),
        "{step}"
    );
    let archived = step["detail"]["archived"].as_array().expect("archived");
    assert!(!archived.is_empty(), "{step}");
    for name in archived {
        let name = name.as_str().expect("a name");
        assert!(archive.join(name).is_file(), "{name}");
        assert!(!scratch.receipts().join(name).exists(), "{name}");
    }
    // Nothing prunes the archive: a later run keeps what it holds.
    let held = receipt_count(&archive);
    let third = scratch.plan(Some(&archive));
    assert_eq!(third.status.code(), Some(0), "{}", explain(&third));
    assert!(receipt_count(&archive) >= held, "the archive was pruned");

    for (name, path, reason) in [
        (
            "claim-relative",
            PathBuf::from("../archive"),
            "the archive path is not absolute",
        ),
        (
            "claim-dotdot",
            PathBuf::from("ROOT/work/../archive"),
            "the archive path is not absolute",
        ),
        (
            "claim-inside",
            PathBuf::from("ROOT/work/archive"),
            "the archive is inside the working directory",
        ),
        (
            "claim-uncreatable",
            PathBuf::from("ROOT/file/archive"),
            "the archive is not writable",
        ),
    ] {
        let scratch = Scratch::new(name);
        scratch.fill();
        fs::write(scratch.root.join("file"), "a file").expect("a file");
        let path = path
            .to_str()
            .expect("UTF-8")
            .replace("ROOT", scratch.root.to_str().expect("UTF-8"));
        let second = scratch.plan(Some(Path::new(&path)));
        assert_eq!(second.status.code(), Some(0), "{}", explain(&second));
        assert_eq!(receipt_count(&scratch.receipts()), 52, "{name}: none moved");
        let step = scratch.retention_step(&second);
        assert_eq!(
            step["decision"],
            format!("retention: kept every receipt; {reason}"),
            "{name}"
        );
    }
}
