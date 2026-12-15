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
//! - **Per-invocation artifact isolation:** every shadow evaluation creates a
//!   unique `<stem>.axio-input.json` and `<stem>.shadow-audit.json` pair via
//!   `create_new(true)` so repeated or concurrent runs on the same PR and head
//!   never overwrite or cross-contaminate one another.
//! - **Legacy authority preserved:** every shadow audit record sets
//!   `authoritative_eligible == legacy.eligible` and `authorizes_merge: false`.
//! - **No `axio` crate dependency:** the exported JSON conforms to
//!   `axio.merge.input/1`, and optional evaluation invokes an external `axio`
//!   binary when available.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use issue_dag_core::{Identity, IssueRef, Repo};
use issue_dag_gh::{CheckKind, CheckState, PullRequestGate};
use serde_json::{Map, Value, json};

use crate::gate::{self, Chosen};

const ENV_SHADOW_DIR: &str = "TASKALISK_AXIO_SHADOW_DIR";
const ENV_AXIO_BIN: &str = "TASKALISK_AXIO_BIN";
const ENV_AXIO_TIMEOUT_MS: &str = "TASKALISK_AXIO_TIMEOUT_MS";

const DEFAULT_TIMEOUT_MS: u64 = 5_000;
const POLL_INTERVAL_MS: u64 = 10;
const STREAM_DRAIN_GRACE_MS: u64 = 5;
const MAX_RECEIPT_BYTES: usize = 16 * 1024 * 1024;
const MAX_STDERR_SUMMARY_CHARS: usize = 256;
const MAX_ARTIFACT_CREATE_ATTEMPTS: u32 = 64;

const AXIO_INPUT_SCHEMA: &str = "axio.merge.input/1";
const AXIO_RECEIPT_SCHEMA: &str = "axio.merge.receipt/1";
const AXIO_ERROR_SCHEMA: &str = "axio.merge.error/1";
const AXIO_MERGE_PROFILE: &str = "merge/1";
const AXIO_EVAL_SEMANTICS: &str = "axio.merge.eval/1";
const SHADOW_AUDIT_SCHEMA: &str = "taskalisk.axio_shadow_audit/1";
const SHADOW_POLICY_ID: &str = "taskalisk.admit.shadow/1";

static NEXT_ARTIFACT_SEQ: AtomicU64 = AtomicU64::new(0);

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
    pub ignored_checks: &'a BTreeSet<String>,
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

struct ReservedArtifacts {
    bundle_filename: String,
    bundle_path: PathBuf,
    bundle_file: File,
    audit_file: File,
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

fn reserve_artifacts(dir: &Path, slug: &str) -> Result<ReservedArtifacts, String> {
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    for attempt in 0..MAX_ARTIFACT_CREATE_ATTEMPTS {
        let seq = NEXT_ARTIFACT_SEQ.fetch_add(1, Ordering::Relaxed);
        let stem = if attempt == 0 {
            format!("{slug}-{nanos}-p{pid}-seq{seq}")
        } else {
            format!("{slug}-{nanos}-p{pid}-seq{seq}-r{attempt}")
        };
        let bundle_filename = format!("{stem}.axio-input.json");
        let audit_filename = format!("{stem}.shadow-audit.json");
        let bundle_path = dir.join(&bundle_filename);
        let audit_path = dir.join(&audit_filename);

        let bundle_file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&bundle_path)
        {
            Ok(file) => file,
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(format!("create bundle file: {err}")),
        };

        let audit_file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&audit_path)
        {
            Ok(file) => file,
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                let _ = fs::remove_file(&bundle_path);
                continue;
            }
            Err(err) => {
                let _ = fs::remove_file(&bundle_path);
                return Err(format!("create audit file: {err}"));
            }
        };

        return Ok(ReservedArtifacts {
            bundle_filename,
            bundle_path,
            bundle_file,
            audit_file,
        });
    }
    Err("unable to reserve unique shadow artifact stem".to_owned())
}

fn run_shadow(dir: &Path, input: &ShadowInput<'_>) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|err| format!("create shadow dir: {err}"))?;

    let slug = artifact_slug(input.reference, input.expected_head);
    let mut reserved = reserve_artifacts(dir, &slug)?;

    let BuiltBundle {
        bundle,
        subject_id,
        collection_complete,
    } = build_axio_input(input);
    let bundle_bytes =
        serde_json::to_vec_pretty(&bundle).map_err(|err| format!("serialize bundle: {err}"))?;
    reserved
        .bundle_file
        .write_all(&bundle_bytes)
        .and_then(|()| reserved.bundle_file.flush())
        .map_err(|err| format!("write bundle: {err}"))?;
    drop(reserved.bundle_file);

    let invocation = invoke_axio(&reserved.bundle_path);
    let audit = build_audit_record(
        input,
        &subject_id,
        collection_complete,
        &reserved.bundle_filename,
        invocation,
    );
    let audit_bytes =
        serde_json::to_vec_pretty(&audit).map_err(|err| format!("serialize audit: {err}"))?;
    reserved
        .audit_file
        .write_all(&audit_bytes)
        .and_then(|()| reserved.audit_file.flush())
        .map_err(|err| format!("write audit: {err}"))?;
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

fn canonical_identity_key(identity: &Identity) -> String {
    if identity.bot {
        format!("{}[bot]", identity.name)
    } else {
        identity.name.clone()
    }
}

struct SubjectCoords<'a> {
    repo: String,
    pr_number: i64,
    target: &'a str,
    base: &'a str,
    head: &'a str,
    integration: &'a str,
}

struct BuiltBundle {
    bundle: Value,
    subject_id: String,
    collection_complete: bool,
}

fn push_check_observations(
    observed: &PullRequestGate,
    ignored_checks: &BTreeSet<String>,
    coords: &SubjectCoords<'_>,
    base_complete: bool,
    trusted_ci: &mut BTreeSet<String>,
    observations: &mut Vec<Value>,
) {
    let filtered_checks: Vec<_> = observed
        .checks
        .iter()
        .filter(|check| !ignored_checks.contains(&check.name))
        .cloned()
        .collect();
    let required: Vec<&(String, Option<u64>)> = observed
        .required
        .iter()
        .filter(|(name, _)| !ignored_checks.contains(name))
        .collect();

    let mut runs = gate::latest(&filtered_checks);
    runs.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.app.cmp(&b.app))
    });
    let missing_required = required.iter().any(|(name, app)| {
        !runs
            .iter()
            .any(|check| check.name == *name && (app.is_none() || *app == check.app))
    });
    let ci_complete = base_complete && !missing_required;
    for check in &runs {
        let is_gating = if required.is_empty() {
            check.kind == CheckKind::CheckRun
        } else {
            required
                .iter()
                .any(|(name, app)| *name == check.name && (app.is_none() || *app == check.app))
        };
        let raw_producer = match (check.kind, check.app) {
            (CheckKind::CheckRun, Some(app_id)) => format!("app:{app_id}"),
            (CheckKind::CheckRun, None) => "check_run".to_owned(),
            (CheckKind::Status, _) => "status".to_owned(),
        };
        let producer = if observed.cross_repository {
            format!("untrusted-cross-repo:{raw_producer}")
        } else {
            if is_gating {
                trusted_ci.insert(raw_producer.clone());
            }
            raw_producer
        };
        let obligation = if is_gating { "ci" } else { "ci:informational" };
        let row_complete = if is_gating {
            ci_complete
        } else {
            base_complete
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
            "obligation": obligation,
            "producer": producer,
            "repository": coords.repo,
            "pull_request": coords.pr_number,
            "target": coords.target,
            "base": coords.base,
            "head": coords.head,
            "integration": coords.integration,
            "attempt": 1,
            "tick": 1,
            "collection": collection_word(row_complete),
            "outcome": check_outcome(check.state),
        }));
    }
}

fn push_review_observations(
    input: &ShadowInput<'_>,
    coords: &SubjectCoords<'_>,
    base_complete: bool,
    trusted_review: &mut BTreeSet<String>,
    roster_obligations: &mut BTreeSet<(String, String)>,
    observations: &mut Vec<Value>,
) {
    for entry in input.trust {
        if !entry.is_empty() {
            trusted_review.insert(canonical_identity_key(&Identity::of_entry(entry)));
        }
    }

    if let Some((receipt, reviewer, is_bot)) = &input.review.receipt {
        let producer = canonical_identity_key(&gate::identity(reviewer, *is_bot));
        trusted_review.insert(producer.clone());
        let complete = base_complete && input.review.status != "unsettled";
        observations.push(json!({
            "identity": format!("taskalisk:review:{producer}:{}:attempt:1", receipt.head),
            "obligation": "review",
            "producer": producer,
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

    let mut seen_roster_obs = BTreeSet::new();
    for (login, evidence) in input.roster {
        if login.is_empty() {
            continue;
        }
        let member_key = canonical_identity_key(&Identity::of_entry(login));
        trusted_review.insert(member_key.clone());
        let obligation_id = format!("review:{member_key}");
        roster_obligations.insert((obligation_id.clone(), member_key));

        if let Some((receipt, reviewer, is_bot)) = &evidence.receipt {
            let producer = canonical_identity_key(&gate::identity(reviewer, *is_bot));
            let identity = format!(
                "taskalisk:review:{producer}:{}:attempt:1:ob:{obligation_id}",
                receipt.head
            );
            if seen_roster_obs.insert(identity.clone()) {
                let complete = base_complete && evidence.status != "unsettled";
                observations.push(json!({
                    "identity": identity,
                    "obligation": obligation_id,
                    "producer": producer,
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

fn build_policy_and_context(
    trusted_ci: BTreeSet<String>,
    trusted_review: BTreeSet<String>,
    roster_obligations: BTreeSet<(String, String)>,
) -> (Value, Value) {
    let mut trusted_producers = Map::new();
    trusted_producers.insert(
        "ci".to_owned(),
        json!(trusted_ci.into_iter().collect::<Vec<_>>()),
    );
    trusted_producers.insert(
        "review".to_owned(),
        json!(trusted_review.into_iter().collect::<Vec<_>>()),
    );
    trusted_producers.insert("conversations_resolved".to_owned(), json!(["github"]));

    let mut required = vec![
        "ci".to_owned(),
        "review".to_owned(),
        "conversations_resolved".to_owned(),
    ];
    let mut obligation_specs = Map::new();
    for (obligation_id, member_key) in roster_obligations {
        required.push(obligation_id.clone());
        trusted_producers.insert(obligation_id.clone(), json!([member_key]));
        obligation_specs.insert(
            obligation_id,
            json!({
                "positive_outcomes": ["approved"],
                "adverse_outcomes": ["changes_requested"],
            }),
        );
    }

    let mut policy = Map::new();
    policy.insert("id".to_owned(), json!(SHADOW_POLICY_ID));
    policy.insert("semantics".to_owned(), json!(AXIO_EVAL_SEMANTICS));
    policy.insert("required".to_owned(), json!(required));
    policy.insert("dependencies".to_owned(), json!({}));
    policy.insert("exception_allowed".to_owned(), json!(false));
    policy.insert("nonwaivable".to_owned(), json!([]));
    if !obligation_specs.is_empty() {
        policy.insert(
            "obligation_specs".to_owned(),
            Value::Object(obligation_specs),
        );
    }

    let context = json!({
        "evaluation_tick": 1,
        "window_start_tick": 1,
        "window_end_tick": 1,
        "trusted_producers": Value::Object(trusted_producers),
        "trusted_grant_issuers": [],
    });
    (context, Value::Object(policy))
}

fn build_axio_input(input: &ShadowInput<'_>) -> BuiltBundle {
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
    let mut roster_obligations = BTreeSet::new();
    let mut observations = Vec::new();
    push_check_observations(
        observed,
        input.ignored_checks,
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
        &mut roster_obligations,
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

    let (context, policy) =
        build_policy_and_context(trusted_ci, trusted_review, roster_obligations);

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
        "context": context,
        "policy": policy,
        "observations": observations,
        "grant": Value::Null,
    });

    BuiltBundle {
        bundle,
        subject_id,
        collection_complete: base_complete,
    }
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

fn spawn_bounded_reader(
    pipe: Option<impl Read + Send + 'static>,
) -> mpsc::Receiver<Result<Vec<u8>, String>> {
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let result = pipe.map_or_else(|| Ok(Vec::new()), read_bounded_stream);
        let _ = tx.send(result);
    });
    rx
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn kill_process_group(group: rustix::process::Pid) {
    let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
}

fn invoke_axio(bundle_path: &Path) -> AxioInvocation {
    let bin = std::env::var_os(ENV_AXIO_BIN)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "axio".into());

    let deadline = Instant::now() + timeout_duration();
    let mut command = Command::new(&bin);
    command
        .arg("evaluate")
        .arg("--bundle")
        .arg(bundle_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => return AxioInvocation::Unavailable(format!("spawn axio failed: {err}")),
    };
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let group = rustix::process::Pid::from_child(&child);

    let stdout_rx = spawn_bounded_reader(child.stdout.take());
    let stderr_rx = spawn_bounded_reader(child.stderr.take());

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    #[cfg(any(target_os = "linux", target_os = "macos"))]
                    kill_process_group(group);
                    let _ = child.kill();
                    let _ = child.wait();
                    return AxioInvocation::Unavailable("axio evaluate timed out".to_owned());
                }
                thread::sleep(remaining.min(Duration::from_millis(POLL_INTERVAL_MS)));
            }
            Err(err) => {
                #[cfg(any(target_os = "linux", target_os = "macos"))]
                kill_process_group(group);
                let _ = child.kill();
                let _ = child.wait();
                return AxioInvocation::Unavailable(format!("wait axio failed: {err}"));
            }
        }
    };

    let drain_timeout = || {
        deadline
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(STREAM_DRAIN_GRACE_MS))
    };
    let Ok(stdout_res) = stdout_rx.recv_timeout(drain_timeout()) else {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        kill_process_group(group);
        return AxioInvocation::Unavailable("axio evaluate timed out".to_owned());
    };
    let Ok(stderr_res) = stderr_rx.recv_timeout(drain_timeout()) else {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        kill_process_group(group);
        return AxioInvocation::Unavailable("axio evaluate timed out".to_owned());
    };
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    kill_process_group(group);

    decode_process_output(status.code(), stdout_res, stderr_res)
}

fn is_blank(bytes: &[u8]) -> bool {
    bytes.iter().all(u8::is_ascii_whitespace)
}

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn summarize_stderr(stderr_res: Result<Vec<u8>, String>) -> Option<String> {
    let text = match stderr_res {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(err) => err,
    };
    let folded = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if folded.is_empty() {
        return None;
    }
    let truncated: String = folded.chars().take(MAX_STDERR_SUMMARY_CHARS).collect();
    Some(truncated)
}

fn decode_process_output(
    exit_code: Option<i32>,
    stdout_res: Result<Vec<u8>, String>,
    stderr_res: Result<Vec<u8>, String>,
) -> AxioInvocation {
    match exit_code {
        Some(code @ (0 | 1)) => {
            let stdout_bytes = match stdout_res {
                Ok(bytes) => bytes,
                Err(err) => return AxioInvocation::MalformedReceipt(err),
            };
            if let Err(err) = stderr_res {
                return AxioInvocation::MalformedReceipt(err);
            }
            decode_receipt_output(&stdout_bytes, code == 0)
        }
        Some(2) => {
            let stderr_bytes = match stderr_res {
                Ok(bytes) => bytes,
                Err(err) => return AxioInvocation::MalformedReceipt(err),
            };
            if !is_blank(&stderr_bytes) {
                return decode_error_output(&stderr_bytes);
            }
            let stdout_bytes = match stdout_res {
                Ok(bytes) => bytes,
                Err(err) => return AxioInvocation::MalformedReceipt(err),
            };
            if !is_blank(&stdout_bytes) {
                return decode_error_output(&stdout_bytes);
            }
            AxioInvocation::MalformedReceipt(
                "axio exited with status 2 without evaluation_error payload".to_owned(),
            )
        }
        Some(code) => {
            let detail = summarize_stderr(stderr_res).map_or_else(
                || format!("axio evaluate exited with status {code}"),
                |summary| format!("axio evaluate exited with status {code}: {summary}"),
            );
            AxioInvocation::Unavailable(detail)
        }
        None => AxioInvocation::Unavailable("axio evaluate terminated by signal".to_owned()),
    }
}

fn decode_error_output(bytes: &[u8]) -> AxioInvocation {
    let parsed: Value = match serde_json::from_slice(bytes) {
        Ok(value) => value,
        Err(err) => {
            return AxioInvocation::MalformedReceipt(format!(
                "axio evaluation error JSON decode failed: {err}"
            ));
        }
    };
    let valid_error = parsed.get("schema").and_then(Value::as_str) == Some(AXIO_ERROR_SCHEMA)
        && parsed.get("evaluator_semantics").and_then(Value::as_str) == Some(AXIO_EVAL_SEMANTICS)
        && parsed.get("result_kind").and_then(Value::as_str) == Some("evaluation_error");
    if !valid_error {
        return AxioInvocation::MalformedReceipt(
            "exit status 2 payload does not match normative axio.merge.error/1 contract".to_owned(),
        );
    }
    let (Some(category), Some(reason)) = (
        parsed
            .get("error_category")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty()),
        parsed
            .get("reason")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty()),
    ) else {
        return AxioInvocation::MalformedReceipt(
            "axio.merge.error/1 missing required error_category or reason".to_owned(),
        );
    };
    AxioInvocation::EvaluationError(format!("{category}: {reason}"))
}

fn decode_receipt_output(bytes: &[u8], expected_effective_eligibility: bool) -> AxioInvocation {
    if is_blank(bytes) {
        return AxioInvocation::MalformedReceipt("empty axio receipt output".to_owned());
    }
    let parsed: Value = match serde_json::from_slice(bytes) {
        Ok(value) => value,
        Err(err) => {
            return AxioInvocation::MalformedReceipt(format!("axio JSON decode failed: {err}"));
        }
    };
    let Some(obj) = parsed.as_object() else {
        return AxioInvocation::MalformedReceipt(
            "receipt payload must be a JSON object".to_owned(),
        );
    };

    let valid_envelope = obj.get("schema").and_then(Value::as_str) == Some(AXIO_RECEIPT_SCHEMA)
        && obj.get("profile").and_then(Value::as_str) == Some(AXIO_MERGE_PROFILE)
        && obj.get("evaluator_semantics").and_then(Value::as_str) == Some(AXIO_EVAL_SEMANTICS)
        && obj.get("result_kind").and_then(Value::as_str) == Some("receipt");
    if !valid_envelope {
        return AxioInvocation::MalformedReceipt(
            "receipt envelope does not match normative v1 contract".to_owned(),
        );
    }

    let valid_digests = obj
        .get("policy_digest")
        .and_then(Value::as_str)
        .is_some_and(is_sha256_hex)
        && obj
            .get("evidence_manifest_digest")
            .and_then(Value::as_str)
            .is_some_and(is_sha256_hex)
        && obj
            .get("evaluation_input_digest")
            .and_then(Value::as_str)
            .is_some_and(is_sha256_hex);
    if !valid_digests {
        return AxioInvocation::MalformedReceipt(
            "receipt missing valid 64-character lowercase hex v1 digest fields".to_owned(),
        );
    }

    if !obj.get("obligations").is_some_and(Value::is_array) {
        return AxioInvocation::MalformedReceipt(
            "receipt missing required obligations array".to_owned(),
        );
    }

    if !obj
        .get("exception")
        .is_some_and(|exc| exc.is_null() || exc.is_object())
    {
        return AxioInvocation::MalformedReceipt(
            "receipt missing required nullable field 'exception'".to_owned(),
        );
    }

    let (
        Some(effective_eligibility),
        Some(ordinary_eligibility),
        Some(subject_id),
        Some(policy_id),
    ) = (
        obj.get("effective_eligibility").and_then(Value::as_bool),
        obj.get("ordinary_eligibility").and_then(Value::as_bool),
        obj.get("subject_id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty()),
        obj.get("policy_id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty()),
    )
    else {
        return AxioInvocation::MalformedReceipt(
            "receipt missing required eligibility or identity fields".to_owned(),
        );
    };

    if effective_eligibility != expected_effective_eligibility {
        return AxioInvocation::MalformedReceipt(format!(
            "axio exit code contradicts receipt effective_eligibility={effective_eligibility}"
        ));
    }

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
    expected_subject_id: &str,
    expected_policy_id: &str,
    collection_complete: bool,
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
            if subject_id != expected_subject_id {
                ComparisonSummary {
                    classification: "subject_mismatch",
                    axio_eligible: Some(effective_eligibility),
                    axio_ordinary_eligible: Some(ordinary_eligibility),
                    detail: Some(format!(
                        "receipt subject_id '{subject_id}' does not match exported subject_id '{expected_subject_id}'"
                    )),
                    axio_subject_id: Some(subject_id),
                    axio_policy_id: Some(policy_id),
                    axio_receipt: Some(raw),
                }
            } else if policy_id != expected_policy_id {
                ComparisonSummary {
                    classification: "policy_difference",
                    axio_eligible: Some(effective_eligibility),
                    axio_ordinary_eligible: Some(ordinary_eligibility),
                    detail: Some(format!(
                        "receipt policy_id '{policy_id}' does not match expected policy_id '{expected_policy_id}'"
                    )),
                    axio_subject_id: Some(subject_id),
                    axio_policy_id: Some(policy_id),
                    axio_receipt: Some(raw),
                }
            } else if !collection_complete {
                ComparisonSummary {
                    classification: "incomplete_or_incomparable",
                    axio_eligible: Some(effective_eligibility),
                    axio_ordinary_eligible: Some(ordinary_eligibility),
                    detail: Some(
                        "observation collection was incomplete or candidate head moved".to_owned(),
                    ),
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
    expected_subject_id: &str,
    collection_complete: bool,
    bundle_filename: &str,
    invocation: AxioInvocation,
) -> Value {
    let repo = Repo::of(input.reference).to_string();
    let pr_ref = input.reference.to_string();
    let summary = classify_invocation(
        expected_subject_id,
        SHADOW_POLICY_ID,
        collection_complete,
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
