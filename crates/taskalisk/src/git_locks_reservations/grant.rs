//! Admission evidence emitted by the Git Locks v0.9.0 wrapper.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::claim_authority::{AcquisitionId, Lease};

use super::ReservationError;

pub(super) struct Expected {
    pub(super) job: String,
    paths: BTreeSet<String>,
    meters: BTreeMap<String, u32>,
}

impl Expected {
    pub(super) fn from_args(args: &[String]) -> Result<Self, ReservationError> {
        let Some(job) = args.get(2) else {
            return Err(ReservationError::InvalidRequest);
        };
        let mut tokens = args.iter().skip(7);
        let mut paths = BTreeSet::new();
        let mut meters = BTreeMap::new();
        while let Some(arg) = tokens.next() {
            match arg.as_str() {
                "--" => break,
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

    pub(super) fn matches_task(&self, state: &Value, handle: &str, expires_at: u64) -> bool {
        state["job"] == self.job
            && state["state"] == "live"
            && state["acquisition"] == handle
            && deadline(state) == Some(expires_at)
            && self.matches_paths(state)
    }

    pub(super) fn matches_meter(
        &self,
        state: &Value,
        meter: &str,
        count: u32,
        handle: &str,
        expires_at: u64,
    ) -> bool {
        state["semaphore"] == meter
            && state["slots"].as_array().is_some_and(|slots| {
                slots.iter().any(|slot| {
                    slot["job"] == self.job
                        && slot["acquisition"] == handle
                        && deadline(slot) == Some(expires_at)
                        && slot.get("count").map_or(Some(1), Value::as_u64)
                            == Some(u64::from(count))
                })
            })
    }

    fn matches_paths(&self, state: &Value) -> bool {
        state["paths"].as_array().is_some_and(|paths| {
            let observed = paths
                .iter()
                .map(Value::as_str)
                .collect::<Option<BTreeSet<_>>>();
            observed.is_some_and(|observed| {
                observed.len() == paths.len()
                    && observed
                        .into_iter()
                        .eq(self.paths.iter().map(String::as_str))
            })
        })
    }
}

#[derive(Default)]
pub(super) struct Found {
    paths: BTreeSet<String>,
    meters: BTreeMap<String, u32>,
    identity: Option<(String, u64)>,
    refused: bool,
}

impl Found {
    pub(super) const fn definitely_refused(&self) -> bool {
        self.refused && self.identity.is_none()
    }

    pub(super) fn observe(
        &mut self,
        expected: &Expected,
        line: &str,
    ) -> Result<(), ReservationError> {
        let line: Value = issue_dag_bundle::parse_strict_json(line, "Git Locks lifecycle")
            .map_err(|_| ReservationError::Unconfirmed)?;
        match line.get("event").and_then(Value::as_str) {
            Some("refused") if self.identity.is_none() => {
                self.refused = true;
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

    pub(super) fn finish(self) -> Result<(String, Lease), ReservationError> {
        let (handle, expires_at) = self.identity.ok_or(ReservationError::Unconfirmed)?;
        let acquisition = AcquisitionId::from_backend_handle(handle.as_bytes())
            .ok_or(ReservationError::Unconfirmed)?;
        Ok((handle, Lease::new(acquisition, expires_at)))
    }
}

fn deadline(state: &Value) -> Option<u64> {
    state["expires"].as_u64()?.checked_mul(1000)
}
