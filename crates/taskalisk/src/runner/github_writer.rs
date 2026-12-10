//! Host-side draft publication with an exact GitHub App repository scope.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io;
use std::num::{NonZeroU32, NonZeroU64};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde::Deserialize;
use serde_json::{Value, json};

use super::ScopedGitHubIssueReader;
use super::github_issuer::{
    Clock, SystemClock, request_attempt_by_until, request_by, request_by_until,
    revoke_installation_token,
};
use super::unix_broker::{invalid, refused};

const RULES_PAGE_SIZE: usize = 100;
const RULES_READ_TIMEOUT: Duration = Duration::from_secs(30);

/// Holds a host-only installation token with agent write permissions.
pub struct GitHubWriteCredential {
    curl: PathBuf,
    token: String,
    repositories: BTreeMap<Repo, NonZeroU64>,
    expires_at: Instant,
    app: NonZeroU64,
    clock: Arc<dyn Clock>,
}

pub(super) enum ProgressWriteFailure {
    Refused(io::Error),
    Unconfirmed(io::Error),
}

impl From<io::Error> for ProgressWriteFailure {
    fn from(error: io::Error) -> Self {
        Self::Refused(error)
    }
}

/// Publishes same-repository draft pull requests through the verified installation.
pub struct ScopedGitHubDraftWriter<'a> {
    credential: &'a GitHubWriteCredential,
    policy_token: &'a str,
}

#[derive(Deserialize)]
struct GitHubDraft {
    number: NonZeroU32,
    draft: bool,
    state: Option<String>,
    head: GitHubBranch,
    base: GitHubBranch,
}

#[derive(Deserialize)]
struct GitHubBranch {
    #[serde(rename = "ref")]
    name: String,
    sha: Option<String>,
    repo: GitHubRepository,
}

#[derive(Deserialize)]
struct GitHubProgressComment {
    #[serde(rename = "id")]
    _id: NonZeroU64,
    body: String,
}

#[derive(Deserialize)]
struct GitHubRepository {
    id: NonZeroU64,
    full_name: String,
}

#[derive(Deserialize)]
struct BranchRule {
    #[serde(rename = "type")]
    kind: String,
    ruleset_id: Option<NonZeroU64>,
    #[serde(default)]
    parameters: Value,
}

#[derive(Deserialize)]
struct Ruleset {
    id: NonZeroU64,
    target: String,
    enforcement: String,
    bypass_actors: Option<Vec<BypassActor>>,
    rules: Vec<BranchRule>,
}

#[derive(Deserialize)]
struct BypassActor {
    actor_type: String,
    actor_id: Option<NonZeroU64>,
}

impl BypassActor {
    fn excludes_app(&self, app: NonZeroU64) -> bool {
        match self.actor_type.as_str() {
            "Integration" => self.actor_id.is_some_and(|id| id != app),
            "Team" | "RepositoryRole" | "OrganizationAdmin" | "EnterpriseOwner" | "DeployKey"
            | "User" => true,
            _ => false,
        }
    }
}

impl GitHubWriteCredential {
    pub(super) fn new(
        curl: PathBuf,
        token: String,
        repositories: BTreeMap<Repo, NonZeroU64>,
        expires_at: Instant,
        app: NonZeroU64,
    ) -> Self {
        Self {
            curl,
            token,
            repositories,
            expires_at,
            app,
            clock: Arc::new(SystemClock),
        }
    }

    /// Replace the clock that decides expiry; tests use a hand-advanced clock.
    #[cfg(test)]
    fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Verify repository identities and active main rules before opening a draft writer.
    /// The host policy credential only reads rulesets and must be authorized to see their
    /// bypass actors. It is held by the host and is never used for agent writes.
    /// # Errors
    /// Refuses expired credentials, a mismatched inventory, or insufficient branch rules.
    pub fn writer<'a>(
        &'a self,
        gh: &Path,
        policy_token: &'a str,
    ) -> io::Result<ScopedGitHubDraftWriter<'a>> {
        self.writer_before(gh, policy_token, self.expires_at, &|| false)
    }

    pub(super) fn writer_before<'a>(
        &'a self,
        gh: &Path,
        policy_token: &'a str,
        deadline: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<ScopedGitHubDraftWriter<'a>> {
        let deadline = deadline.min(self.expires_at);
        if policy_token == self.token
            || policy_token.is_empty()
            || !policy_token
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
        {
            return Err(refused(
                "writer requires a separate host ruleset credential",
            ));
        }
        ScopedGitHubIssueReader::new_for_verified_ids(
            gh,
            &self.token,
            &self.repositories,
            deadline,
            cancelled,
        )?;
        for repository in self.repositories.keys() {
            self.verify_main(repository, policy_token, deadline, cancelled)?;
        }
        Ok(ScopedGitHubDraftWriter {
            credential: self,
            policy_token,
        })
    }

    pub(super) fn revoke_legacy(&self) -> io::Result<()> {
        revoke_installation_token(&self.curl, &self.token)
    }

    pub(super) fn legacy_environment(&self) -> (&str, Instant) {
        (&self.token, self.expires_at)
    }

    pub(super) fn remaining_validity(&self) -> Duration {
        self.expires_at.saturating_duration_since(self.clock.now())
    }

    fn verify_main(
        &self,
        repository: &Repo,
        policy_token: &str,
        deadline: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        if self.expires_at <= self.clock.now() {
            return Err(refused("GitHub installation credential expired"));
        }
        let deadline = deadline
            .min(self.expires_at)
            .min(self.clock.now() + RULES_READ_TIMEOUT);
        let mut details = BTreeMap::new();
        let (mut pull_request, mut signed_commits, mut owner_review) = (false, false, false);
        for page in 1.. {
            let rules: Vec<BranchRule> = request_by_until(
                &*self.clock,
                &self.curl,
                &format!(
                    "repos/{repository}/rules/branches/main?per_page={RULES_PAGE_SIZE}&page={page}"
                ),
                &self.token,
                None,
                deadline,
                cancelled,
            )?
            .json(200)?;
            if rules.len() > RULES_PAGE_SIZE {
                return Err(invalid("GitHub returned an oversized rules page"));
            }
            for rule in &rules {
                if !matches!(rule.kind.as_str(), "pull_request" | "required_signatures") {
                    continue;
                }
                let id = rule
                    .ruleset_id
                    .ok_or_else(|| refused("main rule has no ruleset identity"))?;
                if let std::collections::btree_map::Entry::Vacant(entry) = details.entry(id) {
                    let ruleset: Ruleset = request_by_until(
                        &*self.clock,
                        &self.curl,
                        &format!("repos/{repository}/rulesets/{id}?includes_parents=true"),
                        policy_token,
                        None,
                        deadline,
                        cancelled,
                    )?
                    .json(200)?;
                    if ruleset.id != id
                        || ruleset.target != "branch"
                        || ruleset.enforcement != "active"
                    {
                        return Err(refused(
                            "main ruleset identity or enforcement could not be verified",
                        ));
                    }
                    let actors = ruleset
                        .bypass_actors
                        .ok_or_else(|| refused("main ruleset bypass actors are unavailable"))?;
                    let applies = actors.iter().all(|actor| actor.excludes_app(self.app));
                    entry.insert(applies.then_some(ruleset.rules));
                }
                let Some(detail) = details
                    .get(&id)
                    .and_then(Option::as_ref)
                    .and_then(|rules| rules.iter().find(|detail| detail.kind == rule.kind))
                else {
                    continue;
                };
                match rule.kind.as_str() {
                    "pull_request" => {
                        pull_request = true;
                        owner_review |= rule.parameters["require_code_owner_review"] == true
                            && detail.parameters["require_code_owner_review"] == true;
                    }
                    "required_signatures" => signed_commits = true,
                    _ => (),
                }
            }
            if rules.len() < RULES_PAGE_SIZE || (signed_commits && owner_review) {
                break;
            }
        }
        if !pull_request || !signed_commits {
            return Err(refused(
                "main must require pull requests and signed commits for the GitHub App",
            ));
        }
        if !owner_review && self.has_codeowners(repository, deadline, cancelled)? {
            return Err(refused("main must require review from its code owners"));
        }
        if self.clock.now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "GitHub rules verification timed out",
            ));
        }
        Ok(())
    }

    fn has_codeowners(
        &self,
        repository: &Repo,
        deadline: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<bool> {
        for path in [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"] {
            let response = request_by_until(
                &*self.clock,
                &self.curl,
                &format!("repos/{repository}/contents/{path}?ref=main"),
                &self.token,
                None,
                deadline,
                cancelled,
            )?;
            if response.status == 404 {
                continue;
            }
            let item: Value = response.json(200)?;
            if item["type"]
                .as_str()
                .is_some_and(|kind| matches!(kind, "file" | "symlink"))
            {
                return Ok(true);
            }
            if !item.is_array() {
                return Err(invalid("GitHub did not confirm the CODEOWNERS lookup"));
            }
        }
        Ok(false)
    }
}

impl ScopedGitHubDraftWriter<'_> {
    /// Publish the verified head SHA to a draft approved by the task lifecycle.
    /// Makes one POST only after GitHub confirms the exact repository IDs,
    /// branches, draft state, and current commit.
    ///
    /// # Errors
    /// Refuses an out-of-scope target or a stale draft. A failed POST or
    /// uncertain response must be reconciled before another attempt.
    pub fn post_progress(
        &self,
        issue: &IssueRef,
        number: NonZeroU32,
        branch: &str,
        commit: &str,
    ) -> io::Result<()> {
        self.post_progress_before(
            issue,
            number,
            branch,
            commit,
            self.credential.expires_at,
            &|| false,
        )
        .map_err(|error| match error {
            ProgressWriteFailure::Refused(error) | ProgressWriteFailure::Unconfirmed(error) => {
                error
            }
        })
    }

    pub(super) fn post_progress_before(
        &self,
        issue: &IssueRef,
        number: NonZeroU32,
        branch: &str,
        commit: &str,
        deadline: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), ProgressWriteFailure> {
        let deadline = deadline.min(self.credential.expires_at);
        let repository = Repo::of(issue);
        if !self.credential.repositories.contains_key(&repository) {
            return Err(refused("progress task is outside the verified installation scope").into());
        }
        if !valid_head(branch) || !valid_commit(commit) {
            return Err(invalid("progress requires a task branch and a full commit SHA").into());
        }
        self.credential
            .verify_main(&repository, self.policy_token, deadline, cancelled)?;
        if self.approved_draft_head_before(issue, number, branch, deadline, cancelled)? != commit {
            return Err(refused("GitHub no longer reports the approved task head").into());
        }
        // A POST that never launched sent nothing, so GitHub holds no
        // comment and the write is refused. Once it launched, a lost or
        // unexpected result may hide a comment and stays unconfirmed.
        let comment: GitHubProgressComment = request_attempt_by_until(
            &*self.credential.clock,
            &self.credential.curl,
            &format!("repos/{repository}/issues/{number}/comments"),
            &self.credential.token,
            Some(&json!({"body": commit})),
            deadline,
            cancelled,
        )
        .map_err(|failure| {
            if failure.started {
                ProgressWriteFailure::Unconfirmed(failure.error)
            } else {
                ProgressWriteFailure::Refused(failure.error)
            }
        })?
        .json(201)
        .map_err(ProgressWriteFailure::Unconfirmed)?;
        if comment.body != commit {
            return Err(ProgressWriteFailure::Unconfirmed(invalid(
                "GitHub did not confirm the progress comment",
            )));
        }
        Ok(())
    }

    pub(super) fn approved_draft_head_before(
        &self,
        issue: &IssueRef,
        number: NonZeroU32,
        branch: &str,
        deadline: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<String> {
        let repository = Repo::of(issue);
        let id = self
            .credential
            .repositories
            .get(&repository)
            .ok_or_else(|| refused("progress task is outside the verified installation scope"))?;
        if !valid_head(branch) {
            return Err(invalid("progress requires an approved task branch"));
        }
        let draft: GitHubDraft = request_by_until(
            &*self.credential.clock,
            &self.credential.curl,
            &format!("repos/{repository}/pulls/{number}"),
            &self.credential.token,
            None,
            deadline.min(self.credential.expires_at),
            cancelled,
        )?
        .json(200)?;
        if draft.number != number
            || !draft.draft
            || draft.state.as_deref() != Some("open")
            || !draft.head.matches(branch, &repository, *id)
            || !draft.base.matches("main", &repository, *id)
        {
            return Err(refused("GitHub no longer reports the approved task draft"));
        }
        draft
            .head
            .sha
            .filter(|sha| valid_commit(sha))
            .ok_or_else(|| invalid("GitHub task draft has no valid head SHA"))
    }

    /// Create a same-repository draft targeting main from an approved task branch.
    ///
    /// The lifecycle supplies the approved task and its branch. This method
    /// makes one POST. The resulting number is returned only after the
    /// response confirms the repository IDs, draft state, and branch pair.
    /// # Errors
    /// Refuses an out-of-scope task, an invalid branch, and a credential
    /// that is expired. A POST or response failure leaves the outcome
    /// unconfirmed and must be reconciled before another attempt.
    pub fn create_draft(
        &self,
        issue: &IssueRef,
        head: &str,
        title: &str,
        body: &str,
    ) -> io::Result<u32> {
        let repository = Repo::of(issue);
        let id = self
            .credential
            .repositories
            .get(&repository)
            .ok_or_else(|| refused("draft task is outside the verified installation scope"))?;
        if !valid_head(head) || title.trim().is_empty() {
            return Err(refused(
                "draft requires a same-repository task branch and a title",
            ));
        }
        self.credential.verify_main(
            &repository,
            self.policy_token,
            self.credential.expires_at,
            &|| false,
        )?;
        let response: GitHubDraft = request_by(
            &*self.credential.clock,
            &self.credential.curl,
            &format!("repos/{repository}/pulls"),
            &self.credential.token,
            Some(&json!({ "base":"main", "head":head, "draft":true, "title":title, "body":body })),
            self.credential.expires_at,
        )?
        .json(201)?;
        if !response.draft
            || !response.head.matches(head, &repository, *id)
            || !response.base.matches("main", &repository, *id)
        {
            return Err(invalid(
                "GitHub did not confirm the requested draft identity",
            ));
        }
        Ok(response.number.get())
    }
}

impl GitHubBranch {
    fn matches(&self, branch: &str, repository: &Repo, id: NonZeroU64) -> bool {
        self.name == branch
            && self.repo.id == id
            && Repo::parse(&self.repo.full_name).as_ref() == Some(repository)
    }
}

pub(super) fn valid_head(head: &str) -> bool {
    head != "main"
        && !head.is_empty()
        && !head.starts_with('-')
        && !head.contains("..")
        && head.split('/').all(|segment| {
            !segment.is_empty()
                && !segment.starts_with('.')
                && !segment.ends_with('.')
                && Path::new(segment).extension() != Some(OsStr::new("lock"))
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        })
}

pub fn valid_commit(commit: &str) -> bool {
    commit.len() == 40
        && commit
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc;
    use std::thread;

    use super::*;

    /// One overall limit on a whole `drive` call: the POST starting, the
    /// writer returning, and every wait in between share a single deadline of
    /// this length, so the worst case is one `SAFETY_STOP`, not one per wait.
    /// It exists only to fail loudly, naming the event that never arrived, so a
    /// deadlock cannot hang CI. It decides nothing on a slow machine: no
    /// assertion, retry or margin depends on it, and a passing run never gets
    /// near it. Threads and fixture processes left behind by a failure are
    /// abandoned, never joined.
    const SAFETY_STOP: Duration = Duration::from_secs(300);

    /// A clock that moves only when the test advances it.
    struct FakeClock {
        base: Instant,
        advanced_nanos: AtomicU64,
    }

    impl FakeClock {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                base: Instant::now(),
                advanced_nanos: AtomicU64::new(0),
            })
        }

        fn advance(&self, by: Duration) {
            let nanos = u64::try_from(by.as_nanos()).expect("fixture advance");
            self.advanced_nanos.fetch_add(nanos, Ordering::SeqCst);
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            self.base + Duration::from_nanos(self.advanced_nanos.load(Ordering::SeqCst))
        }

        /// Longer than `SAFETY_STOP`, so the real request cap never decides
        /// the outcome: only the fake clock's expiry can end the POST.
        fn request_limit(&self, _remaining: Duration) -> Duration {
            SAFETY_STOP * 2
        }
    }

    enum Event {
        Started,
        Returned(io::Result<()>),
    }

    enum Driven {
        /// The writer returned; `started` says whether the POST had started.
        Returned {
            result: io::Result<()>,
            started: bool,
        },
        /// `SAFETY_STOP` passed without this event.
        Stopped(&'static str),
    }

    /// Runs the writer against `script` as its HTTP client. Once the POST has
    /// announced itself the fake clock jumps past expiry; then the call waits
    /// for the writer to return. A writer that returns first is reported at
    /// once with its real result. The writer runs on a detached thread that
    /// owns everything it uses, so a hang cannot block this call.
    fn drive(progress: bool, script: &str) -> (Driven, tempfile::TempDir) {
        const COMMIT: &str = "abcdef0123456789abcdef0123456789abcdef01";
        const LIFETIME: Duration = Duration::from_secs(3600);
        let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("fixture issue");
        let number = NonZeroU32::new(161).expect("fixture draft");
        let id = NonZeroU64::new(89).expect("fixture repository");
        let app = NonZeroU64::new(123).expect("fixture app");
        let fixture = tempfile::tempdir().expect("fixture directory");
        let root = fixture.path().to_path_buf();
        for name in ["started", "release"] {
            let status = Command::new("/usr/bin/mkfifo")
                .arg(root.join(name))
                .status()
                .expect("run mkfifo");
            assert!(status.success(), "mkfifo {name}");
        }
        let curl = root.join("fixture-curl");
        fs::write(&curl, script).expect("write HTTP fixture");
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o700))
            .expect("make fixture executable");
        let clock = FakeClock::new();
        let credential = GitHubWriteCredential::new(
            curl,
            "ghs_fixture".into(),
            BTreeMap::from([(Repo::of(&issue), id)]),
            clock.now() + LIFETIME,
            app,
        )
        .with_clock(clock.clone());
        let (events, inbox) = mpsc::channel();
        // Blocks on the FIFO until the POST opens it, or forever.
        let started_events = events.clone();
        let started_fifo = root.join("started");
        thread::spawn(move || {
            let _ = fs::read(started_fifo);
            let _ = started_events.send(Event::Started);
        });
        thread::spawn(move || {
            let writer = ScopedGitHubDraftWriter {
                credential: &credential,
                policy_token: "fixture_policy",
            };
            let result = if progress {
                writer.post_progress(&issue, number, "task/13-runner", COMMIT)
            } else {
                writer
                    .create_draft(
                        &issue,
                        "task/13-runner",
                        "Runner",
                        "Closes flyingrobots/taskalisk#13",
                    )
                    .map(|_| ())
            };
            let _ = events.send(Event::Returned(result));
        });
        let stop = Instant::now() + SAFETY_STOP;
        let mut started = false;
        let driven = loop {
            let wait = stop.saturating_duration_since(Instant::now());
            match inbox.recv_timeout(wait) {
                Ok(Event::Started) => {
                    started = true;
                    clock.advance(LIFETIME + Duration::from_secs(1));
                }
                Ok(Event::Returned(result)) => break Driven::Returned { result, started },
                Err(_) if started => {
                    break Driven::Stopped(
                        "the writer never returned after the credential expired",
                    );
                }
                Err(_) => break Driven::Stopped("the POST never started"),
            }
        };
        if matches!(driven, Driven::Stopped(_)) {
            release_fixture(&root);
        }
        (driven, fixture)
    }

    /// Lets a fixture stuck on the `release` FIFO finish. The open is
    /// non-blocking, so with no reader it fails at once instead of hanging.
    fn release_fixture(root: &Path) {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;

        let opened = fs::OpenOptions::new()
            .write(true)
            .custom_flags(rustix::fs::OFlags::NONBLOCK.bits().cast_signed())
            .open(root.join("release"));
        if let Ok(mut release) = opened {
            let _ = release.write_all(b"go\n");
        }
    }

    /// The POST is held on a FIFO the test never releases, so only the expiry
    /// interrupt can end it. Real time remains in one place: the writer polls
    /// its cancel check every 10 ms, so the interrupt lands a few milliseconds
    /// of real time after the clock advances. No assertion depends on it.
    #[test]
    fn writer_posts_are_interrupted_at_credential_expiry() {
        for progress in [false, true] {
            let (driven, fixture) = drive(progress, FIXTURE_CURL);
            let (result, started) = match driven {
                Driven::Returned { result, started } => (result, started),
                Driven::Stopped(event) => panic!("event never arrived: {event}"),
            };
            assert!(started, "the writer returned before the POST: {result:?}");
            assert!(
                matches!(result, Err(ref error) if error.kind() == io::ErrorKind::TimedOut),
                "{result:?}"
            );
            assert_eq!(
                fs::read_to_string(fixture.path().join("writes")).expect("POST started"),
                "attempt\n"
            );
            assert!(!fixture.path().join("finished").exists());
        }
    }

    /// A writer that fails before the POST is reported at once with its real
    /// error, not after `SAFETY_STOP` as a POST that never started.
    #[test]
    fn a_writer_failure_before_the_post_is_reported_with_its_cause() {
        for progress in [false, true] {
            let (driven, fixture) = drive(progress, "#!/bin/sh\n/bin/cat > /dev/null\nexit 76\n");
            let Driven::Returned { result, started } = driven else {
                panic!("the writer did not return after failing before the POST");
            };
            assert!(!started);
            assert!(
                matches!(result, Err(ref error) if error.kind() == io::ErrorKind::Other),
                "{result:?}"
            );
            assert!(!fixture.path().join("writes").exists());
        }
    }

    /// What one progress write left behind: the writer's classification and
    /// the fixture's call log, one `attempt` line per POST the client sent.
    #[derive(Debug)]
    enum Progressed {
        Written,
        Refused,
        Unconfirmed,
    }

    /// Runs one progress write against `post`, the shell branch that answers
    /// the comment POST, and returns its classification with the call log.
    /// `on_head` runs in the shell after the approved draft head is read,
    /// the last request before the POST.
    fn progress_write(on_head: &str, post: &str) -> (Progressed, String) {
        progress_write_by(on_head, post, |_| Arc::new(SystemClock))
    }

    /// [`progress_write`] with the credential on the clock `clock_for` builds
    /// from the fixture directory.
    fn progress_write_by(
        on_head: &str,
        post: &str,
        clock_for: impl FnOnce(&Path) -> Arc<dyn Clock>,
    ) -> (Progressed, String) {
        const COMMIT: &str = "abcdef0123456789abcdef0123456789abcdef01";
        let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("fixture issue");
        let fixture = tempfile::tempdir().expect("fixture directory");
        let curl = fixture.path().join("fixture-curl");
        let script = PROGRESS_CURL
            .replace("ON_HEAD", on_head)
            .replace("ON_POST", post);
        fs::write(&curl, script).expect("write HTTP fixture");
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o700))
            .expect("make fixture executable");
        let clock = clock_for(fixture.path());
        let credential = GitHubWriteCredential::new(
            curl,
            "ghs_fixture".into(),
            BTreeMap::from([(
                Repo::of(&issue),
                NonZeroU64::new(89).expect("fixture repository"),
            )]),
            clock.now() + PROGRESS_LIFETIME,
            NonZeroU64::new(123).expect("fixture app"),
        )
        .with_clock(clock);
        let writer = ScopedGitHubDraftWriter {
            credential: &credential,
            policy_token: "fixture_policy",
        };
        let result = writer.post_progress_before(
            &issue,
            NonZeroU32::new(161).expect("fixture draft"),
            "task/13-runner",
            COMMIT,
            credential.expires_at,
            &|| false,
        );
        let progressed = match result {
            Ok(()) => Progressed::Written,
            Err(ProgressWriteFailure::Refused(_)) => Progressed::Refused,
            Err(ProgressWriteFailure::Unconfirmed(_)) => Progressed::Unconfirmed,
        };
        let log = fs::read_to_string(fixture.path().join("writes")).unwrap_or_default();
        (progressed, log)
    }

    /// The HTTP client cannot launch for the POST, so no request was sent and
    /// GitHub holds no comment: the write is refused, never unconfirmed, and
    /// the call log records zero attempts.
    #[test]
    fn a_progress_write_that_never_sends_is_refused() {
        let (progressed, log) = progress_write(r#"/bin/chmod 000 "$0""#, "");
        assert!(matches!(progressed, Progressed::Refused), "{progressed:?}");
        assert_eq!(log, "", "the POST was attempted");
    }

    /// The POST reached the client and its result was lost, so GitHub may
    /// hold the comment: the write is unconfirmed and the call log records
    /// exactly one attempt.
    #[test]
    fn a_progress_write_whose_result_is_lost_is_unconfirmed() {
        for post in ["exit 76", r#"printf '%s\n502' '{"message":"late"}'"#] {
            let (progressed, log) = progress_write(":", post);
            assert!(
                matches!(progressed, Progressed::Unconfirmed),
                "{progressed:?} after {post}"
            );
            assert_eq!(log, "attempt\n", "after {post}");
        }
    }

    /// The witness can tell success apart: a confirmed comment is written
    /// once.
    #[test]
    fn a_confirmed_progress_write_succeeds_after_one_attempt() {
        let (progressed, log) = progress_write(
            ":",
            r#"printf '%s\n201' '{"id":5,"body":"abcdef0123456789abcdef0123456789abcdef01"}'"#,
        );
        assert!(matches!(progressed, Progressed::Written), "{progressed:?}");
        assert_eq!(log, "attempt\n");
    }

    /// The credential lifetime [`progress_write_by`] grants.
    const PROGRESS_LIFETIME: Duration = Duration::from_secs(3600);

    /// A clock that stands still until `marker` exists, then reads past
    /// [`PROGRESS_LIFETIME`]. The fixture creates the marker from inside a
    /// request, so expiry lands at a chosen point with no real-time race.
    struct ExpiresOnMarker {
        base: Instant,
        marker: PathBuf,
    }

    impl Clock for ExpiresOnMarker {
        fn now(&self) -> Instant {
            if self.marker.exists() {
                self.base + PROGRESS_LIFETIME + Duration::from_secs(1)
            } else {
                self.base
            }
        }

        fn request_limit(&self, _remaining: Duration) -> Duration {
            SAFETY_STOP
        }
    }

    /// The POST is sent and confirmed, but the deadline passes before the
    /// writer reads the reply. GitHub may hold the comment, so the write is
    /// unconfirmed, never refused: a refusal would let the broker drop the
    /// reconciliation hold on a comment that exists.
    #[test]
    fn a_progress_write_sent_before_its_deadline_passes_is_unconfirmed() {
        let (progressed, log) = progress_write_by(
            ":",
            r#"printf '%s\n201' '{"id":5,"body":"abcdef0123456789abcdef0123456789abcdef01"}'"#,
            |root| {
                Arc::new(ExpiresOnMarker {
                    base: Instant::now(),
                    marker: root.join("writes"),
                })
            },
        );
        assert!(
            matches!(progressed, Progressed::Unconfirmed),
            "{progressed:?}"
        );
        assert_eq!(log, "attempt\n");
    }

    /// A request whose deadline has already passed never launches the HTTP
    /// client, so it reports `started: false` and sends nothing.
    #[test]
    fn a_request_past_its_deadline_never_starts() {
        let fixture = tempfile::tempdir().expect("fixture directory");
        let curl = fixture.path().join("fixture-curl");
        fs::write(
            &curl,
            "#!/bin/sh\nprintf 'attempt\\n' >> \"${0%/*}/writes\"\nprintf '{}\\n201'\n",
        )
        .expect("write HTTP fixture");
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o700))
            .expect("make fixture executable");
        let clock = FakeClock::new();
        let deadline = clock.now();
        let Err(failure) = request_attempt_by_until(
            &*clock,
            &curl,
            "repos/flyingrobots/taskalisk/issues/161/comments",
            "ghs_fixture",
            Some(&json!({"body": "late"})),
            deadline,
            &|| false,
        ) else {
            panic!("a request past its deadline succeeded");
        };
        assert!(!failure.started, "{:?}", failure.error);
        assert_eq!(failure.error.kind(), io::ErrorKind::TimedOut);
        assert!(!fixture.path().join("writes").exists(), "the POST was sent");
    }

    /// Answers the verification reads and the draft head read, then logs
    /// each comment POST before `ON_POST` answers it.
    const PROGRESS_CURL: &str = r#"#!/bin/sh
root=${0%/*}
request=$(/bin/cat)
rules='[{"type":"pull_request","ruleset_id":7,"parameters":{"require_code_owner_review":true}},{"type":"required_signatures","ruleset_id":7}]'
case "$request" in
*'/rules/branches/main?'*) printf '%s\n200' "$rules" ;;
*'/rulesets/7?'*)
    printf '{"id":7,"target":"branch","enforcement":"active","bypass_actors":[],"rules":%s}\n200' "$rules" ;;
*'/pulls/161"'*)
    ON_HEAD
    printf '%s\n200' '{"number":161,"draft":true,"state":"open","head":{"ref":"task/13-runner","sha":"abcdef0123456789abcdef0123456789abcdef01","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}},"base":{"ref":"main","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}}}' ;;
*'/issues/161/comments"'*)
    printf 'attempt\n' >> "$root/writes"
    ON_POST ;;
*) exit 76 ;;
esac
"#;

    /// Answers the verification reads, then holds the POST on the `release`
    /// FIFO after announcing it on the `started` FIFO.
    const FIXTURE_CURL: &str = r#"#!/bin/sh
root=${0%/*}
request=$(/bin/cat)
rules='[{"type":"pull_request","ruleset_id":7,"parameters":{"require_code_owner_review":true}},{"type":"required_signatures","ruleset_id":7}]'
case "$request" in
*'/rules/branches/main?'*) printf '%s\n200' "$rules" ;;
*'/rulesets/7?'*)
    printf '{"id":7,"target":"branch","enforcement":"active","bypass_actors":[],"rules":%s}\n200' "$rules" ;;
*'/pulls/161"'*)
    printf '%s\n200' '{"number":161,"draft":true,"state":"open","head":{"ref":"task/13-runner","sha":"abcdef0123456789abcdef0123456789abcdef01","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}},"base":{"ref":"main","repo":{"id":89,"full_name":"flyingrobots/taskalisk"}}}' ;;
*'/pulls"'*|*'/issues/161/comments"'*)
    printf 'attempt\n' >> "$root/writes"
    printf 'started\n' > "$root/started"
    /bin/cat "$root/release" > /dev/null
    : > "$root/finished" || exit 76
    printf '%s\n502' '{"message":"late response"}' ;;
*) exit 76 ;;
esac
"#;
}
