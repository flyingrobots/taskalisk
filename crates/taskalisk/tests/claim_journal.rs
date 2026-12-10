//! The coordinated claim journal against real Git: a bare remote standing in
//! for the dedicated claim repository, independent coordinator clones, and
//! SSH commit signatures (flyingrobots/taskalisk#198, ADR 0015 D5).
//!
//! The remote refuses non-fast-forward updates and deletion, as a protected
//! namespace does. Commits the tests craft directly in the remote stand for
//! a writer the host admitted: the journal must still refuse to recognize
//! ownership from them.

use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use issue_dag_core::IssueRef;
use taskalisk::claim_authority::{
    AcquisitionId, AttemptId, Authority, Eligibility, Lease, Mutation, MutationReply, Observation,
    Operation, OperationId, Outcome, Request, ScopeId, StoreId, Subject, Transition, attempt,
    reconcile,
};
use taskalisk::claim_journal::{
    CLAIM_REF_PREFIX, Config, GitJournal, JournalError, Prepared, acquisition_for,
};

const START: u64 = 1_700_000_000_000;
const LEASE: u64 = 60_000;
/// The remote deadline of an ordinary test coordinator: long enough never to
/// fire on a slow machine.
const REMOTE_DEADLINE: u64 = 120_000;
/// The remote deadline of a coordinator whose remote stops answering: long
/// enough for a freshly written script to start, which macOS may scan first.
const SHORT_DEADLINE: u64 = 5_000;
/// How long a silent remote stays silent, in seconds: far beyond
/// [`SHORT_DEADLINE`] and the bound the tests check.
const SILENCE_SECS: u64 = 60;
/// The longest a bounded call may take, deadline and teardown included.
const BOUND: std::time::Duration = std::time::Duration::from_secs(30);
const SCOPE: ScopeId = ScopeId::from_bytes([1; 16]);
const STORE: StoreId = StoreId::from_bytes([2; 16]);

struct Fixture {
    dir: tempfile::TempDir,
    remote: PathBuf,
    allowed: PathBuf,
    trusted: PathBuf,
    untrusted: PathBuf,
    clock: Arc<AtomicU64>,
}

/// Runs git for the fixture, isolated from the caller's configuration.
fn git(git_dir: &Path, args: &[&str], input: Option<&[u8]>) -> std::process::Output {
    use std::io::Write as _;
    let mut command = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            command.env_remove(name);
        }
    }
    let mut child = command
        .arg("--git-dir")
        .arg(git_dir)
        .args(["-c", "init.defaultBranch=main"])
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run git");
    let mut stdin = child.stdin.take().expect("stdin");
    if let Some(input) = input {
        stdin.write_all(input).expect("write git input");
    }
    drop(stdin);
    child.wait_with_output().expect("git output")
}

fn git_ok(git_dir: &Path, args: &[&str], input: Option<&[u8]>) -> String {
    let output = git(git_dir, args, input);
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("UTF-8")
        .trim_end()
        .to_owned()
}

fn keygen(path: &Path, comment: &str) {
    let status = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", comment, "-f"])
        .arg(path)
        .stdin(Stdio::null())
        .status()
        .expect("run ssh-keygen");
    assert!(status.success(), "ssh-keygen failed");
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().expect("temporary directory");
    let trusted = dir.path().join("coordinator");
    let untrusted = dir.path().join("intruder");
    keygen(&trusted, "coordinator");
    keygen(&untrusted, "intruder");
    let public = std::fs::read_to_string(trusted.with_extension("pub")).expect("public key");
    let allowed = dir.path().join("allowed_signers");
    std::fs::write(
        &allowed,
        format!("taskalisk-coordinator namespaces=\"git\" {public}"),
    )
    .expect("allowed signers");
    let remote = dir.path().join("claims.git");
    git_ok(&remote, &["init", "-q", "--bare"], None);
    git_ok(
        &remote,
        &["config", "receive.denyNonFastForwards", "true"],
        None,
    );
    git_ok(&remote, &["config", "receive.denyDeletes", "true"], None);
    Fixture {
        dir,
        remote,
        allowed,
        trusted,
        untrusted,
        clock: Arc::new(AtomicU64::new(START)),
    }
}

impl Fixture {
    fn config(&self, name: &str) -> Config {
        let repository = self.dir.path().join(format!("{name}.git"));
        if !repository.exists() {
            git_ok(&repository, &["init", "-q", "--bare"], None);
        }
        Config {
            scope: SCOPE,
            store: STORE,
            repository,
            remote: self.remote.to_str().expect("UTF-8 path").to_owned(),
            signing_key: self.trusted.clone(),
            allowed_signers: self.allowed.clone(),
            lease_ms: NonZeroU64::new(LEASE).expect("lease"),
            remote_deadline_ms: NonZeroU64::new(REMOTE_DEADLINE).expect("remote deadline"),
        }
    }

    /// A coordinator clone named `name` whose remote is reached through a
    /// named Git remote, with `program` as its upload-pack or receive-pack
    /// (`side`), so a test can stand in for a remote that never answers.
    fn journal_through(&self, name: &str, side: &str, program: &Path) -> GitJournal {
        let mut config = self.config(name);
        git_ok(
            &config.repository,
            &["config", "remote.claims.url", &config.remote],
            None,
        );
        git_ok(
            &config.repository,
            &[
                "config",
                &format!("remote.claims.{side}"),
                &format!("'{}'", program.display()),
            ],
            None,
        );
        "claims".clone_into(&mut config.remote);
        config.remote_deadline_ms = NonZeroU64::new(SHORT_DEADLINE).expect("short deadline");
        let clock = Arc::clone(&self.clock);
        GitJournal::open(config, Box::new(move || Some(clock.load(Ordering::SeqCst))))
            .expect("open journal")
    }

    /// A shell script that answers its first `answered` calls with `git
    /// <service>` and then never answers. The silent process writes its ID
    /// to `<service>.pid`.
    fn silent_after(&self, service: &str, answered: u32) -> PathBuf {
        let count = self.dir.path().join(format!("{service}.calls"));
        let script = self.dir.path().join(format!("{service}.sh"));
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n\
                 calls=$(cat '{count}' 2>/dev/null || echo 0)\n\
                 echo $((calls + 1)) > '{count}'\n\
                 if [ \"$calls\" -ge {answered} ]; then echo $$ > '{pid}'; exec sleep {SILENCE_SECS}; fi\n\
                 exec git {service} \"$@\"\n",
                count = count.display(),
                pid = self.dir.path().join(format!("{service}.pid")).display(),
            ),
        )
        .expect("write script");
        std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .expect("make the script executable");
        script
    }

    /// Asserts that the silent `service` process has gone: the journal
    /// killed Git's whole process group, not only Git.
    fn assert_silent_stopped(&self, service: &str) {
        let pid = std::fs::read_to_string(self.dir.path().join(format!("{service}.pid")))
            .expect("the silent remote started");
        let pid = pid.trim();
        // An orphan is reaped by the init process shortly after it dies.
        let gone = (0..100).any(|_| {
            let alive = Command::new("kill")
                .args(["-0", pid])
                .stderr(Stdio::null())
                .status()
                .expect("run kill")
                .success();
            if alive {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            !alive
        });
        assert!(gone, "the silent {service} process {pid} is still running");
    }

    /// An independent coordinator clone named `name`.
    fn journal(&self, name: &str) -> GitJournal {
        let clock = Arc::clone(&self.clock);
        GitJournal::open(
            self.config(name),
            Box::new(move || Some(clock.load(Ordering::SeqCst))),
        )
        .expect("open journal")
    }

    fn advance(&self, ms: u64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }

    fn remote_tip(&self, id: u64) -> Option<String> {
        let name = format!("{CLAIM_REF_PREFIX}{id}");
        let out = git_ok(
            &self.remote,
            &["for-each-ref", "--format=%(objectname)", &name],
            None,
        );
        (!out.is_empty()).then_some(out)
    }

    fn remote_history(&self, id: u64) -> Vec<String> {
        self.remote_tip(id).map_or_else(Vec::new, |tip| {
            git_ok(&self.remote, &["rev-list", &tip], None)
                .lines()
                .map(str::to_owned)
                .collect()
        })
    }

    fn record(&self, commit: &str) -> serde_json::Value {
        let text = git_ok(
            &self.remote,
            &["cat-file", "blob", &format!("{commit}:claim.json")],
            None,
        );
        serde_json::from_str(&text).expect("record JSON")
    }

    /// Writes a commit straight into the remote, as a writer the host
    /// admitted would, signed by `key` or unsigned.
    fn craft(&self, parents: &[&str], blob: &[u8], key: Option<&Path>) -> String {
        let blob = git_ok(&self.remote, &["hash-object", "-w", "--stdin"], Some(blob));
        let listing = format!("100644 blob {blob}\tclaim.json\n");
        let tree = git_ok(&self.remote, &["mktree"], Some(listing.as_bytes()));
        let signing = key.map(|key| format!("user.signingKey={}", key.display()));
        let mut args = vec!["-c", "gpg.format=ssh"];
        if let Some(signing) = &signing {
            args.extend(["-c", signing.as_str()]);
        }
        args.extend(["commit-tree", tree.as_str()]);
        for parent in parents {
            args.extend(["-p", parent]);
        }
        if signing.is_some() {
            args.push("-S");
        }
        args.extend(["-m", "crafted"]);
        git_ok(&self.remote, &args, None)
    }

    fn set_remote_ref(&self, id: u64, commit: &str) {
        git_ok(
            &self.remote,
            &["update-ref", &format!("{CLAIM_REF_PREFIX}{id}"), commit],
            None,
        );
    }
}

fn subject(id: u64) -> Subject {
    Subject::github_com(
        SCOPE,
        STORE,
        NonZeroU64::new(id).expect("issue ID"),
        IssueRef::parse("example/taskalisk#12").expect("canonical issue"),
    )
}

fn request(id: u64, attempt: u8, operation: Operation) -> Request {
    Request::new(
        subject(id),
        OperationId::from_bytes([attempt.wrapping_add(100); 16]),
        AttemptId::from_bytes([attempt; 16]),
        operation,
    )
}

fn acquisition(attempt: u8) -> AcquisitionId {
    acquisition_for(&AttemptId::from_bytes([attempt; 16])).expect("acquisition")
}

/// The transition a coordinator would submit after a fresh observation.
fn transition(journal: &mut GitJournal, request: Request) -> Transition {
    let Observation::Available { revision, .. } = journal.observe(&request.subject) else {
        panic!("the journal is available");
    };
    Transition {
        request,
        predecessor: revision,
    }
}

fn granted(reply: Option<MutationReply>) -> Lease {
    match reply.map(|reply| reply.outcome) {
        Some(Mutation::Granted(lease)) => lease,
        other => panic!("expected a grant, got {other:?}"),
    }
}

fn acquire(fx: &Fixture, journal: &mut GitJournal, id: u64, attempt_byte: u8) -> String {
    let live = attempt(
        journal,
        &request(id, attempt_byte, Operation::Acquire),
        Eligibility::Eligible,
    );
    assert_eq!(live.receipt().outcome(), Outcome::Acquired, "{live:?}");
    fx.remote_tip(id).expect("a claim ref")
}

/// Loses every reply: the push happens, the coordinator never hears.
struct LostReply<'a>(&'a mut GitJournal);

impl Authority for LostReply<'_> {
    fn observe(&mut self, subject: &Subject) -> Observation {
        self.0.observe(subject)
    }
    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        let _ = self.0.mutate(transition);
        None
    }
    fn reconcile(&mut self, _: &Transition) -> Option<MutationReply> {
        None
    }
}

/// Times out before the push reaches the remote: the signed intent exists
/// and may still be delivered later.
struct InFlight<'a>(&'a mut GitJournal, Option<String>);

impl Authority for InFlight<'_> {
    fn observe(&mut self, subject: &Subject) -> Observation {
        self.0.observe(subject)
    }
    fn mutate(&mut self, transition: &Transition) -> Option<MutationReply> {
        match self.0.prepare(transition) {
            Prepared::Intent(commit) => self.1 = Some(commit),
            Prepared::Settled(reply) => panic!("expected an intent, got {reply:?}"),
        }
        None
    }
    fn reconcile(&mut self, _: &Transition) -> Option<MutationReply> {
        None
    }
}

// --- Acceptance: independent clones race first creation and existing-tip updates.

#[test]
fn independent_clones_racing_first_creation_admit_one_owner() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let mut b = fx.journal("b");
    let ta = transition(&mut a, request(7, 1, Operation::Acquire));
    let tb = transition(&mut b, request(7, 2, Operation::Acquire));
    assert_eq!(ta.predecessor, None);
    assert_eq!(tb.predecessor, None);

    // Both coordinators build and sign a root before either pushes.
    assert!(matches!(a.prepare(&ta), Prepared::Intent(_)));
    assert!(matches!(b.prepare(&tb), Prepared::Intent(_)));

    let won = granted(a.mutate(&ta));
    assert_eq!(won.acquisition, acquisition(1));
    assert_eq!(won.expires_at, START + LEASE);
    let lost = b.mutate(&tb);
    assert_eq!(lost.map(|reply| reply.outcome), Some(Mutation::Contended));

    assert_eq!(fx.remote_history(7).len(), 1);
    for journal in [&mut a, &mut b] {
        let verified = journal.verify(&subject(7)).expect("verified history");
        assert_eq!(verified.history.len(), 1);
        assert_eq!(
            verified.lease,
            Some(Lease::new(acquisition(1), START + LEASE))
        );
    }
}

#[test]
fn independent_clones_racing_an_existing_tip_admit_one_owner() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let mut b = fx.journal("b");
    acquire(&fx, &mut a, 7, 1);
    fx.advance(1_000);
    let released = attempt(
        &mut a,
        &request(7, 3, Operation::Release(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(released.receipt().outcome(), Outcome::Released);
    let tip = fx.remote_tip(7).expect("tip");

    fx.advance(1_000);
    let ta = transition(&mut a, request(7, 4, Operation::Acquire));
    let tb = transition(&mut b, request(7, 5, Operation::Acquire));
    assert!(ta.predecessor.is_some());
    assert_eq!(ta.predecessor, tb.predecessor);
    assert!(matches!(a.prepare(&ta), Prepared::Intent(_)));
    assert!(matches!(b.prepare(&tb), Prepared::Intent(_)));

    let won = granted(b.mutate(&tb));
    assert_eq!(won.acquisition, acquisition(5));
    assert_eq!(
        a.mutate(&ta).map(|reply| reply.outcome),
        Some(Mutation::Contended)
    );

    let history = fx.remote_history(7);
    assert_eq!(history.len(), 3);
    assert_eq!(history[1], tip);
    let verified = a.verify(&subject(7)).expect("verified");
    assert_eq!(
        verified.lease.map(|lease| lease.acquisition),
        Some(acquisition(5))
    );
}

#[test]
fn concurrent_coordinators_admit_exactly_one_acquisition() {
    let fx = fixture();
    let racers: Vec<_> = (1..=4)
        .map(|n| {
            let mut journal = fx.journal(&format!("racer-{n}"));
            std::thread::spawn(move || {
                attempt(
                    &mut journal,
                    &request(9, n, Operation::Acquire),
                    Eligibility::Eligible,
                )
                .receipt()
                .outcome()
            })
        })
        .collect();
    // Every racer is started before any is joined.
    let mut outcomes = Vec::with_capacity(racers.len());
    for racer in racers {
        outcomes.push(racer.join().expect("racer"));
    }
    outcomes.sort_by_key(|outcome| *outcome != Outcome::Acquired);
    assert_eq!(outcomes[0], Outcome::Acquired, "{outcomes:?}");
    assert!(
        outcomes[1..]
            .iter()
            .all(|outcome| *outcome == Outcome::Contended),
        "{outcomes:?}"
    );
    assert_eq!(fx.remote_history(9).len(), 1);
}

// --- Acceptance: malformed record, bad signature, unexpected ancestry, illegal override.

#[test]
fn a_malformed_record_is_refused() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 7, 1);
    let mut extra = fx.record(&tip);
    extra["note"] = serde_json::json!("unexpected");
    let mut wrong_format = fx.record(&tip);
    wrong_format["format"] = serde_json::json!("taskalisk.claim-journal/0");
    let mut duplicated = serde_json::to_string(&fx.record(&tip)).expect("JSON");
    duplicated.insert_str(1, "\"at\":0,");
    for (id, blob) in [
        (11, b"not JSON".to_vec()),
        (12, extra.to_string().into_bytes()),
        (13, wrong_format.to_string().into_bytes()),
        (14, duplicated.into_bytes()),
    ] {
        let root = fx.craft(&[], &blob, Some(&fx.trusted));
        fx.set_remote_ref(id, &root);
        assert_eq!(
            a.verify(&subject(id)),
            Err(JournalError::Malformed { commit: root }),
            "case {id}"
        );
        assert_eq!(a.observe(&subject(id)), Observation::Unavailable);
        let live = attempt(
            &mut a,
            &request(id, 2, Operation::Acquire),
            Eligibility::Eligible,
        );
        assert_eq!(live.receipt().outcome(), Outcome::Unavailable);
        assert_eq!(fx.remote_history(id).len(), 1);
    }
}

#[test]
fn a_record_under_another_task_ref_is_refused() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 7, 1);
    fx.set_remote_ref(8, &tip);
    assert_eq!(
        a.verify(&subject(8)),
        Err(JournalError::Malformed { commit: tip })
    );
}

#[test]
fn a_commit_without_a_trusted_signature_is_refused() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 7, 1);
    let mut renewal = fx.record(&tip);
    renewal["request"]["attempt"] = bytes(3);
    renewal["request"]["operation"] =
        serde_json::json!({"kind": "renew", "acquisition": renewal["acquisition"]});
    renewal["at"] = serde_json::json!(START + 1_000);
    renewal["expires_at"] = serde_json::json!(START + 1_000 + LEASE);
    let blob = renewal.to_string().into_bytes();

    // The same record signed by the trusted key is a legal renewal.
    let legal = fx.craft(&[&tip], &blob, Some(&fx.trusted));
    fx.set_remote_ref(7, &legal);
    let verified = a.verify(&subject(7)).expect("a trusted renewal");
    assert_eq!(verified.history.len(), 2);

    // The same renewal for another task, under a trusted root for that
    // task, signed by an untrusted key or not at all.
    for (id, key) in [(21, Some(fx.untrusted.as_path())), (22, None)] {
        let mut fresh = fx.journal(&format!("fresh-{id}"));
        let mut root = fx.record(&tip);
        root["request"]["subject"]["task"]["id"] = serde_json::json!(id);
        root["task_key"] = serde_json::json!(format!("github.com:{id}"));
        let root = fx.craft(&[], root.to_string().as_bytes(), Some(&fx.trusted));
        let mut child = renewal.clone();
        child["request"]["subject"]["task"]["id"] = serde_json::json!(id);
        child["task_key"] = serde_json::json!(format!("github.com:{id}"));
        let forged_child = fx.craft(&[&root], child.to_string().as_bytes(), key);
        fx.set_remote_ref(id, &forged_child);
        assert_eq!(
            fresh.verify(&subject(id)),
            Err(JournalError::BadSignature {
                commit: forged_child
            }),
            "case {id}"
        );
        assert_eq!(fresh.observe(&subject(id)), Observation::Unavailable);
    }
}

#[test]
fn a_merge_commit_is_unexpected_ancestry() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 7, 1);
    let mut other = fx.record(&tip);
    other["request"]["attempt"] = bytes(4);
    let side = fx.craft(&[], other.to_string().as_bytes(), Some(&fx.trusted));
    let blob = git_ok(
        &fx.remote,
        &["cat-file", "blob", &format!("{tip}:claim.json")],
        None,
    );
    let merge = fx.craft(&[&tip, &side], blob.as_bytes(), Some(&fx.trusted));
    fx.set_remote_ref(7, &merge);
    assert_eq!(
        a.verify(&subject(7)),
        Err(JournalError::UnexpectedAncestry { commit: merge })
    );
    assert_eq!(a.observe(&subject(7)), Observation::Unavailable);
}

#[test]
fn a_rewound_or_deleted_claim_ref_is_unexpected_ancestry() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let first = acquire(&fx, &mut a, 7, 1);
    fx.advance(1_000);
    let renewed = attempt(
        &mut a,
        &request(7, 2, Operation::Renew(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(renewed.receipt().outcome(), Outcome::Renewed);
    let second = fx.remote_tip(7).expect("tip");
    assert_eq!(a.verify(&subject(7)).expect("verified").tip, Some(second));

    // A host administrator rewinds the protected ref.
    fx.set_remote_ref(7, &first);
    assert_eq!(
        a.verify(&subject(7)),
        Err(JournalError::UnexpectedAncestry { commit: first })
    );

    // And then deletes it.
    git_ok(
        &fx.remote,
        &["update-ref", "-d", &format!("{CLAIM_REF_PREFIX}7")],
        None,
    );
    assert!(matches!(
        a.verify(&subject(7)),
        Err(JournalError::UnexpectedAncestry { .. })
    ));
    let live = attempt(
        &mut a,
        &request(7, 5, Operation::Acquire),
        Eligibility::Eligible,
    );
    assert_eq!(live.receipt().outcome(), Outcome::Unavailable);
}

#[test]
fn an_illegal_transition_that_overrides_a_live_owner_is_refused() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let mut b = fx.journal("b");
    let tip = acquire(&fx, &mut a, 7, 1);

    // The coordinator itself never builds the override.
    fx.advance(1_000);
    let ours = Transition {
        request: request(7, 2, Operation::Acquire),
        predecessor: a.verify(&subject(7)).expect("verified").revision,
    };
    match b.prepare(&ours) {
        Prepared::Settled(reply) => assert_eq!(reply.outcome, Mutation::Contended),
        Prepared::Intent(commit) => panic!("built an override {commit}"),
    }
    assert_eq!(fx.remote_history(7).len(), 1);

    // A well-formed, trusted-signed override written straight to the ref.
    let mut over = fx.record(&tip);
    over["request"]["attempt"] = bytes(2);
    over["acquisition"] = serde_json::to_value(acquisition(2)).expect("JSON");
    over["at"] = serde_json::json!(START + 1_000);
    over["expires_at"] = serde_json::json!(START + 1_000 + LEASE);
    let forged = fx.craft(&[&tip], over.to_string().as_bytes(), Some(&fx.trusted));
    fx.set_remote_ref(7, &forged);

    for journal in [&mut a, &mut b] {
        assert_eq!(
            journal.verify(&subject(7)),
            Err(JournalError::IllegalTransition {
                commit: forged.clone()
            })
        );
        assert_eq!(journal.observe(&subject(7)), Observation::Unavailable);
    }
    let live = attempt(
        &mut b,
        &request(7, 2, Operation::Renew(acquisition(2))),
        Eligibility::Eligible,
    );
    assert_eq!(live.receipt().outcome(), Outcome::Unavailable);
}

#[test]
fn the_lease_rules_refuse_stale_and_expired_transitions() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 7, 1);
    let base = fx.record(&tip);
    let renew = |attempt: u8, acq: &AcquisitionId, at: u64, expires: u64| {
        let mut record = base.clone();
        record["request"]["attempt"] = bytes(attempt);
        record["request"]["operation"] = serde_json::json!({
            "kind": "renew",
            "acquisition": serde_json::to_value(acq).expect("JSON"),
        });
        record["acquisition"] = serde_json::to_value(acq).expect("JSON");
        record["at"] = serde_json::json!(at);
        record["expires_at"] = serde_json::json!(expires);
        record.to_string()
    };
    let cases = [
        // Renewal under an acquisition that is not current.
        renew(3, &acquisition(9), START + 1, START + 1 + LEASE),
        // Renewal at or after the deadline.
        renew(3, &acquisition(1), START + LEASE, START + 2 * LEASE),
        // Renewal that does not extend the deadline.
        renew(3, &acquisition(1), START + 1, START + LEASE),
        // Time running backwards.
        renew(3, &acquisition(1), START - 1, START + 2 * LEASE),
        // A repeated attempt.
        renew(1, &acquisition(1), START + 1, START + 1 + LEASE),
    ];
    for (n, blob) in cases.iter().enumerate() {
        let forged = fx.craft(&[&tip], blob.as_bytes(), Some(&fx.trusted));
        fx.set_remote_ref(7, &forged);
        let mut fresh = fx.journal(&format!("fresh-{n}"));
        assert_eq!(
            fresh.verify(&subject(7)),
            Err(JournalError::IllegalTransition { commit: forged }),
            "case {n}"
        );
    }
}

// --- Acceptance: a timed-out push may still land; a replay converges or stays unresolved.

#[test]
fn a_push_whose_reply_is_lost_converges_without_a_second_claim() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let request = request(7, 1, Operation::Acquire);
    let live = attempt(&mut LostReply(&mut a), &request, Eligibility::Eligible);
    assert_eq!(live.receipt().outcome(), Outcome::Unconfirmed);
    assert_eq!(fx.remote_history(7).len(), 1, "the push landed");

    let settled = reconcile(&mut a, &live);
    assert_eq!(settled.receipt().outcome(), Outcome::Acquired);
    assert_eq!(
        settled.receipt().lease(),
        Some((&acquisition(1), START + LEASE))
    );

    // Replaying the same transition converges on the landed one.
    let submitted = Transition {
        request,
        predecessor: None,
    };
    fx.advance(5_000);
    let replayed = granted(a.mutate(&submitted));
    assert_eq!(replayed, Lease::new(acquisition(1), START + LEASE));
    let mut b = fx.journal("b");
    let elsewhere = granted(b.mutate(&submitted));
    assert_eq!(elsewhere, replayed);
    assert_eq!(fx.remote_history(7).len(), 1);
    let settled_elsewhere = reconcile(&mut b, &live);
    assert_eq!(settled_elsewhere.receipt().outcome(), Outcome::Acquired);
}

#[test]
fn a_timed_out_push_stays_unresolved_until_it_lands_once() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let request = request(7, 1, Operation::Acquire);
    let mut in_flight = InFlight(&mut a, None);
    let live = attempt(&mut in_flight, &request, Eligibility::Eligible);
    let intent = in_flight.1.expect("a signed intent");
    assert_eq!(live.receipt().outcome(), Outcome::Unconfirmed);
    assert_eq!(fx.remote_tip(7), None);

    // An absent attempt after a read is still ambiguous.
    let pending = reconcile(&mut a, &live);
    assert_eq!(pending.receipt().outcome(), Outcome::Unconfirmed);
    let mut b = fx.journal("b");
    let submitted = Transition {
        request,
        predecessor: None,
    };
    assert_eq!(b.reconcile(&submitted), None);

    // The coordinator restarts and replays the durable intent: the exact
    // commit lands, once.
    drop(a);
    let mut restarted = fx.journal("a");
    let lease = granted(restarted.mutate(&submitted));
    assert_eq!(lease, Lease::new(acquisition(1), START + LEASE));
    assert_eq!(fx.remote_tip(7), Some(intent.clone()));
    let again = granted(restarted.mutate(&submitted));
    assert_eq!(again, lease);
    assert_eq!(fx.remote_history(7), vec![intent]);
    let settled = reconcile(&mut b, &live);
    assert_eq!(settled.receipt().outcome(), Outcome::Acquired);
}

// --- flyingrobots/taskalisk#515: every fetch and push ends by its deadline.

#[test]
fn a_fetch_from_a_remote_that_never_answers_ends_by_its_deadline_as_unavailable() {
    let fx = fixture();
    let mut a = fx.journal("a");
    acquire(&fx, &mut a, 7, 1);
    // The first upload-pack call answers the ref listing; the fetch that
    // follows meets a remote that never answers.
    let silent = fx.silent_after("upload-pack", 1);
    let mut b = fx.journal_through("b", "uploadpack", &silent);

    let started = std::time::Instant::now();
    let observed = b.observe(&subject(7));
    let elapsed = started.elapsed();

    assert_eq!(observed, Observation::Unavailable);
    assert_eq!(
        std::fs::read_to_string(fx.dir.path().join("upload-pack.calls"))
            .expect("call count")
            .trim(),
        "2",
        "the listing answered and the fetch reached the silent remote"
    );
    assert!(
        elapsed >= std::time::Duration::from_millis(SHORT_DEADLINE),
        "the fetch ended at {elapsed:?}, before its deadline"
    );
    assert!(elapsed < BOUND, "the fetch took {elapsed:?}");
    fx.assert_silent_stopped("upload-pack");
}

#[test]
fn a_push_to_a_remote_that_never_answers_ends_by_its_deadline_as_unconfirmed() {
    let fx = fixture();
    let silent = fx.silent_after("receive-pack", 0);
    let mut b = fx.journal_through("b", "receivepack", &silent);
    let request = request(7, 1, Operation::Acquire);

    let started = std::time::Instant::now();
    let live = attempt(&mut b, &request, Eligibility::Eligible);
    let elapsed = started.elapsed();

    assert_eq!(live.receipt().outcome(), Outcome::Unconfirmed);
    assert!(
        elapsed >= std::time::Duration::from_millis(SHORT_DEADLINE),
        "the push ended at {elapsed:?}, before its deadline"
    );
    assert!(elapsed < BOUND, "the push took {elapsed:?}");
    fx.assert_silent_stopped("receive-pack");
    assert_eq!(fx.remote_tip(7), None);

    // The caller reconciles. The push never landed, so the attempt stays
    // unresolved until a replay of the same intent lands, once.
    let mut replay = fx.journal("b");
    assert_eq!(
        reconcile(&mut replay, &live).receipt().outcome(),
        Outcome::Unconfirmed
    );
    let submitted = Transition {
        request,
        predecessor: None,
    };
    let lease = granted(replay.mutate(&submitted));
    assert_eq!(lease, Lease::new(acquisition(1), START + LEASE));
    assert_eq!(fx.remote_history(7).len(), 1);
    assert_eq!(
        reconcile(&mut replay, &live).receipt().outcome(),
        Outcome::Acquired
    );
}

#[test]
fn a_delayed_push_excluded_by_a_successor_is_definitely_contended() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let mut b = fx.journal("b");
    let request_a = request(7, 1, Operation::Acquire);
    let live = attempt(
        &mut InFlight(&mut a, None),
        &request_a,
        Eligibility::Eligible,
    );
    assert_eq!(live.receipt().outcome(), Outcome::Unconfirmed);

    let winner = acquire(&fx, &mut b, 7, 2);
    let settled = reconcile(&mut a, &live);
    assert_eq!(settled.receipt().outcome(), Outcome::Contended);

    // The delayed write arrives and cannot land.
    let submitted = Transition {
        request: request_a,
        predecessor: None,
    };
    assert_eq!(
        a.mutate(&submitted).map(|reply| reply.outcome),
        Some(Mutation::Contended)
    );
    assert_eq!(fx.remote_history(7), vec![winner]);
    let verified = a.verify(&subject(7)).expect("verified");
    assert_eq!(
        verified.lease.map(|lease| lease.acquisition),
        Some(acquisition(2))
    );
}

// --- The lease lifecycle and the identity rules.

#[test]
fn renewal_and_release_append_signed_transitions() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let root = acquire(&fx, &mut a, 7, 1);

    fx.advance(15_000);
    let renewed = attempt(
        &mut a,
        &request(7, 2, Operation::Renew(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(renewed.receipt().outcome(), Outcome::Renewed);
    assert_eq!(
        renewed.receipt().lease(),
        Some((&acquisition(1), START + 15_000 + LEASE))
    );

    let stale = attempt(
        &mut a,
        &request(7, 3, Operation::Renew(acquisition(9))),
        Eligibility::Eligible,
    );
    assert_eq!(stale.receipt().outcome(), Outcome::Superseded);

    fx.advance(1_000);
    let released = attempt(
        &mut a,
        &request(7, 4, Operation::Release(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(released.receipt().outcome(), Outcome::Released);
    let Observation::Available { lease, .. } = a.observe(&subject(7)) else {
        panic!("available");
    };
    assert_eq!(lease, None);

    let history = fx.remote_history(7);
    assert_eq!(history.len(), 3);
    assert_eq!(history[2], root);
    for commit in &history {
        let parents = git_ok(
            &fx.remote,
            &["rev-list", "--parents", "-n", "1", commit],
            None,
        );
        assert!(parents.split(' ').count() <= 2, "one parent at most");
        let verify = git(
            &fx.remote,
            &[
                "-c",
                "gpg.format=ssh",
                "-c",
                &format!("gpg.ssh.allowedSignersFile={}", fx.allowed.display()),
                "verify-commit",
                commit,
            ],
            None,
        );
        assert!(verify.status.success(), "a trusted signature on {commit}");
    }
}

#[test]
fn an_expired_lease_is_not_renewed() {
    let fx = fixture();
    let mut a = fx.journal("a");
    acquire(&fx, &mut a, 7, 1);
    fx.advance(LEASE);
    let late = attempt(
        &mut a,
        &request(7, 2, Operation::Renew(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(late.receipt().outcome(), Outcome::Expired);
    let later = attempt(
        &mut a,
        &request(7, 3, Operation::Acquire),
        Eligibility::Eligible,
    );
    assert_eq!(later.receipt().outcome(), Outcome::Expired);
    assert_eq!(fx.remote_history(7).len(), 1);
}

#[test]
fn the_record_names_the_provider_stable_id_full_key_and_display_address() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 4242, 1);
    let record = fx.record(&tip);
    assert_eq!(record["format"], "taskalisk.claim-journal/1");
    assert_eq!(record["task_key"], "github.com:4242");
    assert_eq!(
        record["request"]["subject"]["task"],
        serde_json::json!({"kind": "github_com", "id": 4242, "issue": "example/taskalisk#12"})
    );
    assert_eq!(
        record["request"]["operation"],
        serde_json::json!({"kind": "acquire"})
    );
    assert_eq!(
        record["acquisition"],
        serde_json::to_value(acquisition(1)).expect("JSON")
    );
    assert_eq!(record["at"], START);
    assert_eq!(record["expires_at"], START + LEASE);
    assert_eq!(
        GitJournal::claim_ref(&subject(4242)).as_deref(),
        Some("refs/heads/task-claims/github.com/4242")
    );
}

#[test]
fn a_same_host_or_foreign_store_subject_is_refused() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let local = Subject::local(
        SCOPE,
        STORE,
        IssueRef::parse("example/taskalisk#12").expect("issue"),
    );
    let other_store = Subject::github_com(
        SCOPE,
        StoreId::from_bytes([3; 16]),
        NonZeroU64::new(7).expect("ID"),
        IssueRef::parse("example/taskalisk#12").expect("issue"),
    );
    for subject in [local, other_store] {
        assert_eq!(
            GitJournal::claim_ref(&subject).is_some(),
            subject.github_com_id().is_some()
        );
        assert_eq!(a.observe(&subject), Observation::Foreign);
        assert_eq!(a.verify(&subject), Err(JournalError::Foreign));
        let request = Request::new(
            subject,
            OperationId::from_bytes([1; 16]),
            AttemptId::from_bytes([1; 16]),
            Operation::Acquire,
        );
        let live = attempt(&mut a, &request, Eligibility::Eligible);
        assert_eq!(live.receipt().outcome(), Outcome::Ineligible);
    }
    assert!(
        std::fs::read_dir(fx.remote.join("refs/heads"))
            .expect("refs")
            .next()
            .is_none()
    );
}

#[test]
fn a_moved_issue_is_refused_until_its_alias_is_reconciled() {
    let fx = fixture();
    let mut a = fx.journal("a");
    acquire(&fx, &mut a, 7, 1);
    let moved = Subject::github_com(
        SCOPE,
        STORE,
        NonZeroU64::new(7).expect("ID"),
        IssueRef::parse("example/elsewhere#3").expect("issue"),
    );
    let request = Request::new(
        moved,
        OperationId::from_bytes([1; 16]),
        AttemptId::from_bytes([2; 16]),
        Operation::Renew(acquisition(1)),
    );
    let live = attempt(&mut a, &request, Eligibility::Eligible);
    assert_eq!(live.receipt().outcome(), Outcome::Ineligible);
    assert_eq!(fx.remote_history(7).len(), 1);
}

#[test]
fn opening_refuses_relative_paths_and_option_like_remotes() {
    let fx = fixture();
    let clock = || -> taskalisk::claim_journal::Clock { Box::new(|| Some(START)) };
    let mut relative = fx.config("a");
    relative.repository = PathBuf::from("a.git");
    assert!(matches!(
        GitJournal::open(relative, clock()),
        Err(JournalError::Unavailable(_))
    ));
    let mut option = fx.config("a");
    option.remote = "--upload-pack=touch".to_owned();
    assert!(matches!(
        GitJournal::open(option, clock()),
        Err(JournalError::Unavailable(_))
    ));
    let mut missing = fx.config("a");
    missing.repository = fx.dir.path().join("absent.git");
    assert!(matches!(
        GitJournal::open(missing, clock()),
        Err(JournalError::Unavailable(_))
    ));
}

/// Sixteen copies of `byte`, as an attempt ID is written in a record.
fn bytes(byte: u8) -> serde_json::Value {
    serde_json::to_value([byte; 16]).expect("JSON")
}

#[test]
fn a_claim_watch_confirms_a_journal_acquisition_until_it_is_released() {
    use taskalisk::claim_watch::{Acquisition, AuthorityAcquisition, Ownership};

    let fx = fixture();
    let mut a = fx.journal("a");
    let mut b = fx.journal("b");
    acquire(&fx, &mut a, 7, 1);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut watch = AuthorityAcquisition::new(&mut b, subject(7), acquisition(1));
    assert_eq!(watch.confirm(deadline), Ownership::Current);
    let mut other = AuthorityAcquisition::new(&mut b, subject(7), acquisition(2));
    assert_eq!(other.confirm(deadline), Ownership::Lost);

    let released = attempt(
        &mut a,
        &request(7, 3, Operation::Release(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(released.receipt().outcome(), Outcome::Released);
    let mut watch = AuthorityAcquisition::new(&mut b, subject(7), acquisition(1));
    assert_eq!(watch.confirm(deadline), Ownership::Lost);
}

// --- Operator recovery of an expired lease (flyingrobots/taskalisk#199).

#[test]
fn an_expired_lease_is_recovered_only_after_its_deadline() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 7, 1);

    let early = attempt(
        &mut a,
        &request(7, 2, Operation::Recover(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(early.receipt().outcome(), Outcome::Held);
    // The journal refuses an early recovery even when it is submitted
    // directly, and writes nothing.
    let direct = transition(&mut a, request(7, 3, Operation::Recover(acquisition(1))));
    assert_eq!(
        a.mutate(&direct).map(|reply| reply.outcome),
        Some(Mutation::Contended)
    );
    let other = transition(&mut a, request(7, 4, Operation::Recover(acquisition(9))));
    assert_eq!(
        a.mutate(&other).map(|reply| reply.outcome),
        Some(Mutation::Superseded)
    );
    assert_eq!(fx.remote_history(7).len(), 1);

    fx.advance(LEASE);
    let recovered = attempt(
        &mut a,
        &request(7, 5, Operation::Recover(acquisition(1))),
        Eligibility::Eligible,
    );
    assert_eq!(recovered.receipt().outcome(), Outcome::Released);
    let history = fx.remote_history(7);
    assert_eq!(history.len(), 2);
    assert_eq!(history[1], tip);
    let record = fx.record(&history[0]);
    assert_eq!(record["request"]["operation"]["kind"], "recover");
    assert!(record["expires_at"].is_null());

    // An independent clone verifies the recovery and acquires the task.
    let mut b = fx.journal("b");
    let next = attempt(
        &mut b,
        &request(7, 6, Operation::Acquire),
        Eligibility::Eligible,
    );
    assert_eq!(next.receipt().outcome(), Outcome::Acquired);
}

#[test]
fn a_recovery_recorded_before_the_deadline_is_an_illegal_transition() {
    let fx = fixture();
    let mut a = fx.journal("a");
    let tip = acquire(&fx, &mut a, 7, 1);
    let mut early = fx.record(&tip);
    early["request"]["attempt"] = bytes(2);
    early["request"]["operation"] = serde_json::json!({
        "kind": "recover",
        "acquisition": serde_json::to_value(acquisition(1)).expect("JSON"),
    });
    early["at"] = serde_json::json!(START + LEASE - 1);
    early["expires_at"] = serde_json::Value::Null;
    let forged = fx.craft(&[&tip], early.to_string().as_bytes(), Some(&fx.trusted));
    fx.set_remote_ref(7, &forged);
    let mut fresh = fx.journal("fresh");
    assert_eq!(
        fresh.verify(&subject(7)),
        Err(JournalError::IllegalTransition { commit: forged })
    );
}
