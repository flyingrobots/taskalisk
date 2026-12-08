//! Read a complete reservation from one Git Locks v0.9.0 state tree.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use crate::claim_authority::{AcquisitionId, Lease};

use super::ReservationError;
use super::clock::Deadline;
use super::grant::Expected;
use super::observer::read_output;

const STATE_REF: &str = "refs/locks/state";

pub(super) struct Snapshot<'a> {
    directory: &'a Path,
    utilities: &'a OsStr,
    deadline: Deadline,
    root: String,
}

impl<'a> Snapshot<'a> {
    pub(super) fn open(
        directory: &'a Path,
        utilities: &'a OsStr,
        deadline: &Deadline,
    ) -> Result<Self, ReservationError> {
        let mut snapshot = Self {
            directory,
            utilities,
            deadline: deadline.clone(),
            root: String::new(),
        };
        snapshot.root = snapshot.root()?;
        Ok(snapshot)
    }

    /// Checks the complete reservation in this immutable state tree.
    ///
    /// Returns `Ok(false)` when every check passed but the state ref moved
    /// while reading, so the tree is no longer the current state. A grant
    /// missing or different in this tree is a definite mismatch.
    pub(super) fn verify(
        &self,
        expected: &Expected,
        handle: &str,
        expires_at: u64,
    ) -> Result<bool, ReservationError> {
        let job_oid = self.lookup(&format!("jobs/{}", expected.job))?;
        let job_body = self.blob(&job_oid)?;
        let job = Record::parse(&job_body)?;
        if !job.matches_job(&expected.job, handle, expires_at)
            || job.field("note") != expected.note.as_deref()
            || !job
                .paths
                .iter()
                .copied()
                .eq(expected.paths.iter().map(String::as_str))
        {
            return Err(ReservationError::Unconfirmed);
        }
        for path in &expected.paths {
            let hash = self.oid(&["hash-object", "--stdin"], Some(path.as_bytes()))?;
            if self.lookup(&format!("paths/{hash}"))? != job_oid {
                return Err(ReservationError::Unconfirmed);
            }
        }
        for (meter, count) in expected.meters() {
            let meta = self.lookup(&format!("sem/{meter}/meta"))?;
            let meta_body = self.blob(&meta)?;
            let meta = Record::parse(&meta_body)?;
            if meta.field("schema") != Some("git-locks-sem/1")
                || meta.field("semaphore") != Some(meter)
                || !meta.paths.is_empty()
                || meta.number("created").is_none()
                || meta
                    .number("capacity")
                    .is_none_or(|capacity| capacity < u64::from(count))
            {
                return Err(ReservationError::Unconfirmed);
            }
            let generation = self.lookup(&format!("sem/{meter}/gen"))?;
            self.blob(&generation)?;
            let slot = self.lookup(&format!("sem/{meter}/slots/{}", expected.job))?;
            let slot_body = self.blob(&slot)?;
            let slot = Record::parse(&slot_body)?;
            if slot.field("semaphore") != Some(meter)
                || !slot.paths.is_empty()
                || slot.slot_count() != Some(count)
                || !slot.matches(&expected.job, handle, expires_at)
            {
                return Err(ReservationError::Unconfirmed);
            }
        }
        Ok(self.root()? == self.root)
    }

    pub(super) fn task_lease(
        &self,
        job: &str,
        task_key: &str,
        note: &str,
    ) -> Result<Lease, ReservationError> {
        let job_oid = self.lookup(&format!("jobs/{job}"))?;
        let record = self.blob(&job_oid)?;
        let record = Record::parse(&record)?;
        let handle = record
            .field("acquisition")
            .ok_or(ReservationError::Unconfirmed)?;
        let expires_at = record
            .number("expires")
            .and_then(|seconds| seconds.checked_mul(1000))
            .ok_or(ReservationError::Unconfirmed)?;
        if !record.matches_job(job, handle, expires_at)
            || record.field("note") != Some(note)
            || !record.paths.contains(task_key)
        {
            return Err(ReservationError::Unconfirmed);
        }
        let hash = self.oid(&["hash-object", "--stdin"], Some(task_key.as_bytes()))?;
        if self.lookup(&format!("paths/{hash}"))? != job_oid || self.root()? != self.root {
            return Err(ReservationError::Unconfirmed);
        }
        let acquisition = AcquisitionId::from_backend_handle(handle.as_bytes())
            .ok_or(ReservationError::Unconfirmed)?;
        Ok(Lease::new(acquisition, expires_at))
    }

    fn root(&self) -> Result<String, ReservationError> {
        let row = self.read(
            &[
                "for-each-ref",
                "--count=2",
                "--format=%(refname)%09%(objecttype)%09%(objectname)%09%(symref)",
                STATE_REF,
            ],
            None,
        )?;
        let mut fields = row.trim_end_matches('\n').split('\t');
        if fields.next() == Some(STATE_REF)
            && fields.next() == Some("tree")
            && let Some(oid) = fields.next().filter(|oid| valid_oid(oid))
            && fields.next() == Some("")
            && fields.next().is_none()
        {
            Ok(oid.to_owned())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }

    /// Resolves one evidence entry of the captured tree. It accepts only a
    /// single ordinary (`100644`) blob listed at exactly `path`.
    ///
    /// It checks only the entries used as evidence. Git Locks 0.9.0 is
    /// stricter: its client rejects the whole tree when any entry is not a
    /// `100644` blob.
    fn lookup(&self, path: &str) -> Result<String, ReservationError> {
        let row = self.read(
            &[
                "--literal-pathspecs",
                "ls-tree",
                "-z",
                &self.root,
                "--",
                path,
            ],
            None,
        )?;
        let (entry, rest) = row.split_once('\0').ok_or(ReservationError::Unconfirmed)?;
        let (header, entry_path) = entry
            .split_once('\t')
            .ok_or(ReservationError::Unconfirmed)?;
        let mut fields = header.split(' ');
        match (fields.next(), fields.next(), fields.next(), fields.next()) {
            (Some("100644"), Some("blob"), Some(oid), None)
                if rest.is_empty() && entry_path == path && valid_oid(oid) =>
            {
                Ok(oid.to_owned())
            }
            _ => Err(ReservationError::Unconfirmed),
        }
    }

    fn blob(&self, oid: &str) -> Result<String, ReservationError> {
        self.read(&["cat-file", "blob", oid], None)
    }

    fn oid(&self, args: &[&str], input: Option<&[u8]>) -> Result<String, ReservationError> {
        let output = self.read(args, input)?;
        let oid = output.trim_end_matches('\n');
        if valid_oid(oid) {
            Ok(oid.to_owned())
        } else {
            Err(ReservationError::Unconfirmed)
        }
    }

    fn read(&self, args: &[&str], input: Option<&[u8]>) -> Result<String, ReservationError> {
        let mut command = Command::new("git");
        command
            .env_clear()
            .env("PATH", self.utilities)
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_NO_LAZY_FETCH", "1")
            .current_dir(self.directory)
            .arg("--git-dir=.")
            .args(args);
        read_output(command, input, &self.deadline)
    }
}

fn valid_oid(oid: &str) -> bool {
    matches!(oid.len(), 40 | 64)
        && oid
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn decimal(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let digits = value.trim_start_matches('0');
    if digits.is_empty() {
        Some(0)
    } else {
        u64::try_from(digits.parse::<i64>().ok()?).ok()
    }
}

struct Record<'a> {
    fields: BTreeMap<&'a str, &'a str>,
    paths: BTreeSet<&'a str>,
}

impl<'a> Record<'a> {
    fn parse(record: &'a str) -> Result<Self, ReservationError> {
        if record.contains(['\r', '\0']) {
            return Err(ReservationError::Unconfirmed);
        }
        let mut fields = BTreeMap::new();
        let mut paths = BTreeSet::new();
        let mut lines = record.lines();
        for line in lines.by_ref() {
            if line == "paths:" {
                break;
            }
            let (key, value) = line.split_once(": ").ok_or(ReservationError::Unconfirmed)?;
            if fields.insert(key, value).is_some() {
                return Err(ReservationError::Unconfirmed);
            }
        }
        for path in lines {
            if path.is_empty() || !paths.insert(path) {
                return Err(ReservationError::Unconfirmed);
            }
        }
        Ok(Self { fields, paths })
    }

    fn field(&self, name: &str) -> Option<&'a str> {
        self.fields.get(name).copied()
    }

    fn matches_job(&self, job: &str, handle: &str, expires_at: u64) -> bool {
        self.field("schema") == Some("git-locks/1")
            && self
                .field("family")
                .is_none_or(|value| decimal(value).is_some())
            && self.matches(job, handle, expires_at)
    }

    fn slot_count(&self) -> Option<u32> {
        match (self.field("schema"), self.field("count")) {
            (Some("git-locks-slot/1"), None) => Some(1),
            (Some("git-locks-slot/2"), Some(count)) => decimal(count)
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n > 1),
            _ => None,
        }
    }

    fn number(&self, key: &str) -> Option<u64> {
        self.field(key).and_then(decimal)
    }

    fn matches(&self, job: &str, handle: &str, expires_at: u64) -> bool {
        self.field("job") == Some(job)
            && self.field("acquisition") == Some(handle)
            && self
                .field("holder")
                .is_some_and(|holder| !holder.is_empty())
            && self.number("claimed").is_some()
            && self
                .number("expires")
                .and_then(|seconds| seconds.checked_mul(1000))
                == Some(expires_at)
    }
}

#[cfg(test)]
mod tests {
    use super::Record;

    #[test]
    fn a_job_requires_valid_claimed_and_family_fields() {
        let record = concat!(
            "schema: git-locks/1\njob: test-job\nholder: test-holder\n",
            "acquisition: exact\nclaimed: 2\nexpires: 60\nfamily: 0\n",
            "paths:\ntask/example/taskalisk#12\n",
        );
        assert!(
            Record::parse(record)
                .expect("job record")
                .matches_job("test-job", "exact", 60_000)
        );
        for malformed in [
            record.replace("claimed: 2", "claimed: +2"),
            record.replace("family: 0", "family: 9223372036854775808"),
        ] {
            assert!(
                !Record::parse(&malformed)
                    .expect("well-formed record fields")
                    .matches_job("test-job", "exact", 60_000)
            );
        }
    }

    #[test]
    fn a_weighted_slot_rejects_a_sign_in_the_count() {
        let valid = Record::parse("schema: git-locks-slot/2\ncount: 2").expect("slot fields");
        let invalid = Record::parse("schema: git-locks-slot/2\ncount: +2").expect("slot fields");
        assert_eq!(valid.slot_count(), Some(2));
        assert_eq!(invalid.slot_count(), None);
    }
}
