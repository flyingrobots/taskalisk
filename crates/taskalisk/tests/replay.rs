//! Capturing a live plan's observation bundle and replanning from it with
//! reads disabled (flyingrobots/taskalisk#59), against the fake `gh`
//! (`tests/fake_gh.py`) and a temporary git repository, as `tests/cli.rs`
//! runs the binary.
//!
//! "Reads disabled" is proven, not assumed: a replay runs with a `gh` and a
//! `git` first on `PATH` that log every call, and both logs stay empty.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use issue_dag_bundle::{Evaluator, evaluate, load_for_ranking};
use serde_json::{Value, json};

mod fixture_executable;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A token value no adapter needs, planted where the bundle would carry it.
const TOKEN: &str = "zz9tok0123";

const PLAN_STATE: &str = include_str!("../../../tests/fixtures/live/plan.json");
const RICH_STATE: &str = include_str!("../../../tests/fixtures/live/rich.json");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

/// A fake GitHub, a git repository, and a `bin/` whose `gh` and `git` log
/// every call and answer nothing, for runs that must read nothing.
struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(state: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-replay-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).expect("a temporary directory");
        fs::create_dir_all(dir.join("noread")).expect("a temporary directory");
        let dir = dir.canonicalize().expect("a canonical directory");
        let script = |path: PathBuf, text: String| fixture_executable::write(&path, text, 0o755);
        script(
            dir.join("bin/gh"),
            format!(
                "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
                root().join("tests/fake_gh.py").display()
            ),
        );
        // The same fake gh, and a git that logs and fails: a replay that
        // reached either would leave a line in its log.
        script(
            dir.join("noread/gh"),
            format!(
                "#!/bin/sh\nexec python3 '{}' \"$@\"\n",
                root().join("tests/fake_gh.py").display()
            ),
        );
        script(
            dir.join("noread/git"),
            format!(
                "#!/bin/sh\necho \"git $*\" >> '{}'\nexit 1\n",
                dir.join("git.log").display()
            ),
        );
        fs::write(dir.join("state.json"), state).expect("the state");
        fs::write(dir.join("log"), "").expect("the gh log");
        fs::write(dir.join("git.log"), "").expect("the git log");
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
            &["branch", "task/2-home-two"],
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

    fn repo(&self) -> String {
        self.dir.join("repo").to_str().expect("UTF-8").to_owned()
    }

    /// The binary, run from `cwd` under the fixture, with `bin` first on
    /// `PATH`, and `env` set.
    fn run(&self, bin: &str, cwd: &str, args: &[&str], env: &[(&str, &str)]) -> Run {
        let cwd = self.dir.join(cwd);
        fs::create_dir_all(&cwd).expect("the working directory");
        let mut path = self.dir.join(bin).into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .current_dir(&cwd)
            .env("PATH", path)
            .env("FAKE_GH_STATE", self.dir.join("state.json"))
            .env("FAKE_GH_LOG", self.dir.join("log"))
            .stdin(Stdio::null())
            .args(args);
        for name in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ] {
            command.env_remove(name);
        }
        for (key, value) in env {
            command.env(key, value);
        }
        let output = command.output().expect("the binary runs");
        Run { output, cwd }
    }

    /// A live plan of the fixture's repository.
    fn live(&self, cwd: &str, args: &[&str]) -> Run {
        let repo = self.repo();
        let mut all = vec!["plan", "--repo", repo.as_str()];
        all.extend_from_slice(args);
        self.run("bin", cwd, &all, &[])
    }

    /// A replay with reads disabled: the logging `gh` and `git` first on
    /// `PATH`, both logs emptied first.
    fn replay(&self, cwd: &str, args: &[&str]) -> Run {
        fs::write(self.dir.join("log"), "").expect("the gh log");
        fs::write(self.dir.join("git.log"), "").expect("the git log");
        let mut all = vec!["plan"];
        all.extend_from_slice(args);
        self.run("noread", cwd, &all, &[])
    }

    /// What the replay's `gh` and `git` were asked, which must be nothing.
    fn reads(&self) -> String {
        fs::read_to_string(self.dir.join("log")).expect("the gh log")
            + &fs::read_to_string(self.dir.join("git.log")).expect("the git log")
    }

    /// Changes the fake GitHub's state with `change`.
    fn change(&self, change: impl FnOnce(&mut Value)) {
        let path = self.dir.join("state.json");
        let mut state: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("the state")).expect("JSON");
        change(&mut state);
        fs::write(&path, state.to_string()).expect("the state");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct Run {
    output: Output,
    cwd: PathBuf,
}

impl Run {
    fn status(&self) -> i32 {
        self.output.status.code().expect("an exit status")
    }

    fn stdout(&self) -> Vec<Value> {
        parse(&self.output.stdout)
    }

    fn stderr(&self) -> Vec<Value> {
        parse(&self.output.stderr)
    }

    fn receipt(&self) -> Vec<Value> {
        let boot = &self.stdout()[0];
        let path = boot["paths"]["receipt"].as_str().expect("a receipt path");
        parse(&fs::read(path).expect("the receipt"))
    }

    /// The receipt directory, `.parley/receipts/`.
    fn receipts(&self) -> PathBuf {
        self.cwd.join(".parley/receipts")
    }

    /// The receipt step that records the capture.
    fn capture(&self) -> Value {
        self.receipt()
            .into_iter()
            .find(|l| l["detail"]["bundle"]["path"].is_string())
            .unwrap_or_else(|| panic!("no capture step: {}", self.explain()))["detail"]
            .clone()
    }

    /// A captured file, by the path the capture step names.
    fn captured(&self, which: &str) -> PathBuf {
        let detail = self.capture();
        self.receipts()
            .join(detail[which]["path"].as_str().expect("a path"))
    }

    fn explain(&self) -> String {
        format!(
            "exit {:?}\nstdout:\n{}\nstderr:\n{}",
            self.output.status.code(),
            String::from_utf8_lossy(&self.output.stdout),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }

    fn errors(&self) -> Vec<Value> {
        self.stderr()
            .into_iter()
            .filter(|l| l["_schema"]["id"] == "parley.error")
            .collect()
    }
}

fn parse(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .expect("UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect()
}

fn schema(line: &Value) -> &str {
    line["_schema"]["id"].as_str().unwrap_or_default()
}

/// What a plan decided, without what only a display shows (titles, URLs,
/// branches) and without the run's envelope: the plan line's outcome,
/// frontier and batch, and each node, edge, wave, batch and finding line.
fn decided(lines: &[Value]) -> Vec<Value> {
    /// What only a display shows, at any depth.
    fn strip(value: &mut Value) {
        match value {
            Value::Object(object) => {
                for key in ["title", "url", "recoverable_branches"] {
                    object.remove(key);
                }
                object.values_mut().for_each(strip);
            }
            Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    lines
        .iter()
        .filter(|l| {
            schema(l).starts_with("taskalisk.")
                && !matches!(schema(l), "taskalisk.rendering" | "taskalisk.artifact")
        })
        .map(|l| {
            let mut l = l.clone();
            let object = l.as_object_mut().expect("an object");
            // The envelope, and the plan line's digest of the shown document.
            for key in ["t", "seq", "run", "artifact_hash"] {
                object.remove(key);
            }
            strip(&mut l);
            l
        })
        .collect()
}

/// Two plans decided the same, line by line.
fn assert_same_plan(replayed: &[Value], captured: &[Value]) {
    let (replayed, captured) = (decided(replayed), decided(captured));
    for (r, c) in replayed.iter().zip(&captured) {
        assert_eq!(r.to_string(), c.to_string(), "a line differs");
    }
    assert_eq!(
        replayed.len(),
        captured.len(),
        "the number of lines differs"
    );
}

fn validate(lines: &[Value]) {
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

fn evaluator() -> Evaluator {
    Evaluator {
        name: "taskalisk".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

#[test]
fn a_capture_writes_the_bundle_the_plan_was_made_from() {
    let fixture = Fixture::new(RICH_STATE);
    let run = fixture.live("live", &["--capture-bundle"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let detail = run.capture();
    let run_id = run.stdout()[0]["run"]
        .as_str()
        .expect("a run id")
        .to_owned();
    // Beside the receipt, in the run's own directory, which retention
    // deletes with it, and which .parley/.gitignore keeps out of git.
    assert_eq!(detail["bundle"]["path"], format!("{run_id}/bundle.json"));
    assert_eq!(
        detail["evaluation"]["path"],
        format!("{run_id}/evaluation.json")
    );
    let text = fs::read_to_string(run.captured("bundle")).expect("the bundle");
    assert_eq!(
        detail["bundle"]["sha256"].as_str().map(str::len),
        Some(64),
        "{detail}"
    );
    // The bundle loader reads it, and it holds every slot the run reads
    // (OB14): an offline plan from it is not missing anything.
    let (bundle, _) = load_for_ranking(&text).expect("a bundle");
    assert_eq!(bundle.parameters.home.to_string(), "flyingrobots/geordi");
    let record = evaluate(&text, &evaluator()).expect("every slot the run reads");
    assert_eq!(record.result()["outcome"], "planned");
    // The evaluation record retains the bundle, whole.
    let saved: Value =
        serde_json::from_str(&fs::read_to_string(run.captured("evaluation")).expect("the record"))
            .expect("JSON");
    assert_eq!(saved["record"], "taskalisk-evaluation/1");
    assert_eq!(
        saved["observations"]["value"],
        serde_json::from_str::<Value>(&text).expect("JSON")
    );
    assert_eq!(&saved["result"], record.result());
    // The receipt itself still holds no issue body.
    let receipt = fs::read_to_string(run.stdout()[0]["paths"]["receipt"].as_str().expect("path"))
        .expect("the receipt");
    assert!(!receipt.contains("```yaml"), "a body reached the receipt");
    // The bundle does: it is the run's whole input.
    assert!(text.contains("```yaml"));
    // But never a stranger's body: it is not read (threat model C3, C15).
    let value: Value = serde_json::from_str(&text).expect("JSON");
    let stranger = &value["observations"]["issues"]["flyingrobots/geordi#77"]["value"];
    assert_eq!(stranger["author_association"], "NONE", "{stranger}");
    assert!(stranger.get("body").is_none(), "{stranger}");
}

#[test]
fn version_three_live_plan_replays_a_held_task_in_a_mixed_graph() {
    let profile = "issue-dag-planning/3";
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    state["issues"]["flyingrobots/echo#5"]["state"] = json!("closed");
    let body = &mut state["issues"]["flyingrobots/geordi#1"]["body"];
    *body = json!(body.as_str().expect("task body").replace(
        ".dag: issue-dag/2",
        ".dag: issue-dag/3\n.deferred: waiting for an operator",
    ));
    let fixture = Fixture::new(&state.to_string());
    let live = fixture.live(
        "v3-live",
        &["--capture-bundle", "--profile", profile, "--emit-roadmap"],
    );
    assert_eq!(live.status(), 0, "{}", live.explain());
    let lines = live.stdout();
    let plan = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.plan")
        .expect("plan");
    assert_eq!(plan["ok"], true);
    assert_eq!(plan["_schema"]["version"], "1.2.0");
    assert_eq!(plan["planning_profile"], profile);
    assert_eq!(plan["source"]["schema"], "issue-dag/3");
    assert_eq!(
        plan["source"]["formats"],
        json!(["issue-dag/2", "issue-dag/3"])
    );
    assert!(
        plan["frontier"]
            .as_array()
            .unwrap()
            .contains(&json!("flyingrobots/geordi#1"))
    );
    assert!(
        !plan["batch"]
            .as_array()
            .unwrap()
            .contains(&json!("flyingrobots/geordi#1"))
    );
    validate(&lines);

    let assert_roadmap = |output: &[Value]| {
        let roadmap = output
            .iter()
            .find(|row| row["format"] == "roadmap")
            .expect("roadmap rendering")["text"]
            .as_str()
            .expect("roadmap text");
        assert!(roadmap.contains(&format!("Planning profile `{profile}`")));
        assert!(roadmap.contains(&format!(
            "`taskalisk plan [--root <ref>] --profile {profile} --emit-roadmap`"
        )));
        assert!(!roadmap.contains("Estimated critical path"));
    };
    assert_roadmap(&lines);

    let record: Value = serde_json::from_str(
        &fs::read_to_string(live.captured("evaluation")).expect("saved evaluation"),
    )
    .expect("record JSON");
    assert_eq!(record["profile"], profile);
    assert_eq!(record["formats"], json!(["issue-dag/2", "issue-dag/3"]));
    assert_eq!(
        record["observations"]["value"]["bundle"],
        "taskalisk-mixed-format-observations/1"
    );
    for (name, flag) in [("bundle", "--from-bundle"), ("evaluation", "--from-record")] {
        let path = live.captured(name);
        let offline = fixture.replay(
            name,
            &[flag, path.to_str().expect("input path"), "--emit-roadmap"],
        );
        assert_eq!(offline.status(), 0, "{}", offline.explain());
        assert_eq!(fixture.reads(), "", "replay called gh or git");
        let offline = offline.stdout();
        assert_same_plan(&offline, &lines);
        assert_roadmap(&offline);
        validate(&offline);
    }
}

#[test]
fn version_four_live_plan_replays_with_both_earlier_formats() {
    let profile = "issue-dag-planning/4";
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    state["issues"]["flyingrobots/echo#5"]["state"] = json!("closed");
    for (issue, declaration) in [
        (
            "flyingrobots/geordi#1",
            ".dag: issue-dag/4\n.holds: [inventory/readers]\n.deferred: waiting for an operator",
        ),
        ("flyingrobots/geordi#2", ".dag: issue-dag/3"),
    ] {
        let body = &mut state["issues"][issue]["body"];
        *body = json!(
            body.as_str()
                .expect("task body")
                .replace(".dag: issue-dag/2", declaration)
        );
    }
    let fixture = Fixture::new(&state.to_string());
    let live = fixture.live("live", &["--capture-bundle", "--profile", profile]);
    assert_eq!(live.status(), 0, "{}", live.explain());
    let lines = live.stdout();
    let plan = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.plan")
        .expect("plan");
    let formats = json!(["issue-dag/2", "issue-dag/3", "issue-dag/4"]);
    assert_eq!(plan["_schema"]["version"], "1.3.0");
    assert_eq!(plan["planning_profile"], profile);
    assert_eq!(plan["source"]["formats"], formats);
    assert_eq!(plan["source"]["schema"], "issue-dag/4");
    let held = json!("flyingrobots/geordi#1");
    assert!(
        plan["frontier"]
            .as_array()
            .expect("frontier")
            .contains(&held)
    );
    assert!(!plan["batch"].as_array().expect("batch").contains(&held));
    validate(&lines);

    let record: Value =
        serde_json::from_slice(&fs::read(live.captured("evaluation")).expect("saved evaluation"))
            .expect("record JSON");
    assert_eq!(record["profile"], profile);
    assert_eq!(record["formats"], formats);
    for (artifact, flag) in [("bundle", "--from-bundle"), ("evaluation", "--from-record")] {
        let path = live.captured(artifact);
        let replay = fixture.replay(artifact, &[flag, path.to_str().expect("input path")]);
        assert_eq!(replay.status(), 0, "{}", replay.explain());
        assert_eq!(fixture.reads(), "", "replay called gh or git");
        let replayed = replay.stdout();
        assert_same_plan(&replayed, &lines);
        validate(&replayed);
    }
}

#[test]
fn doctor_reports_a_version_four_resource_key_violation() {
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    let body = &mut state["issues"]["flyingrobots/geordi#1"]["body"];
    *body = json!(body.as_str().expect("task body").replace(
        ".dag: issue-dag/2",
        ".dag: issue-dag/4\n.holds: [inventory/`readers]",
    ));
    let fixture = Fixture::new(&state.to_string());
    let live = fixture.live(
        "bad-resources",
        &["--capture-bundle", "--profile", "issue-dag-planning/4"],
    );
    assert_eq!(live.status(), 2, "{}", live.explain());
    let bundle = live.captured("bundle");
    let doctor_replay = fixture.run(
        "noread",
        "doctor-v4",
        &["doctor", "--bundle", bundle.to_str().expect("bundle path")],
        &[],
    );
    let doctor_live = fixture.run(
        "bin",
        "doctor-v4-live",
        &[
            "doctor",
            "--repo",
            "flyingrobots/geordi",
            "--profile",
            "issue-dag-planning/4",
        ],
        &[],
    );
    let receipt = doctor_live.receipt();
    let input = receipt
        .iter()
        .find(|row| row["event"] == "receipt.inputs")
        .expect("doctor observation input");
    assert_eq!(
        input["inputs"][0]["sha256"],
        live.capture()["bundle"]["sha256"]
    );
    for doctor in [doctor_live, doctor_replay] {
        assert_eq!(doctor.status(), 1, "{}", doctor.explain());
        let lines = doctor.stdout();
        let subject = lines
            .iter()
            .find(|row| {
                row["subject"] == "flyingrobots/geordi#1" && schema(row) == "taskalisk.doctor.issue"
            })
            .expect("format error by issue");
        assert_eq!(subject["_schema"]["version"], "1.3.0");
        assert!(
            subject["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .any(|finding| finding["code"] == "format.L5" && finding["severity"] == "error")
        );
        validate(&lines);
    }
}

#[test]
fn doctor_audits_relationships_only_for_the_selected_formats() {
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    let body = &mut state["issues"]["flyingrobots/geordi#1"]["body"];
    *body = json!(body.as_str().expect("task body").replace(
        ".dag: issue-dag/2",
        ".dag: issue-dag/4\n.holds: [inventory/readers]",
    ));
    state["relationship_pages"]["blocked_by"]["flyingrobots/geordi#1"] =
        json!([["flyingrobots/echo#5", "flyingrobots/echo#5"]]);
    let fixture = Fixture::new(&state.to_string());
    for profile in ["issue-dag-planning/2", "issue-dag-planning/3"] {
        let doctor = fixture.run(
            "bin",
            profile,
            &[
                "doctor",
                "--repo",
                "flyingrobots/geordi",
                "--relationships",
                "--profile",
                profile,
            ],
            &[],
        );
        assert_eq!(doctor.status(), 1, "{}", doctor.explain());
        let lines = doctor.stdout();
        let subject = lines
            .iter()
            .find(|row| row["subject"] == "flyingrobots/geordi#1")
            .expect("doctor issue");
        let findings = subject["findings"].as_array().expect("findings");
        assert!(
            findings
                .iter()
                .any(|finding| finding["code"] == "version.P3")
        );
        assert!(
            findings
                .iter()
                .all(|finding| finding["family"] != "body" && finding["family"] != "relationship")
        );
        assert!(
            !fixture
                .reads()
                .contains("repos/flyingrobots/geordi/issues/1/dependencies/blocked_by?")
        );
        validate(&lines);
    }

    fixture.change(|state| {
        state["relationship_pages"]["blocked_by"]["flyingrobots/geordi#1"] = json!([[]]);
    });
    let doctor = fixture.run(
        "bin",
        "doctor-v4-audit",
        &[
            "doctor",
            "--repo",
            "flyingrobots/geordi",
            "--relationships",
            "--profile",
            "issue-dag-planning/4",
        ],
        &[],
    );
    assert_eq!(doctor.status(), 0, "{}", doctor.explain());
    let lines = doctor.stdout();
    let subject = lines
        .iter()
        .find(|row| row["subject"] == "flyingrobots/geordi#1")
        .expect("doctor issue");
    assert!(
        subject["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| { finding["code"] == "taskalisk.relationship-drift" })
    );
    assert!(
        fixture
            .reads()
            .contains("repos/flyingrobots/geordi/issues/1/dependencies/blocked_by?")
    );
    validate(&lines);
}

#[test]
fn the_legacy_profile_reports_how_to_plan_a_version_three_issue() {
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    let body = &mut state["issues"]["flyingrobots/geordi#1"]["body"];
    *body = json!(body.as_str().expect("task body").replace(
        ".dag: issue-dag/2",
        ".dag: issue-dag/3\n.deferred: waiting for an operator",
    ));
    let fixture = Fixture::new(&state.to_string());
    let legacy = fixture.live("legacy-plan", &[]);
    assert_eq!(legacy.status(), 2, "{}", legacy.explain());
    let lines = legacy.stdout();
    let finding = lines
        .iter()
        .find(|row| {
            row["code"] == "frontmatter.violation" && row["subject"] == "flyingrobots/geordi#1"
        })
        .expect("version finding");
    assert_eq!(
        finding["message"],
        "the selected profile does not admit issue-dag/3. Use issue-dag-planning/3 to plan this document"
    );
}

#[test]
fn doctor_describes_a_version_three_format_error_from_a_bundle() {
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    let body = &mut state["issues"]["flyingrobots/geordi#1"]["body"];
    *body = json!(body.as_str().expect("task body").replace(
        ".dag: issue-dag/2",
        ".dag: issue-dag/3\n.deferred: []\n.invalid: true",
    ));
    let fixture = Fixture::new(&state.to_string());
    let live = fixture.live(
        "format-error",
        &["--capture-bundle", "--profile", "issue-dag-planning/3"],
    );
    let bundle = live.captured("bundle");
    let doctor = fixture.run(
        "noread",
        "doctor-v3",
        &["doctor", "--bundle", bundle.to_str().expect("bundle path")],
        &[],
    );
    assert_eq!(doctor.status(), 1, "{}", doctor.explain());
    let lines = doctor.stdout();
    let subject = lines
        .iter()
        .find(|row| {
            row["subject"] == "flyingrobots/geordi#1" && schema(row) == "taskalisk.doctor.issue"
        })
        .expect("format error by issue");
    assert_eq!(subject["_schema"]["version"], "1.2.0");
    assert!(
        subject["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| finding["code"] == "format.V13")
    );
    let unknown_key = subject["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == "format.V2")
        .expect("unknown format key");
    assert_eq!(
        unknown_key["message"],
        "a key is not defined by the declared frontmatter format"
    );
    validate(&lines);
}

#[test]
fn explanation_uses_the_version_three_batch_order() {
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    for (number, status) in [(1, ""), (2, ".status: active\n")] {
        let issue = format!("flyingrobots/geordi#{number}");
        state["issues"][issue.as_str()]["body"] = json!(format!(
            "```yaml\n.dag: issue-dag/2\n.id: {issue}\n.kind: task\n.type: task\n.blocked_by: []\n.holds: [shared]\n{status}```\n"
        ));
    }
    let fixture = Fixture::new(&state.to_string());
    let flags = [
        "--profile",
        "issue-dag-planning/3",
        "--root",
        "flyingrobots/geordi#1",
        "--root",
        "flyingrobots/geordi#2",
    ];
    let live = fixture.live("v3-order", &flags);
    assert_eq!(live.status(), 0, "{}", live.explain());
    let lines = live.stdout();
    let plan = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.plan")
        .expect("plan");
    assert_eq!(plan["batch"], json!(["flyingrobots/geordi#1"]));

    let explanation = fixture.live(
        "v3-explain",
        &[&flags[..], &["--explain", "flyingrobots/geordi#1"]].concat(),
    );
    assert_eq!(explanation.status(), 0, "{}", explanation.explain());
    let lines = explanation.stdout();
    let subject = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.explanation")
        .expect("explanation");
    assert_eq!(subject["in_batch"], true);
}

#[test]
fn explanation_does_not_attribute_a_deferral_to_an_absent_status() {
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    state["issues"]["flyingrobots/echo#5"]["state"] = json!("closed");
    let body = &mut state["issues"]["flyingrobots/geordi#1"]["body"];
    *body = json!(
        body.as_str()
            .expect("task body")
            .replace(".dag: issue-dag/2", ".dag: issue-dag/3\n.deferred: Waiting",)
    );
    let fixture = Fixture::new(&state.to_string());
    let run = fixture.live(
        "v3-deferred-explanation",
        &[
            "--profile",
            "issue-dag-planning/3",
            "--explain",
            "flyingrobots/geordi#1",
        ],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let subject = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.explanation")
        .expect("explanation");
    assert_eq!(subject["status"], "not_dispatchable");
    assert_eq!(subject["on_frontier"], true);
    assert_eq!(subject["in_batch"], false);
    assert!(subject.get("dispatch_hold").is_none(), "{subject}");
    validate(&lines);
}

#[test]
fn weighted_live_plan_preserves_both_paths_through_bundle_and_record_replay() {
    let profile = "taskalisk/weighted-critical-path/1";
    let mut state: Value = serde_json::from_str(PLAN_STATE).expect("fixture state");
    let body = &mut state["issues"]["flyingrobots/geordi#2"]["body"];
    *body = json!(body.as_str().expect("task body").replace(
        "area: notes are free",
        ".size_hours: 8\narea: notes are free",
    ));
    let fixture = Fixture::new(&state.to_string());
    let old = fixture.live("old-plan", &["--capture-bundle"]);
    assert_eq!(old.status(), 0, "{}", old.explain());
    let old_lines = old.stdout();
    let old_plan = old_lines
        .iter()
        .find(|row| schema(row) == "taskalisk.plan")
        .expect("plan");

    let live = fixture.live("weighted-plan", &["--capture-bundle", "--profile", profile]);
    assert_eq!(live.status(), 0, "{}", live.explain());
    let lines = live.stdout();
    let plan = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.plan")
        .expect("plan");
    assert_eq!(
        plan["metrics"]["critical_path"],
        old_plan["metrics"]["critical_path"]
    );
    assert_eq!(old_plan["_schema"]["version"], "1.0.0");
    assert_eq!(plan["_schema"]["version"], "1.1.0");
    assert_eq!(plan["planning_profile"], profile);
    assert_eq!(plan["metrics"]["critical_path_length"], 3);
    assert_eq!(
        plan["metrics"]["weighted_critical_path"],
        json!([
            "flyingrobots/echo#5",
            "flyingrobots/geordi#1",
            "flyingrobots/geordi#2",
        ])
    );
    assert_eq!(plan["metrics"]["weighted_critical_path_hours"], 10);
    assert_eq!(plan["metrics"]["default_size_hours"], 1);
    assert_eq!(plan["batch"], old_plan["batch"]);
    validate(&lines);

    let record: Value = serde_json::from_str(
        &fs::read_to_string(live.captured("evaluation")).expect("saved evaluation"),
    )
    .expect("record JSON");
    assert_eq!(record["profile"], profile);
    assert_eq!(
        record["observations"]["value"]["bundle"],
        "taskalisk-weighted-observations/1"
    );
    assert_eq!(record["observations"]["value"]["profile"], profile);
    assert_eq!(record["result"]["weighted_critical_path_hours"], 10);
    for (name, flag) in [("bundle", "--from-bundle"), ("evaluation", "--from-record")] {
        let path = live.captured(name);
        let offline = fixture.replay(name, &[flag, path.to_str().expect("input path")]);
        assert_eq!(offline.status(), 0, "{}", offline.explain());
        assert_eq!(fixture.reads(), "", "replay called gh or git");
        let offline = offline.stdout();
        assert_same_plan(&offline, &lines);
        validate(&offline);
    }
}

#[test]
fn weighted_frontier_keeps_the_batch_in_dispatch_score_order() {
    let fixture = Fixture::new(PLAN_STATE);
    let original = root().join(
        "tests/fixtures/issue-dag/corpus/cases/graph/s2-pull-request-overrides-blocked/bundle.json",
    );
    let mut bundle: Value =
        serde_json::from_str(&fs::read_to_string(original).expect("original bundle"))
            .expect("JSON");
    bundle["bundle"] = json!("taskalisk-weighted-observations/1");
    bundle["profile"] = json!("taskalisk/weighted-critical-path/1");
    bundle["observations"]["home_open_pull_requests"]["value"] = json!([]);
    bundle["observations"]["home_open_issues"]["value"] = json!(["o/r#1", "o/r#2"]);
    let issues = &mut bundle["observations"]["issues"];
    let mut task = issues["o/r#1"].clone();
    let text = "```yaml\n.dag: issue-dag/2\n.id: o/r#1\n.kind: task\n.type: feature\n.blocked_by: []\n```\n";
    task["value"]["body"]["value"]["text"] = json!(text);
    issues["o/r#1"] = task.clone();
    task["value"]["address"] = json!("o/r#2");
    task["value"]["body"]["value"]["text"] = json!(
        text.replace("o/r#1", "o/r#2")
            .replace(".type: feature\n", ".type: feature\n.size_hours: 8\n")
    );
    issues["o/r#2"] = task;
    let path = fixture.dir.join("weighted-ordered-batch.json");
    fs::write(&path, bundle.to_string()).expect("write the bundle");
    let run = fixture.replay(
        "weighted-batch",
        &["--from-bundle", path.to_str().expect("path")],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let plan = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.plan")
        .expect("plan");
    let batch = lines
        .iter()
        .find(|row| schema(row) == "taskalisk.batch")
        .expect("batch");
    assert_eq!(plan["frontier"], json!(["o/r#2", "o/r#1"]));
    assert_eq!(plan["batch"], json!(["o/r#1", "o/r#2"]));
    assert_eq!(batch["members"][0]["priority_score"], 10);
    assert_eq!(batch["members"][1]["priority_score"], 10);
    assert_eq!(fixture.reads(), "");
    validate(&lines);
}

#[test]
fn weighted_roadmap_records_profile_depth_units_and_regeneration() {
    let fixture = Fixture::new(PLAN_STATE);
    let profile = "taskalisk/weighted-critical-path/1";
    let live = fixture.live(
        "weighted-roadmap",
        &["--profile", profile, "--emit-roadmap"],
    );
    assert_eq!(live.status(), 0, "{}", live.explain());
    let lines = live.stdout();
    let roadmap = lines
        .iter()
        .find(|row| row["format"] == "roadmap")
        .expect("roadmap rendering")["text"]
        .as_str()
        .expect("roadmap text");
    assert!(roadmap.contains(&format!("Planning profile `{profile}`")));
    assert!(roadmap.contains(&format!(
        "`taskalisk plan [--root <ref>] --profile {profile} --emit-roadmap`"
    )));
    assert!(roadmap.contains("| Depth (hours) |"));
    assert!(roadmap.contains("| Estimated critical path (3 hours) |"));
    validate(&lines);
}

#[test]
fn replay_discovery_names_each_supported_plan_schema_version() {
    let fixture = Fixture::new(PLAN_STATE);
    let help = fixture.replay("replay-help", &["--from-bundle", "unused.json", "--help"]);
    assert_eq!(help.status(), 0, "{}", help.explain());
    let lines = help.stdout();
    let versions: Vec<_> = lines
        .iter()
        .filter(|line| schema(line) == "parley.schema" && line["id"] == "taskalisk.plan")
        .map(|line| line["version"].as_str().expect("schema version"))
        .collect();
    assert_eq!(
        versions,
        ["1.0.0", "1.1.0", "1.2.0", "1.3.0", "1.4.0", "1.5.0"]
    );
    assert_eq!(fixture.reads(), "");
    validate(&lines);
}

#[test]
fn tools_consume_the_observations_captured_by_a_weighted_plan() {
    let profile = "taskalisk/weighted-critical-path/1";
    let fixture = Fixture::new(PLAN_STATE);
    let captured = fixture.live("weighted", &["--capture-bundle", "--profile", profile]);
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    let path = captured.captured("bundle");
    let path = path.to_str().expect("bundle path");
    let compare = fixture.run(
        "noread",
        "compare",
        &[
            "compare-plans",
            "--from-bundle",
            path,
            "--before",
            "issue-dag-planning/2",
            "--after",
            profile,
        ],
        &[],
    );
    assert_eq!(compare.status(), 0, "{}", compare.explain());
    let doctor = fixture.run("noread", "doctor", &["doctor", "--bundle", path], &[]);
    assert_eq!(doctor.status(), 0, "{}", doctor.explain());
    assert!(
        doctor
            .stdout()
            .iter()
            .any(|row| schema(row) == "taskalisk.doctor")
    );
}

#[test]
fn weighted_replay_refuses_profile_overrides_and_disagreeing_retained_identities() {
    let profile = "taskalisk/weighted-critical-path/1";
    let fixture = Fixture::new(PLAN_STATE);
    let captured = fixture.live("weighted", &["--capture-bundle", "--profile", profile]);
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    let path = captured.captured("bundle");
    let override_attempt = fixture.replay(
        "override",
        &[
            "--from-bundle",
            path.to_str().expect("path"),
            "--profile",
            "issue-dag-planning/2",
        ],
    );
    assert_eq!(
        override_attempt.status(),
        3,
        "{}",
        override_attempt.explain()
    );
    assert!(
        override_attempt
            .explain()
            .contains("--profile cannot be given")
    );
    assert_eq!(fixture.reads(), "");

    let mut record: Value = serde_json::from_str(
        &fs::read_to_string(captured.captured("evaluation")).expect("saved evaluation"),
    )
    .expect("record JSON");
    record["observations"]["value"]["profile"] = json!("issue-dag-planning/2");
    let path = fixture.dir.join("mismatched-evaluation.json");
    fs::write(&path, record.to_string()).expect("save mismatched record");
    let mismatched = fixture.replay("mismatch", &["--from-record", path.to_str().expect("path")]);
    assert_eq!(mismatched.status(), 2, "{}", mismatched.explain());
    assert_eq!(mismatched.errors()[0]["code"], "evaluation.invalid");
    assert_eq!(mismatched.errors()[0]["detail"]["at"], "profile");
    assert_eq!(fixture.reads(), "");
}

#[test]
fn capture_is_off_by_default() {
    let fixture = Fixture::new(RICH_STATE);
    let run = fixture.live("live", &[]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    // The run's own directory holds its build artifacts
    // (flyingrobots/taskalisk#234), and no capture.
    let receipts = run.receipts();
    let captured: Vec<PathBuf> = fs::read_dir(&receipts)
        .expect("the receipts")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.is_dir())
        .flat_map(|dir| ["bundle.json", "evaluation.json"].map(|name| dir.join(name)))
        .filter(|p| p.exists())
        .collect();
    assert!(captured.is_empty(), "nothing captured: {captured:?}");
}

#[test]
fn a_replay_with_reads_disabled_gives_the_captured_plan_after_live_state_changed() {
    let fixture = Fixture::new(RICH_STATE);
    let captured = fixture.live("live", &["--sem-capacity", "gpu=1", "--capture-bundle"]);
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    let bundle = captured.captured("bundle");

    // Live state moves on: the first frontier task closes.
    fixture.change(|state| {
        state["issues"]["flyingrobots/geordi#3"]["state"] = json!("closed");
        state["issues"]["flyingrobots/geordi#3"]["state_reason"] = json!("completed");
    });
    let moved = fixture.live("moved", &["--sem-capacity", "gpu=1"]);
    assert_eq!(moved.status(), 0, "{}", moved.explain());
    assert_ne!(
        decided(&moved.stdout()),
        decided(&captured.stdout()),
        "the live plan changed"
    );

    let replay = fixture.replay(
        "replay",
        &["--from-bundle", bundle.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 0, "{}", replay.explain());
    assert_eq!(fixture.reads(), "", "a replay read gh or git");
    assert_same_plan(&replay.stdout(), &captured.stdout());
    let plan = &replay.stdout()[1];
    assert_eq!(schema(plan), "taskalisk.plan");
    assert_eq!(plan["frontier"], captured.stdout()[1]["frontier"]);
}

fn remote_review_fixture() -> Fixture {
    let fixture = Fixture::new(PLAN_STATE);
    fixture.change(|state| {
        state["collaborators"]["flyingrobots/echo"] = json!({"reviewer": "write"});
        state["collaborators"]["flyingrobots/geordi"] = json!({"reviewer": "write"});
        state["prs"] = json!([{
            "number": 8,
            "isDraft": true,
            "author": {"login": "reviewer"},
            "isCrossRepository": false,
            "closingIssuesReferences": [{
                "number": 1,
                "repository": {"name": "geordi", "owner": {"login": "flyingrobots"}},
            }],
        }]);
        state["prs_by_repo"]["flyingrobots/echo"] = json!([{
            "number": 8,
            "isDraft": false,
            "author": {"login": "reviewer"},
            "isCrossRepository": false,
            "closingIssuesReferences": [{
                "number": 5,
                "repository": {"name": "echo", "owner": {"login": "flyingrobots"}},
            }, {
                "number": 1,
                "repository": {"name": "geordi", "owner": {"login": "flyingrobots"}},
            }],
        }]);
    });
    fixture
}

#[test]
fn recorded_remote_pr_inventory_replays_and_missing_inventory_fails_closed() {
    let fixture = remote_review_fixture();
    let captured = fixture.live("cross-repo", &["--capture-bundle"]);
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    let bundle = captured.captured("bundle");
    let record = captured.captured("evaluation");
    let mut obs: Value = serde_json::from_slice(&fs::read(&bundle).expect("bundle")).expect("JSON");
    assert_eq!(obs["bundle"], "taskalisk-repository-pulls-observations/1");
    assert_eq!(obs["profile"], "taskalisk/cross-repository-pull-requests/1");
    assert_eq!(
        obs["observations"]["repository_open_pull_requests"]["flyingrobots/echo"]["value"][0]["repository"],
        "flyingrobots/echo",
    );
    for (i, flag, path) in [(0, "--from-bundle", &bundle), (1, "--from-record", &record)] {
        let replay = fixture.replay(
            &format!("remote-replay-{i}"),
            &[flag, path.to_str().expect("UTF-8")],
        );
        assert_eq!(replay.status(), 0, "{}", replay.explain());
        assert_eq!(fixture.reads(), "");
        let lines = replay.stdout();
        assert_same_plan(&lines, &captured.stdout());
        let home = lines
            .iter()
            .find(|line| line["event"] == "node" && line["id"] == "flyingrobots/geordi#1")
            .expect("home task");
        assert_eq!(home["_schema"]["version"], "1.1.0");
        assert_eq!(
            home["linked_open_prs"],
            json!([
                {"number": 8, "isDraft": true},
                {"number": 8, "isDraft": false, "repository": "flyingrobots/echo"},
            ])
        );
    }
    obs["observations"]["repository_open_pull_requests"]
        .as_object_mut()
        .expect("inventories")
        .remove("flyingrobots/echo");
    let missing = fixture.dir.join("missing-remote.json");
    fs::write(&missing, obs.to_string()).expect("tampered bundle");
    let replay = fixture.replay(
        "missing-remote",
        &["--from-bundle", missing.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(fixture.reads(), "");
    assert!(
        replay.errors().iter().any(|line| {
            line["code"] == "bundle.incomplete"
                && line["detail"]["missing"]
                    == json!(["repository_open_pull_requests", "flyingrobots/echo"])
        }),
        "{}",
        replay.explain()
    );
}

#[test]
fn a_recorded_remote_pr_inventory_rejects_duplicate_identities() {
    let fixture = remote_review_fixture();
    let mut duplicate = captured_bundle(&fixture);
    let pulls =
        duplicate["observations"]["repository_open_pull_requests"]["flyingrobots/echo"]["value"]
            .as_array_mut()
            .expect("the remote inventory");
    let mut conflicting = pulls[0].clone();
    conflicting["draft"] = json!(true);
    pulls.push(conflicting);
    let duplicate_path = fixture.dir.join("duplicate-remote.json");
    fs::write(&duplicate_path, duplicate.to_string()).expect("tampered bundle");
    let replay = fixture.replay(
        "duplicate-remote",
        &["--from-bundle", duplicate_path.to_str().expect("UTF-8")],
    );
    assert_eq!(
        replay.status(),
        2,
        "accepted duplicate PR identities: {}",
        replay.explain()
    );
    assert!(
        replay
            .errors()
            .iter()
            .any(|line| line["code"] == "bundle.invalid")
    );
    assert_eq!(fixture.reads(), "");
}

#[test]
fn a_replayed_plan_writes_lines_that_validate() {
    let fixture = Fixture::new(PLAN_STATE);
    let captured = fixture.live(
        "live",
        &["--root", "flyingrobots/geordi#9", "--capture-bundle"],
    );
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    let bundle = captured.captured("bundle");
    let replay = fixture.replay(
        "replay",
        &["--from-bundle", bundle.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 0, "{}", replay.explain());
    assert_eq!(fixture.reads(), "");
    validate(&replay.stdout());
    validate(&replay.receipt());
    // The receipt names the bundle as the run's declared input.
    let head = &replay.receipt()[0];
    assert_eq!(head["inputs"][0]["role"], "observations");
    assert_eq!(head["effects"]["network"], false);
}

#[test]
fn an_evaluation_record_replays_offline() {
    let fixture = Fixture::new(RICH_STATE);
    let captured = fixture.live("live", &["--capture-bundle"]);
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    let record = captured.captured("evaluation");
    fixture.change(|state| {
        state["issues"]["flyingrobots/geordi#3"]["state"] = json!("closed");
    });

    let replay = fixture.replay(
        "replay",
        &["--from-record", record.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 0, "{}", replay.explain());
    assert_eq!(fixture.reads(), "", "a replay read gh or git");
    assert_same_plan(&replay.stdout(), &captured.stdout());
    let step = replay
        .receipt()
        .into_iter()
        .find(|l| l["detail"]["replay"].is_string())
        .unwrap_or_else(|| panic!("no replay step: {}", replay.explain()));
    assert_eq!(step["detail"]["replay"], "reproduced");

    // A record whose result is not what its bundle plans: the difference
    // is reported, and no plan is written from it.
    let mut tampered: Value =
        serde_json::from_str(&fs::read_to_string(&record).expect("the record")).expect("JSON");
    tampered["result"]["batch"] = json!([]);
    let path = fixture.dir.join("tampered.json");
    fs::write(&path, tampered.to_string()).expect("a record");
    let replay = fixture.replay(
        "tampered",
        &["--from-record", path.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(replay.errors()[0]["code"], "evaluation.differs");
    assert!(
        replay
            .stdout()
            .iter()
            .all(|l| schema(l) != "taskalisk.plan")
    );
}

#[test]
fn a_record_that_did_not_retain_its_bundle_cannot_replay() {
    let fixture = Fixture::new(RICH_STATE);
    let live = fixture.live("live", &[]);
    assert_eq!(live.status(), 0, "{}", live.explain());
    let record = live
        .receipt()
        .into_iter()
        .find_map(|l| {
            (l["detail"]["record"]["record"] == "taskalisk-evaluation/1")
                .then(|| l["detail"]["record"].clone())
        })
        .expect("the receipt's record");
    let path = fixture.dir.join("unretained.json");
    fs::write(&path, record.to_string()).expect("a record");
    let replay = fixture.replay("replay", &["--from-record", path.to_str().expect("UTF-8")]);
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(fixture.reads(), "");
    assert_eq!(replay.errors()[0]["code"], "evaluation.unavailable");
    assert!(
        replay
            .stdout()
            .iter()
            .all(|l| schema(l) != "taskalisk.plan")
    );
}

/// A captured bundle as JSON, to take apart.
fn captured_bundle(fixture: &Fixture) -> Value {
    let captured = fixture.live("live", &["--capture-bundle"]);
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    serde_json::from_str(&fs::read_to_string(captured.captured("bundle")).expect("the bundle"))
        .expect("JSON")
}

#[test]
fn a_missing_slot_makes_the_bundle_unusable_never_empty() {
    let fixture = Fixture::new(RICH_STATE);
    let mut bundle = captured_bundle(&fixture);
    // OB5: the run reads echo#5's issue slot; drop it.
    bundle["observations"]["issues"]
        .as_object_mut()
        .expect("issues")
        .remove("flyingrobots/echo#5")
        .expect("echo#5 was read");
    let path = fixture.dir.join("missing.json");
    fs::write(&path, bundle.to_string()).expect("a bundle");
    let replay = fixture.replay("replay", &["--from-bundle", path.to_str().expect("UTF-8")]);
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(fixture.reads(), "");
    let errors = replay.errors();
    assert_eq!(errors.len(), 1, "{}", replay.explain());
    assert_eq!(errors[0]["code"], "bundle.incomplete");
    assert_eq!(
        errors[0]["detail"]["missing"],
        json!(["issues", "flyingrobots/echo#5"])
    );
    assert!(
        replay
            .stdout()
            .iter()
            .all(|l| schema(l) != "taskalisk.plan")
    );
}

#[test]
fn an_unavailable_slot_makes_the_run_incomplete_never_empty() {
    let fixture = Fixture::new(RICH_STATE);
    let mut bundle = captured_bundle(&fixture);
    bundle["observations"]["issues"]["flyingrobots/echo#5"] =
        json!({"unavailable": "HTTP 502 from the issues endpoint"});
    let path = fixture.dir.join("unavailable.json");
    fs::write(&path, bundle.to_string()).expect("a bundle");
    let replay = fixture.replay("replay", &["--from-bundle", path.to_str().expect("UTF-8")]);
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(fixture.reads(), "");
    let errors = replay.errors();
    assert_eq!(errors.len(), 1, "{}", replay.explain());
    assert_eq!(errors[0]["code"], "observation.unavailable");
    assert_eq!(
        errors[0]["detail"]["unavailable"],
        "HTTP 502 from the issues endpoint"
    );
    assert!(
        replay
            .stdout()
            .iter()
            .all(|l| schema(l) != "taskalisk.plan")
    );
}

#[test]
fn a_file_that_is_not_a_bundle_is_a_reported_error() {
    let fixture = Fixture::new(PLAN_STATE);
    let path = fixture.dir.join("not-a-bundle.json");
    fs::write(&path, r#"{"bundle": "issue-dag-observations/9"}"#).expect("a file");
    let replay = fixture.replay("replay", &["--from-bundle", path.to_str().expect("UTF-8")]);
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(replay.errors()[0]["code"], "bundle.invalid");
    let absent = fixture.dir.join("absent.json");
    let replay = fixture.replay(
        "absent",
        &["--from-bundle", absent.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(replay.errors()[0]["code"], "bundle.unreadable");
    assert_eq!(fixture.reads(), "");
}

/// The largest bundle or record a replay reads: 64 MiB.
const READ_LIMIT: u64 = 64 * 1024 * 1024;

#[test]
fn a_file_over_the_read_limit_is_refused_unread() {
    let fixture = Fixture::new(PLAN_STATE);
    // A sparse file one byte over the limit: refused before it is read.
    let path = fixture.dir.join("huge.json");
    fs::File::create(&path)
        .and_then(|f| f.set_len(READ_LIMIT + 1))
        .expect("a sparse file");
    for (flag, code) in [
        ("--from-bundle", "bundle.unreadable"),
        ("--from-record", "evaluation.unreadable"),
    ] {
        let replay = fixture.replay("huge", &[flag, path.to_str().expect("UTF-8")]);
        assert_eq!(replay.status(), 2, "{}", replay.explain());
        let errors = replay.errors();
        assert_eq!(errors[0]["code"], code, "{}", replay.explain());
        assert_eq!(
            errors[0]["detail"]["limit"],
            READ_LIMIT,
            "{}",
            replay.explain()
        );
    }
    // A file at the limit is read (and here is not JSON).
    fs::File::create(&path)
        .and_then(|f| f.set_len(READ_LIMIT))
        .expect("a sparse file");
    let replay = fixture.replay("limit", &["--from-bundle", path.to_str().expect("UTF-8")]);
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(replay.errors()[0]["code"], "bundle.invalid");
    assert_eq!(fixture.reads(), "");
}

#[test]
fn with_reads_disabled_and_no_bundle_the_command_exits_2() {
    let fixture = Fixture::new(PLAN_STATE);
    let repo = fixture.repo();
    let run = fixture.replay("offline", &["--offline", "--repo", &repo]);
    assert_eq!(run.status(), 2, "{}", run.explain());
    assert_eq!(fixture.reads(), "", "--offline read gh or git");
    assert_eq!(run.errors()[0]["code"], "plan.reads_disabled");
}

#[test]
fn a_replay_refuses_the_flags_its_bundle_already_answers() {
    let fixture = Fixture::new(PLAN_STATE);
    for extra in [
        &["--root", "flyingrobots/geordi#9"][..],
        &["--sem-capacity", "gpu=1"],
        &["--trust", "dev"],
        &["--trust-owner", "o"],
        &["--trust-repo", "o/r"],
        &["--trust-codeowners"],
        &["--repo", "."],
        &["--capture-bundle"],
        &["--from-record", "x.json"],
    ] {
        let mut args = vec!["--from-bundle", "x.json"];
        args.extend_from_slice(extra);
        let run = fixture.replay("refused", &args);
        assert_eq!(run.status(), 3, "{extra:?}: {}", run.explain());
        assert_eq!(run.stderr()[0]["code"], "startup.arguments_invalid");
    }
    let run = fixture.replay("refused", &["--offline", "--capture-bundle"]);
    assert_eq!(run.status(), 3, "{}", run.explain());
}

#[test]
fn a_planted_token_never_reaches_a_bundle() {
    let fixture = Fixture::new(RICH_STATE);
    // The token in a trusted issue's body, as GitHub would return it, and
    // in the environment as the gh token.
    fixture.change(|state| {
        let body = state["issues"]["flyingrobots/geordi#3"]["body"]
            .as_str()
            .expect("a body")
            .to_owned();
        state["issues"]["flyingrobots/geordi#3"]["body"] =
            json!(format!("{body}\nleaked: {TOKEN}\n"));
    });
    let repo = fixture.repo();
    let run = fixture.run(
        "bin",
        "live",
        &["plan", "--repo", &repo, "--capture-bundle"],
        &[("GH_TOKEN", TOKEN)],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let detail = run.capture();
    for which in ["bundle", "evaluation"] {
        let text = fs::read_to_string(run.captured(which)).expect("a captured file");
        assert!(!text.contains(TOKEN), "the token reached the {which}");
        assert!(text.contains("[redacted]"), "{which} was not redacted");
    }
    // The capture says where it redacted, so a replay that differs can be
    // told apart from a defect.
    assert!(
        detail["redacted"]
            .as_array()
            .is_some_and(|at| !at.is_empty()),
        "{detail}"
    );
    // The redacted bundle is still a bundle.
    let text = fs::read_to_string(run.captured("bundle")).expect("the bundle");
    load_for_ranking(&text).expect("a bundle");
}

/// The `taskalisk.rendering` lines of a run.
fn renderings(run: &Run) -> Vec<Value> {
    run.stdout()
        .into_iter()
        .filter(|l| schema(l) == "taskalisk.rendering")
        .collect()
}

#[test]
fn a_replay_renders_the_status_coloured_diagram() {
    let fixture = Fixture::new(PLAN_STATE);
    let bundle = root().join("tests/fixtures/render/bundles/golden-plan-rich--every-status.json");
    let run = fixture.replay(
        "emit",
        &[
            "--from-bundle",
            bundle.to_str().expect("UTF-8"),
            "--emit-mermaid",
        ],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_eq!(fixture.reads(), "");
    let lines = renderings(&run);
    assert_eq!(lines.len(), 1, "{}", run.explain());
    validate(&lines);
    let text = lines[0]["text"].as_str().expect("text");
    // A bundle records no title (OB12): each node shows the replay's
    // placeholder.
    for node in [
        r#"["flyingrobots/geordi#1: (title not recorded in the bundle)"]:::review"#,
        r#"["flyingrobots/geordi#3: (title not recorded in the bundle)"]:::wip"#,
        r#"["flyingrobots/geordi#4: (title not recorded in the bundle)"]:::parked"#,
        r#"["flyingrobots/echo#5: (title not recorded in the bundle)"]:::open"#,
        r#"["flyingrobots/echo#6: (title not recorded in the bundle)"]:::blocked"#,
        r#"["flyingrobots/bunny#7: done"]:::done"#,
        r#"click N_flyingrobots_2fbunny_237 "https://github.com/flyingrobots/bunny/issues/7""#,
    ] {
        assert!(text.contains(node), "{node}:\n{text}");
    }
    assert_eq!(lines[0]["legend"], taskalisk::views::LEGEND);
    assert_eq!(lines[0]["_schema"]["version"], "1.1.0");
    // What a replay's receipt records of the view: the flag in `argv` and
    // a copy of the line. Its `resolved` holds the question alone.
    let receipt = run.receipt();
    let argv: Vec<&str> = receipt[0]["argv"]
        .as_array()
        .expect("argv")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(argv.contains(&"--emit-mermaid"), "{argv:?}");
    assert_eq!(receipt[0]["resolved"].get("options"), None);
    assert!(
        receipt.contains(&lines[0]),
        "the receipt lacks the rendering"
    );
}

#[test]
fn a_plan_that_is_not_ok_renders_no_view() {
    let fixture = Fixture::new(PLAN_STATE);
    let bundle = root().join("tests/fixtures/issue-dag/corpus/cases/graph/graph-cycle/bundle.json");
    for flag in ["--emit-mermaid", "--emit-roadmap"] {
        let run = fixture.replay(
            "cycle",
            &["--from-bundle", bundle.to_str().expect("UTF-8"), flag],
        );
        let plan = run
            .stdout()
            .into_iter()
            .find(|l| schema(l) == "taskalisk.plan")
            .unwrap_or_else(|| panic!("a plan line: {}", run.explain()));
        assert_eq!(plan["ok"], false, "{}", run.explain());
        assert!(renderings(&run).is_empty(), "{flag}: {}", run.explain());
    }
}

#[test]
fn the_committed_bundle_of_this_repository_replays_offline() {
    let dir = root().join("tests/fixtures/bundles");
    let bundle = dir.join("flyingrobots-taskalisk.bundle.json");
    let text = fs::read_to_string(&bundle).expect("the committed bundle");
    let expected: Value = serde_json::from_str(
        &fs::read_to_string(dir.join("flyingrobots-taskalisk.result.json"))
            .expect("the committed result"),
    )
    .expect("JSON");
    // OB14: it holds every slot its run reads, and plans to the result the
    // live run recorded when it was captured.
    let record = evaluate(&text, &evaluator()).expect("every slot the run reads");
    assert_eq!(record.result(), &expected);
    // Nothing machine-local: no home directory, no absolute user path.
    for local in ["/Users/", "/home/", "C:\\"] {
        assert!(!text.contains(local), "the bundle holds {local}");
    }
    let fixture = Fixture::new(PLAN_STATE);
    let replay = fixture.replay(
        "replay",
        &["--from-bundle", bundle.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 0, "{}", replay.explain());
    assert_eq!(fixture.reads(), "");
    let plan = &replay.stdout()[1];
    assert_eq!(schema(plan), "taskalisk.plan");
    assert_eq!(plan["source"]["repository"], "flyingrobots/taskalisk");
}

/// #51: a captured bundle carries the cause of a reference gh could not
/// find (OB17), and a replay with reads disabled reports it as the live run
/// did.
#[test]
fn a_captured_cause_replays_as_the_live_run_reported_it() {
    let fixture = Fixture::new(PLAN_STATE);
    let captured = fixture.live(
        "live",
        &["--root", "flyingrobots/nothere#1", "--capture-bundle"],
    );
    assert_eq!(captured.status(), 2, "{}", captured.explain());
    let bundle_path = captured.captured("bundle");
    let bundle: Value =
        serde_json::from_str(&fs::read_to_string(&bundle_path).expect("the bundle")).expect("JSON");
    let slot = &bundle["observations"]["issues"]["flyingrobots/nothere#1"];
    assert_eq!(slot["not_found"], "repository", "{slot}");
    assert!(slot["unavailable"].is_string(), "{slot}");
    let live = captured.errors();
    assert_eq!(live.len(), 1, "{}", captured.explain());
    assert_eq!(live[0]["code"], "issue.not_found");
    let replay = fixture.replay(
        "replay",
        &["--from-bundle", bundle_path.to_str().expect("UTF-8")],
    );
    assert_eq!(replay.status(), 2, "{}", replay.explain());
    assert_eq!(fixture.reads(), "");
    validate(&replay.stdout());
    validate(&replay.stderr());
    let replayed = replay.errors();
    assert_eq!(replayed.len(), 1, "{}", replay.explain());
    assert_eq!(replayed[0]["code"], "issue.not_found");
    assert_eq!(replayed[0]["detail"]["source"], "bundle");
    for key in ["reference", "not_found", "rule", "error"] {
        assert_eq!(replayed[0]["detail"][key], live[0]["detail"][key], "{key}");
    }
    assert_eq!(replayed[0]["problem"], live[0]["problem"]);
}

#[test]
fn compare_plans_names_the_task_newly_blocked_by_an_unconditional_hold() {
    let fixture = Fixture::new(PLAN_STATE);
    let bundle = root().join(
        "tests/fixtures/issue-dag/corpus/cases/graph/s2-pull-request-overrides-blocked/bundle.json",
    );
    let run = fixture.run(
        "noread",
        "compare",
        &[
            "compare-plans",
            "--from-bundle",
            bundle.to_str().expect("UTF-8"),
            "--before",
            "issue-dag-planning/2",
            "--after",
            "taskalisk/unconditional-hold-preview/1",
        ],
        &[],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let comparison = lines
        .iter()
        .find(|line| schema(line) == "taskalisk.plan_comparison")
        .expect("one comparison");
    assert_eq!(comparison["before"], "issue-dag-planning/2");
    assert_eq!(
        comparison["after"],
        "taskalisk/unconditional-hold-preview/1"
    );
    assert_eq!(comparison["newly_blocked"], json!(["o/r#1"]));
    assert_eq!(comparison["newly_ready"], json!([]));
    assert_eq!(
        comparison["rank_changes"],
        json!([{
            "issue": "o/r#1",
            "before": {"rank": 1, "score": 1010},
            "after": {"rank": 1, "score": 10}
        }])
    );
    assert_eq!(comparison["resource_conflict_changes"], json!([]));
    assert_eq!(comparison["finding_consequence_changes"], json!([]));
    assert!(comparison["bundle_sha256"].is_string());
    assert_eq!(comparison["evaluator"]["name"], "taskalisk");
    assert_eq!(fixture.reads(), "", "a comparison read gh or git");
    validate(&lines);
}

#[test]
fn compare_plans_applies_weighted_score_depth_without_changing_readiness() {
    let fixture = Fixture::new(PLAN_STATE);
    let original = root().join(
        "tests/fixtures/issue-dag/corpus/cases/graph/s2-pull-request-overrides-blocked/bundle.json",
    );
    let mut bundle: Value =
        serde_json::from_str(&fs::read_to_string(original).expect("original bundle"))
            .expect("JSON");
    let body = &mut bundle["observations"]["issues"]["o/r#1"]["value"]["body"]["value"]["text"];
    *body = json!(
        body.as_str()
            .expect("body")
            .replace(".status: blocked\n", ".status: blocked\n.size_hours: 8\n",)
    );
    let path = fixture.dir.join("weighted-comparison.json");
    fs::write(&path, bundle.to_string()).expect("write the comparison bundle");
    let run = fixture.run(
        "noread",
        "weighted-compare",
        &[
            "compare-plans",
            "--from-bundle",
            path.to_str().expect("UTF-8"),
            "--before",
            "issue-dag-planning/2",
            "--after",
            "taskalisk/weighted-critical-path/1",
        ],
        &[],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let comparison = lines
        .iter()
        .find(|line| schema(line) == "taskalisk.plan_comparison")
        .expect("one comparison");
    assert_eq!(comparison["newly_blocked"], json!([]));
    assert_eq!(comparison["newly_ready"], json!([]));
    assert_eq!(comparison["resource_conflict_changes"], json!([]));
    assert_eq!(
        comparison["rank_changes"],
        json!([{
            "issue": "o/r#1",
            "before": {"rank": 1, "score": 1010},
            "after": {"rank": 1, "score": 1080}
        }])
    );
    assert_eq!(fixture.reads(), "", "a comparison read gh or git");
    validate(&lines);
}

#[test]
fn compare_plans_reports_a_resource_skip_removed_by_the_hold() {
    let fixture = Fixture::new(PLAN_STATE);
    let original = root().join(
        "tests/fixtures/issue-dag/corpus/cases/graph/s2-pull-request-overrides-blocked/bundle.json",
    );
    let mut bundle: Value =
        serde_json::from_str(&fs::read_to_string(original).expect("original bundle"))
            .expect("JSON");
    let issues = &mut bundle["observations"]["issues"];
    let body = &mut issues["o/r#1"]["value"]["body"]["value"]["text"];
    *body = json!(
        body.as_str()
            .expect("body")
            .replace(".status: blocked", ".status: blocked\n.holds: [shared]")
    );
    let mut competitor = issues["o/r#1"].clone();
    competitor["value"]["address"] = json!("o/r#2");
    let body = &mut competitor["value"]["body"]["value"]["text"];
    *body = json!(
        body.as_str()
            .expect("body")
            .replace("o/r#1", "o/r#2")
            .replace(".status: blocked\n", "")
    );
    issues["o/r#2"] = competitor;
    bundle["observations"]["home_open_issues"]["value"] = json!(["o/r#1", "o/r#2"]);
    let path = fixture.dir.join("shared-resource.json");
    fs::write(&path, bundle.to_string()).expect("write a comparison bundle");
    let run = fixture.run(
        "noread",
        "compare",
        &[
            "compare-plans",
            "--from-bundle",
            path.to_str().expect("UTF-8"),
            "--before",
            "issue-dag-planning/2",
            "--after",
            "taskalisk/unconditional-hold-preview/1",
        ],
        &[],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let comparison = lines
        .iter()
        .find(|line| schema(line) == "taskalisk.plan_comparison")
        .expect("one comparison");
    assert_eq!(
        comparison["rank_changes"],
        json!([{
            "issue": "o/r#1",
            "before": {"rank": 1, "score": 1010},
            "after": {"rank": 1, "score": 10}
        }])
    );
    assert_eq!(
        comparison["resource_conflict_changes"],
        json!([{
            "issue": "o/r#2",
            "before": {"reason": "holds conflict", "semaphores": null},
            "after": null
        }])
    );
    assert_eq!(fixture.reads(), "");
    validate(&lines);
}

#[test]
fn compare_plans_reports_the_missing_observation_path() {
    let fixture = Fixture::new(PLAN_STATE);
    let mut bundle = captured_bundle(&fixture);
    bundle["observations"]
        .as_object_mut()
        .expect("observations")
        .remove("home_open_pull_requests")
        .expect("PRs were observed");
    let path = fixture.dir.join("missing-pr-list.json");
    fs::write(&path, bundle.to_string()).expect("write a comparison bundle");
    let run = fixture.run(
        "noread",
        "compare",
        &[
            "compare-plans",
            "--from-bundle",
            path.to_str().expect("UTF-8"),
            "--before",
            "issue-dag-planning/2",
            "--after",
            "taskalisk/unconditional-hold-preview/1",
        ],
        &[],
    );
    assert_eq!(run.status(), 2, "{}", run.explain());
    let errors = run.errors();
    assert_eq!(errors[0]["code"], "bundle.incomplete");
    assert_eq!(
        errors[0]["detail"]["missing"],
        json!(["home_open_pull_requests"])
    );
    assert!(
        run.stdout()
            .iter()
            .all(|line| schema(line) != "taskalisk.plan_comparison")
    );
}

#[test]
fn compare_plans_preserves_its_input_when_pruning_receipts() {
    compare_with_receipt_pruning(InputPath::DirectSymlink);
}

#[test]
fn compare_plans_preserves_an_intermediate_input_symlink() {
    compare_with_receipt_pruning(InputPath::IntermediateSymlink);
}

#[test]
fn compare_plans_preserves_case_aliases_on_case_insensitive_storage() {
    compare_with_receipt_pruning(InputPath::CaseAlias);
}

#[derive(Clone, Copy)]
enum InputPath {
    DirectSymlink,
    IntermediateSymlink,
    CaseAlias,
}

fn compare_with_receipt_pruning(input: InputPath) {
    let fixture = Fixture::new(PLAN_STATE);
    let captured = fixture.live("compare", &["--capture-bundle"]);
    assert_eq!(captured.status(), 0, "{}", captured.explain());
    let bundle = captured.captured("bundle");
    let bytes = fs::read(&bundle).expect("the captured bundle");
    let receipts = captured.receipts();
    for i in 0..49 {
        let receipt = receipts.join(format!("ZZ{i:02}.jsonl"));
        fs::write(
            receipt,
            "{\"event\":\"receipt.head\",\"tool\":\"taskalisk\"}\n{\"event\":\"end\"}\n",
        )
        .expect("a newer completed receipt");
    }
    let alias = match input {
        InputPath::DirectSymlink | InputPath::IntermediateSymlink => {
            let alias = fixture.dir.join("oldest-bundle.json");
            let named_target = if matches!(input, InputPath::IntermediateSymlink) {
                let external = fixture.dir.join("external.json");
                fs::write(&external, &bytes).expect("a bundle outside the receipt directory");
                let inner = bundle.with_file_name("inner-symlink.json");
                std::os::unix::fs::symlink(external, &inner).expect("an intermediate sidecar link");
                inner
            } else {
                bundle.clone()
            };
            std::os::unix::fs::symlink(named_target, &alias).expect("a symlink to the input");
            alias
        }
        InputPath::CaseAlias => {
            let suffix = bundle
                .strip_prefix(&receipts)
                .expect("bundle under receipts");
            let alias = fixture
                .dir
                .join("compare/.PARLEY/RECEIPTS")
                .join(suffix.to_str().expect("UTF-8").to_ascii_lowercase());
            if !alias.try_exists().expect("the alias can be checked") {
                // A case-sensitive volume has no alias to test.
                return;
            }
            assert_eq!(
                fs::read(&alias).expect("the input alias is readable"),
                bytes
            );
            alias
        }
    };
    let run = fixture.run(
        "noread",
        "compare",
        &[
            "compare-plans",
            "--from-bundle",
            alias.to_str().expect("UTF-8"),
            "--before",
            "issue-dag-planning/2",
            "--after",
            "taskalisk/unconditional-hold-preview/1",
        ],
        &[],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    assert_eq!(fs::read(alias).expect("the named path survives"), bytes);
    assert_eq!(fs::read(bundle).expect("the input receipt survives"), bytes);
    assert!(
        !receipts.join("ZZ00.jsonl").exists(),
        "retention still prunes an older receipt"
    );
}

#[test]
fn completed_prerequisite_preview_blocks_every_other_close_reason() {
    let fixture = Fixture::new(PLAN_STATE);
    let original = root()
        .join("tests/fixtures/issue-dag/corpus/cases/graph/g2-not-planned-satisfies/bundle.json");
    let original: Value =
        serde_json::from_slice(&fs::read(original).expect("fixture bundle")).expect("JSON bundle");
    for (case, reason) in [
        ("completed", Some("completed")),
        ("not-planned", Some("not_planned")),
        ("duplicate", Some("duplicate")),
        ("unknown", None),
    ] {
        let mut bundle = original.clone();
        bundle["observations"]["issues"]["o/r#2"]["value"]["state_reason"] = json!(reason);
        let path = fixture.dir.join(format!("{case}.json"));
        fs::write(&path, bundle.to_string()).expect("comparison bundle");
        let run = fixture.run(
            "noread",
            case,
            &[
                "compare-plans",
                "--from-bundle",
                path.to_str().expect("bundle path"),
                "--before",
                "issue-dag-planning/2",
                "--after",
                "taskalisk/completed-prerequisites-preview/1",
            ],
            &[],
        );
        assert_eq!(run.status(), 0, "{}", run.explain());
        let lines = run.stdout();
        let report = lines
            .iter()
            .find(|line| schema(line) == "taskalisk.plan_comparison")
            .expect("comparison report");
        assert_eq!(report["_schema"]["version"], "1.1.0");
        assert_eq!(report["newly_ready"], json!([]));
        let changes = &report["closed_prerequisite_changes"];
        assert_eq!(changes["newly_satisfied"], json!([]));
        if case == "completed" {
            assert_eq!(report["newly_blocked"], json!([]));
            assert_eq!(changes["newly_unsatisfied"], json!([]));
        } else {
            assert_eq!(
                report["newly_blocked"],
                json!(["o/r#1"]),
                "{case}: {report}"
            );
            assert_eq!(
                changes["newly_unsatisfied"],
                json!([{"blocker": "o/r#2", "task": "o/r#1"}])
            );
        }
        validate(&lines);
    }
}

#[test]
fn repository_holds_preview_removes_local_conflicts_but_keeps_host_conflicts() {
    let fixture = Fixture::new(RICH_STATE);
    for (case, host) in [("ordinary", false), ("host", true)] {
        if host {
            fixture.change(|state| {
                for issue in ["flyingrobots/echo#5", "flyingrobots/geordi#3"] {
                    let body = &mut state["issues"][issue]["body"];
                    *body = json!(
                        body.as_str()
                            .expect("body")
                            .replace(".holds: [", ".holds: [host/")
                    );
                }
            });
        }
        let captured = fixture.live(case, &["--sem-capacity", "gpu=2", "--capture-bundle"]);
        assert_eq!(captured.status(), 0, "{}", captured.explain());
        let bundle = captured.captured("bundle");
        let run = fixture.run(
            "noread",
            &format!("compare-{case}"),
            &[
                "compare-plans",
                "--from-bundle",
                bundle.to_str().expect("bundle"),
                "--before",
                "issue-dag-planning/2",
                "--after",
                "taskalisk/repository-holds-preview/1",
            ],
            &[],
        );
        assert_eq!(run.status(), 0, "{}", run.explain());
        let lines = run.stdout();
        let comparison = lines
            .iter()
            .find(|line| schema(line) == "taskalisk.plan_comparison")
            .expect("comparison");
        assert_eq!(comparison["newly_ready"], json!([]));
        assert_eq!(comparison["newly_blocked"], json!([]));
        let changes = &comparison["hold_conflict_changes"];
        assert_eq!(changes["added"], json!([]));
        if host {
            assert_eq!(changes["removed"], json!([]));
            assert_eq!(comparison["resource_conflict_changes"], json!([]));
        } else {
            assert_eq!(
                changes["removed"],
                json!([{
                    "first": "flyingrobots/echo#5",
                    "first_key": "docs/",
                    "second": "flyingrobots/geordi#3",
                    "second_key": "docs/plans/"
                }])
            );
            assert_eq!(
                comparison["resource_conflict_changes"],
                json!([{
                    "issue": "flyingrobots/echo#5",
                    "before": {"reason": "holds conflict", "semaphores": null},
                    "after": null
                }])
            );
        }
        validate(&lines);
    }
}

#[test]
fn compare_plans_reports_both_preview_deltas_in_a_single_result() {
    let fixture = Fixture::new(RICH_STATE);
    let live = fixture.live("capture-both", &["--capture-bundle"]);
    assert_eq!(live.status(), 0, "{}", live.explain());
    let path = live.captured("bundle");
    let args = [
        "compare-plans",
        "--from-bundle",
        path.to_str().expect("UTF-8"),
        "--before",
        "taskalisk/repository-holds-preview/1",
        "--after",
        "taskalisk/completed-prerequisites-preview/1",
    ];
    fs::write(fixture.dir.join("log"), "").expect("the gh log");
    fs::write(fixture.dir.join("git.log"), "").expect("the git log");
    let machine = fixture.run("noread", "both-previews", &args, &[]);
    assert_eq!(machine.status(), 0, "{}", machine.explain());
    assert_eq!(fixture.reads(), "");
    let lines = machine.stdout();
    let report = lines
        .iter()
        .find(|line| schema(line) == "taskalisk.plan_comparison")
        .expect("comparison");
    assert_eq!(report["_schema"]["version"], "1.2.0");
    assert_eq!(
        report["closed_prerequisite_changes"]["newly_unsatisfied"],
        json!([{"blocker": "flyingrobots/echo#99", "task": "flyingrobots/geordi#1"}]),
    );
    assert_eq!(
        report["hold_conflict_changes"]["added"],
        json!([{
            "first": "flyingrobots/echo#5", "first_key": "docs/",
            "second": "flyingrobots/geordi#3", "second_key": "docs/plans/"
        }]),
    );
    validate(&lines);

    let mut args = args.to_vec();
    args.push("--human");
    let prose = fixture.run("noread", "both-human", &args, &[]);
    assert_eq!(prose.status(), 0, "{}", prose.explain());
    let stdout = String::from_utf8_lossy(&prose.output.stdout);
    assert!(stdout.contains("Closed prerequisite changes:"), "{stdout}");
    assert!(stdout.contains("Hold conflict changes:"), "{stdout}");
}

#[test]
fn repository_alias_bundle_and_record_keep_the_enrolled_batch_and_never_read_live() {
    let fixture = Fixture::new(PLAN_STATE);
    let capture = include_str!("../../../tests/fixtures/live/alias-replay.json");
    let evaluator = Evaluator {
        name: "taskalisk".to_owned(),
        version: "fixture".to_owned(),
    };
    let record = evaluate(capture, &evaluator)
        .expect("alias evaluation record")
        .to_json();
    for (flag, content) in [("--from-bundle", capture), ("--from-record", &record)] {
        let path = fixture.dir.join(format!("{flag}.json"));
        fs::write(&path, content).expect("replay input");
        let run = fixture.replay(
            "alias-planning",
            &[flag, path.to_str().expect("path"), "--emit-roadmap"],
        );
        assert_eq!(
            run.status(),
            0,
            "first replay error: {:?}",
            run.errors().first()
        );
        let lines = run.stdout();
        let plan = lines
            .iter()
            .find(|line| schema(line) == "taskalisk.plan")
            .expect("alias plan line");
        assert_eq!(plan["_schema"]["version"], "1.4.0");
        assert_eq!(
            plan["planning_profile"],
            "taskalisk/verified-repository-aliases-preview/1"
        );
        assert_eq!(plan["frontier"], json!(["moved/zeta#1", "middle/work#1"]));
        assert_eq!(plan["batch"], json!(["moved/zeta#1"]));
        let roadmap = lines
            .iter()
            .find(|line| line["format"] == "roadmap")
            .expect("roadmap");
        let text = roadmap["text"].as_str().expect("roadmap text");
        assert!(text.contains("taskalisk/verified-repository-aliases-preview/1"));
        assert!(text.contains(&format!("taskalisk plan {flag} FILE --emit-roadmap")));
        assert_eq!(fixture.reads(), "");
        validate(&lines);
        validate(&run.receipt());
    }
}

#[test]
fn repository_alias_refusal_from_a_bundle_has_no_plan_and_never_reads_live() {
    let fixture = Fixture::new(PLAN_STATE);
    let mut input: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/live/alias-replay.json"
    ))
    .expect("fixture JSON");
    input["alias_evidence"]["bindings"]["legacy/alpha"] =
        json!({"bound":{"canonical":"legacy/alpha","id":24}});
    input["observations"] = json!({});
    let capture = input.to_string();
    let evaluator = Evaluator {
        name: "taskalisk".to_owned(),
        version: "fixture".to_owned(),
    };
    let record = evaluate(&capture, &evaluator)
        .expect("refusal record")
        .to_json();
    for (flag, content) in [
        ("--from-bundle", capture.as_str()),
        ("--from-record", record.as_str()),
    ] {
        let path = fixture.dir.join(format!("refused-{flag}.json"));
        fs::write(&path, content).expect("refused alias input");
        let run = fixture.replay("alias-refusal", &[flag, path.to_str().expect("path")]);
        assert_eq!(run.status(), 2);
        assert_eq!(run.errors()[0]["code"], "repository_alias.refused");
        assert_eq!(run.errors()[0]["detail"]["code"], "historical_name_reused");
        assert!(
            run.stdout()
                .iter()
                .all(|line| schema(line) != "taskalisk.plan")
        );
        assert_eq!(fixture.reads(), "");
        validate(&run.stderr());
    }
}

#[test]
fn an_invalid_aliased_graph_reports_the_violation_without_a_dispatch_batch() {
    let fixture = Fixture::new(PLAN_STATE);
    let mut input: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/live/alias-replay.json"
    ))
    .expect("fixture JSON");
    let body =
        &mut input["observations"]["issues"]["moved/zeta#1"]["value"]["body"]["value"]["text"];
    *body = json!(
        body.as_str()
            .expect("task body")
            .replace(".dag: issue-dag/2", ".dag: issue-dag/4")
            .replace(".holds: [shared]", ".holds: [inventory/`readers]")
    );
    let path = fixture.dir.join("invalid-alias-graph.json");
    fs::write(&path, input.to_string()).expect("invalid alias graph observations");
    let run = fixture.replay(
        "invalid-alias-graph",
        &["--from-bundle", path.to_str().expect("path")],
    );
    assert_eq!(run.status(), 2);
    let lines = run.stdout();
    let plan = lines
        .iter()
        .find(|line| schema(line) == "taskalisk.plan")
        .expect("invalid plan line");
    assert_eq!(plan["outcome"], "invalid");
    assert_eq!(plan["error_codes"], json!(["frontmatter.invalid"]));
    assert!(plan.get("batch").is_none());
    assert_eq!(fixture.reads(), "");
    validate(&lines);
    validate(&run.stderr());
}

#[test]
fn a_changed_alias_batch_lock_claim_refuses_record_replay_even_with_the_same_winner() {
    let fixture = Fixture::new(PLAN_STATE);
    let capture = include_str!("../../../tests/fixtures/live/alias-replay.json");
    let record = evaluate(capture, &evaluator()).expect("alias evaluation record");
    let mut edited: Value = serde_json::from_str(&record.to_json()).expect("record JSON");
    for id in ["middle/work#1", "moved/zeta#1"] {
        let text = &mut edited["observations"]["value"]["observations"]["issues"][id]["value"]["body"]
            ["value"]["text"];
        *text = json!(
            text.as_str()
                .expect("task body")
                .replace("[shared]", "[renamed]")
        );
    }
    let path = fixture.dir.join("drifted-lock-record.json");
    fs::write(&path, edited.to_string()).expect("drifted alias record");

    let run = fixture.replay(
        "changed-alias-lock",
        &["--from-record", path.to_str().expect("path")],
    );
    assert_eq!(run.status(), 2, "first error: {:?}", run.errors().first());
    assert_eq!(run.errors()[0]["code"], "evaluation.differs");
    assert!(
        run.stdout()
            .iter()
            .all(|line| schema(line) != "taskalisk.batch")
    );
    assert_eq!(fixture.reads(), "");
    validate(&run.stderr());
}

#[test]
fn an_unsupported_alias_record_names_a_compatible_evaluator_as_the_remedy() {
    let fixture = Fixture::new(PLAN_STATE);
    let capture = include_str!("../../../tests/fixtures/live/alias-replay.json");
    let record = evaluate(capture, &evaluator()).expect("an alias evaluation record");
    let mut record: Value = serde_json::from_str(&record.to_json()).expect("record JSON");
    let profile = json!("taskalisk/verified-repository-aliases-preview/99");
    record["profile"] = profile.clone();
    record["observations"]["value"]["profile"] = profile;
    let path = fixture.dir.join("unsupported-alias-record.json");
    fs::write(&path, record.to_string()).expect("unsupported alias record");
    let run = fixture.replay(
        "unsupported-alias-record",
        &["--from-record", path.to_str().expect("path")],
    );
    let errors = run.errors();
    assert_eq!(errors[0]["code"], "evaluation.unavailable");
    assert!(
        errors[0]["remedy"]
            .as_str()
            .expect("remedy")
            .contains("recorded alias format")
    );
    assert_eq!(fixture.reads(), "");
}

#[test]
fn a_future_alias_record_still_has_alias_specific_guidance_without_a_known_bundle() {
    let fixture = Fixture::new(PLAN_STATE);
    let capture = include_str!("../../../tests/fixtures/live/alias-replay.json");
    let record = evaluate(capture, &evaluator()).expect("an alias evaluation record");
    let original: Value = serde_json::from_str(&record.to_json()).expect("record JSON");
    // Each case identifies the alias family in exactly one field.
    for (record_tag, profile_tag, observations) in [
        (
            "taskalisk-repository-alias-evaluation/99",
            "issue-dag-planning/4",
            json!({"unavailable": "not retained"}),
        ),
        (
            "taskalisk-evaluation/99",
            "taskalisk/verified-repository-aliases-preview/99",
            json!({"unavailable": "not retained"}),
        ),
        (
            "taskalisk-evaluation/99",
            "issue-dag-planning/4",
            json!({"value": {"bundle": "taskalisk-repository-alias-observations/99"}}),
        ),
    ] {
        let mut input = original.clone();
        input["record"] = json!(record_tag);
        input["profile"] = json!(profile_tag);
        input["observations"] = observations;
        let path = fixture.dir.join("future-alias-record.json");
        fs::write(&path, input.to_string()).expect("future alias record");
        let run = fixture.replay(
            "future-alias-record",
            &["--from-record", path.to_str().expect("path")],
        );
        let errors = run.errors();
        assert_eq!(errors[0]["code"], "evaluation.invalid");
        assert!(
            errors[0]["remedy"]
                .as_str()
                .expect("remedy")
                .contains("recorded alias format"),
            "wrong remedy for {record_tag} with {profile_tag}: {:?}",
            errors[0]["remedy"],
        );
        assert_eq!(fixture.reads(), "");
    }
}

/// Every file under the run's receipt directory, sidecars and stored
/// captures included, with its text.
fn receipt_files(run: &Run) -> Vec<(PathBuf, String)> {
    let mut pending = vec![run.receipts()];
    let mut files = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).expect("a receipt directory") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let text = fs::read_to_string(&path).expect("a receipt file");
                files.push((path, text));
            }
        }
    }
    files
}

/// A copy of the live capture's `which` file under a directory whose name
/// holds [`TOKEN`], outside the replay's working directory.
fn input_under_token(fixture: &Fixture, live: &Run, which: &str) -> PathBuf {
    let dir = fixture.dir.join(format!("in-{TOKEN}"));
    fs::create_dir_all(&dir).expect("the input directory");
    let path = dir.join(format!("{which}.json"));
    fs::copy(live.captured(which), &path).expect("the input is copied");
    path
}

/// A replay with reads disabled and `GH_TOKEN` set to [`TOKEN`].
fn replay_with_token(fixture: &Fixture, cwd: &str, flag: &str, path: &Path) -> Run {
    fs::write(fixture.dir.join("log"), "").expect("the gh log");
    fs::write(fixture.dir.join("git.log"), "").expect("the git log");
    fixture.run(
        "noread",
        cwd,
        &["plan", flag, path.to_str().expect("UTF-8")],
        &[("GH_TOKEN", TOKEN)],
    )
}

#[test]
fn a_token_in_a_replayed_input_path_reaches_no_receipt_line() {
    let fixture = Fixture::new(PLAN_STATE);
    let live = fixture.live("live", &["--capture-bundle"]);
    assert_eq!(live.status(), 0, "{}", live.explain());
    for (which, flag) in [("bundle", "--from-bundle"), ("evaluation", "--from-record")] {
        let path = input_under_token(&fixture, &live, which);
        let replay = replay_with_token(&fixture, &format!("leak-{which}"), flag, &path);
        assert_eq!(replay.status(), 0, "{flag}: {}", replay.explain());
        let files = receipt_files(&replay);
        assert!(!files.is_empty(), "{flag}: no receipt was written");
        for (file, text) in files {
            assert!(
                !text.contains(TOKEN),
                "{flag}: {} holds the declared token: {text}",
                file.display()
            );
        }
        validate(&replay.receipt());
    }
}

#[test]
fn the_receipt_head_names_each_input_a_token_was_scrubbed_from() {
    let fixture = Fixture::new(PLAN_STATE);
    let live = fixture.live("live", &["--capture-bundle"]);
    assert_eq!(live.status(), 0, "{}", live.explain());
    let path = input_under_token(&fixture, &live, "bundle");
    let replay = replay_with_token(&fixture, "named", "--from-bundle", &path);
    assert_eq!(replay.status(), 0, "{}", replay.explain());
    let receipt = replay.receipt();
    let head = &receipt[0];
    // parley.receipt.head 2.0.0: `redacted.inputs` lists the inputs whose
    // path carried a replaced value; the effect that names the same path
    // gets a `redaction` record pointing into the head (spec 5.3).
    assert_eq!(head["redacted"]["inputs"], json!([0]), "{head}");
    let at: Vec<_> = receipt
        .iter()
        .filter(|l| l["event"] == "redaction" && l["in"] == head["seq"])
        .map(|l| l["at"].clone())
        .collect();
    assert_eq!(at, vec![json!("/effects/reads/0")], "{receipt:?}");
}

#[test]
fn a_replay_from_a_path_holding_a_token_still_plans_and_keeps_its_digest() {
    let fixture = Fixture::new(PLAN_STATE);
    let live = fixture.live("live", &["--capture-bundle"]);
    assert_eq!(live.status(), 0, "{}", live.explain());
    for (which, flag) in [("bundle", "--from-bundle"), ("evaluation", "--from-record")] {
        let path = input_under_token(&fixture, &live, which);
        let replay = replay_with_token(&fixture, &format!("digest-{which}"), flag, &path);
        assert_eq!(replay.status(), 0, "{flag}: {}", replay.explain());
        assert_eq!(fixture.reads(), "", "{flag}: the replay read gh or git");
        assert_same_plan(&replay.stdout(), &live.stdout());
        let inputs = replay
            .receipt()
            .into_iter()
            .find(|l| l["event"] == "receipt.inputs")
            .expect("an inputs line");
        // Oracle: the live run's capture step, which digested the file
        // before it was copied under the token's directory.
        assert_eq!(
            inputs["inputs"][0]["sha256"],
            live.capture()[which]["sha256"],
            "{flag}"
        );
    }
}

#[test]
fn doctor_with_a_token_in_a_missing_bundle_path_reaches_no_receipt_line() {
    // The reproduction in flyingrobots/taskalisk#244.
    let fixture = Fixture::new(PLAN_STATE);
    let missing = fixture.dir.join(format!("absent/{TOKEN}.json"));
    let doctor = fixture.run(
        "noread",
        "doctor-leak",
        &["doctor", "--bundle", missing.to_str().expect("UTF-8")],
        &[("GH_TOKEN", TOKEN)],
    );
    assert_ne!(doctor.status(), 3, "{}", doctor.explain());
    let files = receipt_files(&doctor);
    assert!(!files.is_empty(), "no receipt was written");
    for (file, text) in files {
        assert!(
            !text.contains(TOKEN),
            "{} holds the declared token: {text}",
            file.display()
        );
    }
    validate(&doctor.receipt());
}

#[test]
fn a_token_that_contains_another_leaves_no_tail_in_a_receipt() {
    // GH_TOKEN is a prefix of GITHUB_TOKEN; the binary reads GH_TOKEN
    // first. Replacing the shorter value first would leave `0123`.
    let short = &TOKEN[..6];
    let fixture = Fixture::new(PLAN_STATE);
    let missing = fixture.dir.join(format!("absent/{TOKEN}.json"));
    let doctor = fixture.run(
        "noread",
        "doctor-nested",
        &["doctor", "--bundle", missing.to_str().expect("UTF-8")],
        &[("GH_TOKEN", short), ("GITHUB_TOKEN", TOKEN)],
    );
    assert_ne!(doctor.status(), 3, "{}", doctor.explain());
    let files = receipt_files(&doctor);
    assert!(!files.is_empty(), "no receipt was written");
    for (file, text) in files {
        assert!(
            !text.contains(short) && !text.contains("[redacted]0123"),
            "{} holds part of the longer token: {text}",
            file.display()
        );
    }
}

/// The skill's result lines for `compare-plans`: one
/// `taskalisk.plan_comparison`, what two profiles' plans of one bundle
/// change, read from the bundle alone.
#[test]
fn skill_claim_compare_plans_lines() {
    let fixture = Fixture::new(PLAN_STATE);
    let bundle = root().join(
        "tests/fixtures/issue-dag/corpus/cases/graph/s2-pull-request-overrides-blocked/bundle.json",
    );
    let run = fixture.run(
        "noread",
        "claim",
        &[
            "compare-plans",
            "--from-bundle",
            bundle.to_str().expect("UTF-8"),
            "--before",
            "issue-dag-planning/2",
            "--after",
            "taskalisk/unconditional-hold-preview/1",
        ],
        &[],
    );
    assert_eq!(run.status(), 0, "{}", run.explain());
    let lines = run.stdout();
    let results: Vec<&str> = lines
        .iter()
        .map(schema)
        .filter(|id| id.starts_with("taskalisk."))
        .collect();
    assert_eq!(results, ["taskalisk.plan_comparison"], "{}", run.explain());
    let comparison = &lines[1];
    assert_eq!(schema(comparison), "taskalisk.plan_comparison");
    assert_eq!(comparison["before"], "issue-dag-planning/2");
    assert_eq!(
        comparison["after"],
        "taskalisk/unconditional-hold-preview/1"
    );
    for change in [
        "newly_blocked",
        "newly_ready",
        "rank_changes",
        "resource_conflict_changes",
        "finding_consequence_changes",
    ] {
        assert!(comparison[change].is_array(), "no {change}: {comparison}");
    }
    assert_eq!(
        comparison["newly_blocked"],
        json!(["o/r#1"]),
        "a change is reported"
    );
    let digest: String = {
        use sha2::{Digest, Sha256};
        Sha256::digest(fs::read(&bundle).expect("the bundle"))
            .iter()
            .fold(String::new(), |mut out, b| {
                use std::fmt::Write as _;
                let _ = write!(out, "{b:02x}");
                out
            })
    };
    assert_eq!(comparison["bundle_sha256"], digest, "one bundle");
    assert_eq!(fixture.reads(), "", "a comparison read gh or git");
}

/// `--capture-bundle` writes `bundle.json` and `evaluation.json` in the
/// run's own directory beside its receipt, `.parley/receipts/<run>/`.
#[test]
fn skill_claim_capture_bundle_files() {
    let fixture = Fixture::new(RICH_STATE);
    let run = fixture.live("capture", &["--capture-bundle"]);
    assert_eq!(run.status(), 0, "{}", run.explain());
    let boot = &run.stdout()[0];
    let id = boot["run"].as_str().expect("a run id");
    let receipt = PathBuf::from(boot["paths"]["receipt"].as_str().expect("a receipt"));
    let dir = receipt.with_extension("");
    assert_eq!(dir, run.receipts().join(id));
    for name in ["bundle.json", "evaluation.json"] {
        let file = dir.join(name);
        let text = fs::read_to_string(&file).unwrap_or_else(|_| panic!("{}", file.display()));
        serde_json::from_str::<Value>(&text).expect("a JSON file");
    }
    assert_eq!(run.captured("bundle"), dir.join("bundle.json"));
    assert_eq!(run.captured("evaluation"), dir.join("evaluation.json"));
}
