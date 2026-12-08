//! The `taskalisk.claim-journal/1` record and the lease rules a history of
//! records must follow.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::claim_authority::{AcquisitionId, Lease, Operation, Request};

/// The record format every journal commit carries.
pub const FORMAT: &str = "taskalisk.claim-journal/1";

/// The one file in every journal commit's tree.
pub const FILE: &str = "claim.json";

/// One transition, as the coordinator signed it.
///
/// The request names the provider namespace and stable issue ID with the
/// last verified display address; `task_key` repeats the full key so a
/// reader can check the ref-to-task mapping without decoding the ref.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub format: String,
    pub task_key: String,
    pub request: Request,
    pub acquisition: AcquisitionId,
    pub at: u64,
    pub expires_at: Option<u64>,
}

impl Record {
    /// Reads a record, refusing duplicate members, unknown members, another
    /// format and fields that contradict each other.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(bytes).ok()?;
        let value = issue_dag_bundle::parse_strict_json(text, "claim record").ok()?;
        let record: Self = serde_json::from_value(value.clone()).ok()?;
        if serde_json::to_value(&record).ok()? != value || !record.consistent() {
            return None;
        }
        Some(record)
    }

    /// The bytes the journal writes.
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        let mut bytes = serde_json::to_vec(self).map_err(|error| error.to_string())?;
        bytes.push(b'\n');
        Ok(bytes)
    }

    fn consistent(&self) -> bool {
        let subject = &self.request.subject;
        if self.format != FORMAT
            || subject.github_com_id().is_none()
            || self.task_key != subject.task_key()
        {
            return false;
        }
        let extends = self.expires_at.is_some_and(|expires| expires > self.at);
        match &self.request.operation {
            Operation::Observe => false,
            Operation::Acquire => {
                extends
                    && super::acquisition_for(&self.request.attempt).as_ref()
                        == Some(&self.acquisition)
            }
            Operation::Renew(named) => extends && named == &self.acquisition,
            Operation::Release(named) | Operation::Recover(named) => {
                self.expires_at.is_none() && named == &self.acquisition
            }
        }
    }

    /// The lease this record leaves, or `None` after a release.
    pub fn lease(&self) -> Option<Lease> {
        self.expires_at
            .map(|expires| Lease::new(self.acquisition.clone(), expires))
    }
}

/// The lease state a history has reached.
#[derive(Default)]
pub struct Rules {
    lease: Option<Lease>,
    at: Option<u64>,
    attempts: BTreeSet<[u8; 16]>,
}

impl Rules {
    /// The current acquisition, which may have passed its deadline.
    pub const fn lease(&self) -> Option<&Lease> {
        self.lease.as_ref()
    }

    /// Applies one transition, or returns `false` when the rules forbid it.
    ///
    /// Time never runs backwards and an attempt appears once. An acquisition
    /// needs no live or expired owner: expiry opens recovery, never an
    /// automatic takeover (ADR 0015 D6). A renewal names the current
    /// acquisition before its deadline and extends it; a release names the
    /// current acquisition; an operator recovery names the current
    /// acquisition at or after its deadline.
    pub fn apply(&mut self, record: &Record) -> bool {
        if self.at.is_some_and(|at| record.at < at)
            || !self.attempts.insert(*record.request.attempt.as_bytes())
        {
            return false;
        }
        let legal = match (&record.request.operation, &self.lease) {
            (Operation::Acquire, None) => true,
            (Operation::Renew(named), Some(current)) => {
                named == &current.acquisition
                    && record.at < current.expires_at
                    && record
                        .expires_at
                        .is_some_and(|expires| expires > current.expires_at)
            }
            (Operation::Release(named), Some(current)) => named == &current.acquisition,
            (Operation::Recover(named), Some(current)) => {
                named == &current.acquisition && record.at >= current.expires_at
            }
            _ => false,
        };
        if legal {
            self.lease = record.lease();
            self.at = Some(record.at);
        }
        legal
    }
}
