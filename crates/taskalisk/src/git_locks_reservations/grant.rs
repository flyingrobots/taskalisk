//! Admission evidence emitted by the Git Locks v0.9.0 wrapper.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::claim_authority::{AcquisitionId, Lease};

use super::ReservationError;

pub(super) struct Expected {
    pub(super) job: String,
    pub(super) paths: BTreeSet<String>,
    meters: BTreeMap<String, u32>,
    pub(super) note: Option<String>,
}

impl Expected {
    pub(super) fn from_args(args: &[String]) -> Result<Self, ReservationError> {
        let Some(job) = args.get(2) else {
            return Err(ReservationError::InvalidRequest);
        };
        let mut tokens = args.iter().skip(7);
        let mut paths = BTreeSet::new();
        let mut meters = BTreeMap::new();
        let mut note = None;
        while let Some(arg) = tokens.next() {
            match arg.as_str() {
                "--" => break,
                "--note" => {
                    note = Some(
                        tokens
                            .next()
                            .ok_or(ReservationError::InvalidRequest)?
                            .clone(),
                    );
                }
                "--sem" => {
                    let charge = tokens.next().ok_or(ReservationError::InvalidRequest)?;
                    let (name, count) = match charge.split_once('*') {
                        Some((name, count)) => (
                            name,
                            count
                                .parse()
                                .map_err(|_| ReservationError::InvalidRequest)?,
                        ),
                        None => (charge.as_str(), 1),
                    };
                    meters.insert(name.to_owned(), count);
                }
                path => {
                    paths.insert(path.strip_prefix("./").unwrap_or(path).to_owned());
                }
            }
        }
        Ok(Self {
            job: job.clone(),
            paths,
            meters,
            note,
        })
    }

    pub(super) fn complete(&self, found: &Found) -> bool {
        found.paths == self.paths && found.meters == self.meters
    }

    pub(super) fn meters(&self) -> impl Iterator<Item = (&str, u32)> {
        self.meters
            .iter()
            .map(|(name, count)| (name.as_str(), *count))
    }

    /// Git Locks 0.9.0 reports an undefined requested meter while planning,
    /// before it builds or commits a new state tree, and then exits 1.
    fn matches_missing_meter(&self, line: &Value) -> bool {
        line.as_object().is_some_and(|fields| fields.len() == 2)
            && line["semaphore"]
                .as_str()
                .is_some_and(|name| self.meters.contains_key(name))
    }

    fn matches_refusal(&self, line: &Value) -> bool {
        match line.get("reason").and_then(Value::as_str) {
            // Printed only after every attempt met a stale snapshot, which Git
            // rejects while preparing the ref transaction, before any commit.
            Some("transaction") => {
                line.as_object().is_some_and(|fields| fields.len() == 3)
                    && line["detail"].is_string()
            }
            Some("capacity") => {
                line["semaphore"]
                    .as_str()
                    .is_some_and(|name| self.meters.contains_key(name))
                    && line["capacity"]
                        .as_u64()
                        .is_some_and(|capacity| capacity > 0)
                    && line["live"].is_u64()
            }
            None if line.get("reason").is_none() => {
                line["path"]
                    .as_str()
                    .is_some_and(|path| self.paths.contains(path))
                    && line["job"].as_str().is_some_and(|job| !job.is_empty())
                    && line["holder"]
                        .as_str()
                        .is_some_and(|holder| !holder.is_empty())
                    && deadline(line).is_some()
            }
            // An active job may be this attempt after a committed write lost
            // its acknowledgement. That refusal carries no acquisition handle.
            _ => false,
        }
    }
}

#[derive(Default)]
pub(super) struct Found {
    paths: BTreeSet<String>,
    meters: BTreeMap<String, u32>,
    identity: Option<(String, u64)>,
    refused: bool,
    undefined_meter: bool,
    /// A lifecycle line was malformed or contradicted earlier evidence.
    contradicted: bool,
}

impl Found {
    pub(super) const fn definitely_refused(&self) -> bool {
        self.refused && self.identity.is_none() && !self.contradicted
    }

    /// The stated reason for a definitive refusal.
    pub(super) const fn refusal(&self) -> ReservationError {
        if self.undefined_meter {
            ReservationError::UndefinedMeter
        } else {
            ReservationError::Contended
        }
    }

    /// Records one lifecycle line. A rejected line is remembered, so it can
    /// never settle a refusal later.
    pub(super) fn observe(
        &mut self,
        expected: &Expected,
        line: &str,
    ) -> Result<(), ReservationError> {
        let observed = self.observe_line(expected, line);
        if observed.is_err() {
            self.contradicted = true;
        }
        observed
    }

    fn observe_line(&mut self, expected: &Expected, line: &str) -> Result<(), ReservationError> {
        let line: Value = issue_dag_bundle::parse_strict_json(line, "Git Locks lifecycle")
            .map_err(|_| ReservationError::Unconfirmed)?;
        match line.get("event").and_then(Value::as_str) {
            Some("refused") if self.identity.is_none() && expected.matches_refusal(&line) => {
                self.refused = true;
                return Ok(());
            }
            Some("missing") if self.identity.is_none() && expected.matches_missing_meter(&line) => {
                self.refused = true;
                self.undefined_meter = true;
                return Ok(());
            }
            Some("claimed" | "acquired") if !self.refused => {}
            _ => return Err(ReservationError::Unconfirmed),
        }
        if line["job"].as_str() != Some(expected.job.as_str()) {
            return Err(ReservationError::Unconfirmed);
        }
        let handle = line["acquisition"]
            .as_str()
            .filter(|handle| !handle.is_empty() && !handle.contains(['\r', '\n', '\0']))
            .ok_or(ReservationError::Unconfirmed)?;
        let expires_at = deadline(&line).ok_or(ReservationError::Unconfirmed)?;
        if let Some((known_handle, known_expiry)) = &self.identity
            && (known_handle != handle || *known_expiry != expires_at)
        {
            return Err(ReservationError::Unconfirmed);
        }
        if line["event"] == "claimed" {
            self.observe_paths(expected, &line)?;
        } else {
            self.observe_meter(expected, &line)?;
        }
        self.identity = Some((handle.to_owned(), expires_at));
        Ok(())
    }

    fn observe_paths(&mut self, expected: &Expected, line: &Value) -> Result<(), ReservationError> {
        if line["note"].as_str() != expected.note.as_deref() {
            return Err(ReservationError::Unconfirmed);
        }
        let paths = line["paths"]
            .as_array()
            .ok_or(ReservationError::Unconfirmed)?;
        let observed = paths
            .iter()
            .map(|path| path.as_str().map(str::to_owned))
            .collect::<Option<BTreeSet<_>>>()
            .ok_or(ReservationError::Unconfirmed)?;
        if self.paths.is_empty() && observed.len() == paths.len() && observed == expected.paths {
            self.paths = observed;
            Ok(())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }

    fn observe_meter(&mut self, expected: &Expected, line: &Value) -> Result<(), ReservationError> {
        let name = line["semaphore"]
            .as_str()
            .ok_or(ReservationError::Unconfirmed)?;
        let count = line
            .get("count")
            .map_or(Some(1), Value::as_u64)
            .and_then(|count| u32::try_from(count).ok())
            .ok_or(ReservationError::Unconfirmed)?;
        if expected.meters.get(name) == Some(&count)
            && self.meters.insert(name.to_owned(), count).is_none()
        {
            Ok(())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }

    pub(super) fn evidence(&self) -> Result<(&str, Lease), ReservationError> {
        let (handle, expires_at) = self
            .identity
            .as_ref()
            .ok_or(ReservationError::Unconfirmed)?;
        let acquisition = AcquisitionId::from_backend_handle(handle.as_bytes())
            .ok_or(ReservationError::Unconfirmed)?;
        Ok((handle, Lease::new(acquisition, *expires_at)))
    }
}

fn deadline(state: &Value) -> Option<u64> {
    state["expires"].as_u64()?.checked_mul(1000)
}
