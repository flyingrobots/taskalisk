//! Argument construction for one atomic task and resource reservation.

mod barrier;
mod clock;
mod grant;
mod observer;
mod process;
mod snapshot;
pub mod staged;

use std::collections::BTreeSet;

use issue_dag_core::{IssueRef, MeterClaim};

use crate::{render, sha256};

pub use clock::Clock;
pub use process::{GitLocksStore, PendingReservation, RenewalError, Reservation, ReserveFailure};

/// The lease, in seconds, that a renewal requests: ADR 0015 D6's pilot
/// default.
pub const RENEWAL_LEASE_SECONDS: u64 = 60;

/// How often a running task renews its reservation: ADR 0015 D6's pilot
/// default.
pub const RENEWAL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(15);

/// A refused or incompletely observed reservation operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReservationError {
    /// The request cannot be represented in Git Locks.
    InvalidRequest,
    /// The configured store or executable is unavailable or changed.
    Unavailable,
    /// The authority definitively refused the request without a grant.
    Contended,
    /// The store does not define a requested meter. Nothing was granted.
    UndefinedMeter,
    /// A declared hold lies under `task/`, which only task keys may use.
    TaskNamespaceHold,
    /// An earlier local attempt still owns the durable admission barrier.
    RecoveryRequired,
    /// The exact authority outcome still needs reconciliation.
    Unconfirmed,
}

/// Whether a declared hold lies under `task/`, where Taskalisk keeps task
/// keys. Such a hold could cover this task's key or other tasks' keys.
fn in_task_namespace(hold: &str) -> bool {
    let path = hold.strip_prefix("./").unwrap_or(hold);
    let path = path.strip_suffix('/').unwrap_or(path);
    path == "task" || path.starts_with("task/")
}

fn task_job(task_key: &str) -> String {
    format!("taskalisk-{}", sha256::hex(task_key.as_bytes()))
}

/// Builds a Git Locks v0.9.0 wrapper invocation up to the command boundary.
///
/// The task is always a path in the reservation. The backend publishes that
/// path, the declared holds, and all weighted meters in one transaction. The
/// caller supplies the trusted command after the final separator. It returns
/// `None` for a request Git Locks cannot represent, including a task whose
/// owner or repository name is `.` or `..`, and for any hold under `task/`,
/// which is reserved for task keys.
#[must_use]
pub fn wrapper_args(
    task: &IssueRef,
    holder: &str,
    ttl_seconds: u64,
    holds: &BTreeSet<String>,
    meters: &[MeterClaim],
) -> Option<Vec<String>> {
    if holder.is_empty()
        || holder.contains(['\n', '\r', '\0'])
        || ttl_seconds == 0
        || i64::try_from(ttl_seconds).is_err()
    {
        return None;
    }

    let task_key = crate::task_lease::key(task);
    let job = task_job(&task_key);
    let mut args = vec![
        "with".to_owned(),
        "--job".to_owned(),
        job,
        "--holder".to_owned(),
        holder.to_owned(),
        "--ttl".to_owned(),
        ttl_seconds.to_string(),
    ];
    if holds.iter().any(|hold| in_task_namespace(hold)) {
        return None;
    }
    // Owner and repository names may consist of dots, which Git Locks
    // refuses as path components only after the intent is written.
    if [task.owner(), task.repo()]
        .iter()
        .any(|name| matches!(*name, "." | ".."))
    {
        return None;
    }
    args.extend(render::lock_args(holds, meters)?);
    args.push(task_key);
    args.push("--".to_owned());
    Some(args)
}
