//! Renewal of a held reservation under its acquisition guard.

use crate::claim_authority::Lease;

use super::{GitLocksStore, Reservation};

/// Why a renewal did not confirm a longer hold.
///
/// Every error leaves the reservation's lease as it was before the call.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenewalError {
    /// The reservation holds meter slots. Git Locks 0.9.0 renews a job and
    /// its paths under the acquisition guard but not its meter slots, and
    /// its only slot refresh is unguarded. Nothing was submitted.
    Metered,
    /// The TTL cannot be represented. Nothing was submitted.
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
    /// The renewal's outcome is not proven.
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
    pub fn renew(&self, grant: &mut Reservation, ttl_seconds: u64) -> Result<Lease, RenewalError> {
        let _ = (self, grant, ttl_seconds, classify);
        Err(RenewalError::Unavailable)
    }
}

/// Reads the exit status and output of one `git locks extend` for `job`.
/// Returns the new expiry in milliseconds since the Unix epoch.
fn classify(job: &str, exit: Option<i32>, stdout: &str, stderr: &str) -> Result<u64, RenewalError> {
    let _ = (job, exit, stdout, stderr);
    Err(RenewalError::Unconfirmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const JOB: &str = "taskalisk-0123";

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
