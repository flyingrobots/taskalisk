//! The offline budget planner uses the ordinary observation and admission path.

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs};

use serde_json::{Value, json};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const CATALOG: &str = include_str!("../../../tests/fixtures/budgets/catalog.json");
const BUNDLE: &str = include_str!("../../../tests/fixtures/budgets/merge-order.json");

struct Inputs(PathBuf);

impl Inputs {
    fn new(bundle: &str) -> Self {
        let path = env::temp_dir().join(format!(
            "taskalisk-budget-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("private budget test input directory");
        fs::write(path.join("catalog.json"), CATALOG).expect("catalog");
        fs::write(path.join("bundle.json"), bundle).expect("bundle");
        Self(path)
    }

    fn run(&self, extra: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_taskalisk"))
            .args([
                "budget-plan",
                "--from-bundle",
                "bundle.json",
                "--catalog",
                "catalog.json",
            ])
            .args(extra)
            .current_dir(&self.0)
            .env("PATH", self.0.join("no-tools"))
            .output()
            .expect("run the actual budget command")
    }
}

impl Drop for Inputs {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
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
    assert_eq!(result["requested_order"]["fits"], false);
    assert_eq!(result["requested_order"]["first_failure"]["issue"], "o/r#1");
    assert_eq!(result["batch"]["fits"], false);
    assert_eq!(result["batch"]["violations"][0]["budget"], "package-bytes");
    assert_eq!(result["ignored_untrusted"], json!(["o/r#5"]));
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
