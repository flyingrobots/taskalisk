//! Host-side draft publication with an exact GitHub App repository scope.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io;
use std::num::{NonZeroU32, NonZeroU64};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde::Deserialize;
use serde_json::{Value, json};

use super::ScopedGitHubIssueReader;
use super::github_issuer::{request_by, request_by_until, revoke_installation_token};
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
    pub(super) const fn new(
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
        }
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
        self.expires_at.saturating_duration_since(Instant::now())
    }

    fn verify_main(
        &self,
        repository: &Repo,
        policy_token: &str,
        deadline: Instant,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        if self.expires_at <= Instant::now() {
            return Err(refused("GitHub installation credential expired"));
        }
        let deadline = deadline
            .min(self.expires_at)
            .min(Instant::now() + RULES_READ_TIMEOUT);
        let mut details = BTreeMap::new();
        let (mut pull_request, mut signed_commits, mut owner_review) = (false, false, false);
        for page in 1.. {
            let rules: Vec<BranchRule> = request_by_until(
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
        if Instant::now() >= deadline {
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
        let comment: GitHubProgressComment = request_by_until(
            &self.credential.curl,
            &format!("repos/{repository}/issues/{number}/comments"),
            &self.credential.token,
            Some(&json!({"body": commit})),
            deadline,
            cancelled,
        )
        .and_then(|reply| reply.json(201))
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

    use super::*;

    /// Credential lifetimes to try, in seconds. Starting the fixture shell
    /// scripts that precede the POST can take longer than a short lifetime on
    /// a loaded machine, so the test widens the lifetime until the POST has
    /// demonstrably started, then checks the interrupt.
    ///
    /// Every lifetime must stay below `HTTP_TIMEOUT` (10 s, `github_issuer`).
    /// `request_by_until` caps each request at `remaining.min(HTTP_TIMEOUT)`,
    /// so a POST that starts with 10 s or more of credential left is ended by
    /// that cap with `ErrorKind::Other`, not by expiry with `TimedOut`, and the
    /// test would no longer pin interruption at expiry.
    const LIFETIMES: [u64; 10] = [2, 4, 8, 8, 8, 8, 8, 8, 8, 8];

    struct Outcome {
        result: io::Result<()>,
        posts: Option<String>,
        finished: bool,
        elapsed: Duration,
        response_delay: Duration,
    }

    fn attempt(progress: bool, lifetime: Duration) -> Outcome {
        const COMMIT: &str = "abcdef0123456789abcdef0123456789abcdef01";
        let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("fixture issue");
        let number = NonZeroU32::new(161).expect("fixture draft");
        let repository = Repo::of(&issue);
        let id = NonZeroU64::new(89).expect("fixture repository");
        let app = NonZeroU64::new(123).expect("fixture app");
        // The POST would answer well after the credential expires, however
        // long the lifetime is, so only the interrupt can end it early.
        let response_delay = lifetime + Duration::from_secs(6);
        let fixture = tempfile::tempdir().expect("fixture directory");
        let curl = fixture.path().join("fixture-curl");
        let script = r#"#!/bin/sh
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
    /bin/sleep DELAY
    : > "$root/finished" || exit 76
    printf '%s\n502' '{"message":"late response"}' ;;
*) exit 76 ;;
esac
"#
        .replace("DELAY", &response_delay.as_secs().to_string());
        fs::write(&curl, script).expect("write HTTP fixture");
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o700))
            .expect("make fixture executable");
        let started = Instant::now();
        let credential = GitHubWriteCredential::new(
            curl,
            "ghs_fixture".into(),
            BTreeMap::from([(repository, id)]),
            started + lifetime,
            app,
        );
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
        Outcome {
            result,
            elapsed: started.elapsed(),
            posts: fs::read_to_string(fixture.path().join("writes")).ok(),
            finished: fixture.path().join("finished").exists(),
            response_delay,
        }
    }

    #[test]
    fn writer_posts_are_interrupted_at_credential_expiry() {
        for progress in [false, true] {
            let mut tries = LIFETIMES
                .iter()
                .map(|seconds| Duration::from_secs(*seconds));
            let mut lifetime = tries.next().expect("at least one lifetime");
            let mut outcome = attempt(progress, lifetime);
            // No POST means the credential expired during the preceding
            // verification requests; the interrupt was not exercised.
            for next in tries {
                if outcome.posts.is_some() {
                    break;
                }
                lifetime = next;
                outcome = attempt(progress, lifetime);
            }
            assert_eq!(
                outcome.posts.as_deref(),
                Some("attempt\n"),
                "the POST never started in any attempt (last lifetime {lifetime:?})"
            );
            assert!(
                matches!(outcome.result, Err(ref error) if error.kind() == io::ErrorKind::TimedOut),
                "{:?}",
                outcome.result
            );
            assert!(!outcome.finished);
            assert!(
                outcome.elapsed >= lifetime,
                "interrupted at {:?}, before expiry at {lifetime:?}",
                outcome.elapsed
            );
            assert!(outcome.elapsed < outcome.response_delay);
        }
    }
}
