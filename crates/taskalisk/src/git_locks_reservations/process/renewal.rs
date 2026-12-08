//! Renewal of a held reservation under its acquisition guard.
//!
//! Git Locks 0.9.0 `extend --acquisition` rewrites a job's record with a
//! later expiry and moves its path refs to the new record in one ref
//! transaction, but only while the job's current record carries that
//! acquisition. It leaves the job's meter slots at their original expiry.
//! The client's only slot refresh, `sem acquire`, has no acquisition guard:
//! it commits separately from `extend` and refreshes any live slot held
//! under the job name, whoever calls it. So a metered reservation is
//! refused.
//!
//! The conservative deadline after an unconfirmed renewal assumes one host
//! and one wall clock that does not step backwards: Git Locks reads its time
//! with `date +%s` no earlier than the request started, so a committed
//! renewal expires no earlier than the start, in whole seconds, plus the TTL.

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::Value;

use crate::claim_authority::Lease;

use super::super::clock::Deadline;
use super::{GitLocksStore, Reservation, WAIT};

const MAX_OUTPUT: u64 = 64 * 1024;

/// Why a renewal did not confirm a longer hold.
///
/// Every error except [`RenewalError::Unconfirmed`] leaves the
/// reservation's lease as it was before the call. `Unconfirmed` may follow a
/// committed renewal, so it shortens the lease to the conservative deadline
/// described on [`GitLocksStore::renew`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenewalError {
    /// The reservation holds meter slots. Git Locks 0.9.0 renews a job and
    /// its paths under the acquisition guard but not its meter slots, and
    /// its only slot refresh is unguarded. Nothing was submitted.
    Metered,
    /// The TTL is zero, or the expiry it gives (now, plus the operation
    /// deadline, plus the TTL) does not fit a signed 64-bit epoch in seconds
    /// or a lease in milliseconds. Nothing was submitted.
    InvalidRequest,
    /// This handle no longer holds its reservation: it was released or its
    /// hold process ended. Nothing was submitted.
    NotHeld,
    /// The store or client is unavailable or changed. Nothing was submitted.
    Unavailable,
    /// The reservation's job belongs to a different acquisition.
    Superseded,
    /// The lease had expired, by this handle's clock or the authority's.
    Expired,
    /// The authority holds no job for this reservation.
    Missing,
    /// The renewal was submitted and its outcome is not proven.
    Unconfirmed,
}

impl GitLocksStore {
    /// Renews a held, unmetered reservation's task lease and path holds
    /// together, guarded by its acquisition, to `ttl_seconds` from now.
    ///
    /// # Errors
    ///
    /// Refuses a metered reservation as [`RenewalError::Metered`]. A renewal
    /// answered `superseded`, `expired` or `missing` yields no confirmed hold.
    ///
    /// Before submitting, it checks in this order and stops at the first
    /// failure: meters ([`RenewalError::Metered`]), the wall clock
    /// ([`RenewalError::Unavailable`] when unusable), the TTL
    /// ([`RenewalError::InvalidRequest`]), the hold process
    /// ([`RenewalError::NotHeld`]), the store
    /// ([`RenewalError::Unavailable`]), and the lease by this handle's clock
    /// ([`RenewalError::Expired`]).
    ///
    /// On success the handle carries the renewed lease, which one current
    /// state tree confirmed, and the returned lease is a copy of it. A
    /// definite answer and every refusal before submission leave the
    /// handle's lease unchanged. After [`RenewalError::Unconfirmed`] the
    /// renewal may have committed a shorter lease than the handle held, so
    /// the handle's deadline becomes the earlier of its previous deadline
    /// and the request's start, floored to whole seconds, plus the TTL. It
    /// never adopts an expiry the client reported but no state tree
    /// confirmed. That bound assumes one host and one wall clock that does
    /// not step backwards. Call this every
    /// [`RENEWAL_INTERVAL`](super::super::RENEWAL_INTERVAL) with
    /// [`RENEWAL_LEASE_SECONDS`](super::super::RENEWAL_LEASE_SECONDS) to
    /// follow ADR 0015 D6.
    pub fn renew(&self, grant: &mut Reservation, ttl_seconds: u64) -> Result<Lease, RenewalError> {
        let deadline = self.clock.deadline(WAIT);
        if grant.expected.meters().next().is_some() {
            return Err(RenewalError::Metered);
        }
        let started_ms = self.clock.wall_millis().ok_or(RenewalError::Unavailable)?;
        let floor_ms = conservative_expiry(started_ms, ttl_seconds)?;
        if !grant.process.is_running() {
            return Err(RenewalError::NotHeld);
        }
        if grant.store != self.identity {
            return Err(RenewalError::Unavailable);
        }
        // An expired lease opens recovery (ADR 0015 D6), so this handle
        // never submits its renewal. A lease that expires after this check
        // is refused by Git Locks, which renews only a live record.
        if !self.is_live(&grant.lease) {
            return Err(RenewalError::Expired);
        }
        let mut command = self.command().map_err(|_| RenewalError::Unavailable)?;
        command.args([
            "extend",
            "--job",
            &grant.expected.job,
            "--ttl",
            &ttl_seconds.to_string(),
            "--acquisition",
            &grant.private_handle,
        ]);
        let outcome = run(command, &deadline)
            .and_then(|(exit, stdout, stderr)| {
                classify(&grant.expected.job, exit, &stdout, &stderr)
            })
            .and_then(|expires_at| {
                let renewed = Lease::new(grant.lease.acquisition.clone(), expires_at);
                let previous = std::mem::replace(&mut grant.lease, renewed);
                if self.verify_before(grant, &deadline).is_ok() {
                    Ok(grant.lease.clone())
                } else {
                    grant.lease = previous;
                    Err(RenewalError::Unconfirmed)
                }
            });
        if outcome == Err(RenewalError::Unconfirmed) {
            grant.lease.expires_at = grant.lease.expires_at.min(floor_ms);
        }
        outcome
    }
}

/// The earliest expiry, in milliseconds, that Git Locks can commit for a
/// renewal of `ttl_seconds` requested at `started_ms`: the start floored to
/// whole seconds, as `date +%s` reads it, plus the TTL.
///
/// Refuses a zero TTL, and a TTL whose latest possible expiry, allowing for
/// the operation deadline, does not fit a signed 64-bit epoch in seconds or
/// a lease in milliseconds.
fn conservative_expiry(started_ms: u128, ttl_seconds: u64) -> Result<u64, RenewalError> {
    let start = u64::try_from(started_ms / 1000).ok();
    let latest = start
        .and_then(|seconds| seconds.checked_add(WAIT.as_secs()))
        .and_then(|seconds| seconds.checked_add(ttl_seconds));
    match (start, latest) {
        (Some(start), Some(latest))
            if ttl_seconds > 0
                && i64::try_from(latest).is_ok()
                && latest.checked_mul(1000).is_some() =>
        {
            // Below `latest`, so it fits too.
            Ok((start + ttl_seconds) * 1000)
        }
        _ => Err(RenewalError::InvalidRequest),
    }
}

/// Runs one mutating client command to completion within `deadline` and
/// returns its exit status, stdout and stderr. A failure to start submitted
/// nothing; every later failure leaves the outcome unknown.
fn run(
    mut command: Command,
    deadline: &Deadline,
) -> Result<(Option<i32>, String, String), RenewalError> {
    if deadline.expired() {
        return Err(RenewalError::Unavailable);
    }
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| RenewalError::Unavailable)?;
    let streams = [
        child.stdout.take().map(collect),
        child.stderr.take().map(collect),
    ];
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if !deadline.expired() => thread::sleep(Duration::from_millis(2)),
            _ => {
                let _ = child.kill();
                thread::spawn(move || {
                    let _ = child.wait();
                });
                return Err(RenewalError::Unconfirmed);
            }
        }
    };
    let [Some(stdout), Some(stderr)] = streams.map(|receiver| {
        receiver
            .and_then(|receiver| receiver.recv_timeout(deadline.remaining()).ok())
            .flatten()
    }) else {
        return Err(RenewalError::Unconfirmed);
    };
    if deadline.expired() {
        return Err(RenewalError::Unconfirmed);
    }
    Ok((status.code(), stdout, stderr))
}

/// Reads a whole stream on its own thread, up to [`MAX_OUTPUT`] bytes of
/// UTF-8. Anything longer or malformed reads as `None`.
fn collect(stream: impl Read + Send + 'static) -> mpsc::Receiver<Option<String>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let text = stream
            .take(MAX_OUTPUT + 1)
            .read_to_end(&mut bytes)
            .ok()
            .filter(|_| (bytes.len() as u64) <= MAX_OUTPUT)
            .and_then(|_| String::from_utf8(bytes).ok());
        let _ = sender.send(text);
    });
    receiver
}

/// Reads the exit status and output of one `git locks extend` for `job`.
/// Returns the new expiry in milliseconds since the Unix epoch.
///
/// Only two answers are definite: exit 0 with one `extended` line for this
/// job on stdout and nothing on stderr, or exit 1 with one correlated
/// `superseded`, `expired` or `missing` line on stderr and nothing on
/// stdout. Git Locks 0.9.0 prints those refusals after reading the job's
/// current record and before it plans any write. Everything else, including
/// a `transaction` refusal and every exit 2, proves nothing.
fn classify(job: &str, exit: Option<i32>, stdout: &str, stderr: &str) -> Result<u64, RenewalError> {
    match (exit, single_line(stdout), single_line(stderr)) {
        (Some(0), Some(line), None) if stderr.is_empty() => {
            let line = parse(line)?;
            if fields(&line) == ["event", "expires", "job"]
                && line["event"] == "extended"
                && line["job"] == job
                && let Some(expires) = line["expires"].as_u64()
                && i64::try_from(expires).is_ok()
            {
                expires.checked_mul(1000).ok_or(RenewalError::Unconfirmed)
            } else {
                Err(RenewalError::Unconfirmed)
            }
        }
        (Some(1), None, Some(line)) if stdout.is_empty() => {
            let line = parse(line)?;
            if line["job"] != job {
                return Err(RenewalError::Unconfirmed);
            }
            match (fields(&line).as_slice(), line["event"].as_str()) {
                (["event", "job"], Some("missing")) => Err(RenewalError::Missing),
                (["event", "job", "reason"], Some("refused")) => match line["reason"].as_str() {
                    Some("superseded") => Err(RenewalError::Superseded),
                    Some("expired") => Err(RenewalError::Expired),
                    _ => Err(RenewalError::Unconfirmed),
                },
                _ => Err(RenewalError::Unconfirmed),
            }
        }
        _ => Err(RenewalError::Unconfirmed),
    }
}

/// The text of `output` when it is exactly one newline-terminated line.
fn single_line(output: &str) -> Option<&str> {
    output
        .strip_suffix('\n')
        .filter(|line| !line.is_empty() && !line.contains('\n'))
}

fn parse(line: &str) -> Result<Value, RenewalError> {
    issue_dag_bundle::parse_strict_json(line, "Git Locks renewal")
        .map_err(|_| RenewalError::Unconfirmed)
}

/// The sorted field names of a JSON object; empty for anything else.
fn fields(line: &Value) -> Vec<&str> {
    line.as_object().map_or_else(Vec::new, |object| {
        let mut names: Vec<&str> = object.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const JOB: &str = "taskalisk-0123";

    #[test]
    fn the_conservative_expiry_floors_the_start_to_whole_seconds() {
        assert_eq!(
            conservative_expiry(1_700_000_000_999, 60),
            Ok(1_700_000_060_000)
        );
        assert_eq!(
            conservative_expiry(1_700_000_000_000, 60),
            Ok(1_700_000_060_000)
        );
    }

    #[test]
    fn a_ttl_whose_expiry_does_not_fit_a_lease_is_refused() {
        let now = 1_700_000_000_000;
        let fits = u64::MAX / 1000 - 1_700_000_000 - WAIT.as_secs();
        assert!(conservative_expiry(now, fits).is_ok());
        for ttl in [
            0,
            fits + 1,
            100_000_000_000_000_000,
            i64::MAX.unsigned_abs(),
            u64::MAX,
        ] {
            assert_eq!(
                conservative_expiry(now, ttl),
                Err(RenewalError::InvalidRequest),
                "{ttl}"
            );
        }
        // The epoch bound applies too: a start near the end of time.
        assert_eq!(
            conservative_expiry(u128::from(i64::MAX.unsigned_abs()) * 1000, 1),
            Err(RenewalError::InvalidRequest)
        );
    }

    #[test]
    fn an_extended_line_for_this_job_confirms_the_new_expiry() {
        assert_eq!(
            classify(
                JOB,
                Some(0),
                "{\"event\":\"extended\",\"job\":\"taskalisk-0123\",\"expires\":1700000060}\n",
                "",
            ),
            Ok(1_700_000_060_000)
        );
    }

    #[test]
    fn an_extension_that_does_not_name_this_job_exactly_is_unconfirmed() {
        for stdout in [
            "{\"event\":\"extended\",\"job\":\"other\",\"expires\":1700000060}\n",
            "{\"event\":\"extended\",\"job\":\"taskalisk-0123\"}\n",
            "{\"event\":\"extended\",\"job\":\"taskalisk-0123\",\"expires\":-1}\n",
            "{\"event\":\"extended\",\"job\":\"taskalisk-0123\",\"expires\":1,\"extra\":1}\n",
            "{\"event\":\"extended\",\"job\":\"taskalisk-0123\",\"expires\":1700000060}",
            "{\"event\":\"extended\",\"job\":\"taskalisk-0123\",\"expires\":1700000060}\n\n",
            "",
        ] {
            assert_eq!(
                classify(JOB, Some(0), stdout, ""),
                Err(RenewalError::Unconfirmed),
                "{stdout:?}"
            );
        }
    }

    #[test]
    fn a_correlated_refusal_with_exit_1_is_definitive() {
        for (stderr, expected) in [
            (
                "{\"event\":\"refused\",\"reason\":\"superseded\",\"job\":\"taskalisk-0123\"}\n",
                RenewalError::Superseded,
            ),
            (
                "{\"event\":\"refused\",\"reason\":\"expired\",\"job\":\"taskalisk-0123\"}\n",
                RenewalError::Expired,
            ),
            (
                "{\"event\":\"missing\",\"job\":\"taskalisk-0123\"}\n",
                RenewalError::Missing,
            ),
        ] {
            assert_eq!(
                classify(JOB, Some(1), "", stderr),
                Err(expected),
                "{stderr}"
            );
        }
    }

    #[test]
    fn any_other_answer_is_unconfirmed() {
        let superseded =
            "{\"event\":\"refused\",\"reason\":\"superseded\",\"job\":\"taskalisk-0123\"}\n";
        for (exit, stdout, stderr) in [
            // A refusal settles nothing unless the client exits 1.
            (Some(2), "", superseded),
            (None, "", superseded),
            // A refusal for another job, or with output on stdout.
            (
                Some(1),
                "",
                "{\"event\":\"refused\",\"reason\":\"superseded\",\"job\":\"other\"}\n",
            ),
            (Some(1), "x\n", superseded),
            // Two answers contradict each other.
            (
                Some(1),
                "",
                "{\"event\":\"missing\",\"job\":\"taskalisk-0123\"}\n{\"event\":\"missing\",\"job\":\"taskalisk-0123\"}\n",
            ),
            // Retries exhausted: nothing was renewed, and nothing is proven
            // about the holder.
            (
                Some(1),
                "",
                "{\"event\":\"refused\",\"reason\":\"transaction\",\"detail\":\"stale\"}\n",
            ),
            (
                Some(2),
                "",
                "{\"event\":\"error\",\"reason\":\"store-write\",\"detail\":\"x\"}\n",
            ),
            // Success on stdout with a failing status.
            (
                Some(1),
                "{\"event\":\"extended\",\"job\":\"taskalisk-0123\",\"expires\":1700000060}\n",
                "",
            ),
            // Success with a lifecycle complaint on stderr.
            (
                Some(0),
                "{\"event\":\"extended\",\"job\":\"taskalisk-0123\",\"expires\":1700000060}\n",
                superseded,
            ),
        ] {
            assert_eq!(
                classify(JOB, exit, stdout, stderr),
                Err(RenewalError::Unconfirmed),
                "{exit:?} {stdout:?} {stderr:?}"
            );
        }
    }
}
