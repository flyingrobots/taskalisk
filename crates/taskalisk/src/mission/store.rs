//! The pin store: one Git ref per mission, each pin a commit on it.
//!
//! `refs/taskalisk/missions/<mission>` names the newest pin. Each pin is a
//! commit whose tree holds exactly two files: `manifest.json`, the pinned
//! manifest's exact bytes, and `pin.json`, one `taskalisk.mission-pin/1`
//! record. The first pin is a root commit; each later pin has the earlier
//! one as its only parent, so every pinned manifest stays in the history
//! and can be read by its digest. The ref moves only by compare-and-swap
//! from the tip that was read.
//!
//! The store must sit outside the executing agent's write scope: see
//! `docs/topics/missions.md`. Reading checks every pin: a manifest whose
//! digest is not its record's, a record that names another mission or
//! breaks the chain, or a tree with anything else in it is corrupt.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::claim_journal::git;
use crate::mission::manifest::{self, is_digest, is_login};

/// The pin record's format.
pub const FORMAT: &str = "taskalisk.mission-pin/1";
/// The ref prefix of every mission.
pub const PREFIX: &str = "refs/taskalisk/missions/";
/// The most pins of one mission read.
const MAX_PINS: usize = 10_000;

/// Why the store could not be used.
#[derive(Debug)]
pub enum Error {
    /// The store could not be read or written.
    Unavailable(String),
    /// The store's history does not hold together.
    Corrupt(String),
    /// The ref moved after it was read.
    Contended(String),
}

/// One pin's record, `pin.json`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// [`FORMAT`].
    pub format: String,
    /// The mission ID.
    pub mission: String,
    /// The `sha256:` digest of `manifest.json`.
    pub digest: String,
    /// The login that pinned it, in ASCII lower case.
    pub pinned_by: String,
    /// The digest of the pin it replaced, or `None` for the first.
    pub previous_digest: Option<String>,
    /// When it was pinned, in POSIX milliseconds.
    pub at: u64,
}

/// One pin as read from the store.
#[derive(Clone, Debug)]
pub struct Pin {
    /// The commit that holds it.
    pub commit: String,
    /// Its record.
    pub record: Record,
    /// The manifest's exact bytes.
    pub manifest: Vec<u8>,
}

/// A Git repository that holds pins.
pub struct Store {
    git_dir: PathBuf,
}

/// The `sha256:` digest of `bytes`.
#[must_use]
pub fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", crate::sha256::hex(bytes))
}

/// The ref of `mission`.
#[must_use]
pub fn reference(mission: &str) -> String {
    format!("{PREFIX}{mission}")
}

impl Store {
    /// Opens the repository at `path`: a bare repository, or a checkout
    /// whose `.git` is a directory.
    ///
    /// # Errors
    ///
    /// [`Error::Unavailable`] when `path` is not a Git repository.
    pub fn open(path: &Path) -> Result<Self, Error> {
        let dotted = path.join(".git");
        let git_dir = if dotted.is_dir() {
            dotted
        } else {
            path.to_path_buf()
        };
        let store = Self { git_dir };
        let inside = store.git(&["rev-parse", "--git-dir"], None, &[])?;
        if inside.is_empty() {
            return Err(Error::Unavailable(
                "the store is not a Git repository".to_owned(),
            ));
        }
        Ok(store)
    }

    fn git(
        &self,
        args: &[&str],
        input: Option<&[u8]>,
        env: &[(&str, String)],
    ) -> Result<String, Error> {
        git::text(&self.git_dir, &[], args, input, env).map_err(Error::Unavailable)
    }

    fn blob(&self, commit: &str, name: &str) -> Result<Vec<u8>, Error> {
        let spec = format!("{commit}:{name}");
        let out = git::run(&self.git_dir, &[], &["cat-file", "blob", &spec], None, &[])
            .map_err(Error::Unavailable)?;
        if out.success {
            Ok(out.stdout)
        } else {
            Err(Error::Corrupt(format!("pin {commit} has no {name}")))
        }
    }

    /// Every pin of `mission`, newest first; empty when it was never
    /// pinned.
    ///
    /// # Errors
    ///
    /// [`Error::Corrupt`] when any pin does not hold together, and
    /// [`Error::Unavailable`] when the store cannot be read.
    pub fn history(&self, mission: &str) -> Result<Vec<Pin>, Error> {
        let name = reference(mission);
        let tip = git::run(
            &self.git_dir,
            &[],
            &["rev-parse", "--verify", "-q", &format!("{name}^{{commit}}")],
            None,
            &[],
        )
        .map_err(Error::Unavailable)?;
        if !tip.success {
            return Ok(Vec::new());
        }
        let tip = tip.text().map_err(Error::Unavailable)?;
        let listed = self.git(&["rev-list", "--parents", &tip], None, &[])?;
        let mut pins = Vec::new();
        let mut expected = Some(tip);
        for line in listed.lines() {
            if pins.len() >= MAX_PINS {
                return Err(Error::Corrupt(format!(
                    "{name} has more than {MAX_PINS} pins"
                )));
            }
            let mut ids = line.split(' ');
            let commit = ids.next().unwrap_or_default().to_owned();
            let parents: Vec<&str> = ids.collect();
            if expected.as_deref() != Some(commit.as_str()) || parents.len() > 1 {
                return Err(Error::Corrupt(format!(
                    "{name} is not a single chain of pins at {commit}"
                )));
            }
            expected = parents.first().map(|p| (*p).to_owned());
            pins.push(self.pin(mission, &commit)?);
        }
        for pair in pins.windows(2) {
            if pair[0].record.previous_digest.as_deref() != Some(pair[1].record.digest.as_str()) {
                return Err(Error::Corrupt(format!(
                    "pin {} does not name the pin before it",
                    pair[0].commit
                )));
            }
        }
        if pins
            .last()
            .is_some_and(|first| first.record.previous_digest.is_some())
        {
            return Err(Error::Corrupt(format!(
                "the first pin of {name} names a previous pin"
            )));
        }
        Ok(pins)
    }

    fn pin(&self, mission: &str, commit: &str) -> Result<Pin, Error> {
        let names = self.git(&["ls-tree", "--name-only", commit], None, &[])?;
        if names.lines().collect::<Vec<_>>() != ["manifest.json", "pin.json"] {
            return Err(Error::Corrupt(format!(
                "pin {commit} must hold exactly manifest.json and pin.json"
            )));
        }
        let record: Record = serde_json::from_slice(&self.blob(commit, "pin.json")?)
            .map_err(|error| Error::Corrupt(format!("pin {commit}: pin.json: {error}")))?;
        let manifest = self.blob(commit, "manifest.json")?;
        let parsed = manifest::parse(&manifest);
        let holds = record.format == FORMAT
            && record.mission == mission
            && is_digest(&record.digest)
            && is_login(&record.pinned_by)
            && record.previous_digest.as_deref().is_none_or(is_digest)
            && digest(&manifest) == record.digest
            && parsed.is_ok_and(|m| m.mission() == mission);
        if !holds {
            return Err(Error::Corrupt(format!(
                "pin {commit} does not match its record"
            )));
        }
        Ok(Pin {
            commit: commit.to_owned(),
            record,
            manifest,
        })
    }

    /// Adds a pin on top of `parent` (`None` for the first) and moves the
    /// mission's ref to it, only if the ref still names `parent`.
    ///
    /// # Errors
    ///
    /// [`Error::Contended`] when the ref moved, and [`Error::Unavailable`]
    /// when the store cannot be written.
    pub fn append(
        &self,
        parent: Option<&str>,
        record: &Record,
        manifest: &[u8],
    ) -> Result<String, Error> {
        let text = serde_json::to_string(record)
            .map_err(|error| Error::Unavailable(error.to_string()))?
            + "\n";
        let blob = |bytes: &[u8]| self.git(&["hash-object", "-w", "--stdin"], Some(bytes), &[]);
        let manifest_blob = blob(manifest)?;
        let record_blob = blob(text.as_bytes())?;
        let listing = format!(
            "100644 blob {manifest_blob}\tmanifest.json\n100644 blob {record_blob}\tpin.json\n"
        );
        let tree = self.git(&["mktree"], Some(listing.as_bytes()), &[])?;
        let message = format!(
            "Pin mission {} at {} by {}\n",
            record.mission, record.digest, record.pinned_by
        );
        let email = format!("{}@users.noreply.github.com", record.pinned_by);
        let env = [
            ("GIT_AUTHOR_NAME", record.pinned_by.clone()),
            ("GIT_AUTHOR_EMAIL", email.clone()),
            ("GIT_COMMITTER_NAME", record.pinned_by.clone()),
            ("GIT_COMMITTER_EMAIL", email),
        ];
        let mut args = vec!["commit-tree", tree.as_str()];
        if let Some(parent) = parent {
            args.extend(["-p", parent]);
        }
        args.extend(["-m", message.as_str()]);
        let commit = self.git(&args, None, &env)?;
        let name = reference(&record.mission);
        let old = parent.unwrap_or("");
        let moved = git::run(
            &self.git_dir,
            &[],
            &["update-ref", &name, &commit, old],
            None,
            &[],
        )
        .map_err(Error::Unavailable)?;
        if moved.success {
            Ok(commit)
        } else {
            Err(Error::Contended(format!(
                "{name} moved while it was pinned: {}",
                moved.diagnostic()
            )))
        }
    }
}
