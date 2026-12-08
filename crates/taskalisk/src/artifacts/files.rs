//! This module owns writing a plan's artifacts beside its receipt.
//!
//! [`write`] stores `dag.json`, `dag.md`, `dag.dot` and `dag.html`, then `manifest.json`,
//! through [`Run::store`]: into `.parley/receipts/<run>/`, each created new
//! (`O_EXCL`), so retention deletes them with the receipt and
//! `.parley/.gitignore` keeps them out of git. Each file written gets one
//! `taskalisk.artifact` result line with its absolute path, its size and its
//! SHA-256. The manifest names the files and the receipt by paths relative to
//! itself, so it holds no machine-local path (doctrine 7).
//!
//! A file that cannot be written is an output failure: a `parley.error`
//! (`artifact.unwritable`) and exit 4, never a silent skip. The files
//! already written stay, with their lines; no later file is attempted.

use std::path::{Path, PathBuf};

use issue_dag_core::{Outcome, Parameters};
use serde_json::{Map, Value, json};

use super::{ARTIFACT_SCHEMA, MANIFEST_SCHEMA, dot, graph, html, json, markdown};
use crate::parley::Run;
use crate::render::{Display, message_at};
use crate::sha256;

/// One file of the run: its kind, its name and its text.
struct File {
    kind: &'static str,
    name: &'static str,
    text: String,
}

/// Writes the artifacts of an `ok` plan into the run's own directory, and
/// one `taskalisk.artifact` line per file; a plan that is not `ok` writes
/// none.
pub fn write(run: &mut Run<'_>, parameters: &Parameters, outcome: &Outcome, display: &Display) {
    let Ok(Some(mut graph)) = graph(parameters, outcome, Some(display)) else {
        return;
    };
    let redacted = run.redact(&mut graph);
    let files = [
        File {
            kind: "graph",
            name: "dag.json",
            text: json(&graph),
        },
        File {
            kind: "mermaid",
            name: "dag.md",
            text: markdown(&graph),
        },
        File {
            kind: "dot",
            name: "dag.dot",
            text: dot(&graph),
        },
        File {
            kind: "html",
            name: "dag.html",
            text: html(&graph),
        },
    ];
    let mut listed = Vec::new();
    for file in &files {
        let Some(entry) = store(run, file) else {
            return;
        };
        listed.push(entry);
    }
    let manifest = json!({
        "_schema": {"id": MANIFEST_SCHEMA.0, "version": MANIFEST_SCHEMA.1},
        "run": run.id(),
        "artifact_hash": graph["artifact_hash"],
        "receipt": format!("../{}.jsonl", run.id()),
        "artifacts": listed,
    });
    let manifest = File {
        kind: "manifest",
        name: "manifest.json",
        text: json(&manifest),
    };
    if store(run, &manifest).is_some() {
        run.step(
            "wrote the plan's build artifacts",
            "an ok plan writes its graph (dag.json), its diagrams (dag.md, dag.dot), its viewer (dag.html) and their manifest beside its receipt (paths relative to .parley/receipts/), where .parley/.gitignore keeps them out of git and retention deletes them with it; a declared secret's value is redacted first, at the pointers listed (flyingrobots/taskalisk#234, flyingrobots/taskalisk#236)",
            Some(json!({"directory": run.id(), "redacted": redacted})),
        );
    }
}

/// Stores one file and writes its line; `None`, after an error that ends
/// the run with 4, when it cannot be written.
fn store(run: &mut Run<'_>, file: &File) -> Option<Value> {
    let directory = run
        .receipt_path()
        .parent()
        .map_or_else(PathBuf::new, Path::to_path_buf);
    let bytes = file.text.len();
    let digest = sha256::hex(file.text.as_bytes());
    match run.store(file.name, &file.text) {
        Ok(relative) => {
            let mut fields = Map::new();
            fields.insert("kind".into(), json!(file.kind));
            fields.insert(
                "path".into(),
                json!(directory.join(relative).display().to_string()),
            );
            fields.insert("bytes".into(), json!(bytes));
            fields.insert("sha256".into(), json!(digest));
            run.result(message_at("artifact", ARTIFACT_SCHEMA.1, fields));
            Some(json!({"kind": file.kind, "path": file.name, "bytes": bytes, "sha256": digest}))
        }
        Err(error) => {
            let path = directory.join(run.id()).join(file.name);
            run.error(
                "artifact.unwritable",
                &format!(
                    "the plan's build artifact {} could not be written: {error}",
                    file.name
                ),
                Some("make .parley/receipts writable and plan again; the plan's result lines are complete"),
                Some(false),
                Some(json!({
                    "phase": "artifacts",
                    "kind": file.kind,
                    "path": path.display().to_string(),
                    "error": error.to_string(),
                })),
            );
            run.sink_failed();
            None
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use issue_dag_bundle::load;
    use issue_dag_core::{Outcome, Parameters, RecordedForge, plan};
    use serde_json::{Value, json};

    use super::write;
    use crate::parley::{Run, Start};
    use crate::render::Display;

    const RICH: &str = include_str!(
        "../../../../tests/fixtures/render/bundles/golden-plan-rich--every-status.json"
    );

    fn planned() -> (Parameters, Outcome) {
        let bundle = load(RICH).expect("the fixture bundle loads");
        let forge = RecordedForge::new(&bundle.observations);
        let outcome = plan(&bundle.parameters, &forge).expect("the fixture plans");
        (bundle.parameters, outcome)
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("taskalisk-artifacts-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    fn start(cwd: &Path) -> Start<'_> {
        Start {
            tool: "taskalisk",
            v: "0",
            command: "plan",
            cwd,
            argv: Vec::new(),
            resolved: json!({}),
            inputs: Vec::new(),
            effects: json!({"reads": [], "writes": [], "network": false, "idempotent": true}),
            secrets: Vec::new(),
            secret_names: Vec::new(),
            human: None,
            retention: 50,
        }
    }

    fn lines(bytes: &[u8]) -> Vec<Value> {
        std::str::from_utf8(bytes)
            .expect("UTF-8")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect()
    }

    /// The receipts directory turns read-only after the receipt is open, as
    /// when a volume is remounted or an operator changes its mode: the run
    /// can still finish its receipt, but cannot create its own directory.
    #[test]
    fn an_unwritable_run_directory_is_exit_4_with_a_parley_error() {
        let dir = scratch("unwritable");
        let receipts = dir.join(".parley/receipts");
        let (parameters, outcome) = planned();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = {
            let mut run = Run::start(start(&dir), &mut out, &mut err).expect("a run");
            fs::set_permissions(&receipts, fs::Permissions::from_mode(0o555))
                .expect("the receipts directory turns read-only");
            assert!(
                fs::create_dir(receipts.join("probe")).is_err(),
                "precondition: the receipts directory refuses a new entry for this user"
            );
            write(&mut run, &parameters, &outcome, &Display::default());
            run.end()
        };
        fs::set_permissions(&receipts, fs::Permissions::from_mode(0o755)).expect("restored");
        let errors = lines(&err);
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(status, 4, "stderr: {errors:?}");
        let codes: Vec<&Value> = errors.iter().map(|line| &line["code"]).collect();
        assert_eq!(codes, [&json!("artifact.unwritable")], "{errors:?}");
        assert_eq!(errors[0]["_schema"]["id"], "parley.error");
        assert_eq!(errors[0]["detail"]["kind"], "graph");
    }
}
