//! The ports the planner reads through, and an in-memory forge that answers
//! from recorded observations (decision 0001, section 2).

use std::collections::BTreeMap;

use crate::local::{AheadBehind, Branch, Worktree};
use crate::observation::{
    Body, CodeownersFile, Issue, Lookup, Missing, NotFound, Observed, Parameters, PullRequest, Repo,
};
use crate::reference::IssueRef;

/// The forge, the port every observation of a run is read through.
///
/// Each observation of the profile and the admission policy is one lookup
/// here. Each answer is a slot ([`Observed`]): an unavailable one
/// makes the run incomplete, never empty. [`Missing`] means the observation
/// was not recorded at all, which makes the evidence unusable (bundle rule
/// OB5).
pub trait Forge {
    /// Local observations supplied by the combined observation adapter for lifecycle planning.
    /// # Errors
    /// Missing when a replay lacks this profile's required input.
    fn lifecycle_local(&self) -> Lookup<crate::lifecycle_audit::LocalWork> {
        Err(Missing::at(
            &["lifecycle_local"],
            "the local work inventory".into(),
        ))
    }

    /// The references of every open issue of the home repository that is
    /// not a pull request (profile rule I4, bundle rule OB6).
    ///
    /// # Errors
    ///
    /// [`Missing`] when the listing was not recorded.
    fn home_open_issues(&self) -> Lookup<Vec<IssueRef>>;

    /// The open pull requests of the home repository (bundle rule OB7).
    ///
    /// # Errors
    ///
    /// [`Missing`] when the list was not recorded.
    fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>>;

    /// The open pull requests in a repository discovered by the planning profile.
    /// # Errors
    /// [`Missing`] when the required repository inventory was not recorded.
    fn repository_open_pull_requests(&self, repo: &Repo) -> Lookup<Vec<PullRequest>> {
        Err(missing_pull_requests(repo))
    }

    /// Prepare metadata for one discovery wave. Every reference is in the read scope.
    fn prepare_issues(&self, _references: &[IssueRef]) {}

    /// Prepare body and edit observations for one discovery wave after author admission.
    fn prepare_bodies(&self, _references: &[IssueRef]) {}

    /// What a reference resolves to (bundle rule OB8). Unavailable when it
    /// resolves to nothing the planner can see (profile rule D10).
    ///
    /// # Errors
    ///
    /// [`Missing`] when the issue was not recorded.
    fn issue(&self, reference: &IssueRef) -> Lookup<Issue>;

    /// Which part of `reference` the lookup did not find, when
    /// [`Forge::issue`] answered unavailable and recorded a cause (bundle
    /// rule OB17, profile rules D11 to D13); `None` otherwise. A forge that
    /// records no cause, such as one whose lookups cannot tell the parts
    /// apart, answers `None`: the run is incomplete just the same (D10).
    ///
    /// A forge that wraps another must forward this method as well as
    /// [`Forge::issue`]: the default answers `None`, so a wrapper that
    /// forwards only `issue` silently drops the cause.
    fn not_found(&self, reference: &IssueRef) -> Option<NotFound> {
        let _ = reference;
        None
    }

    /// The body of the issue a reference resolves to, and the actor of
    /// every edit of it (bundle rule OB8). A separate read from
    /// [`Forge::issue`], so that a planner reads it only for an issue whose
    /// author is trusted: an issue a stranger wrote costs no further query
    /// (threat model C15).
    ///
    /// A caller asks for it only after it has read the issue and admitted
    /// its author ([`crate::Admission::trusted`]); the planner is the only
    /// caller. Asking for the body of a stranger's issue defeats C15.
    ///
    /// # Errors
    ///
    /// [`Missing`] when the body was not recorded.
    fn body(&self, reference: &IssueRef) -> Lookup<Body>;

    /// The permission of a login on a repository (bundle rule OB10), or
    /// `None` when the login is not a collaborator. `login` is in lower case.
    ///
    /// # Errors
    ///
    /// [`Missing`] when the permission was not recorded.
    fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>>;

    /// The CODEOWNERS file of a repository, or `None` when it has none
    /// (bundle rule OB11).
    ///
    /// # Errors
    ///
    /// [`Missing`] when the file was not recorded.
    fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>>;
}

/// The local repository, the port local state is read through.
///
/// The `issue-dag-planning/2` profile reads nothing from it: branch names
/// are hints outside the profile (its section 13). The port exists so that
/// adapters and later profiles have one place to read local state from.
///
/// The inventory reads the branches, the worktrees and how far each has
/// diverged from a base. A read that fails answers
/// [`Observed::Unavailable`], never an empty value.
pub trait LocalRepository {
    /// The names of the local branches.
    fn branch_names(&self) -> Observed<Vec<String>>;

    /// The local and remote-tracking branches with their tips; a symbolic
    /// ref such as `origin/HEAD` is not a branch.
    fn branches(&self) -> Observed<Vec<Branch>>;

    /// The worktrees, the main one first.
    fn worktrees(&self) -> Observed<Vec<Worktree>>;

    /// How far `revision` has diverged from `base`. Unavailable when either
    /// does not resolve to a commit.
    fn ahead_behind(&self, revision: &str, base: &str) -> Observed<AheadBehind>;
}

/// A local repository with no branches, for runs that read none.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLocalRepository;

impl LocalRepository for NoLocalRepository {
    fn branch_names(&self) -> Observed<Vec<String>> {
        Observed::Value(Vec::new())
    }

    fn branches(&self) -> Observed<Vec<Branch>> {
        Observed::Value(Vec::new())
    }

    fn worktrees(&self) -> Observed<Vec<Worktree>> {
        Observed::Value(Vec::new())
    }

    fn ahead_behind(&self, revision: &str, base: &str) -> Observed<AheadBehind> {
        Observed::Unavailable(format!(
            "no local repository: {revision} and {base} resolve to nothing"
        ))
    }
}

/// The observations of one run, as recorded (bundle section 2). A member
/// that is `None`, or a key a map lacks, was not recorded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Observations {
    /// The lifecycle-aware profile's exact local branch comparisons.
    pub lifecycle_local: Option<Observed<crate::lifecycle_audit::LocalWork>>,

    /// `home_open_issues` (OB6).
    pub home_open_issues: Option<Observed<Vec<IssueRef>>>,
    /// `home_open_pull_requests` (OB7).
    pub home_open_pull_requests: Option<Observed<Vec<PullRequest>>>,
    /// Open pull requests of each additional repository read by Taskalisk.
    pub repository_open_pull_requests: BTreeMap<Repo, Observed<Vec<PullRequest>>>,
    /// `issues`, keyed by the reference read (OB8).
    pub issues: BTreeMap<IssueRef, Observed<Issue>>,
    /// The cause recorded beside an unavailable `issues` slot (OB17), keyed
    /// as `issues`. A reference whose slot records no cause has no key.
    pub not_found: BTreeMap<IssueRef, NotFound>,
    /// The `body` slot of each issue whose body was read, keyed as
    /// `issues` (OB8). A body the run never read, such as that of an issue
    /// whose author is not trusted, has no key (OB14).
    pub bodies: BTreeMap<IssueRef, Observed<Body>>,
    /// `permissions`: repository, then login in lower case (OB10).
    pub permissions: BTreeMap<Repo, BTreeMap<String, Observed<Option<String>>>>,
    /// `codeowners` (OB11).
    pub codeowners: Option<BTreeMap<Repo, Observed<Option<CodeownersFile>>>>,
}

/// An observation bundle (bundle rule OB1): the run parameters and the
/// observations, everything a run reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bundle {
    /// The run parameters.
    pub parameters: Parameters,
    /// The observations.
    pub observations: Observations,
}

/// A forge that answers every lookup from recorded observations.
#[derive(Clone, Copy, Debug)]
pub struct RecordedForge<'a> {
    observations: &'a Observations,
}

impl<'a> RecordedForge<'a> {
    /// A forge over recorded observations.
    #[must_use]
    pub const fn new(observations: &'a Observations) -> Self {
        Self { observations }
    }
}

fn recorded<T: Clone>(slot: Option<&Observed<T>>, missing: impl FnOnce() -> Missing) -> Lookup<T> {
    slot.cloned().ok_or_else(missing)
}

/// The body slot of `reference`, at its path in the bundle (OB8, OB16).
fn missing_body(reference: &IssueRef) -> Missing {
    let key = reference.to_string();
    Missing::at(
        &["issues", &key, "value", "body"],
        format!("the body of {reference}"),
    )
}

fn missing_pull_requests(repo: &Repo) -> Missing {
    Missing::at(
        &["repository_open_pull_requests", &repo.to_string()],
        format!("the open pull requests of {repo}"),
    )
}

impl Forge for RecordedForge<'_> {
    fn lifecycle_local(&self) -> Lookup<crate::lifecycle_audit::LocalWork> {
        recorded(self.observations.lifecycle_local.as_ref(), || {
            Missing::at(&["lifecycle_local"], "the local work inventory".into())
        })
    }

    fn home_open_issues(&self) -> Lookup<Vec<IssueRef>> {
        recorded(self.observations.home_open_issues.as_ref(), || {
            Missing::at(
                &["home_open_issues"],
                "the listing of the open home issues".to_owned(),
            )
        })
    }

    fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>> {
        recorded(self.observations.home_open_pull_requests.as_ref(), || {
            Missing::at(
                &["home_open_pull_requests"],
                "the open home pull requests".to_owned(),
            )
        })
    }

    fn repository_open_pull_requests(&self, repo: &Repo) -> Lookup<Vec<PullRequest>> {
        recorded(
            self.observations.repository_open_pull_requests.get(repo),
            || missing_pull_requests(repo),
        )
    }

    fn issue(&self, reference: &IssueRef) -> Lookup<Issue> {
        recorded(self.observations.issues.get(reference), || {
            Missing::at(
                &["issues", &reference.to_string()],
                format!("the issue {reference}"),
            )
        })
    }

    fn not_found(&self, reference: &IssueRef) -> Option<NotFound> {
        match self.observations.issues.get(reference) {
            Some(Observed::Unavailable(_)) => self.observations.not_found.get(reference).copied(),
            _ => None,
        }
    }

    fn body(&self, reference: &IssueRef) -> Lookup<Body> {
        match self.observations.issues.get(reference) {
            Some(Observed::Value(_)) => recorded(self.observations.bodies.get(reference), || {
                missing_body(reference)
            }),
            // An issue that could not be read has no body to read.
            Some(Observed::Unavailable(why)) => Ok(Observed::Unavailable(why.clone())),
            None => Err(missing_body(reference)),
        }
    }

    fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>> {
        recorded(
            self.observations
                .permissions
                .get(repo)
                .and_then(|table| table.get(login)),
            || {
                Missing::at(
                    &["permissions", &repo.to_string(), login],
                    format!("the permission of {login} on {repo}"),
                )
            },
        )
    }

    fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>> {
        recorded(
            self.observations
                .codeowners
                .as_ref()
                .and_then(|files| files.get(repo)),
            || {
                Missing::at(
                    &["codeowners", &repo.to_string()],
                    format!("the CODEOWNERS of {repo}"),
                )
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Forge, LocalRepository, NoLocalRepository, Observations, RecordedForge};
    use crate::observation::{Body, Issue, IssueState, Observed, Repo};
    use crate::reference::IssueRef;

    #[test]
    fn no_local_repository_answers_empty_lists_and_no_divergence() {
        let local = NoLocalRepository;
        assert_eq!(local.branch_names(), Observed::Value(Vec::new()));
        assert_eq!(local.branches(), Observed::Value(Vec::new()));
        assert_eq!(local.worktrees(), Observed::Value(Vec::new()));
        assert!(matches!(
            local.ahead_behind("HEAD", "main"),
            Observed::Unavailable(_)
        ));
    }

    #[test]
    fn a_slot_not_recorded_is_missing_never_empty() {
        let observations = Observations::default();
        let forge = RecordedForge::new(&observations);
        let repo = Repo::parse("o/r").expect("a repository");
        let reference = IssueRef::parse("o/r#1").expect("a reference");
        assert!(forge.home_open_issues().is_err());
        assert!(forge.home_open_pull_requests().is_err());
        assert!(forge.issue(&reference).is_err());
        assert!(forge.permission(&repo, "dev").is_err());
        assert!(forge.codeowners(&repo).is_err());
    }

    fn issue() -> Observed<Issue> {
        Observed::Value(Issue {
            address: IssueRef::parse("o/r#1").expect("a reference"),
            pull_request: false,
            state: IssueState::Open,
            state_reason: None,
            author: None,
            author_association: None,
        })
    }

    #[test]
    fn the_body_is_its_own_read() {
        let reference = IssueRef::parse("o/r#1").expect("a reference");
        let body = Observed::Value(Body {
            text: "text".to_owned(),
            editors: vec![None],
        });
        let mut observations = Observations::default();
        observations.issues.insert(reference.clone(), issue());
        observations.bodies.insert(reference.clone(), body.clone());
        let forge = RecordedForge::new(&observations);
        assert_eq!(forge.issue(&reference), Ok(issue()));
        assert_eq!(forge.body(&reference), Ok(body));
    }

    #[test]
    fn a_body_not_recorded_is_missing_never_empty() {
        let reference = IssueRef::parse("o/r#1").expect("a reference");
        let mut observations = Observations::default();
        let forge = RecordedForge::new(&observations);
        assert!(forge.body(&reference).is_err(), "no issue recorded");
        observations.issues.insert(reference.clone(), issue());
        let forge = RecordedForge::new(&observations);
        assert!(forge.body(&reference).is_err(), "no body recorded");
        observations.issues.insert(
            reference.clone(),
            Observed::Unavailable("HTTP 502".to_owned()),
        );
        let forge = RecordedForge::new(&observations);
        assert_eq!(
            forge.body(&reference),
            Ok(Observed::Unavailable("HTTP 502".to_owned()))
        );
    }

    #[test]
    fn an_unavailable_slot_answers_unavailable() {
        let observations = Observations {
            home_open_issues: Some(Observed::Unavailable("truncated".to_owned())),
            ..Observations::default()
        };
        let forge = RecordedForge::new(&observations);
        assert_eq!(
            forge.home_open_issues(),
            Ok(Observed::Unavailable("truncated".to_owned()))
        );
    }
}
