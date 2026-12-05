//! This module owns writing a plan's artifacts beside its receipt.
//!
//! Stub: the red commit of flyingrobots/taskalisk#234.

use issue_dag_core::{Outcome, Parameters};

use crate::parley::Run;
use crate::render::Display;

/// Writes the artifacts of an `ok` plan into the run's own directory.
pub(crate) fn write(
    run: &mut Run<'_>,
    parameters: &Parameters,
    outcome: &Outcome,
    display: &Display,
) {
    let _ = (run, parameters, outcome, display);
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
