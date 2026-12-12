//! The coordinated claim journal: task claims on protected refs of a
//! dedicated Git remote, one ref per task (ADR 0015 D1, D2 and D5;
//! flyingrobots/taskalisk#198).
//!
//! # Layout
//!
//! A GitHub.com task's claim history lives on
//! `refs/heads/task-claims/github.com/<issue database ID>` of the remote
//! ([`CLAIM_REF_PREFIX`]). Each commit's tree holds one file, `claim.json`,
//! a `taskalisk.claim-journal/1` record: the provider namespace and stable
//! issue ID with the full task key and the last verified display address,
//! the scope and store, the operation and attempt identities, the
//! acquisition, the coordinator time and the granted deadline. The first
//! transition is a root commit; every later one has exactly one parent, the
//! tip the coordinator observed. Every commit is signed with the
//! coordinator's SSH key.
//!
//! # Writing
//!
//! [`GitJournal::prepare`] fetches the ref, verifies it, checks the
//! observed predecessor and the lease rules against fresh coordinator
//! time, builds and signs the commit, and records it as this attempt's
//! intent under `refs/taskalisk/claim-attempts/` in the coordinator's own
//! repository before anything is pushed (ADR 0015 D7).
//! [`Authority::mutate`] pushes that exact commit as an ordinary
//! fast-forward, never forced. A retry of the same attempt, from the same
//! process or after a restart, pushes the same commit again, so at most one
//! transition for an attempt can land. An acquisition's identity is derived
//! from its attempt ([`acquisition_for`]).
//!
//! # Recognizing ownership
//!
//! A pushed commit is only Git history. [`GitJournal::verify`] recognizes
//! a lease only after it checks the whole history: one chain of
//! single-parent commits from one root that extends what this coordinator
//! last fetched (`refs/taskalisk/claims/`), a trusted signature on every
//! commit (`git verify-commit` against the configured allowed-signers file
//! at full trust), a well-formed record naming this task, scope and store,
//! and a legal lease transition at every step. Any failure makes the
//! journal unavailable for that task; it never reads as a free task.
//!
//! The remote must refuse non-fast-forward updates and deletion of the
//! claim refs, and only the coordinator may write them. The journal checks
//! what it can see, but a coordinator that has never fetched a ref cannot
//! tell a rewritten history from the original.

pub(crate) mod git;
mod record;

use std::num::NonZeroU64;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::claim_authority::{
    AcquisitionId, AttemptId, Authority, Lease, Mutation, MutationReply, Observation, Operation,
    ScopeId, StoreId, StoreRevision, Subject, Transition,
};
use record::{FILE, Record, Rules};

/// The namespace that holds one claim ref per GitHub.com task.
pub const CLAIM_REF_PREFIX: &str = "refs/heads/task-claims/github.com/";

/// Where the coordinator keeps the last fetched tip of each claim ref.
const FETCHED_PREFIX: &str = "refs/taskalisk/claims/github.com/";

/// Where the coordinator records each attempt's signed commit before it
/// pushes it.
const INTENT_PREFIX: &str = "refs/taskalisk/claim-attempts/";

/// The author and committer of every journal commit.
const IDENTITY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "taskalisk coordinator"),
    ("GIT_AUTHOR_EMAIL", "taskalisk@users.noreply.invalid"),
    ("GIT_COMMITTER_NAME", "taskalisk coordinator"),
    ("GIT_COMMITTER_EMAIL", "taskalisk@users.noreply.invalid"),
];

/// The authority time, in milliseconds, or `None` when it is unusable.
pub type Clock = Box<dyn FnMut() -> Option<u64> + Send>;

/// What a coordinator needs to read and write the journal.
#[derive(Clone, Debug)]
pub struct Config {
    /// The deployment scope every record must name.
    pub scope: ScopeId,
    /// The public identity of this journal as a claim store.
    pub store: StoreId,
    /// The coordinator's own Git directory, absolute.
    pub repository: PathBuf,
    /// The dedicated remote that holds the protected claim refs: a URL or
    /// an absolute path.
    pub remote: String,
    /// The coordinator's SSH signing key, absolute (`user.signingKey`).
    pub signing_key: PathBuf,
    /// The SSH allowed-signers file naming the trusted coordinator keys,
    /// absolute (`gpg.ssh.allowedSignersFile`).
    pub allowed_signers: PathBuf,
    /// The lease each acquisition or renewal grants, in milliseconds.
    /// ADR 0015 D6's pilot default is 60 seconds.
    pub lease_ms: NonZeroU64,
    /// How long one read or one push may wait on the remote, in
    /// milliseconds. A read that outlives it reports the journal
    /// unavailable; a push that outlives it gets no reply, so the caller
    /// treats it as unconfirmed and reconciles.
    pub remote_deadline_ms: NonZeroU64,
}

/// Why the journal could not establish a verified claim history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JournalError {
    /// Git, the remote, the clock or the configuration failed.
    Unavailable(String),
    /// The subject is not a GitHub.com task of this scope and store.
    Foreign,
    /// A record does not follow the journal schema, or names another task.
    Malformed { commit: String },
    /// A commit is not signed by a trusted coordinator key.
    BadSignature { commit: String },
    /// The history is not one chain of single-parent commits that extends
    /// what this coordinator last fetched.
    UnexpectedAncestry { commit: String },
    /// A well-formed record makes a transition the lease rules forbid.
    IllegalTransition { commit: String },
}

/// One verified transition of a claim ref, oldest first.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    /// The signed commit that records the transition.
    pub commit: String,
    /// The request and predecessor the record binds.
    pub transition: Transition,
    /// The acquisition the transition grants, renews or releases.
    pub acquisition: AcquisitionId,
    /// The coordinator time of the transition.
    pub at: u64,
    /// The deadline the transition grants, if it grants one.
    pub expires_at: Option<u64>,
}

impl Entry {
    /// The disposition this landed transition records.
    fn reply(&self) -> MutationReply {
        let outcome = self.expires_at.map_or_else(
            || Mutation::Released(self.acquisition.clone()),
            |expires| Mutation::Granted(Lease::new(self.acquisition.clone(), expires)),
        );
        MutationReply {
            transition: self.transition.clone(),
            outcome,
        }
    }
}

/// A claim ref whose whole history passed verification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Verified {
    /// The verified tip, or `None` when the ref does not exist.
    pub tip: Option<String>,
    /// The digest of the tip, the predecessor of the next transition.
    pub revision: Option<StoreRevision>,
    /// The subject the latest record names, with its last display address.
    pub subject: Option<Subject>,
    /// The current acquisition, which may have passed its deadline.
    pub lease: Option<Lease>,
    /// Every transition, oldest first.
    pub history: Vec<Entry>,
}

/// The result of preparing a transition for submission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Prepared {
    /// A signed commit, recorded as this attempt's intent, ready to push.
    Intent(String),
    /// The disposition is already established without a push: the attempt
    /// already landed, or nothing was written.
    Settled(Box<MutationReply>),
}

/// The acquisition identity the journal derives from an acquiring attempt.
#[must_use]
pub fn acquisition_for(attempt: &AttemptId) -> Option<AcquisitionId> {
    let mut handle = b"taskalisk-claim-journal/1:".to_vec();
    handle.extend_from_slice(attempt.as_bytes());
    AcquisitionId::from_backend_handle(&handle)
}

/// The store revision of a journal commit.
fn revision(commit: &str) -> StoreRevision {
    let mut digest = Sha256::new();
    digest.update(b"taskalisk-claim-journal/1\0");
    digest.update(commit.as_bytes());
    StoreRevision::from_bytes(digest.finalize().into())
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

fn settled(transition: &Transition, outcome: Mutation) -> Prepared {
    Prepared::Settled(Box::new(MutationReply {
        transition: transition.clone(),
        outcome,
    }))
}

/// A claim authority on a dedicated Git remote.
pub struct GitJournal {
    config: Config,
    clock: Clock,
}

impl GitJournal {
    /// Opens the journal over the coordinator's own Git directory.
    ///
    /// # Errors
    ///
    /// [`JournalError::Unavailable`] for a relative path, an unusable remote
    /// or a repository Git cannot open.
    pub fn open(config: Config, clock: Clock) -> Result<Self, JournalError> {
        let unavailable = |why: &str| Err(JournalError::Unavailable(why.to_owned()));
        if ![
            &config.repository,
            &config.signing_key,
            &config.allowed_signers,
        ]
        .iter()
        .all(|path| path.is_absolute())
        {
            return unavailable("the repository, signing key and allowed signers must be absolute");
        }
        if config.remote.is_empty()
            || config.remote.starts_with('-')
            || config.remote.chars().any(char::is_control)
        {
            return unavailable("the remote must be a URL or an absolute path");
        }
        git::text(
            &config.repository,
            &[],
            &["rev-parse", "--git-dir"],
            None,
            &[],
        )
        .map_err(JournalError::Unavailable)?;
        Ok(Self { config, clock })
    }

    /// The protected ref that holds the subject's claim history, or `None`
    /// for a same-host task.
    #[must_use]
    pub fn claim_ref(subject: &Subject) -> Option<String> {
        subject
            .github_com_id()
            .map(|id| format!("{CLAIM_REF_PREFIX}{id}"))
    }

    fn task_id(&self, subject: &Subject) -> Result<NonZeroU64, JournalError> {
        if subject.scope() != self.config.scope || subject.store() != self.config.store {
            return Err(JournalError::Foreign);
        }
        subject.github_com_id().ok_or(JournalError::Foreign)
    }

    fn git(&self, config: &[String], args: &[&str]) -> Result<String, String> {
        git::text(&self.config.repository, config, args, None, &[])
    }

    /// The commit an exact local ref names, or `None`.
    fn local_ref(&self, name: &str) -> Result<Option<String>, String> {
        let out = self.git(
            &[],
            &["for-each-ref", "--format=%(refname)%00%(objectname)", name],
        )?;
        Ok(out.lines().find_map(|line| {
            let (found, oid) = line.split_once('\0')?;
            (found == name && git::is_oid(oid)).then(|| oid.to_owned())
        }))
    }

    /// When a call to the remote that starts now must end.
    fn deadline(&self) -> Instant {
        let now = Instant::now();
        // A deadline beyond what the clock can represent is a year away.
        now.checked_add(Duration::from_millis(self.config.remote_deadline_ms.get()))
            .unwrap_or_else(|| now + Duration::from_hours(365 * 24))
    }

    /// The commit the remote's claim ref names, or `None`; the listing ends
    /// by `deadline`.
    fn remote_tip(&self, name: &str, deadline: Instant) -> Result<Option<String>, String> {
        let args = ["ls-remote", "--refs", &self.config.remote, name];
        let output = git::run_by(&self.config.repository, &args, deadline)?;
        if !output.success {
            return Err(format!("git ls-remote failed: {}", output.diagnostic()));
        }
        let out = output.text()?;
        Ok(out.lines().find_map(|line| {
            let (oid, found) = line.split_once('\t')?;
            (found == name && git::is_oid(oid)).then(|| oid.to_owned())
        }))
    }

    /// Fetches the subject's claim ref and verifies its whole history.
    ///
    /// # Errors
    ///
    /// The first [`JournalError`] that refuses the history.
    pub fn verify(&mut self, subject: &Subject) -> Result<Verified, JournalError> {
        let id = self.task_id(subject)?;
        let claim = format!("{CLAIM_REF_PREFIX}{id}");
        let fetched = format!("{FETCHED_PREFIX}{id}");
        let unavailable = JournalError::Unavailable;
        // The listing and the fetch share one deadline.
        let deadline = self.deadline();
        let last = self.local_ref(&fetched).map_err(unavailable)?;
        let Some(remote) = self.remote_tip(&claim, deadline).map_err(unavailable)? else {
            // A claim ref this coordinator fetched before has been deleted.
            if let Some(commit) = last {
                return Err(JournalError::UnexpectedAncestry { commit });
            }
            return Ok(Verified {
                tip: None,
                revision: None,
                subject: None,
                lease: None,
                history: Vec::new(),
            });
        };
        // No `+`: a remote history that does not extend the last fetched tip
        // is refused, and the fetched ref keeps the tip it had.
        let refspec = format!("{claim}:{fetched}");
        let fetch = git::run_by(
            &self.config.repository,
            &[
                "fetch",
                "--no-tags",
                "--no-write-fetch-head",
                "--no-recurse-submodules",
                &self.config.remote,
                &refspec,
            ],
            deadline,
        )
        .map_err(unavailable)?;
        if !fetch.success {
            let why = fetch.diagnostic();
            return Err(if why.contains("non-fast-forward") {
                JournalError::UnexpectedAncestry { commit: remote }
            } else {
                JournalError::Unavailable(why)
            });
        }
        let tip = self
            .local_ref(&fetched)
            .map_err(unavailable)?
            .ok_or_else(|| JournalError::Unavailable("the fetch wrote no claim ref".to_owned()))?;
        self.verify_history(subject, &tip)
    }

    fn verify_history(&self, subject: &Subject, tip: &str) -> Result<Verified, JournalError> {
        let chain = self.chain(tip)?;
        let mut rules = Rules::default();
        let mut history = Vec::with_capacity(chain.len());
        let mut parent: Option<&str> = None;
        let mut latest = None;
        for commit in &chain {
            let refuse = |error: fn(String) -> JournalError| error(commit.clone());
            if !self.signed(commit)? {
                return Err(refuse(|commit| JournalError::BadSignature { commit }));
            }
            let record = self
                .read_record(commit)?
                .filter(|record| record.request.subject.same_authority_task(subject))
                .ok_or_else(|| refuse(|commit| JournalError::Malformed { commit }))?;
            if !rules.apply(&record) {
                return Err(refuse(|commit| JournalError::IllegalTransition { commit }));
            }
            history.push(Entry {
                commit: commit.clone(),
                transition: Transition {
                    request: record.request.clone(),
                    predecessor: parent.map(revision),
                },
                acquisition: record.acquisition.clone(),
                at: record.at,
                expires_at: record.expires_at,
            });
            latest = Some(record.request.subject);
            parent = Some(commit);
        }
        Ok(Verified {
            tip: Some(tip.to_owned()),
            revision: Some(revision(tip)),
            subject: latest,
            lease: rules.lease().cloned(),
            history,
        })
    }

    /// The commits from the root to `tip`, refusing anything but one chain
    /// of single-parent commits from one root.
    fn chain(&self, tip: &str) -> Result<Vec<String>, JournalError> {
        let listing = self
            .git(&[], &["rev-list", "--parents", tip])
            .map_err(JournalError::Unavailable)?;
        let lines: Vec<Vec<&str>> = listing
            .lines()
            .map(|line| line.split(' ').collect())
            .collect();
        let mut chain = Vec::with_capacity(lines.len());
        for (index, fields) in lines.iter().enumerate() {
            let expected = lines.get(index + 1).and_then(|next| next.first());
            let ancestry = match (&fields[..], expected) {
                ([commit], None) | ([commit, _], Some(_)) if git::is_oid(commit) => {
                    fields.get(1) == expected
                }
                _ => false,
            };
            let commit = fields.first().copied().unwrap_or_default().to_owned();
            if !ancestry {
                return Err(JournalError::UnexpectedAncestry { commit });
            }
            chain.push(commit);
        }
        chain.reverse();
        Ok(chain)
    }

    /// Whether a trusted coordinator key signed `commit`.
    fn signed(&self, commit: &str) -> Result<bool, JournalError> {
        let config = [
            "gpg.format=ssh".to_owned(),
            "gpg.ssh.program=ssh-keygen".to_owned(),
            format!(
                "gpg.ssh.allowedSignersFile={}",
                self.config.allowed_signers.display()
            ),
            "gpg.minTrustLevel=fully".to_owned(),
        ];
        git::run(
            &self.config.repository,
            &config,
            &["verify-commit", commit],
            None,
            &[],
        )
        .map(|output| output.success)
        .map_err(JournalError::Unavailable)
    }

    /// The record of `commit`, or `None` when its tree is not exactly one
    /// regular `claim.json` holding a well-formed record.
    fn read_record(&self, commit: &str) -> Result<Option<Record>, JournalError> {
        let listing = git::run(
            &self.config.repository,
            &[],
            &["ls-tree", "-z", commit],
            None,
            &[],
        )
        .map_err(JournalError::Unavailable)?;
        if !listing.success {
            return Err(JournalError::Unavailable(listing.diagnostic()));
        }
        let entries: Vec<&[u8]> = listing
            .stdout
            .split(|byte| *byte == 0)
            .filter(|entry| !entry.is_empty())
            .collect();
        let [entry] = entries[..] else {
            return Ok(None);
        };
        let Some(blob) = std::str::from_utf8(entry)
            .ok()
            .and_then(|entry| entry.strip_prefix("100644 blob "))
            .and_then(|rest| rest.strip_suffix(&format!("\t{FILE}")[..]))
            .filter(|blob| git::is_oid(blob))
        else {
            return Ok(None);
        };
        let bytes = git::run(
            &self.config.repository,
            &[],
            &["cat-file", "blob", blob],
            None,
            &[],
        )
        .map_err(JournalError::Unavailable)?;
        if !bytes.success {
            return Err(JournalError::Unavailable(bytes.diagnostic()));
        }
        Ok(Record::parse(&bytes.stdout))
    }

    /// The transition an intent commit records, from the commit itself.
    fn intent_transition(&self, commit: &str) -> Result<(Record, Transition), String> {
        let record = self
            .read_record(commit)
            .map_err(|error| format!("{error:?}"))?
            .ok_or_else(|| format!("the intent {commit} holds no record"))?;
        let parents = self.git(&[], &["rev-list", "--parents", "-n", "1", commit])?;
        let predecessor = match parents.split(' ').collect::<Vec<_>>()[..] {
            [_] => None,
            [_, parent] => Some(revision(parent)),
            _ => return Err(format!("the intent {commit} has more than one parent")),
        };
        let transition = Transition {
            request: record.request.clone(),
            predecessor,
        };
        Ok((record, transition))
    }

    /// Builds and signs the transition and records it as this attempt's
    /// intent before anything is pushed.
    ///
    /// A transition this attempt already recorded returns its recorded
    /// commit. One that already landed, or that the observed predecessor,
    /// the lease rules or the clock refuse, settles without a write.
    pub fn prepare(&mut self, transition: &Transition) -> Prepared {
        let subject = &transition.request.subject;
        if self.task_id(subject).is_err() {
            return settled(transition, Mutation::Unavailable);
        }
        let intent = format!(
            "{INTENT_PREFIX}{}",
            hex(transition.request.attempt.as_bytes())
        );
        match self.local_ref(&intent) {
            Ok(Some(commit)) => return self.recorded(transition, commit),
            Ok(None) => (),
            Err(_) => return settled(transition, Mutation::Unavailable),
        }
        let Ok(verified) = self.verify(subject) else {
            return settled(transition, Mutation::Unavailable);
        };
        if let Some(entry) = verified
            .history
            .iter()
            .find(|entry| entry.transition.request.attempt == transition.request.attempt)
        {
            return if entry.transition == *transition {
                Prepared::Settled(Box::new(entry.reply()))
            } else {
                settled(transition, Mutation::Unavailable)
            };
        }
        if verified.revision != transition.predecessor {
            return settled(transition, Mutation::Contended);
        }
        let last_at = verified.history.last().map(|entry| entry.at);
        let record = match self.next_record(transition, verified.lease.as_ref(), last_at) {
            Ok(record) => record,
            Err(outcome) => return settled(transition, outcome),
        };
        let parent = verified.tip.as_deref();
        match self.commit(&record, parent) {
            Ok(commit) => {
                let create = format!("create {intent} {commit}\n");
                match git::run(
                    &self.config.repository,
                    &[],
                    &["update-ref", "--stdin"],
                    Some(create.as_bytes()),
                    &[],
                ) {
                    Ok(output) if output.success => Prepared::Intent(commit),
                    // Another process recorded this attempt first.
                    _ => match self.local_ref(&intent) {
                        Ok(Some(commit)) => self.recorded(transition, commit),
                        _ => settled(transition, Mutation::Unavailable),
                    },
                }
            }
            Err(_) => settled(transition, Mutation::Unavailable),
        }
    }

    /// The recorded intent, if it records exactly this transition.
    fn recorded(&self, transition: &Transition, commit: String) -> Prepared {
        match self.intent_transition(&commit) {
            Ok((_, recorded)) if recorded == *transition => Prepared::Intent(commit),
            _ => settled(transition, Mutation::Unavailable),
        }
    }

    /// The record of the next transition under the lease rules at fresh
    /// coordinator time, or the outcome that refuses it before any write.
    fn next_record(
        &mut self,
        transition: &Transition,
        current: Option<&Lease>,
        last_at: Option<u64>,
    ) -> Result<Record, Mutation> {
        let request = &transition.request;
        let now = (self.clock)()
            .filter(|now| last_at.is_none_or(|last| *now >= last))
            .ok_or(Mutation::Unavailable)?;
        let expires = now
            .checked_add(self.config.lease_ms.get())
            .ok_or(Mutation::Unavailable)?;
        let (acquisition, expires_at) = match (&request.operation, current) {
            (Operation::Acquire, None) => (
                acquisition_for(&request.attempt).ok_or(Mutation::Unavailable)?,
                Some(expires),
            ),
            (Operation::Acquire, Some(_)) => return Err(Mutation::Contended),
            (
                Operation::Renew(named) | Operation::Release(named) | Operation::Recover(named),
                Some(lease),
            ) if named != &lease.acquisition => {
                return Err(Mutation::Superseded);
            }
            (Operation::Renew(_) | Operation::Release(_) | Operation::Recover(_), None) => {
                return Err(Mutation::Superseded);
            }
            // Recovery clears only a lease whose deadline has passed; a live
            // owner excludes it.
            (Operation::Recover(named), Some(lease)) => {
                if lease.expires_at > now {
                    return Err(Mutation::Contended);
                }
                (named.clone(), None)
            }
            (Operation::Renew(named), Some(lease)) => {
                if lease.expires_at <= now {
                    return Err(Mutation::Expired);
                }
                if expires <= lease.expires_at {
                    return Err(Mutation::Unavailable);
                }
                (named.clone(), Some(expires))
            }
            (Operation::Release(named), Some(_)) => (named.clone(), None),
            (Operation::Observe, _) => return Err(Mutation::Unavailable),
        };
        Ok(Record {
            format: record::FORMAT.to_owned(),
            task_key: request.subject.task_key(),
            request: request.clone(),
            acquisition,
            at: now,
            expires_at,
        })
    }

    /// Writes the record as a signed commit on `parent`, or as a root.
    fn commit(&self, record: &Record, parent: Option<&str>) -> Result<String, String> {
        let bytes = record.to_bytes()?;
        let blob = git::text(
            &self.config.repository,
            &[],
            &["hash-object", "-w", "--stdin"],
            Some(&bytes),
            &[],
        )?;
        let listing = format!("100644 blob {blob}\t{FILE}\n");
        let tree = git::text(
            &self.config.repository,
            &[],
            &["mktree"],
            Some(listing.as_bytes()),
            &[],
        )?;
        let signing = [
            "gpg.format=ssh".to_owned(),
            "gpg.ssh.program=ssh-keygen".to_owned(),
            format!("user.signingKey={}", self.config.signing_key.display()),
        ];
        let kind = match record.request.operation {
            Operation::Acquire => "acquire",
            Operation::Renew(_) => "renew",
            Operation::Release(_) => "release",
            Operation::Recover(_) => "recover",
            Operation::Observe => "observe",
        };
        let message = format!("taskalisk claim: {kind} {}", record.task_key);
        let mut args = vec!["commit-tree", tree.as_str()];
        if let Some(parent) = parent {
            args.extend(["-p", parent]);
        }
        args.extend(["-S", "-m", message.as_str()]);
        let date = format!("@{} +0000", record.at / 1_000);
        let mut env: Vec<(&str, String)> = IDENTITY
            .iter()
            .map(|(name, value)| (*name, (*value).to_owned()))
            .collect();
        env.extend([
            ("GIT_AUTHOR_DATE", date.clone()),
            ("GIT_COMMITTER_DATE", date),
        ]);
        git::text(&self.config.repository, &signing, &args, None, &env)
    }

    /// Pushes the recorded commit as an ordinary fast-forward and reads
    /// what the remote answered.
    fn push(&mut self, transition: &Transition, commit: &str) -> Option<MutationReply> {
        let claim = Self::claim_ref(&transition.request.subject)?;
        let refspec = format!("{commit}:{claim}");
        // A push that outlives its deadline gets no reply: it may still
        // land, so the caller reconciles.
        let output = git::run_by(
            &self.config.repository,
            &["push", "--porcelain", &self.config.remote, &refspec],
            self.deadline(),
        )
        .ok()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let flag = stdout.lines().find_map(|line| {
            let mut fields = line.split('\t');
            let flag = fields.next()?;
            (fields.next()? == refspec).then(|| flag.to_owned())
        })?;
        match flag.as_str() {
            " " | "*" | "=" => {
                let (record, landed) = self.intent_transition(commit).ok()?;
                (landed == *transition).then(|| {
                    Entry {
                        commit: commit.to_owned(),
                        transition: landed,
                        acquisition: record.acquisition.clone(),
                        at: record.at,
                        expires_at: record.expires_at,
                    }
                    .reply()
                })
            }
            // Refused: this push wrote nothing, but an earlier push of the
            // same commit may have landed or may still land. Only the
            // verified history settles it.
            "!" => self.reconcile(transition),
            _ => None,
        }
    }
}

impl Authority for GitJournal {
    fn observe(&mut self, subject: &Subject) -> Observation {
        match self.verify(subject) {
            Ok(verified) => match (self.clock)() {
                Some(now) => Observation::available(
                    verified.subject.unwrap_or_else(|| subject.clone()),
                    now,
                    verified.revision,
                    verified.lease,
                ),
                None => Observation::Unavailable,
            },
            Err(JournalError::Foreign) => Observation::Foreign,
            Err(_) => Observation::Unavailable,
        }
    }

    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        match self.prepare(transition) {
            Prepared::Settled(reply) => Some(*reply),
            Prepared::Intent(commit) => self.push(transition, &commit),
        }
    }

    fn reconcile(&mut self, transition: &Transition) -> Option<MutationReply> {
        let verified = self.verify(&transition.request.subject).ok()?;
        let history = &verified.history;
        if let Some(entry) = history
            .iter()
            .find(|entry| entry.transition.request.attempt == transition.request.attempt)
        {
            return (entry.transition == *transition).then(|| entry.reply());
        }
        // Under fast-forward-only rules, a different direct successor of
        // the predecessor excludes this transition for good.
        let excluded = transition
            .predecessor
            .map_or(!history.is_empty(), |predecessor| {
                history
                    .iter()
                    .position(|entry| revision(&entry.commit) == predecessor)
                    .is_some_and(|index| index + 1 < history.len())
            });
        excluded.then(|| MutationReply {
            transition: transition.clone(),
            outcome: Mutation::Contended,
        })
    }
}
