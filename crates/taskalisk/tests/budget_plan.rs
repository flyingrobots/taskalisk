//! The offline budget planner uses the ordinary observation and admission path.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs};

use serde_json::{Value, json};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const CATALOG: &str = include_str!("../../../tests/fixtures/budgets/catalog.json");
const BUNDLE: &str = include_str!("../../../tests/fixtures/budgets/merge-order.json");

struct Inputs(PathBuf);

impl Inputs {
    fn new(bundle: &str) -> Self {
        Self::with_catalog(bundle, CATALOG)
    }

    fn with_catalog(bundle: &str, catalog: &str) -> Self {
        let path = env::temp_dir().join(format!(
            "taskalisk-budget-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("private budget test input directory");
        fs::write(path.join("catalog.json"), catalog).expect("catalog");
        fs::write(path.join("bundle.json"), bundle).expect("bundle");
        Self(path)
    }

    fn run(&self, extra: &[&str]) -> Output {
        self.command()
            .args(extra)
            .output()
            .expect("run the actual budget command")
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_taskalisk"));
        command
            .args([
                "budget-plan",
                "--from-bundle",
                "bundle.json",
                "--catalog",
                "catalog.json",
            ])
            .current_dir(&self.0)
            .env("PATH", self.0.join("no-tools"));
        command
    }
}

impl Drop for Inputs {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn receipt(out: &Output) -> Vec<u8> {
    let start = event(&out.stdout, "run");
    fs::read(start["paths"]["receipt"].as_str().expect("receipt path")).expect("receipt")
}

fn event(stream: &[u8], name: &str) -> Value {
    String::from_utf8_lossy(stream)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("Parley JSON line"))
        .find(|record| record["event"] == name)
        .unwrap_or_else(|| {
            panic!(
                "missing {name} event in {}",
                String::from_utf8_lossy(stream)
            )
        })
}

#[test]
fn a_freeing_task_enables_a_consumer_and_the_budget_flags_a_bad_order_and_batch() {
    let out = Inputs::new(BUNDLE).run(&["--order", "o/r#1,o/r#2,o/r#4,o/r#3"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let result = event(&out.stdout, "budget_plan");
    assert_eq!(result["_schema"]["id"], "taskalisk.budget_plan");
    let steps = result["recommended"]["steps"]
        .as_array()
        .expect("recommended steps");
    let order: Vec<_> = steps.iter().map(|step| &step["issue"]).collect();
    assert_eq!(order, ["o/r#2", "o/r#1", "o/r#4", "o/r#3"]);
    assert_eq!(steps[0]["headroom"]["package-bytes"], 15);
    assert_eq!(steps[3]["headroom"]["package-bytes"], 1);
    assert_eq!(
        result["catalog"]["package-bytes"]["measured_at"],
        "2026-12-02"
    );
    assert_eq!(result["recommended"]["complete"], true);
    assert_eq!(
        result["recommended"]["soft_edges"][0],
        json!({"from": "o/r#2", "to": "o/r#1", "budget": "package-bytes"})
    );
    assert_eq!(result["requested_order"]["fits"], false);
    assert_eq!(result["requested_order"]["first_failure"]["issue"], "o/r#1");
    assert_eq!(result["batch"]["fits"], false);
    assert_eq!(result["batch"]["violations"][0]["budget"], "package-bytes");
    assert_eq!(result["ignored_untrusted"], json!(["o/r#5"]));
}

#[test]
fn budget_uses_the_version_three_batch_order() {
    let mut bundle: Value = serde_json::from_str(BUNDLE).expect("fixture bundle");
    bundle["bundle"] = json!("taskalisk-mixed-format-observations/1");
    bundle["format"] = json!("issue-dag/3");
    bundle["profile"] = json!("issue-dag-planning/3");
    bundle["observations"]["home_open_issues"]["value"] = json!(["o/r#1", "o/r#2"]);
    for (issue, status) in [("o/r#1", ""), ("o/r#2", ".status: active\n")] {
        let body = &mut bundle["observations"]["issues"][issue]["value"]["body"]["value"]["text"];
        *body = json!(body.as_str().expect("fixture body").replace(
            ".size_hours: 1\n",
            &format!(".size_hours: 1\n.holds: [shared]\n{status}"),
        ));
    }
    let out = Inputs::new(&bundle.to_string()).run(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let plan = event(&out.stdout, "budget_plan");
    assert_eq!(plan["batch"]["members"], json!(["o/r#1"]));
    assert_eq!(plan["batch"]["fits"], false);
}

#[test]
fn a_declaration_for_an_unknown_budget_gets_a_typed_error() {
    let bundle = BUNDLE.replace("package-bytes", "unknown-budget");
    let out = Inputs::new(&bundle).run(&[]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let error = event(&out.stderr, "error");
    assert_eq!(error["code"], "budget.unknown_budget");
    assert_eq!(error["detail"]["issue"], "o/r#1");
    assert_eq!(error["detail"]["budget"], "unknown-budget");
}

#[test]
fn an_unsafe_prefix_is_flagged_even_when_the_batch_net_fits() {
    let mut bundle: Value = serde_json::from_str(BUNDLE).expect("original bundle");
    let text = &mut bundle["observations"]["issues"]["o/r#3"]["value"]["body"]["value"]["text"];
    *text = Value::String(
        text.as_str()
            .unwrap()
            .replace("\"package-bytes\": 8", "\"package-bytes\": 0"),
    );
    let out = Inputs::new(&bundle.to_string()).run(&["--order", "o/r#2,o/r#1,o/r#3,o/r#4"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let result = event(&out.stdout, "budget_plan");
    assert_eq!(result["requested_order"]["fits"], true);
    assert_eq!(
        result["requested_order"]["steps"][3]["headroom"]["package-bytes"],
        9
    );
    assert_eq!(result["batch"]["fits"], false);
    assert_eq!(result["batch"]["violations"][0]["maximum_used"], "103");
}

#[test]
fn untrusted_and_quoted_budget_declarations_are_ignored() {
    let mut bundle: Value = serde_json::from_str(BUNDLE).expect("original bundle");
    bundle["observations"]["issues"]["o/r#5"]["value"]["body"] = json!({
        "value": {
            "editors": [{"login": "stranger", "type": "User"}],
            "text": "```taskalisk-budget\n{ \"schema\": \"taskalisk-budget/1\", \"deltas\": { \"untrusted\": 999 } }\n```\n"
        }
    });
    let text = &mut bundle["observations"]["issues"]["o/r#1"]["value"]["body"]["value"]["text"];
    *text = json!(format!(
        "{}
> ```taskalisk-budget
> {{ \"schema\": \"taskalisk-budget/1\", \"deltas\": {{ \"quoted\": 999 }} }}
> ```
",
        text.as_str().unwrap()
    ));
    let out = Inputs::new(&bundle.to_string()).run(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let result = event(&out.stdout, "budget_plan");
    assert_eq!(result["ignored_untrusted"], json!(["o/r#5"]));
    assert_eq!(
        result["recommended"]["steps"][3]["headroom"]["package-bytes"],
        1
    );
}

#[test]
fn repeated_json_members_and_impossible_dates_are_errors() {
    for malformed in [
        CATALOG.replace("\"capacity\": 100", "\"capacity\": 100, \"capacity\": 1000"),
        CATALOG.replace("2026-12-02", "2026-02-29"),
        CATALOG.replace("\"capacity\": 100", "\"capacity\": 100.0"),
        CATALOG.replace("Unpacked package bytes at the release baseline", "\u{0085}"),
    ] {
        let out = Inputs::with_catalog(BUNDLE, &malformed).run(&[]);
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(
            event(&out.stderr, "error")["code"],
            "budget.catalog_invalid"
        );
    }
}

#[test]
fn the_receipt_identifies_each_file_by_its_own_digest() {
    let inputs = Inputs::new(BUNDLE);
    let out = inputs.run(&[]);
    assert!(out.status.success());
    let result = event(&out.stdout, "budget_plan");
    let receipt = event(&receipt(&out), "receipt.inputs");
    let descriptors = receipt["inputs"].as_array().expect("input descriptors");
    assert_eq!(descriptors.len(), 2);
    assert_eq!(descriptors[0]["sha256"], result["bundle_sha256"]);
    assert_eq!(descriptors[1]["sha256"], result["catalog_sha256"]);
    assert_ne!(descriptors[0]["sha256"], descriptors[1]["sha256"]);
}

#[test]
fn the_output_and_receipt_use_the_published_schemas() {
    let inputs = Inputs::new(BUNDLE);
    let out = inputs.run(&["--order", "o/r#1,o/r#2,o/r#4,o/r#3"]);
    assert!(out.status.success());
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests");
    let mut process = Command::new("python3")
        .current_dir(tests)
        .arg("validate_lines.py")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("schema validator");
    let mut stdin = process.stdin.take().expect("validator input");
    stdin.write_all(&out.stdout).expect("stdout");
    stdin.write_all(&receipt(&out)).expect("receipt");
    drop(stdin);
    let validated = process.wait_with_output().expect("validator exits");
    assert!(
        validated.status.success(),
        "{}",
        String::from_utf8_lossy(&validated.stdout)
    );
}

#[cfg(unix)]
#[test]
fn retention_protects_both_budget_input_paths() {
    let inputs = Inputs::new(BUNDLE);
    let receipts = inputs.0.join(".parley/receipts");
    fs::create_dir_all(&receipts).expect("receipt directory");
    for number in 0..53 {
        let prefix = format!("older-{number:02}");
        let body = "{\"event\":\"receipt.head\",\"tool\":\"taskalisk\"}\n{\"event\":\"end\"}\n";
        fs::write(receipts.join(format!("{prefix}.jsonl")), body).expect("completed receipt");
    }
    for (number, file) in [(0, "bundle.json"), (1, "catalog.json")] {
        let folder = receipts.join(format!("older-{number:02}"));
        fs::create_dir(&folder).expect("sidecar folder");
        fs::rename(inputs.0.join(file), folder.join(file)).expect("relocate test input");
        std::os::unix::fs::symlink(folder.join(file), inputs.0.join(file))
            .expect("input path alias");
    }
    let out = inputs.run(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(inputs.0.join("bundle.json").exists());
    assert!(inputs.0.join("catalog.json").exists());
    assert!(
        fs::read_dir(receipts)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "jsonl")
            })
            .count()
            <= 50
    );
}

#[test]
fn human_output_discloses_budget_basis_batch_members_and_trust_exclusions() {
    let out = Inputs::new(BUNDLE).run(&["--human", "--order", "o/r#2,o/r#1,o/r#4,o/r#3"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let human = String::from_utf8_lossy(&out.stdout);
    assert!(human.contains("2026-12-02"), "{human}");
    assert!(
        human.contains("Unpacked package bytes at the release baseline"),
        "{human}"
    );
    assert!(
        human.contains("Proposed dispatch batch: o/r#1, o/r#2, o/r#3"),
        "{human}"
    );
    assert!(
        human.contains("Excluded untrusted issues: o/r#5"),
        "{human}"
    );
    assert!(human.contains("Requested order fits"), "{human}");
}

#[test]
fn an_unreadable_input_does_not_erase_the_other_inputs_evidence() {
    let ok = Inputs::new(BUNDLE).run(&[]);
    assert!(ok.status.success());
    let result = event(&ok.stdout, "budget_plan");
    for (index, file, digest) in [
        (0, "bundle.json", "catalog_sha256"),
        (1, "catalog.json", "bundle_sha256"),
    ] {
        let inputs = Inputs::new(BUNDLE);
        fs::remove_file(inputs.0.join(file)).expect("remove only the tested input");
        let out = inputs.run(&[]);
        assert_eq!(out.status.code(), Some(2));
        let receipt = event(&receipt(&out), "receipt.inputs");
        assert_eq!(receipt["inputs"][index]["error"], "input.unreadable");
        assert_eq!(receipt["inputs"][1 - index]["sha256"], result[digest]);
    }
}

#[test]
fn noncanonical_spellings_of_declared_amounts_are_rejected() {
    for amount in ["8.0", "8e0", "-0"] {
        let bundle = BUNDLE.replace(
            "package-bytes\\\": 8",
            &format!("package-bytes\\\": {amount}"),
        );
        assert_ne!(bundle, BUNDLE);
        let out = Inputs::new(&bundle).run(&[]);
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(
            event(&out.stderr, "error")["code"],
            "budget.declaration_invalid"
        );
    }
}

#[test]
fn declared_secrets_cannot_be_written_as_report_object_keys() {
    // Generated fixtures only. These values never name a live credential.
    let cases = [
        (
            "fixture-token-value",
            BUNDLE.replace("package-bytes", "fixture-token-value"),
            CATALOG.replace("package-bytes", "fixture-token-value"),
        ),
        ("o/r#2", BUNDLE.to_owned(), CATALOG.to_owned()),
    ];
    for (secret, bundle, catalog) in cases {
        let inputs = Inputs::with_catalog(&bundle, &catalog);
        let out = inputs
            .command()
            .env("GH_TOKEN", secret)
            .output()
            .expect("budget command");
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(event(&out.stderr, "error")["code"], "budget.secret_in_key");
        for bytes in [&out.stdout, &out.stderr, &receipt(&out)] {
            assert!(!String::from_utf8_lossy(bytes).contains(secret));
        }
    }
}

#[test]
fn a_selected_path_with_a_declared_secret_is_refused_before_receipt_creation() {
    let inputs = Inputs::new(BUNDLE);
    let secret = "fixture-path-secret";
    let catalog = "catalog-fixture-path-secret.json";
    fs::rename(inputs.0.join("catalog.json"), inputs.0.join(catalog)).expect("fixture alias");
    let out = Command::new(env!("CARGO_BIN_EXE_taskalisk"))
        .args([
            "budget-plan",
            "--from-bundle",
            "bundle.json",
            "--catalog",
            catalog,
        ])
        .current_dir(&inputs.0)
        .env("PATH", inputs.0.join("no-tools"))
        .env("GH_TOKEN", secret)
        .output()
        .expect("budget command");
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(
        event(&out.stderr, "startup.failed")["code"],
        "startup.secret_in_path"
    );
    assert!(!String::from_utf8_lossy(&out.stderr).contains(secret));
    assert_eq!(out.stdout, Vec::<u8>::new());
    assert!(!inputs.0.join(".parley/receipts").exists());
}

/// The skill's result lines for `budget-plan`: one `taskalisk.budget_plan`,
/// a cumulative merge budget plan with `recommended`, `requested_order` and
/// `batch`.
#[test]
fn skill_claim_budget_plan_lines() {
    let out = Inputs::new(BUNDLE).run(&["--order", "o/r#1,o/r#2,o/r#4,o/r#3"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let results: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a JSON line"))
        .filter(|l| {
            l["_schema"]["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("taskalisk."))
        })
        .collect();
    assert_eq!(results.len(), 1, "{results:?}");
    let plan = &results[0];
    assert_eq!(plan["_schema"]["id"], "taskalisk.budget_plan");
    for part in ["recommended", "requested_order", "batch"] {
        assert!(plan[part].is_object(), "no {part}: {plan}");
    }
    // Cumulative: a step is judged after every step before it, so the
    // requested order fails where the running total first goes short.
    assert!(plan["recommended"]["steps"].is_array(), "{plan}");
    assert_eq!(plan["requested_order"]["fits"], false, "{plan}");
    assert!(
        plan["requested_order"]["first_failure"].is_object(),
        "{plan}"
    );
    assert!(plan["batch"]["fits"].is_boolean(), "{plan}");
}
