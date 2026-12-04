//! Read a complete reservation from one Git Locks v0.9.0 state tree.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use super::ReservationError;
use super::grant::Expected;

const STATE_REF: &str = "refs/locks/state";
const MAX_OUTPUT: u64 = 64 * 1024;

pub(super) struct Snapshot<'a> {
    directory: &'a Path,
    utilities: &'a OsStr,
    deadline: Instant,
    root: String,
}

impl<'a> Snapshot<'a> {
    pub(super) fn open(
        directory: &'a Path,
        utilities: &'a OsStr,
    ) -> Result<Self, ReservationError> {
        let mut snapshot = Self {
            directory,
            utilities,
            deadline: Instant::now() + Duration::from_secs(5),
            root: String::new(),
        };
        snapshot.root = snapshot.root()?;
        Ok(snapshot)
    }

    pub(super) fn verify(
        &self,
        expected: &Expected,
        handle: &str,
        expires_at: u64,
    ) -> Result<(), ReservationError> {
        let job_oid = self.lookup(&format!("jobs/{}", expected.job))?;
        let job_body = self.blob(&job_oid)?;
        let job = Record::parse(&job_body)?;
        if !job.matches_job(&expected.job, handle, expires_at)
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
        if self.root()? != self.root {
            return Err(ReservationError::Unconfirmed);
        }
        Ok(())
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

    fn lookup(&self, path: &str) -> Result<String, ReservationError> {
        self.oid(
            &["rev-parse", "--verify", &format!("{}:{path}", self.root)],
            None,
        )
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
        if Instant::now() >= self.deadline {
            return Err(ReservationError::Unconfirmed);
        }
        let mut child = Command::new("git")
            .env_clear()
            .env("PATH", self.utilities)
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_NO_LAZY_FETCH", "1")
            .current_dir(self.directory)
            .arg("--git-dir=.")
            .args(args)
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| ReservationError::Unavailable)?;
        if let (Some(input), Some(mut pipe)) = (input, child.stdin.take()) {
            let input = input.to_vec();
            thread::spawn(move || {
                let _ = pipe.write_all(&input);
            });
        }
        let (sender, receiver) = mpsc::sync_channel(1);
        if let Some(stdout) = child.stdout.take() {
            thread::spawn(move || {
                let mut output = Vec::new();
                let result = stdout.take(MAX_OUTPUT + 1).read_to_end(&mut output);
                let _ = sender.send(result.map(|_| output));
            });
        }
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(None) if Instant::now() < self.deadline => {
                    thread::sleep(Duration::from_millis(2));
                }
                _ => {
                    let _ = child.kill();
                    thread::spawn(move || {
                        let _ = child.wait();
                    });
                    return Err(ReservationError::Unconfirmed);
                }
            }
        }
        let bytes = receiver
            .recv_timeout(self.deadline.saturating_duration_since(Instant::now()))
            .ok()
            .and_then(Result::ok)
            .filter(|bytes| (bytes.len() as u64) <= MAX_OUTPUT)
            .ok_or(ReservationError::Unconfirmed)?;
        String::from_utf8(bytes).map_err(|_| ReservationError::Unconfirmed)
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
