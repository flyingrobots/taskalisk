//! A read gate for diagnostic discovery. A reported move never grants alias access.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::num::NonZeroU64;

use issue_dag_core::{
    Body, CodeownersFile, Forge, Issue, IssueRef, Lookup, NotFound, Observed, Parameters,
    PullRequest, Repo,
};
use issue_dag_gh::{GhForge, RepositoryIdentity};

use super::Baseline;

#[derive(Clone)]
pub(super) enum Probe {
    Found(RepositoryIdentity),
    AmbiguousAbsence,
    Unavailable,
    OutOfScope,
}

impl Probe {
    pub(super) fn status(&self, requested: &Repo, expected: Option<NonZeroU64>) -> &'static str {
        match self {
            Self::Found(identity) if expected.is_some_and(|id| id != identity.id) => {
                "old_name_reused"
            }
            Self::Found(identity) if identity.canonical == *requested => "unchanged",
            Self::Found(_) if expected.is_some() => "verified_move",
            Self::Found(_) => "missing_baseline",
            Self::AmbiguousAbsence => "ambiguous_absence",
            Self::Unavailable => "unavailable",
            Self::OutOfScope => "out_of_scope",
        }
    }

    pub(super) const fn identity(&self) -> Option<&RepositoryIdentity> {
        match self {
            Self::Found(identity) => Some(identity),
            _ => None,
        }
    }
}

pub(super) struct GuardedForge<'a> {
    forge: &'a GhForge,
    parameters: &'a Parameters,
    baseline: &'a Baseline,
    probes: RefCell<BTreeMap<Repo, Probe>>,
}

impl<'a> GuardedForge<'a> {
    pub(super) const fn new(
        forge: &'a GhForge,
        parameters: &'a Parameters,
        baseline: &'a Baseline,
    ) -> Self {
        Self {
            forge,
            parameters,
            baseline,
            probes: RefCell::new(BTreeMap::new()),
        }
    }

    pub(super) fn probe(&self, repo: &Repo) -> Probe {
        if !self.parameters.read_scope.contains(repo) {
            return Probe::OutOfScope;
        }
        self.probes
            .borrow_mut()
            .entry(repo.clone())
            .or_insert_with(|| match self.forge.repository_identity(repo) {
                Ok(Some(identity)) => Probe::Found(identity),
                Ok(None) => Probe::AmbiguousAbsence,
                Err(_) => Probe::Unavailable,
            })
            .clone()
    }

    fn may_read(&self, repo: &Repo) -> bool {
        self.probe(repo)
            .status(repo, self.baseline.get(repo).copied())
            == "unchanged"
    }

    fn read<T>(&self, repo: &Repo, lookup: impl FnOnce() -> Lookup<T>) -> Lookup<T> {
        if self.may_read(repo) {
            lookup()
        } else {
            Ok(Observed::Unavailable(format!(
                "the repository {repo} did not resolve to an unchanged, in-scope identity"
            )))
        }
    }

    fn readable(&self, references: &[IssueRef]) -> Vec<IssueRef> {
        references
            .iter()
            .filter(|reference| self.may_read(&Repo::of(reference)))
            .cloned()
            .collect()
    }
}

impl Forge for GuardedForge<'_> {
    fn home_open_issues(&self) -> Lookup<Vec<IssueRef>> {
        self.read(&self.parameters.home, || self.forge.home_open_issues())
    }

    fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>> {
        self.read(&self.parameters.home, || {
            self.forge.home_open_pull_requests()
        })
    }

    fn repository_open_pull_requests(&self, repo: &Repo) -> Lookup<Vec<PullRequest>> {
        self.read(repo, || self.forge.repository_open_pull_requests(repo))
    }

    fn prepare_issues(&self, references: &[IssueRef]) {
        self.forge.prepare_issues(&self.readable(references));
    }

    fn prepare_bodies(&self, references: &[IssueRef]) {
        self.forge.prepare_bodies(&self.readable(references));
    }

    fn issue(&self, reference: &IssueRef) -> Lookup<Issue> {
        self.read(&Repo::of(reference), || self.forge.issue(reference))
    }

    fn not_found(&self, reference: &IssueRef) -> Option<NotFound> {
        self.forge.not_found(reference)
    }

    fn body(&self, reference: &IssueRef) -> Lookup<Body> {
        self.read(&Repo::of(reference), || self.forge.body(reference))
    }

    fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>> {
        self.read(repo, || self.forge.permission(repo, login))
    }

    fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>> {
        self.read(repo, || self.forge.codeowners(repo))
    }
}
