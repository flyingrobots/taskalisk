//! This module owns the projection of a plan into `dag.json`.
//!
//! Stub: the red commit of flyingrobots/taskalisk#234.

use issue_dag_core::{Outcome, Parameters};
use serde_json::Value;

use crate::render::{Display, NotRendered};

pub(super) fn of(
    parameters: &Parameters,
    outcome: &Outcome,
    display: Option<&Display>,
) -> Result<Option<Value>, NotRendered> {
    let _ = (parameters, outcome, display);
    Ok(None)
}
