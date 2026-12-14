//! Opt-in, shadow-only Axio observation export and non-blocking shadow
//! evaluation for `taskalisk admit` (flyingrobots/axio#49).
//!
//! # Invariants
//!
//! - **Strictly opt-in (default OFF):** when `TASKALISK_AXIO_SHADOW_DIR` is
//!   unset or empty, [`maybe_run`] returns immediately with zero filesystem
//!   I/O and zero subprocess calls.
//! - **Fail-open isolation:** no export error, missing binary, evaluation
//!   error, malformed receipt, timeout, or disagreement ever fails Taskalisk,
//!   changes its exit code, or alters stdout/stderr.
//! - **Legacy authority preserved:** every shadow audit record sets
//!   `authoritative_eligible == legacy.eligible` and `authorizes_merge: false`.
//! - **No `axio` crate dependency:** the exported JSON conforms to
//!   `axio.merge.input/1`, and optional evaluation invokes an external `axio`
//!   binary when available.

use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use issue_dag_gh::{CheckKind, CheckState, PullRequestGate};
use serde_json::{Value, json};

use crate::gate::{self, Chosen};

const ENV_SHADOW_DIR: &str = "TASKALISK_AXIO_SHADOW_DIR";
const ENV_AXIO_BIN: &str = "TASKALISK_AXIO_BIN";
const ENV_AXIO_TIMEOUT_MS: &str = "TASKALISK_AXIO_TIMEOUT_MS";

const DEFAULT_TIMEOUT_MS: u64 = 5_000;
const POLL_INTERVAL_MS: u64 = 10;
const MAX_RECEIPT_BYTES: usize = 16 * 1024 * 1024;

const AXIO_INPUT_SCHEMA: &str = "axio.merge.input/1";
const AXIO_RECEIPT_SCHEMA: &str = "axio.merge.receipt/1";
const AXIO_ERROR_SCHEMA: &str = "axio.merge.error/1";
const AXIO_MERGE_PROFILE: &str = "merge/1";
const AXIO_EVAL_SEMANTICS: &str = "axio.merge.eval/1";
const SHADOW_AUDIT_SCHEMA: &str = "taskalisk.axio_shadow_audit/1";
const SHADOW_POLICY_ID: &str = "taskalisk.admit.shadow/1";

/// Immutable review evidence captured by legacy admission for shadow export.
pub struct ReviewEvidence {
    pub status: &'static str,
    pub receipt: Option<Chosen>,
}

/// Immutable inputs consumed by legacy `taskalisk admit` for shadow export.
pub struct ShadowInput<'a> {
    pub reference: &'a IssueRef,
    pub expected_head: &'a str,
    pub head_now: &'a str,
    pub observed: &'a PullRequestGate,
    pub review: &'a ReviewEvidence,
    pub roster: &'a [(String, ReviewEvidence)],
    pub trust: &'a [String],
    pub legacy_eligible: bool,
    pub legacy_refusals: &'a [String],
}

enum AxioInvocation {
    Receipt {
        effective_eligibility: bool,
        ordinary_eligibility: bool,
        subject_id: String,
        policy_id: String,
        raw: Value,
    },
    EvaluationError(String),
    MalformedReceipt(String),
    Unavailable(String),
}

/// Whether opt-in Axio shadow export is enabled in the current environment.
#[must_use]
pub fn is_enabled() -> bool {
    std::env::var_os(ENV_SHADOW_DIR).is_some_and(|value| !value.is_empty())
}

/// Export immutable shadow observations and optionally run a non-blocking
/// shadow-only `axio evaluate` pass when `TASKALISK_AXIO_SHADOW_DIR` is set.
///
/// When `TASKALISK_AXIO_SHADOW_DIR` is unset or empty, performs zero extra I/O
/// and zero subprocess calls. Never fails or writes to stdout/stderr.
pub fn maybe_run(input: &ShadowInput<'_>) {
    let Some(dir) = std::env::var_os(ENV_SHADOW_DIR).filter(|value| !value.is_empty()) else {
        return;
    };
    let _ = run_shadow(&PathBuf::from(dir), input);
}

fn run_shadow(dir: &Path, input: &ShadowInput<'_>) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|err| format!("create shadow dir: {err}"))?;

    let slug = artifact_slug(input.reference, input.expected_head);
    let bundle_filename = format!("{slug}.axio-input.json");
    let audit_filename = format!("{slug}.shadow-audit.json");
    let bundle_path = dir.join(&bundle_filename);
    let audit_path = dir.join(&audit_filename);

    let (bundle, collection_complete) = build_axio_input(input);
    let bundle_bytes =
        serde_json::to_vec_pretty(&bundle).map_err(|err| format!("serialize bundle: {err}"))?;
    fs::write(&bundle_path, &bundle_bytes).map_err(|err| format!("write bundle: {err}"))?;

    let invocation = invoke_axio(&bundle_path);
    let audit = build_audit_record(input, collection_complete, &bundle_filename, invocation);
    let audit_bytes =
        serde_json::to_vec_pretty(&audit).map_err(|err| format!("serialize audit: {err}"))?;
    fs::write(&audit_path, &audit_bytes).map_err(|err| format!("write audit: {err}"))?;
    Ok(())
}

fn artifact_slug(reference: &IssueRef, expected_head: &str) -> String {
    let repo = Repo::of(reference);
    let sanitize = |text: &str| -> String {
        text.chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                    ch
                } else {
                    '_'
                }
            })
            .collect()
    };
    let short_head = expected_head.get(..12).unwrap_or(expected_head);
    format!(
        "{}-{}-pr{}-{}",
        sanitize(repo.owner()),
        sanitize(repo.name()),
        reference.number(),
        sanitize(short_head),
    )
}

const fn check_kind_word(kind: CheckKind) -> &'static str {
    match kind {
        CheckKind::CheckRun => "check_run",
        CheckKind::Status => "status",
    }
}

const fn check_outcome(state: CheckState) -> &'static str {
    match state {
        CheckState::Passed => "success",
        CheckState::Failed => "failure",
        CheckState::Pending => "pending",
    }
}

fn review_outcome(decision: &str, scope: Option<&str>, open_findings: Option<u64>) -> String {
    match decision {
        "READY" => match (scope, open_findings) {
            (Some("full"), Some(0)) => "approved".to_owned(),
            (Some("delta"), _) => "delta_only".to_owned(),
            (None, _) => "scope_undeclared".to_owned(),
            (Some("full"), _) => "findings_open".to_owned(),
            (Some(other), _) => format!("unrecognized_scope:{other}"),
        },
        "CHANGES_REQUIRED" | "BLOCKED" => "changes_requested".to_owned(),
        "INVESTIGATION_REQUIRED" => "investigation_required".to_owned(),
        "REFERRAL" => "referral".to_owned(),
        other => format!("unrecognized:{other}"),
    }
}

const fn collection_word(complete: bool) -> &'static str {
    if complete { "complete" } else { "incomplete" }
}

struct SubjectCoords<'a> {
    repo: String,
    pr_number: i64,
    target: &'a str,
    base: &'a str,
    head: &'a str,
    integration: &'a str,
}

fn push_check_observations(
    observed: &PullRequestGate,
    coords: &SubjectCoords<'_>,
    base_complete: bool,
    trusted_ci: &mut BTreeSet<String>,
    observations: &mut Vec<Value>,
) {
    let mut runs = gate::latest(&observed.checks);
    runs.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.app.cmp(&b.app))
    });
    let missing_required = observed.required.iter().any(|(name, app)| {
        !runs
            .iter()
            .any(|check| check.name == *name && (app.is_none() || *app == check.app))
    });
    let ci_complete = base_complete && !missing_required;
    for check in &runs {
        let raw_producer = match (check.kind, check.app) {
            (CheckKind::CheckRun, Some(app_id)) => format!("app:{app_id}"),
            (CheckKind::CheckRun, None) => "check_run".to_owned(),
            (CheckKind::Status, _) => "status".to_owned(),
        };
        let producer = if observed.cross_repository {
            format!("untrusted-cross-repo:{raw_producer}")
        } else {
            trusted_ci.insert(raw_producer.clone());
            raw_producer
        };
        let app_segment = check
            .app
            .map_or_else(|| "none".to_owned(), |id| id.to_string());
        observations.push(json!({
            "identity": format!(
                "taskalisk:check:{}:{}:{}:attempt:1",
                check_kind_word(check.kind),
                check.name,
                app_segment,
            ),
            "obligation": "ci",
            "producer": producer,
            "repository": coords.repo,
            "pull_request": coords.pr_number,
            "target": coords.target,
            "base": coords.base,
            "head": coords.head,
            "integration": coords.integration,
            "attempt": 1,
            "tick": 1,
            "collection": collection_word(ci_complete),
            "outcome": check_outcome(check.state),
        }));
    }
}

fn push_review_observations(
    input: &ShadowInput<'_>,
    coords: &SubjectCoords<'_>,
    base_complete: bool,
    trusted_review: &mut BTreeSet<String>,
    observations: &mut Vec<Value>,
) {
    for entry in input.trust {
        if !entry.is_empty() {
            trusted_review.insert(entry.clone());
        }
    }
    for (login, _) in input.roster {
        if !login.is_empty() {
            trusted_review.insert(login.clone());
        }
    }
    let mut seen_reviews = BTreeSet::new();
    let review_entries =
        std::iter::once(input.review).chain(input.roster.iter().map(|(_, evidence)| evidence));
    for evidence in review_entries {
        if let Some((receipt, reviewer, _)) = &evidence.receipt {
            trusted_review.insert(reviewer.clone());
            let identity = format!("taskalisk:review:{reviewer}:{}:attempt:1", receipt.head);
            if seen_reviews.insert(identity.clone()) {
                let complete = base_complete && evidence.status != "unsettled";
                observations.push(json!({
                    "identity": identity,
                    "obligation": "review",
                    "producer": reviewer,
                    "repository": coords.repo,
                    "pull_request": coords.pr_number,
                    "target": coords.target,
                    "base": coords.base,
                    "head": receipt.head,
                    "integration": coords.integration,
                    "attempt": 1,
                    "tick": 1,
                    "collection": collection_word(complete),
                    "outcome": review_outcome(
                        &receipt.decision,
                        receipt.scope.as_deref(),
                        receipt.open_findings,
                    ),
                }));
            }
        }
    }
}

fn build_axio_input(input: &ShadowInput<'_>) -> (Value, bool) {
    let observed = input.observed;
    let coords = SubjectCoords {
        repo: Repo::of(input.reference).to_string(),
        pr_number: i64::from(input.reference.number()),
        target: &observed.base,
        base: observed.base_sha.as_deref().unwrap_or("unknown"),
        head: &observed.head,
        integration: observed.integration_sha.as_deref().unwrap_or("unknown"),
    };
    let subject_id = format!(
        "taskalisk:{}#{}@{}:{}",
        coords.repo, coords.pr_number, coords.head, coords.integration,
    );
    let coords_complete = observed.base_sha.is_some() && observed.integration_sha.is_some();
    let base_complete =
        coords_complete && observed.head == input.expected_head && observed.head == input.head_now;

    let mut trusted_ci = BTreeSet::new();
    let mut trusted_review = BTreeSet::new();
    let mut observations = Vec::new();
    push_check_observations(
        observed,
        &coords,
        base_complete,
        &mut trusted_ci,
        &mut observations,
    );
    push_review_observations(
        input,
        &coords,
        base_complete,
        &mut trusted_review,
        &mut observations,
    );

    let threads_outcome = if observed.unresolved_threads > 0 {
        "unresolved"
    } else if observed.open_review_requests > 0 {
        "open_review_requests"
    } else if !base_complete {
        "incomplete"
    } else {
        "resolved"
    };
    observations.push(json!({
        "identity": format!("taskalisk:threads:{}#{}@{}:1", coords.repo, coords.pr_number, coords.head),
        "obligation": "conversations_resolved",
        "producer": "github",
        "repository": coords.repo,
        "pull_request": coords.pr_number,
        "target": coords.target,
        "base": coords.base,
        "head": coords.head,
        "integration": coords.integration,
        "attempt": 1,
        "tick": 1,
        "collection": collection_word(base_complete),
        "outcome": threads_outcome,
    }));

    let bundle = json!({
        "schema": AXIO_INPUT_SCHEMA,
        "subject": {
            "id": subject_id,
            "repository": coords.repo,
            "pull_request": coords.pr_number,
            "target": coords.target,
            "base": coords.base,
            "head": coords.head,
            "integration": coords.integration,
        },
        "context": {
            "evaluation_tick": 1,
            "window_start_tick": 1,
            "window_end_tick": 1,
            "trusted_producers": {
                "ci": trusted_ci.into_iter().collect::<Vec<_>>(),
                "review": trusted_review.into_iter().collect::<Vec<_>>(),
                "conversations_resolved": ["github"],
            },
            "trusted_grant_issuers": [],
        },
        "policy": {
            "id": SHADOW_POLICY_ID,
            "semantics": AXIO_EVAL_SEMANTICS,
            "required": ["ci", "review", "conversations_resolved"],
            "dependencies": {},
            "exception_allowed": false,
            "nonwaivable": [],
        },
        "observations": observations,
        "grant": Value::Null,
    });

    (bundle, base_complete)
}

fn timeout_duration() -> Duration {
    let millis = std::env::var(ENV_AXIO_TIMEOUT_MS)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|&ms| ms > 0)
        .unwrap_or(DEFAULT_TIMEOUT_MS);
    Duration::from_millis(millis)
}

fn read_bounded_stream<R: Read>(mut reader: R) -> Result<Vec<u8>, String> {
    let cap = MAX_RECEIPT_BYTES.saturating_add(1);
    let mut buf = Vec::new();
    reader
        .by_ref()
        .take(u64::try_from(cap).unwrap_or(u64::MAX))
        .read_to_end(&mut buf)
        .map_err(|err| format!("read axio output: {err}"))?;
    if buf.len() > MAX_RECEIPT_BYTES {
        return Err(format!(
            "axio output exceeded maximum {MAX_RECEIPT_BYTES} bytes"
        ));
    }
    Ok(buf)
}

fn invoke_axio(bundle_path: &Path) -> AxioInvocation {
    let bin = std::env::var_os(ENV_AXIO_BIN)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "axio".into());

    let mut child = match Command::new(&bin)
        .arg("evaluate")
        .arg("--bundle")
        .arg(bundle_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => return AxioInvocation::Unavailable(format!("spawn axio failed: {err}")),
    };

    let stdout_handle = child
        .stdout
        .take()
        .map(|stdout| thread::spawn(move || read_bounded_stream(stdout)));

    let deadline = Instant::now() + timeout_duration();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    if let Some(handle) = stdout_handle {
                        let _ = handle.join();
                    }
                    return AxioInvocation::Unavailable("axio evaluate timed out".to_owned());
                }
                thread::sleep(Duration::from_millis(POLL_INTERVAL_MS));
            }
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                if let Some(handle) = stdout_handle {
                    let _ = handle.join();
                }
                return AxioInvocation::Unavailable(format!("wait axio failed: {err}"));
            }
        }
    }

    let bytes = match stdout_handle {
        Some(handle) => match handle.join() {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(err)) => return AxioInvocation::MalformedReceipt(err),
            Err(_) => {
                return AxioInvocation::MalformedReceipt(
                    "stdout reader thread panicked".to_owned(),
                );
            }
        },
        None => Vec::new(),
    };

    decode_axio_output(&bytes)
}

fn decode_axio_output(bytes: &[u8]) -> AxioInvocation {
    if bytes.is_empty() {
        return AxioInvocation::MalformedReceipt("empty axio output".to_owned());
    }
    let parsed: Value = match serde_json::from_slice(bytes) {
        Ok(value) => value,
        Err(err) => {
            return AxioInvocation::MalformedReceipt(format!("axio JSON decode failed: {err}"));
        }
    };

    if parsed.get("schema").and_then(Value::as_str) == Some(AXIO_ERROR_SCHEMA)
        && parsed.get("result_kind").and_then(Value::as_str) == Some("evaluation_error")
    {
        let category = parsed
            .get("error_category")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let reason = parsed
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        return AxioInvocation::EvaluationError(format!("{category}: {reason}"));
    }

    let valid_envelope = parsed.get("schema").and_then(Value::as_str) == Some(AXIO_RECEIPT_SCHEMA)
        && parsed.get("profile").and_then(Value::as_str) == Some(AXIO_MERGE_PROFILE)
        && parsed.get("evaluator_semantics").and_then(Value::as_str) == Some(AXIO_EVAL_SEMANTICS)
        && parsed.get("result_kind").and_then(Value::as_str) == Some("receipt");
    if !valid_envelope {
        return AxioInvocation::MalformedReceipt(
            "receipt envelope does not match normative v1 contract".to_owned(),
        );
    }

    let (
        Some(effective_eligibility),
        Some(ordinary_eligibility),
        Some(subject_id),
        Some(policy_id),
    ) = (
        parsed.get("effective_eligibility").and_then(Value::as_bool),
        parsed.get("ordinary_eligibility").and_then(Value::as_bool),
        parsed.get("subject_id").and_then(Value::as_str),
        parsed.get("policy_id").and_then(Value::as_str),
    )
    else {
        return AxioInvocation::MalformedReceipt(
            "receipt missing required eligibility or identity fields".to_owned(),
        );
    };

    AxioInvocation::Receipt {
        effective_eligibility,
        ordinary_eligibility,
        subject_id: subject_id.to_owned(),
        policy_id: policy_id.to_owned(),
        raw: parsed,
    }
}

struct ComparisonSummary {
    classification: &'static str,
    axio_eligible: Option<bool>,
    axio_ordinary_eligible: Option<bool>,
    axio_subject_id: Option<String>,
    axio_policy_id: Option<String>,
    detail: Option<String>,
    axio_receipt: Option<Value>,
}

fn classify_invocation(
    pr_ref: &str,
    expected_head: &str,
    legacy_eligible: bool,
    invocation: AxioInvocation,
) -> ComparisonSummary {
    match invocation {
        AxioInvocation::Unavailable(reason) => ComparisonSummary {
            classification: "axio_unavailable",
            axio_eligible: None,
            axio_ordinary_eligible: None,
            axio_subject_id: None,
            axio_policy_id: None,
            detail: Some(reason),
            axio_receipt: None,
        },
        AxioInvocation::EvaluationError(reason) => ComparisonSummary {
            classification: "axio_evaluation_error",
            axio_eligible: None,
            axio_ordinary_eligible: None,
            axio_subject_id: None,
            axio_policy_id: None,
            detail: Some(reason),
            axio_receipt: None,
        },
        AxioInvocation::MalformedReceipt(reason) => ComparisonSummary {
            classification: "axio_malformed_receipt",
            axio_eligible: None,
            axio_ordinary_eligible: None,
            axio_subject_id: None,
            axio_policy_id: None,
            detail: Some(reason),
            axio_receipt: None,
        },
        AxioInvocation::Receipt {
            effective_eligibility,
            ordinary_eligibility,
            subject_id,
            policy_id,
            raw,
        } => {
            let expected_prefix = format!("taskalisk:{pr_ref}@{expected_head}:");
            if subject_id.starts_with("taskalisk:") && !subject_id.starts_with(&expected_prefix) {
                ComparisonSummary {
                    classification: "incomparable",
                    axio_eligible: Some(effective_eligibility),
                    axio_ordinary_eligible: Some(ordinary_eligibility),
                    detail: Some(format!(
                        "receipt subject '{subject_id}' does not match legacy subject '{pr_ref}@{expected_head}'"
                    )),
                    axio_subject_id: Some(subject_id),
                    axio_policy_id: Some(policy_id),
                    axio_receipt: Some(raw),
                }
            } else {
                ComparisonSummary {
                    classification: if effective_eligibility == legacy_eligible {
                        "agreement"
                    } else {
                        "disagreement"
                    },
                    axio_eligible: Some(effective_eligibility),
                    axio_ordinary_eligible: Some(ordinary_eligibility),
                    axio_subject_id: Some(subject_id),
                    axio_policy_id: Some(policy_id),
                    detail: None,
                    axio_receipt: Some(raw),
                }
            }
        }
    }
}

fn build_audit_record(
    input: &ShadowInput<'_>,
    collection_complete: bool,
    bundle_filename: &str,
    invocation: AxioInvocation,
) -> Value {
    let repo = Repo::of(input.reference).to_string();
    let pr_ref = input.reference.to_string();
    let summary = classify_invocation(
        &pr_ref,
        input.expected_head,
        input.legacy_eligible,
        invocation,
    );

    json!({
        "schema": SHADOW_AUDIT_SCHEMA,
        "authorizes_merge": false,
        "authoritative_eligible": input.legacy_eligible,
        "pull_request": pr_ref,
        "repository": repo,
        "pull_request_number": input.reference.number(),
        "target": input.observed.base,
        "base_sha": input.observed.base_sha,
        "expected_head": input.expected_head,
        "head_sha": input.observed.head,
        "head_now_sha": input.head_now,
        "integration_sha": input.observed.integration_sha,
        "collection_complete": collection_complete,
        "legacy": {
            "eligible": input.legacy_eligible,
            "refusals": input.legacy_refusals,
        },
        "axio_bundle_file": bundle_filename,
        "axio_eligible": summary.axio_eligible,
        "axio_ordinary_eligible": summary.axio_ordinary_eligible,
        "axio_subject_id": summary.axio_subject_id,
        "axio_policy_id": summary.axio_policy_id,
        "classification": summary.classification,
        "detail": summary.detail,
        "axio_receipt": summary.axio_receipt,
    })
}
