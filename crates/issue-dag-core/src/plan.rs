//! A planning run under `issue-dag-planning/2`: discovery and closure
//! (rules D1 to D10), admission (I6), the cross-document rules (X1 to X3),
//! the graph (G1 to G5), status (S1, S2), readiness (Q1, Q2) and the outcome
//! (F1 to F5). Ranking and batch selection (K and B rules) are in `rank` and
//! `batch`.

use std::collections::{BTreeMap, BTreeSet};

use crate::admission::{
    Admission, Distrusted, Gaps, NotAdmitted, PullNotAdmitted, Undecided, lookup,
};
use crate::carrier::{Parse, Slot, Value, parse};
use crate::finding::{Finding, Rule, Severity};
use crate::forge::Forge;
use crate::label::Label;
use crate::observation::{
    Cause, Issue, IssueState, Lookup, Missing, Observed, Parameters, PullRequest, Repo,
    TRUST_POLICY,
};
use crate::record::{FormatVersion, Kind, MeterClaim, Status, TaskType};
use crate::reference::{IssueRef, MAX_NUMBER};
use crate::repository_aliases::AliasEvaluation;
use crate::{Judgement, judge_through};

/// The status of an open node (rule S2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeStatus {
    /// `in-review`: a linked pull request is not a draft.
    InReview,
    /// `wip`: every linked pull request is a draft.
    Wip,
    /// `blocked`: opaque, or `.status: blocked`.
    Blocked,
    /// `in-progress`: `.status: active`.
    InProgress,
    /// `parked`: `.status: parked`.
    Parked,
    /// `open`.
    Open,
}

impl NodeStatus {
    /// The status as the profile writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InReview => "in-review",
            Self::Wip => "wip",
            Self::Blocked => "blocked",
            Self::InProgress => "in-progress",
            Self::Parked => "parked",
            Self::Open => "open",
        }
    }
}

/// A closed issue's close reason, as the compiler reads GitHub's
/// `state_reason`: `completed`, `not_planned`, or anything else (another
/// reason, or none recorded), which is unrecognised.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CloseReason {
    /// `completed`.
    Completed,
    /// `not_planned`.
    NotPlanned,
    /// Any other reason, or none.
    Unrecognised,
}

impl CloseReason {
    /// The reason of a closed issue whose `state_reason` is `state_reason`.
    #[must_use]
    pub fn of(state_reason: Option<&str>) -> Self {
        match state_reason {
            Some("completed") => Self::Completed,
            Some("not_planned") => Self::NotPlanned,
            _ => Self::Unrecognised,
        }
    }

    /// The reason as a report writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::NotPlanned => "not_planned",
            Self::Unrecognised => "unrecognised",
        }
    }
}

/// A node of the graph (rule G1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Node {
    /// Whether its issue is closed (rule G2).
    pub complete: bool,
    /// Whether it is opaque (rules D6, D7).
    pub opaque: bool,
    /// Whether it is untrusted (rule D6).
    pub untrusted: bool,
    /// Its status (rule S2); `None` for a complete node.
    pub status: Option<NodeStatus>,
    /// The `.status` declared by an admitted open node, before planning applies precedence.
    pub declared_status: Option<Status>,
    /// The `.deferred` reason of an admitted open task in a valid
    /// version-three or later document, as decoded; `None` otherwise.
    pub deferred: Option<String>,
    /// Its `.holds` keys; empty for an opaque node (rule T2).
    pub holds: BTreeSet<String>,
    /// Its `.meters` claims; empty for an opaque node.
    pub meters: Vec<MeterClaim>,
    /// Its `.type`; `None` for an opaque node or a task without one.
    pub task_type: Option<TaskType>,
    /// Its `.size_hours` when valid (rule L4); `None` otherwise.
    pub size_hours: Option<u32>,
    /// The admitted pull requests that close it, in the order observed,
    /// where rule S2 reads them: an open home node that is trusted. Empty
    /// otherwise.
    pub pull_requests: Vec<LinkedPullRequest>,
    /// For an opaque node, the documents that name it (in `.blocked_by` or
    /// `.children`), in the order the closure read them, once per mention:
    /// a document that names it twice appears twice, as in the Python.
    /// Empty for any other node.
    pub named_by: Vec<IssueRef>,
}

/// An issue the trust gate kept out of the graph (rules D6, AD8): what a
/// report lists of it, and why. Never its title or any of its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UntrustedIssue {
    /// Whether its issue is closed.
    pub closed: bool,
    /// Its author's login as recorded; `None` for a deleted account.
    pub author: Option<String>,
    /// Why it is not admitted.
    pub reason: NotAdmitted,
}

/// A pull request of the home repository that closes an issue and that the
/// trust gate did not admit (rule AD9): what a report lists of it, and why.
/// Never its title or any of its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UntrustedPullRequest {
    /// Its repository, the home repository.
    pub repository: Repo,
    /// Its number.
    pub number: u64,
    /// Its author's login as recorded; `None` for a deleted account.
    pub author: Option<String>,
    /// Whether its head branch is in another repository, when observed.
    pub cross_repository: Option<bool>,
    /// The issues it closes, as observed.
    pub closes: Vec<IssueRef>,
    /// Why it is not admitted.
    pub reason: PullNotAdmitted,
}

/// An admitted open pull request that closes a node (rules S1, S2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedPullRequest {
    /// Repository whose open inventory observed the pull request.
    pub repository: Repo,
    /// Its number.
    pub number: u64,
    /// Whether it is a draft.
    pub draft: bool,
}

/// An edge `(from, to)`: `from` must be complete before `to` is correct.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edge {
    /// The prerequisite.
    pub from: IssueRef,
    /// The dependent.
    pub to: IssueRef,
}

/// The graph of a run, its readiness and the lists rule W1 reports.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    /// Recorded L2 dispatch holds. Dependency readiness is evaluated independently.
    pub lifecycle_holds: BTreeMap<IssueRef, Vec<crate::lifecycle_audit::DispatchHold>>,

    /// The nodes (rule G1).
    pub nodes: BTreeMap<IssueRef, Node>,
    /// The containers, with their children in written order (rules D9, W1).
    pub containers: BTreeMap<IssueRef, Vec<IssueRef>>,
    /// The containers whose issue is closed, as the closure observed it.
    pub closed_containers: BTreeSet<IssueRef>,
    /// The close reason of each complete node, as [`CloseReason::of`]
    /// reads its issue.
    pub close_reasons: BTreeMap<IssueRef, CloseReason>,
    /// The unmodeled issues (rule D7).
    pub unmodeled: BTreeSet<IssueRef>,
    /// Every issue that is not admitted (rules D6, W1).
    pub untrusted: BTreeSet<IssueRef>,
    /// The numbers of the pull requests that close an issue and are not
    /// admitted (rules AD9, W1).
    pub untrusted_pull_requests: BTreeSet<u64>,
    /// The edges of the graph (rule G3), redundant ones included.
    pub edges: BTreeSet<Edge>,
    /// The satisfied edges: each completed prerequisite of an open task.
    pub satisfied: BTreeSet<Edge>,
    /// Edges held by closed prerequisites without completed closure in the preview.
    pub closed_unsatisfied: BTreeSet<Edge>,
    /// The satisfied edges whose prerequisite was closed as `not_planned`.
    pub not_planned: BTreeSet<Edge>,
    /// The edges the reduction removes (rule G5).
    pub redundant: BTreeSet<Edge>,
    /// The ready set (rule Q1), unordered: its rank order is rule K6's.
    pub ready: BTreeSet<IssueRef>,
    /// Every reference the closure visited, in the order it read them
    /// (D2): the order a report lists what discovery found in.
    pub visit_order: Vec<IssueRef>,
    /// The numbers in `untrusted_pull_requests`, in the order the pull
    /// requests were observed.
    pub untrusted_pull_request_order: Vec<u64>,
    /// Why each issue in `untrusted` is not admitted (AD8), with what a
    /// report lists of it.
    pub untrusted_issue_reasons: BTreeMap<IssueRef, UntrustedIssue>,
    /// Each pull request in `untrusted_pull_request_order`, in that order,
    /// with why it is not admitted (AD9).
    pub untrusted_pull_request_reasons: Vec<UntrustedPullRequest>,
    /// The edges in `not_planned`, by the order the closure read their
    /// tasks, then in the order of each task's `.blocked_by`.
    pub not_planned_order: Vec<Edge>,
}

/// What discovery read (rules D3 to D9) and the lists rule W1 makes of it,
/// which do not depend on the edges: an invalid run reports them whether or
/// not it reports its graph (rule F3, decision D13).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Discovered {
    /// Every reference the closure visited, in the order it read them.
    pub visit_order: Vec<IssueRef>,
    /// The containers, with their children in written order.
    pub containers: BTreeMap<IssueRef, Vec<IssueRef>>,
    /// The unmodeled issues (rule D7).
    pub unmodeled: BTreeSet<IssueRef>,
    /// Every issue that is not admitted (rule D6), with why (AD8).
    pub untrusted_issue_reasons: BTreeMap<IssueRef, UntrustedIssue>,
    /// The pull requests that close an issue and are not admitted, each
    /// once, in the order observed, with why (rule AD9).
    pub untrusted_pull_request_reasons: Vec<UntrustedPullRequest>,
    /// The opaque nodes (rules D6, D7), untrusted ones included.
    pub opaque: BTreeMap<IssueRef, Node>,
    /// The satisfied edges whose prerequisite was closed as `not_planned`,
    /// in the order of [`Graph::not_planned_order`].
    pub not_planned_order: Vec<Edge>,
}

impl Graph {
    /// What discovery read, as an invalid run reports it.
    #[must_use]
    pub fn discovered(&self) -> Discovered {
        Discovered {
            visit_order: self.visit_order.clone(),
            containers: self.containers.clone(),
            unmodeled: self.unmodeled.clone(),
            untrusted_issue_reasons: self.untrusted_issue_reasons.clone(),
            untrusted_pull_request_reasons: self.untrusted_pull_request_reasons.clone(),
            opaque: self
                .nodes
                .iter()
                .filter(|(_, n)| n.opaque)
                .map(|(id, n)| (id.clone(), n.clone()))
                .collect(),
            not_planned_order: self.not_planned_order.clone(),
        }
    }

    /// The dispatchable subset of the ready set (rule Q2).
    #[must_use]
    pub fn dispatchable(&self) -> BTreeSet<IssueRef> {
        self.ready
            .iter()
            .filter(|id| {
                self.nodes.get(*id).is_some_and(|n| {
                    !n.opaque
                        && !n.untrusted
                        && n.status != Some(NodeStatus::Blocked)
                        && !self.lifecycle_holds.contains_key(*id)
                })
            })
            .cloned()
            .collect()
    }
}

/// Why a run is rejected (profile rule I2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rejection {
    /// The trust policy is not `taskalisk/threat-model`.
    UnknownPolicy(String),
    /// A root is not a reference under format rule L1.
    RootNotAReference(String),
    /// A root is in a repository outside the read scope.
    RootOutsideScope(IssueRef),
}

/// The outcome of a run (profile rule F1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A run parameter is invalid.
    Rejected(Rejection),
    /// A required observation is unavailable; no graph (rule F2).
    Incomplete {
        /// Why the observation was unavailable, as recorded.
        unavailable: String,
        /// Which part of a reference was not found, when the slot reported
        /// records it (bundle rules OB16 and OB17, profile rules D11 to
        /// D13), with the reference whose lookup recorded it; its code is
        /// [`crate::NotFound::code`]. A cause is no finding.
        cause: Option<Cause>,
    },
    /// Some rule fails. The graph is reported for diagnosis (rule F3) unless
    /// the edges could not all be resolved (X3) or form a cycle (G4).
    Invalid {
        /// The findings, warnings included.
        findings: BTreeSet<Finding>,
        /// The graph, for diagnosis only.
        graph: Option<Graph>,
        /// Each unknown prerequisite (X3) as an edge from it to the task
        /// that names it: by task in the order the closure read them, then
        /// in the task's `.blocked_by` order, the order a report lists them.
        unknown: Vec<Edge>,
        /// What discovery read, reported with or without the graph
        /// (decision D13); with it, it is [`Graph::discovered`].
        discovered: Discovered,
    },
    /// A plan.
    Planned {
        /// The findings: warnings only.
        findings: BTreeSet<Finding>,
        /// The graph.
        graph: Graph,
    },
}

/// Planning rules available to the evaluator. The published profile is the core default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlanningProfile {
    /// The published issue-dag planning profile.
    #[default]
    V2,
    /// The published mixed-format profile with unconditional deferral.
    V3,
    /// The same graph rules as version three, with version-four document support.
    V4,
    /// The published rules with explicit blocked status taking precedence over PR status.
    UnconditionalHoldPreview,
    /// The published rules with only completed closure satisfying a closed prerequisite.
    CompletedPrerequisitesPreview,
    /// The published graph rules with repository-scoped exclusive holds.
    RepositoryHoldsPreview,
    /// The published graph rules, with estimated hours as the ranking depth.
    WeightedCriticalPath,
    /// Uses the published graph rules with PR inventory across the discovered task repositories.
    CrossRepositoryPullRequests,
    /// Mixed-format planning with lifecycle observations and L2 dispatch holds.
    LifecycleAudit,
}

impl PlanningProfile {
    /// This profile inventories PRs in every discovered task repository.
    #[must_use]
    pub const fn reads_repository_pulls(self) -> bool {
        matches!(
            self,
            Self::CrossRepositoryPullRequests | Self::LifecycleAudit
        )
    }

    /// The latest document format this profile admits.
    #[must_use]
    pub const fn latest_format(self) -> FormatVersion {
        match self {
            Self::V3 => FormatVersion::V3,
            Self::V4 | Self::LifecycleAudit => FormatVersion::V4,
            _ => FormatVersion::V2,
        }
    }

    /// The ranking profile used to select the dispatch batch.
    #[must_use]
    pub const fn dispatch_ranking_profile(self) -> Self {
        match self {
            Self::WeightedCriticalPath => Self::V2,
            _ => self,
        }
    }

    /// The exact identity written by a comparison.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::V2 => "issue-dag-planning/2",
            Self::V3 => "issue-dag-planning/3",
            Self::V4 => "issue-dag-planning/4",
            Self::UnconditionalHoldPreview => "taskalisk/unconditional-hold-preview/1",
            Self::CompletedPrerequisitesPreview => "taskalisk/completed-prerequisites-preview/1",
            Self::RepositoryHoldsPreview => "taskalisk/repository-holds-preview/1",
            Self::WeightedCriticalPath => "taskalisk/weighted-critical-path/1",
            Self::CrossRepositoryPullRequests => "taskalisk/cross-repository-pull-requests/1",
            Self::LifecycleAudit => "taskalisk/lifecycle-audit/1",
        }
    }

    /// Resolves a supported exact identity.
    #[must_use]
    pub fn named(id: &str) -> Option<Self> {
        [
            Self::V2,
            Self::V3,
            Self::V4,
            Self::UnconditionalHoldPreview,
            Self::CompletedPrerequisitesPreview,
            Self::RepositoryHoldsPreview,
            Self::WeightedCriticalPath,
            Self::CrossRepositoryPullRequests,
            Self::LifecycleAudit,
        ]
        .into_iter()
        .find(|profile| profile.id() == id)
    }
}

/// Plans over the observations a forge answers with.
///
/// # Errors
///
/// [`Missing`] when the run reads an observation that was not recorded
/// (bundle rule OB5): the evidence is unusable and no outcome is given.
pub fn plan<F: Forge + ?Sized>(parameters: &Parameters, forge: &F) -> Result<Outcome, Missing> {
    plan_with_profile(parameters, forge, PlanningProfile::V2)
}

/// Plans over the same observations under a selected profile.
///
/// # Errors
/// Returns [`Missing`] when a required observation was not recorded.
pub fn plan_with_profile<F: Forge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    profile: PlanningProfile,
) -> Result<Outcome, Missing> {
    plan_with_alias_evaluation(parameters, forge, profile, None)
}

pub fn plan_with_alias_evaluation<'a, F: Forge + ?Sized>(
    parameters: &'a Parameters,
    forge: &'a F,
    profile: PlanningProfile,
    aliases: Option<&'a mut AliasEvaluation>,
) -> Result<Outcome, Missing> {
    if parameters.trust.policy != TRUST_POLICY {
        return Ok(Outcome::Rejected(Rejection::UnknownPolicy(
            parameters.trust.policy.clone(),
        )));
    }
    let mut roots = Vec::new();
    for text in &parameters.roots {
        let Some(root) = IssueRef::parse(text) else {
            return Ok(Outcome::Rejected(Rejection::RootNotAReference(
                text.clone(),
            )));
        };
        if !parameters.read_scope.contains(&Repo::of(&root)) {
            return Ok(Outcome::Rejected(Rejection::RootOutsideScope(root)));
        }
        roots.push(root);
    }
    match Run::new(parameters, forge, aliases).execute(roots, profile) {
        Ok(outcome) => Ok(outcome),
        Err(Undecided::Unavailable(unavailable)) => Ok(Outcome::Incomplete {
            unavailable,
            cause: None,
        }),
        Err(Undecided::NotFound(unavailable, cause)) => Ok(Outcome::Incomplete {
            unavailable,
            cause: Some(cause),
        }),
        Err(Undecided::Missing(missing)) => Err(missing),
    }
}

fn value<T>(slot: Observed<T>) -> Result<T, Undecided> {
    match slot {
        Observed::Value(v) => Ok(v),
        Observed::Unavailable(why) => Err(Undecided::Unavailable(why)),
    }
}

/// What the fields of a document say, read whether or not it is valid
/// (rule D8): an invalid document is still walked, and is still a node.
#[derive(Clone, Debug, Default)]
struct Reading {
    kind: Option<Kind>,
    declared_format: Option<FormatVersion>,
    /// `.blocked_by` of a task: its references, without the issue's own
    /// address, in written order.
    blocked_by: Vec<IssueRef>,
    /// `.children` of a container, likewise.
    children: Vec<IssueRef>,
    status: Option<Status>,
    /// The decoded `.deferred` reason of a valid document.
    deferred: Option<String>,
    holds: BTreeSet<String>,
    meters: Vec<MeterClaim>,
    task_type: Option<TaskType>,
    size_hours: Option<u32>,
}

impl Reading {
    fn of(parsed: &Parse, address: &IssueRef) -> Self {
        let Parse::Block(block) = parsed else {
            return Self::default();
        };
        let one = |key: &str| match block.slot(key) {
            Slot::One(value) => Some(value),
            Slot::Repeated | Slot::Absent => None,
        };
        let refs = |key: &str| match one(key) {
            Some(Value::List(items)) => items
                .iter()
                .filter_map(|i| IssueRef::parse(i))
                .filter(|r| r != address)
                .collect(),
            _ => Vec::new(),
        };
        let kind = match one(".kind") {
            Some(Value::String(text)) => Kind::parse(text),
            _ => None,
        };
        let status = match one(".status") {
            Some(Value::String(text)) => Status::parse(text),
            _ => None,
        };
        let holds = match one(".holds") {
            Some(Value::List(items)) => items.iter().filter(|i| !i.is_empty()).cloned().collect(),
            _ => BTreeSet::new(),
        };
        let task_type = match one(".type") {
            Some(Value::String(text)) => TaskType::parse(text),
            _ => None,
        };
        // L4: a size from 1 to MAX_NUMBER; any other value is no size.
        let size_hours = match one(".size_hours") {
            Some(Value::Integer(n)) => n
                .to_i64()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| (1..=MAX_NUMBER).contains(n)),
            _ => None,
        };
        let meters = match one(".meters") {
            Some(Value::List(items)) => items.iter().filter_map(|i| MeterClaim::parse(i)).collect(),
            _ => Vec::new(),
        };
        Self {
            kind,
            declared_format: FormatVersion::declared(parsed),
            blocked_by: if kind == Some(Kind::Task) {
                refs(".blocked_by")
            } else {
                Vec::new()
            },
            children: if kind == Some(Kind::Container) {
                refs(".children")
            } else {
                Vec::new()
            },
            status,
            deferred: None,
            holds,
            meters,
            task_type,
            size_hours,
        }
    }

    /// The references rule D8 adds to the closure.
    fn names(&self) -> impl Iterator<Item = &IssueRef> {
        self.blocked_by.iter().chain(self.children.iter())
    }
}

/// What a visited reference turned out to be.
enum Visit {
    /// Outside the read scope; never read (D3).
    OutOfScope,
    /// A pull request (D4).
    PullRequest,
    /// Transferred (D5).
    Transferred,
    /// Not admitted (D6), with why (AD8).
    Untrusted(Box<Issue>, NotAdmitted),
    /// Admitted, with no frontmatter block (D7).
    NoDocument(Box<Issue>),
    /// Admitted, with a document (D8).
    Document(Box<Document>),
}

enum IssueHeader {
    Visited(Visit),
    Trusted(Box<Issue>),
}

/// An admitted issue that holds a document.
struct Document {
    issue: Issue,
    judgement: Judgement,
    reading: Reading,
}

/// For each issue, the number and draft slot of each admitted pull request
/// that closes it (S1). A slot is read only where S2 needs it (I5).
type Linked = BTreeMap<IssueRef, Vec<(Repo, u64, Observed<bool>)>>;

/// The closure of a run (D2): every reference visited, and the documents
/// that name each one.
struct Closure {
    has_roots: bool,
    seeds: BTreeSet<IssueRef>,
    visits: BTreeMap<IssueRef, Visit>,
    /// The references visited, in the order read.
    order: Vec<IssueRef>,
    /// The documents that name each reference, in the order read, once per
    /// mention (a document that names it twice appears twice).
    naming: BTreeMap<IssueRef, Vec<IssueRef>>,
}

impl Closure {
    fn open_task_repositories(&self) -> BTreeSet<Repo> {
        self.visits
            .iter()
            .filter_map(|(reference, visit)| match visit {
                Visit::Document(document)
                    if document.issue.state == IssueState::Open
                        && document.reading.kind == Some(Kind::Task) =>
                {
                    Some(Repo::of(reference))
                }
                _ => None,
            })
            .collect()
    }

    /// A seed that no document read in the run names (D6, D7).
    fn unnamed_seed(&self, reference: &IssueRef) -> bool {
        self.seeds.contains(reference) && self.naming.get(reference).is_none_or(Vec::is_empty)
    }

    /// F5: the issues that receive the D3 or D5 finding about a reference:
    /// each document that names it, or the reference itself when it is a
    /// root that no document names. A seed of the home listing is not a
    /// root: unnamed, it gives no finding (D5).
    fn namers(&self, reference: &IssueRef) -> Vec<IssueRef> {
        match self.naming.get(reference) {
            Some(by) => {
                let mut namers = by.clone();
                namers.sort();
                namers.dedup();
                namers
            }
            None if self.has_roots && self.seeds.contains(reference) => vec![reference.clone()],
            None => Vec::new(),
        }
    }
}

struct Run<'a, F: Forge + ?Sized> {
    parameters: &'a Parameters,
    forge: &'a F,
    admission: Admission<'a, F>,
    aliases: Option<&'a mut AliasEvaluation>,
}

impl<'a, F: Forge + ?Sized> Run<'a, F> {
    fn new(
        parameters: &'a Parameters,
        forge: &'a F,
        aliases: Option<&'a mut AliasEvaluation>,
    ) -> Self {
        Self {
            parameters,
            forge,
            aliases,
            admission: Admission::new(
                forge,
                &parameters.read_scope,
                &parameters.trust.logins,
                parameters.trust.codeowners,
            ),
        }
    }

    /// Discovery reads every observation the rules reach before it decides
    /// that the run cannot go on: one lookup that cannot be made does not
    /// stop the others (D1, D2, I4), so neither the order of the roots nor
    /// that of discovery changes the result, and a missing slot is never
    /// hidden by an unavailable one (OB5).
    fn execute(
        mut self,
        roots: Vec<IssueRef>,
        profile: PlanningProfile,
    ) -> Result<Outcome, Undecided> {
        let has_roots = !roots.is_empty();
        let mut gaps = Gaps::default();
        // D1: the seeds.
        let mut seeds = if has_roots {
            roots
        } else {
            gaps.note(lookup(self.forge.home_open_issues()))
                .unwrap_or_default()
        };
        if !has_roots && let Some(aliases) = &self.aliases {
            for seed in &mut seeds {
                *seed = aliases.canonical_issue(seed);
            }
        }
        let home = self.parameters.home.clone();
        let mut linked = Linked::new();
        let mut untrusted_pull_requests = Vec::new();
        let mut unavailable_prs = Vec::new();
        let inventory = |slot: Lookup<Vec<PullRequest>>, unavailable: &mut Vec<String>| {
            if profile == PlanningProfile::LifecycleAudit
                && let Ok(Observed::Unavailable(reason)) = &slot
            {
                unavailable.push(reason.clone());
                Ok(Observed::Value(Vec::new()))
            } else {
                slot
            }
        };
        let home_pulls = inventory(self.forge.home_open_pull_requests(), &mut unavailable_prs);
        self.link_pull_requests(
            home_pulls,
            &home,
            &mut linked,
            &mut untrusted_pull_requests,
            &mut gaps,
        );
        let closure = self.closure(seeds, has_roots, &mut gaps, profile.latest_format());
        if profile.reads_repository_pulls() {
            for repo in closure
                .open_task_repositories()
                .into_iter()
                .filter(|repo| *repo != home)
            {
                let pulls = inventory(
                    self.forge.repository_open_pull_requests(&repo),
                    &mut unavailable_prs,
                );
                self.link_pull_requests(
                    pulls,
                    &repo,
                    &mut linked,
                    &mut untrusted_pull_requests,
                    &mut gaps,
                );
            }
        }
        gaps.check()?;
        let mut assembly =
            Assembly::new(&closure, untrusted_pull_requests, profile.latest_format());
        assembly.prerequisites(profile);
        assembly.statuses(&linked, &self.parameters.home, profile)?;
        if profile == PlanningProfile::LifecycleAudit {
            let local = value(self.forge.lifecycle_local()?)?;
            crate::lifecycle_audit::apply(&mut assembly.graph, &home, local, &unavailable_prs);
        }
        Ok(assembly.outcome())
    }

    /// I4 and AD9: for each issue, the draft slots of the admitted pull
    /// requests that close it; and those not admitted, with why, each once,
    /// in the order observed.
    fn link_pull_requests(
        &mut self,
        pulls: Lookup<Vec<PullRequest>>,
        repository: &Repo,
        linked: &mut Linked,
        untrusted: &mut Vec<UntrustedPullRequest>,
        gaps: &mut Gaps,
    ) {
        let pulls = gaps.note(lookup(pulls)).unwrap_or_default();
        for pull in pulls {
            if pull.closes.is_empty() {
                continue;
            }
            let permission = if self.aliases.is_some()
                && (pull.repository != *repository
                    || pull
                        .head_repository
                        .as_ref()
                        .is_some_and(|head| head != repository))
            {
                Ok(Some(PullNotAdmitted::NotSameRepository))
            } else {
                self.admission.pull_request_not_admitted(&pull, repository)
            };
            match gaps.note(permission) {
                Some(None) => {
                    let mut closes = pull.closes;
                    if let Some(aliases) = &self.aliases {
                        let mut seen = BTreeSet::new();
                        closes.retain_mut(|closed| {
                            *closed = aliases.canonical_issue(closed);
                            seen.insert(closed.clone())
                        });
                    }
                    for closed in closes {
                        linked.entry(closed).or_default().push((
                            repository.clone(),
                            pull.number,
                            pull.draft.clone(),
                        ));
                    }
                }
                Some(Some(reason))
                    if !untrusted
                        .iter()
                        .any(|u| u.repository == *repository && u.number == pull.number) =>
                {
                    untrusted.push(UntrustedPullRequest {
                        repository: pull.repository.clone(),
                        number: pull.number,
                        author: pull.author.as_ref().map(|a| a.login.clone()),
                        cross_repository: pull.cross_repository,
                        closes: pull.closes.clone(),
                        reason,
                    });
                }
                Some(Some(_)) | None => {}
            }
        }
    }

    /// D2: visits the seeds and every reference D8 adds, each once. A
    /// reference whose visit cannot be decided is noted in `gaps` and adds
    /// nothing; discovery goes on with the rest.
    fn closure(
        &mut self,
        seeds: Vec<IssueRef>,
        has_roots: bool,
        gaps: &mut Gaps,
        latest: FormatVersion,
    ) -> Closure {
        let mut closure = Closure {
            has_roots,
            seeds: seeds.iter().cloned().collect(),
            visits: BTreeMap::new(),
            order: Vec::new(),
            naming: BTreeMap::new(),
        };
        let mut seen = BTreeSet::new();
        let mut next_wave = seeds;
        while !next_wave.is_empty() {
            let wave: Vec<_> = std::mem::take(&mut next_wave)
                .into_iter()
                .filter(|reference| seen.insert(reference.clone()))
                .collect();
            let in_scope: Vec<_> = wave
                .iter()
                .filter(|reference| self.parameters.read_scope.contains(&Repo::of(reference)))
                .cloned()
                .collect();
            self.forge.prepare_issues(&in_scope);
            let headers: Vec<_> = wave
                .into_iter()
                .filter_map(|reference| {
                    gaps.note(self.visit_header(&reference))
                        .map(|header| (reference, header))
                })
                .collect();
            let trusted: Vec<_> = headers
                .iter()
                .filter(|(_, header)| matches!(header, IssueHeader::Trusted(_)))
                .map(|(reference, _)| reference.clone())
                .collect();
            self.forge.prepare_bodies(&trusted);
            for (reference, header) in headers {
                let visit = match header {
                    IssueHeader::Visited(visit) => visit,
                    IssueHeader::Trusted(issue) => {
                        let Some(visit) = gaps.note(self.visit_body(&reference, *issue, latest))
                        else {
                            continue;
                        };
                        visit
                    }
                };
                if let Visit::Document(document) = &visit {
                    for name in document.reading.names() {
                        closure
                            .naming
                            .entry(name.clone())
                            .or_default()
                            .push(reference.clone());
                        next_wave.push(name.clone());
                    }
                }
                closure.order.push(reference.clone());
                closure.visits.insert(reference, visit);
            }
        }
        closure
    }

    /// D3 to D6 for one reference, through the author trust check.
    fn visit_header(&mut self, reference: &IssueRef) -> Result<IssueHeader, Undecided> {
        let repo = Repo::of(reference);
        if !self.parameters.read_scope.contains(&repo) {
            return Ok(IssueHeader::Visited(Visit::OutOfScope));
        }
        // D10 to D13: a reference that resolves to no issue is unavailable,
        // with the cause its slot records, if any (OB17).
        let issue = match self.forge.issue(reference)? {
            Observed::Value(issue) => issue,
            Observed::Unavailable(why) => {
                return Err(match self.forge.not_found(reference) {
                    Some(not_found) => Undecided::NotFound(
                        why,
                        Cause {
                            not_found,
                            reference: reference.clone(),
                        },
                    ),
                    None => Undecided::Unavailable(why),
                });
            }
        };
        if issue.pull_request {
            return Ok(IssueHeader::Visited(Visit::PullRequest));
        }
        if issue.address != *reference {
            return Ok(IssueHeader::Visited(Visit::Transferred));
        }
        let author = issue.author.as_ref();
        if let Some(why) =
            self.admission
                .distrust(author, &repo, issue.author_association.as_deref())?
        {
            let reason = NotAdmitted::Author(Distrusted {
                login: author.map(|a| a.login.clone()),
                why,
            });
            return Ok(IssueHeader::Visited(Visit::Untrusted(
                Box::new(issue),
                reason,
            )));
        }
        Ok(IssueHeader::Trusted(Box::new(issue)))
    }

    /// D6 to D8 after trusted author admission (C15).
    fn visit_body(
        &mut self,
        reference: &IssueRef,
        issue: Issue,
        latest: FormatVersion,
    ) -> Result<Visit, Undecided> {
        let body = value(self.forge.body(reference)?)?;
        let editors =
            self.admission
                .untrusted_editors(issue.author.as_ref(), &body, &Repo::of(reference))?;
        if !editors.is_empty() {
            return Ok(Visit::Untrusted(
                Box::new(issue),
                NotAdmitted::Editors(editors),
            ));
        }
        // One parse serves both the judgement and the reading.
        let mut parsed = parse(&body.text);
        if let Some(aliases) = &mut self.aliases {
            aliases.canonicalize_document(reference, &mut parsed);
        }
        let judgement = judge_through(&parsed, Some(&issue.address), latest);
        if judgement == Judgement::NoDocument {
            return Ok(Visit::NoDocument(Box::new(issue)));
        }
        let mut reading = Reading::of(&parsed, &issue.address);
        reading.deferred = match &judgement {
            Judgement::Valid { record, .. } => record.deferred.clone(),
            _ => None,
        };
        Ok(Visit::Document(Box::new(Document {
            issue,
            judgement,
            reading,
        })))
    }
}

/// The graph as it is assembled from a closure, with the findings so far
/// and what each node was read from.
struct Assembly<'c> {
    graph: Graph,
    findings: BTreeSet<Finding>,
    readings: BTreeMap<IssueRef, &'c Reading>,
    issues: BTreeMap<IssueRef, &'c Issue>,
    /// The X3 edges, in the order of `Outcome::Invalid::unknown`.
    unknown: Vec<Edge>,
}

impl<'c> Assembly<'c> {
    /// D3 to D9 and G1: the nodes, containers and lists, and the findings
    /// of discovery and of each document.
    fn new(
        closure: &'c Closure,
        untrusted_pull_requests: Vec<UntrustedPullRequest>,
        latest: FormatVersion,
    ) -> Self {
        let mut a = Self {
            graph: Graph {
                untrusted_pull_requests: untrusted_pull_requests.iter().map(|p| p.number).collect(),
                untrusted_pull_request_order: untrusted_pull_requests
                    .iter()
                    .map(|p| p.number)
                    .collect(),
                untrusted_pull_request_reasons: untrusted_pull_requests,
                visit_order: closure.order.clone(),
                ..Graph::default()
            },
            findings: BTreeSet::new(),
            unknown: Vec::new(),
            readings: BTreeMap::new(),
            issues: BTreeMap::new(),
        };
        for (reference, visit) in &closure.visits {
            match visit {
                Visit::OutOfScope => a.about(closure, reference, Rule::D3),
                Visit::Transferred => a.about(closure, reference, Rule::D5),
                Visit::PullRequest => a.finding(reference, Rule::D4, None),
                Visit::Untrusted(issue, reason) => {
                    a.graph.untrusted.insert(reference.clone());
                    a.graph.untrusted_issue_reasons.insert(
                        reference.clone(),
                        UntrustedIssue {
                            closed: issue.state == IssueState::Closed,
                            author: issue.author.as_ref().map(|x| x.login.clone()),
                            reason: reason.clone(),
                        },
                    );
                    if !closure.unnamed_seed(reference) {
                        a.opaque(closure, reference, issue, true);
                    }
                }
                Visit::NoDocument(issue) => {
                    if !closure.has_roots && closure.unnamed_seed(reference) {
                        a.graph.unmodeled.insert(reference.clone());
                    } else {
                        a.opaque(closure, reference, issue, false);
                    }
                }
                Visit::Document(document) => a.document(reference, document, latest),
            }
        }
        a
    }

    fn finding(&mut self, subject: &IssueRef, rule: Rule, concerns: Option<&IssueRef>) {
        self.findings
            .insert(Finding::new(subject.clone(), rule, concerns.cloned()));
    }

    /// A D3 or D5 finding about `reference`, to each issue F5 names.
    fn about(&mut self, closure: &Closure, reference: &IssueRef, rule: Rule) {
        for subject in closure.namers(reference) {
            self.finding(&subject, rule, Some(reference));
        }
    }

    fn opaque(
        &mut self,
        closure: &Closure,
        reference: &IssueRef,
        issue: &'c Issue,
        untrusted: bool,
    ) {
        self.close_reason(reference, issue);
        self.graph.nodes.insert(
            reference.clone(),
            Node {
                complete: issue.state == IssueState::Closed,
                opaque: true,
                untrusted,
                named_by: closure.naming.get(reference).cloned().unwrap_or_default(),
                ..Node::default()
            },
        );
        self.issues.insert(reference.clone(), issue);
    }

    /// Records the close reason of a closed node's issue.
    fn close_reason(&mut self, reference: &IssueRef, issue: &Issue) {
        if issue.state == IssueState::Closed {
            self.graph.close_reasons.insert(
                reference.clone(),
                CloseReason::of(issue.state_reason.as_deref()),
            );
        }
    }

    fn document(&mut self, reference: &IssueRef, document: &'c Document, latest: FormatVersion) {
        let labels: Vec<Label> = match &document.judgement {
            Judgement::NoDocument => Vec::new(),
            Judgement::Valid { warnings, .. } => warnings.iter().copied().collect(),
            Judgement::Invalid(v) => v.violations.iter().copied().collect(),
        };
        for label in labels {
            self.findings.insert(Finding::document(
                reference.clone(),
                label,
                latest,
                document.reading.declared_format,
            ));
        }
        let reading = &document.reading;
        if reading.kind == Some(Kind::Container) {
            self.graph
                .containers
                .insert(reference.clone(), reading.children.clone());
            if document.issue.state == IssueState::Closed {
                self.graph.closed_containers.insert(reference.clone());
            }
            return;
        }
        self.close_reason(reference, &document.issue);
        self.graph.nodes.insert(
            reference.clone(),
            Node {
                complete: document.issue.state == IssueState::Closed,
                opaque: false,
                untrusted: false,
                status: None,
                declared_status: None,
                deferred: None,
                holds: reading.holds.clone(),
                meters: reading.meters.clone(),
                task_type: reading.task_type,
                size_hours: reading.size_hours,
                pull_requests: Vec::new(),
                named_by: Vec::new(),
            },
        );
        self.readings.insert(reference.clone(), reading);
        self.issues.insert(reference.clone(), &document.issue);
    }

    /// X2, X3 and G3, for each open task.
    fn prerequisites(&mut self, profile: PlanningProfile) {
        let tasks: Vec<(IssueRef, &Reading)> = self
            .readings
            .iter()
            .filter(|(id, _)| self.graph.nodes.get(*id).is_some_and(|n| !n.complete))
            .map(|(id, r)| (id.clone(), *r))
            .collect();
        for (task, reading) in tasks {
            let mut distinct = BTreeSet::new();
            for prerequisite in &reading.blocked_by {
                if distinct.insert(prerequisite) {
                    self.prerequisite(prerequisite, &task, profile);
                }
            }
        }
        // Each task's edges are in its `.blocked_by` order; a stable sort
        // puts the tasks in the order read.
        let read: BTreeMap<&IssueRef, usize> = self
            .graph
            .visit_order
            .iter()
            .enumerate()
            .map(|(i, id)| (id, i))
            .collect();
        let key = |e: &Edge| read.get(&e.to).copied().unwrap_or(usize::MAX);
        let mut order = std::mem::take(&mut self.graph.not_planned_order);
        order.sort_by_key(key);
        self.graph.not_planned_order = order;
        self.unknown.sort_by_key(key);
    }

    fn prerequisite(&mut self, prerequisite: &IssueRef, task: &IssueRef, profile: PlanningProfile) {
        if self.graph.containers.contains_key(prerequisite) {
            self.finding(task, Rule::X2, Some(prerequisite));
            return;
        }
        let Some(node) = self.graph.nodes.get(prerequisite) else {
            self.finding(task, Rule::X3, Some(prerequisite));
            self.unknown.push(Edge {
                from: prerequisite.clone(),
                to: task.clone(),
            });
            return;
        };
        let edge = Edge {
            from: prerequisite.clone(),
            to: task.clone(),
        };
        if !node.complete {
            self.graph.edges.insert(edge);
            return;
        }
        let close_reason = self.graph.close_reasons.get(prerequisite).copied();
        if profile == PlanningProfile::CompletedPrerequisitesPreview
            && close_reason != Some(CloseReason::Completed)
        {
            self.graph.closed_unsatisfied.insert(edge);
            return;
        }
        if close_reason == Some(CloseReason::NotPlanned)
            && self.graph.not_planned.insert(edge.clone())
        {
            self.graph.not_planned_order.push(edge.clone());
        }
        self.graph.satisfied.insert(edge);
    }

    /// S1 and S2: the status of each open node, from the draft flags of the
    /// admitted pull requests that close it. Those flags are read here, and
    /// only here: an unavailable one makes the run incomplete (I5).
    /// Every linked draft flag is read, including when v3 defers the task (I8).
    /// Of those unavailable, the least reason is reported (OB16).
    fn statuses(
        &mut self,
        linked: &Linked,
        home: &Repo,
        profile: PlanningProfile,
    ) -> Result<(), Undecided> {
        let mut gaps = Gaps::default();
        for (id, node) in &mut self.graph.nodes {
            if node.complete {
                continue;
            }
            let mut pulls = Vec::new();
            let is_task = self
                .readings
                .get(id)
                .is_some_and(|r| r.kind == Some(Kind::Task));
            let in_pr_scope =
                Repo::of(id) == *home || (profile.reads_repository_pulls() && is_task);
            if in_pr_scope && !node.untrusted {
                for (repository, number, slot) in linked.get(id).into_iter().flatten() {
                    if repository != home && !is_task {
                        continue;
                    }
                    if let Some(draft) = gaps.note(value(slot.clone())) {
                        pulls.push(LinkedPullRequest {
                            repository: repository.clone(),
                            number: *number,
                            draft,
                        });
                    }
                }
            }
            let drafts: Vec<bool> = pulls.iter().map(|p| p.draft).collect();
            node.pull_requests = pulls;
            let reading = self.readings.get(id);
            let declared = reading.and_then(|r| r.status);
            node.declared_status = declared;
            node.deferred = reading.filter(|_| is_task).and_then(|r| r.deferred.clone());
            let held = match profile {
                PlanningProfile::V3 | PlanningProfile::V4 | PlanningProfile::LifecycleAudit => {
                    is_task
                        && reading.is_some_and(|r| {
                            r.deferred.is_some() || r.status == Some(Status::Blocked)
                        })
                }
                PlanningProfile::UnconditionalHoldPreview => declared == Some(Status::Blocked),
                _ => false,
            };
            node.status = Some(if held {
                NodeStatus::Blocked
            } else if drafts.iter().any(|draft| !draft) {
                NodeStatus::InReview
            } else if !drafts.is_empty() {
                NodeStatus::Wip
            } else if node.opaque {
                NodeStatus::Blocked
            } else {
                match declared {
                    Some(Status::Active) => NodeStatus::InProgress,
                    Some(Status::Parked) => NodeStatus::Parked,
                    Some(Status::Blocked) => NodeStatus::Blocked,
                    None => NodeStatus::Open,
                }
            });
        }
        gaps.check()
    }

    /// G4, G5, Q1 and F1.
    fn outcome(mut self) -> Outcome {
        let indexed = Indexed::of(&self.graph);
        let (order, cyclic) = indexed.kahn();
        for node in &cyclic {
            self.finding(node, Rule::G4, None);
        }
        let unresolved = self
            .findings
            .iter()
            .any(|f| f.code() == Rule::X3.code() || f.code() == Rule::G4.code());
        let redundant = if cyclic.is_empty() {
            indexed.redundant(&order)
        } else {
            BTreeSet::new()
        };
        let mut graph = self.graph;
        graph.redundant = redundant;
        let targets: BTreeSet<&IssueRef> = graph
            .edges
            .iter()
            .chain(&graph.closed_unsatisfied)
            .map(|edge| &edge.to)
            .collect();
        graph.ready = graph
            .nodes
            .iter()
            .filter(|(id, n)| !n.complete && !targets.contains(id))
            .map(|(id, _)| id.clone())
            .collect();
        let findings = self.findings;
        if findings.iter().any(|f| f.severity() == Severity::Error) {
            Outcome::Invalid {
                findings,
                discovered: graph.discovered(),
                graph: (!unresolved).then_some(graph),
                unknown: self.unknown,
            }
        } else {
            Outcome::Planned { findings, graph }
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How many times this thread's reductions built descendant sets (G5).
    pub(crate) static DESCENDANT_SETS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The open nodes and the edges between them, by position, for Kahn's
/// algorithm (G4) and the reduction (G5).
pub struct Indexed {
    pub ids: Vec<IssueRef>,
    pub children: Vec<Vec<usize>>,
    in_degree: Vec<usize>,
}

impl Indexed {
    pub fn of(graph: &Graph) -> Self {
        let ids: Vec<IssueRef> = graph
            .nodes
            .iter()
            .filter(|(_, n)| !n.complete)
            .map(|(id, _)| id.clone())
            .collect();
        let position: BTreeMap<&IssueRef, usize> =
            ids.iter().enumerate().map(|(i, id)| (id, i)).collect();
        let mut children = vec![Vec::new(); ids.len()];
        let mut in_degree = vec![0; ids.len()];
        for edge in &graph.edges {
            // Every edge joins two open nodes (G3); `edges` holds each once.
            if let (Some(&from), Some(&to)) = (position.get(&edge.from), position.get(&edge.to)) {
                children[from].push(to);
                in_degree[to] += 1;
            }
        }
        Self {
            ids,
            children,
            in_degree,
        }
    }

    /// Kahn's algorithm: the open nodes in a topological order, and (G4)
    /// those left after repeatedly removing every node with no incoming
    /// edge: the members of every cycle and every node downstream of one.
    pub fn kahn(&self) -> (Vec<usize>, BTreeSet<IssueRef>) {
        let mut in_degree = self.in_degree.clone();
        let mut sources: Vec<usize> = (0..self.ids.len()).filter(|&i| in_degree[i] == 0).collect();
        let mut order = Vec::with_capacity(self.ids.len());
        while let Some(u) = sources.pop() {
            order.push(u);
            for &v in &self.children[u] {
                in_degree[v] -= 1;
                if in_degree[v] == 0 {
                    sources.push(v);
                }
            }
        }
        let left = (0..self.ids.len())
            .filter(|&i| in_degree[i] > 0)
            .map(|i| self.ids[i].clone())
            .collect();
        (order, left)
    }

    /// G5, for an acyclic graph with this topological order: `(u, v)` is
    /// redundant when `v` descends from another child of `u`. Descendant
    /// sets are bit sets built in reverse topological order.
    fn redundant(&self, order: &[usize]) -> BTreeSet<Edge> {
        // An edge `(u, v)` is redundant only through another child of `u`.
        // With no node of two children there is none, and the descendant
        // sets, n² bits, are not worth building.
        if self.children.iter().all(|children| children.len() < 2) {
            return BTreeSet::new();
        }
        #[cfg(test)]
        DESCENDANT_SETS.with(|built| built.set(built.get() + 1));
        let words = self.ids.len().div_ceil(64);
        let mut descendants = vec![vec![0_u64; words]; self.ids.len()];
        for &u in order.iter().rev() {
            let mut set = vec![0_u64; words];
            for &c in &self.children[u] {
                set[c / 64] |= 1 << (c % 64);
                for (word, child_word) in set.iter_mut().zip(&descendants[c]) {
                    *word |= child_word;
                }
            }
            descendants[u] = set;
        }
        let mut redundant = BTreeSet::new();
        for (u, children) in self.children.iter().enumerate() {
            // What the children of `u` reach; a child is never its own
            // descendant in an acyclic graph.
            let mut below = vec![0_u64; words];
            for &c in children {
                for (word, child_word) in below.iter_mut().zip(&descendants[c]) {
                    *word |= child_word;
                }
            }
            for &v in children {
                if below[v / 64] & (1 << (v % 64)) != 0 {
                    redundant.insert(Edge {
                        from: self.ids[u].clone(),
                        to: self.ids[v].clone(),
                    });
                }
            }
        }
        redundant
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    use std::time::{Duration, Instant};

    use super::{DESCENDANT_SETS, Edge, LinkedPullRequest, NodeStatus, Outcome, plan};
    use crate::forge::{Forge, Observations, RecordedForge};
    use crate::observation::{
        Actor, Body, CodeownersFile, Issue, IssueState, Lookup, Missing, Observed, Parameters,
        PullRequest, ReadScope, Repo, TRUST_POLICY, TrustParameters,
    };
    use crate::record::TaskType;
    use crate::reference::IssueRef;

    fn reference(text: &str) -> IssueRef {
        IssueRef::parse(text).expect("a reference")
    }

    fn parameters(roots: &[&str]) -> Parameters {
        Parameters {
            home: Repo::parse("o/r").expect("a repository"),
            roots: roots.iter().map(|r| (*r).to_owned()).collect(),
            read_scope: ReadScope {
                owners: BTreeSet::from(["o".to_owned()]),
                repositories: BTreeSet::new(),
            },
            trust: TrustParameters {
                policy: TRUST_POLICY.to_owned(),
                logins: Vec::new(),
                codeowners: false,
            },
            capacities: BTreeMap::new(),
        }
    }

    /// Records an open issue `address` by the owner, with the body `text`.
    fn owned(observations: &mut Observations, address: &str, text: &str) {
        let owner = Actor {
            login: "o".to_owned(),
            actor_type: "User".to_owned(),
        };
        observations.issues.insert(
            reference(address),
            Observed::Value(Issue {
                address: reference(address),
                pull_request: false,
                state: IssueState::Open,
                state_reason: None,
                author: Some(owner.clone()),
                author_association: Some("OWNER".to_owned()),
            }),
        );
        observations.bodies.insert(
            reference(address),
            Observed::Value(Body {
                text: text.to_owned(),
                editors: vec![Some(owner)],
            }),
        );
    }

    #[test]
    fn d7_a_root_without_frontmatter_is_an_opaque_node() {
        let mut observations = Observations {
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            ..Observations::default()
        };
        owned(&mut observations, "o/r#1", "Plain body.");
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert!(graph.unmodeled.is_empty());
        let node = &graph.nodes[&reference("o/r#1")];
        assert!(node.opaque);
        assert_eq!(node.status, Some(NodeStatus::Blocked));
        assert!(graph.dispatchable().is_empty());
    }

    /// A forge that answers from observations and counts each body read.
    struct Counting<'a> {
        inner: RecordedForge<'a>,
        bodies: RefCell<Vec<IssueRef>>,
    }

    impl Forge for Counting<'_> {
        fn home_open_issues(&self) -> Lookup<Vec<IssueRef>> {
            self.inner.home_open_issues()
        }
        fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>> {
            self.inner.home_open_pull_requests()
        }
        fn issue(&self, reference: &IssueRef) -> Lookup<Issue> {
            self.inner.issue(reference)
        }
        fn body(&self, reference: &IssueRef) -> Lookup<Body> {
            self.bodies.borrow_mut().push(reference.clone());
            self.inner.body(reference)
        }
        fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>> {
            self.inner.permission(repo, login)
        }
        fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>> {
            self.inner.codeowners(repo)
        }
    }

    /// Records an open issue `address` by a stranger, and its body when
    /// given.
    fn strangers(observations: &mut Observations, address: &str, body: Option<&str>) {
        let stranger = Actor {
            login: "stranger".to_owned(),
            actor_type: "User".to_owned(),
        };
        observations.issues.insert(
            reference(address),
            Observed::Value(Issue {
                address: reference(address),
                pull_request: false,
                state: IssueState::Open,
                state_reason: None,
                author: Some(stranger.clone()),
                author_association: Some("NONE".to_owned()),
            }),
        );
        if let Some(text) = body {
            observations.bodies.insert(
                reference(address),
                Observed::Value(Body {
                    text: text.to_owned(),
                    editors: vec![Some(stranger)],
                }),
            );
        }
    }

    #[test]
    fn c15_the_body_of_an_untrusted_issue_is_never_read() {
        let mut observations = tasks(vec![(1, task(1, &[2]))]);
        strangers(&mut observations, "o/r#2", Some(&task(2, &[])));
        let forge = Counting {
            inner: RecordedForge::new(&observations),
            bodies: RefCell::new(Vec::new()),
        };
        let outcome = plan(&parameters(&["o/r#1"]), &forge);
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert!(graph.untrusted.contains(&reference("o/r#2")));
        // The trusted issue's body is read through the port, once; the
        // stranger's never.
        assert_eq!(*forge.bodies.borrow(), vec![reference("o/r#1")]);
    }

    #[test]
    fn ob14_a_body_the_run_never_reads_need_not_be_recorded() {
        let mut observations = tasks(vec![(1, task(1, &[2]))]);
        strangers(&mut observations, "o/r#2", None);
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        assert!(
            matches!(outcome, Ok(Outcome::Planned { .. })),
            "got {outcome:?}"
        );
        // The body of a trusted issue the run reads is missing (OB5),
        // never empty.
        observations.bodies.remove(&reference("o/r#1"));
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        assert!(outcome.is_err(), "got {outcome:?}");
    }

    #[test]
    fn ob5_a_slot_that_was_not_recorded_gives_no_outcome() {
        let observations = Observations {
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            ..Observations::default()
        };
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        assert!(outcome.is_err(), "got {outcome:?}");
    }

    /// The body of an open task `o/r#n` with these prerequisites.
    fn task(n: u32, blocked_by: &[u32]) -> String {
        let items: Vec<String> = blocked_by.iter().map(|b| format!("o/r#{b}")).collect();
        format!(
            "```yaml\n.dag: issue-dag/2\n.id: o/r#{n}\n.kind: task\n.type: feature\n.blocked_by: [{}]\n```\n",
            items.join(", ")
        )
    }

    fn tasks(bodies: Vec<(u32, String)>) -> Observations {
        let mut observations = Observations {
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            ..Observations::default()
        };
        for (n, body) in bodies {
            owned(&mut observations, &format!("o/r#{n}"), &body);
        }
        observations
    }

    /// The bound the large graphs below must plan within. Wall-clock time
    /// depends on the machine's load, so the default suite checks only the
    /// graphs; the `perf_` tests, ignored by default, check the bound, and
    /// CI runs them in a release build as a job of their own.
    const LARGE_GRAPH_BOUND: Duration = Duration::from_secs(1);
    const LARGE: u32 = 5_000;

    #[test]
    fn a_chain_of_5000_tasks_plans() {
        chain_of_5000();
    }

    #[test]
    #[ignore = "wall-clock bound; run with --release --ignored"]
    fn perf_a_chain_of_5000_tasks_plans_within_the_bound() {
        let took = chain_of_5000();
        assert!(took < LARGE_GRAPH_BOUND, "a chain took {took:?}");
    }

    #[test]
    fn a_wide_graph_of_5000_tasks_plans() {
        wide_graph_of_5000();
    }

    #[test]
    #[ignore = "wall-clock bound; run with --release --ignored"]
    fn perf_a_wide_graph_of_5000_tasks_plans_within_the_bound() {
        let took = wide_graph_of_5000();
        assert!(took < LARGE_GRAPH_BOUND, "a wide graph took {took:?}");
    }

    #[test]
    fn g4_a_long_cycle_and_what_is_downstream_of_it_are_reported() {
        long_cycle();
    }

    #[test]
    #[ignore = "wall-clock bound; run with --release --ignored"]
    fn perf_g4_a_long_cycle_is_reported_within_the_bound() {
        let took = long_cycle();
        assert!(took < LARGE_GRAPH_BOUND, "a cycle took {took:?}");
    }

    /// Plans a chain of [`LARGE`] tasks, checks the graph, and returns how
    /// long the plan took.
    fn chain_of_5000() -> Duration {
        let observations = tasks(
            (1..=LARGE)
                .map(|n| {
                    let before: Vec<u32> = (n > 1).then(|| n - 1).into_iter().collect();
                    (n, task(n, &before))
                })
                .collect(),
        );
        let root = format!("o/r#{LARGE}");
        let start = Instant::now();
        let outcome = plan(&parameters(&[&root]), &RecordedForge::new(&observations));
        let took = start.elapsed();
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert_eq!(graph.nodes.len(), LARGE as usize);
        assert_eq!(graph.edges.len(), LARGE as usize - 1);
        assert!(graph.redundant.is_empty());
        assert_eq!(graph.ready, BTreeSet::from([reference("o/r#1")]));
        took
    }

    /// Plans a wide graph of [`LARGE`] tasks, checks it, and returns how
    /// long the plan took.
    fn wide_graph_of_5000() -> Duration {
        // o/r#1 blocks every middle task; the sink waits on all of them and
        // on o/r#1 too, an edge the reduction removes (G5).
        let sink = LARGE + 2;
        let mut bodies: Vec<(u32, String)> = vec![(1, task(1, &[]))];
        bodies.extend((2..=LARGE + 1).map(|n| (n, task(n, &[1]))));
        let all: Vec<u32> = (1..=LARGE + 1).collect();
        bodies.push((sink, task(sink, &all)));
        let observations = tasks(bodies);
        let root = format!("o/r#{sink}");
        let start = Instant::now();
        let outcome = plan(&parameters(&[&root]), &RecordedForge::new(&observations));
        let took = start.elapsed();
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert_eq!(graph.edges.len(), 2 * LARGE as usize + 1);
        assert_eq!(
            graph.redundant,
            BTreeSet::from([Edge {
                from: reference("o/r#1"),
                to: reference(&root),
            }])
        );
        assert_eq!(graph.ready, BTreeSet::from([reference("o/r#1")]));
        took
    }

    /// Plans a cycle of 3,000 tasks and one downstream of it, checks that
    /// G4 reports them all, and returns how long the plan took.
    fn long_cycle() -> Duration {
        // 1 <- 2 <- ... <- 3000 <- 1 is a cycle; 3001 waits on it.
        let n = 3_000;
        let mut bodies: Vec<(u32, String)> = (1..=n)
            .map(|i| (i, task(i, &[if i == 1 { n } else { i - 1 }])))
            .collect();
        bodies.push((n + 1, task(n + 1, &[n])));
        bodies.push((n + 2, task(n + 2, &[])));
        let observations = tasks(bodies);
        let roots = [format!("o/r#{}", n + 1), format!("o/r#{}", n + 2)];
        let start = Instant::now();
        let outcome = plan(
            &parameters(&[&roots[0], &roots[1]]),
            &RecordedForge::new(&observations),
        );
        let took = start.elapsed();
        let Ok(Outcome::Invalid {
            findings, graph, ..
        }) = outcome
        else {
            panic!("expected an invalid run, got {outcome:?}");
        };
        assert!(graph.is_none());
        let cyclic: BTreeSet<u32> = findings
            .iter()
            .filter(|f| f.code() == super::Rule::G4.code())
            .map(|f| f.subject.number())
            .collect();
        assert_eq!(cyclic, (1..=n + 1).collect());
        took
    }

    #[test]
    fn each_admitted_body_is_parsed_once() {
        // The judgement and the reading of a body share one parse.
        let observations = tasks(vec![
            (1, task(1, &[])),
            (2, task(2, &[1])),
            (3, task(3, &[2])),
        ]);
        crate::carrier::PARSES.with(|parses| parses.set(0));
        let outcome = plan(&parameters(&["o/r#3"]), &RecordedForge::new(&observations));
        assert!(
            matches!(outcome, Ok(Outcome::Planned { .. })),
            "{outcome:?}"
        );
        assert_eq!(crate::carrier::PARSES.with(std::cell::Cell::get), 3);
    }

    #[test]
    fn g5_descendant_sets_are_built_only_when_a_node_has_two_children() {
        // A chain cannot have a redundant edge, so the reduction builds no
        // descendant sets; a node with two children needs them.
        let chain = tasks(vec![
            (1, task(1, &[])),
            (2, task(2, &[1])),
            (3, task(3, &[2])),
        ]);
        DESCENDANT_SETS.with(|built| built.set(0));
        let outcome = plan(&parameters(&["o/r#3"]), &RecordedForge::new(&chain));
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert!(graph.redundant.is_empty());
        assert_eq!(DESCENDANT_SETS.with(std::cell::Cell::get), 0);

        // o/r#1 blocks o/r#2 and o/r#3, and o/r#2 blocks o/r#3 too.
        let fork = tasks(vec![
            (1, task(1, &[])),
            (2, task(2, &[1])),
            (3, task(3, &[1, 2])),
        ]);
        let outcome = plan(&parameters(&["o/r#3"]), &RecordedForge::new(&fork));
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert_eq!(
            graph.redundant,
            BTreeSet::from([Edge {
                from: reference("o/r#1"),
                to: reference("o/r#3"),
            }])
        );
        assert_eq!(DESCENDANT_SETS.with(std::cell::Cell::get), 1);
    }

    #[test]
    fn d5_a_transferred_listing_seed_that_no_document_names_has_no_finding() {
        // Without roots the seeds come from the home listing (D1). D5 and F5
        // give a transferred reference its own finding only when it is a
        // root that no document names; a listing seed is not a root.
        let mut observations = Observations {
            home_open_issues: Some(Observed::Value(vec![
                reference("o/r#1"),
                reference("o/r#5"),
            ])),
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            ..Observations::default()
        };
        owned(&mut observations, "o/r#1", &task(1, &[]));
        // o/r#5 now answers as o/r#9: it was transferred.
        owned(&mut observations, "o/r#9", "Moved here.");
        let moved = observations
            .issues
            .remove(&reference("o/r#9"))
            .expect("recorded");
        observations.issues.insert(reference("o/r#5"), moved);
        let outcome = plan(&parameters(&[]), &RecordedForge::new(&observations));
        let Ok(Outcome::Planned { findings, graph }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert!(findings.is_empty(), "got {findings:?}");
        assert_eq!(graph.ready, BTreeSet::from([reference("o/r#1")]));
    }

    /// Plans with these roots, in this order and reversed, and returns both
    /// results.
    fn both_orders(roots: &[&str], observations: &Observations) -> [Result<Outcome, Missing>; 2] {
        let reversed: Vec<&str> = roots.iter().rev().copied().collect();
        let forge = RecordedForge::new(observations);
        [
            plan(&parameters(roots), &forge),
            plan(&parameters(&reversed), &forge),
        ]
    }

    #[test]
    fn ob5_a_missing_root_is_not_hidden_by_an_unavailable_one() {
        // o/r#1 is unavailable; o/r#2 was not recorded. Both are seeds, so
        // both are read (D1, D2, I5) and the bundle is unusable (OB5),
        // whichever root comes first.
        let observations = Observations {
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            issues: BTreeMap::from([(
                reference("o/r#1"),
                Observed::Unavailable("HTTP 502".to_owned()),
            )]),
            ..Observations::default()
        };
        for outcome in both_orders(&["o/r#1", "o/r#2"], &observations) {
            assert!(outcome.is_err(), "got {outcome:?}");
        }
    }

    #[test]
    fn ob5_a_missing_prerequisite_is_not_hidden_by_an_unavailable_one() {
        // The root names o/r#2 (unavailable) and o/r#3 (not recorded).
        let mut observations = tasks(vec![(1, task(1, &[2, 3]))]);
        observations.issues.insert(
            reference("o/r#2"),
            Observed::Unavailable("HTTP 502".to_owned()),
        );
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        assert!(outcome.is_err(), "got {outcome:?}");
    }

    #[test]
    fn ob5_a_missing_root_is_not_hidden_by_an_unavailable_pull_request_admission() {
        // The pull request's author needs a permission lookup that is
        // unavailable; the root was not recorded.
        let mut closing = pull("o/r#1", Observed::Value(false));
        closing.author = Some(Actor {
            login: "carol".to_owned(),
            actor_type: "User".to_owned(),
        });
        let mut observations = Observations {
            home_open_pull_requests: Some(Observed::Value(vec![closing])),
            ..Observations::default()
        };
        observations.permissions.insert(
            Repo::parse("o/r").expect("repo"),
            BTreeMap::from([(
                "carol".to_owned(),
                Observed::Unavailable("HTTP 502".to_owned()),
            )]),
        );
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        assert!(outcome.is_err(), "got {outcome:?}");
    }

    #[test]
    fn d2_the_order_of_the_roots_does_not_change_the_result() {
        // Two unavailable roots with different reasons.
        let observations = Observations {
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            issues: BTreeMap::from([
                (
                    reference("o/r#1"),
                    Observed::Unavailable("first".to_owned()),
                ),
                (
                    reference("o/r#2"),
                    Observed::Unavailable("second".to_owned()),
                ),
            ]),
            ..Observations::default()
        };
        let [forward, backward] = both_orders(&["o/r#1", "o/r#2"], &observations);
        assert!(
            matches!(forward, Ok(Outcome::Incomplete { .. })),
            "got {forward:?}"
        );
        assert_eq!(forward, backward);
        // Two roots that were not recorded.
        let observations = Observations {
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            ..Observations::default()
        };
        let [forward, backward] = both_orders(&["o/r#1", "o/r#2"], &observations);
        assert!(forward.is_err(), "got {forward:?}");
        assert_eq!(forward, backward);
    }

    fn pull(closes: &str, draft: Observed<bool>) -> PullRequest {
        PullRequest {
            number: 8,
            repository: Repo::parse("o/r").expect("a repository"),
            head_repository: Repo::parse("o/r"),
            cross_repository: Some(false),
            author: Some(Actor {
                login: "o".to_owned(),
                actor_type: "User".to_owned(),
            }),
            draft,
            closes: vec![reference(closes)],
        }
    }

    #[test]
    fn i5_the_draft_flag_of_a_pull_request_closing_no_node_is_not_read() {
        let mut observations = tasks(vec![(1, task(1, &[]))]);
        observations.home_open_pull_requests = Some(Observed::Value(vec![pull(
            "o/r#9",
            Observed::Unavailable("not a boolean".to_owned()),
        )]));
        let mut owner = BTreeMap::new();
        owner.insert("o".to_owned(), Observed::Value(Some("admin".to_owned())));
        observations
            .permissions
            .insert(Repo::parse("o/r").expect("repo"), owner);
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        assert!(
            matches!(outcome, Ok(Outcome::Planned { .. })),
            "got {outcome:?}"
        );
        // The same flag on a pull request that closes an open node is read.
        observations.home_open_pull_requests = Some(Observed::Value(vec![pull(
            "o/r#1",
            Observed::Unavailable("not a boolean".to_owned()),
        )]));
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        assert!(
            matches!(outcome, Ok(Outcome::Incomplete { .. })),
            "got {outcome:?}"
        );
    }

    #[test]
    fn version_three_requires_the_draft_flag_of_a_pull_request_linked_to_a_deferred_task() {
        let deferred =
            task(1, &[]).replace(".dag: issue-dag/2", ".dag: issue-dag/3\n.deferred: Waiting");
        let mut observations = tasks(vec![(1, deferred)]);
        observations.home_open_pull_requests = Some(Observed::Value(vec![pull(
            "o/r#1",
            Observed::Unavailable("draft status is unavailable".to_owned()),
        )]));
        observations.permissions.insert(
            Repo::parse("o/r").expect("repo"),
            BTreeMap::from([("o".to_owned(), Observed::Value(Some("admin".to_owned())))]),
        );
        let outcome = super::plan_with_profile(
            &parameters(&["o/r#1"]),
            &RecordedForge::new(&observations),
            super::PlanningProfile::V3,
        );
        assert!(
            matches!(&outcome, Ok(Outcome::Incomplete { unavailable, .. }) if unavailable == "draft status is unavailable"),
            "got {outcome:?}"
        );
    }

    #[test]
    fn a_node_carries_its_type_and_size() {
        let sized = "```yaml\n.dag: issue-dag/2\n.id: o/r#2\n.kind: task\n.type: bug\n.blocked_by: []\n.size_hours: 3\n```\n";
        let observations = tasks(vec![(1, task(1, &[])), (2, sized.to_owned())]);
        let outcome = plan(
            &parameters(&["o/r#1", "o/r#2"]),
            &RecordedForge::new(&observations),
        );
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        let one = &graph.nodes[&reference("o/r#1")];
        assert_eq!(
            (one.task_type, one.size_hours),
            (Some(TaskType::Feature), None)
        );
        let two = &graph.nodes[&reference("o/r#2")];
        assert_eq!(
            (two.task_type, two.size_hours),
            (Some(TaskType::Bug), Some(3))
        );
    }

    /// Each complete node carries its close reason as [`CloseReason::of`]
    /// reads it (flyingrobots/taskalisk#277): `completed`, `not_planned`,
    /// and anything else, or none, unrecognised. An open node has none.
    #[test]
    fn a_complete_node_carries_its_normalised_close_reason() {
        let container = "```yaml\n.dag: issue-dag/2\n.id: o/r#9\n.kind: container\n.children: [o/r#1, o/r#2, o/r#3, o/r#4, o/r#5]\n```\n";
        let mut observations = tasks(vec![
            (9, container.to_owned()),
            (1, task(1, &[])),
            (2, task(2, &[])),
            (3, task(3, &[])),
            (4, "Plain body.".to_owned()),
            (5, task(5, &[])),
        ]);
        for (n, reason) in [
            (1, Some("completed")),
            (2, Some("not_planned")),
            (3, Some("duplicate")),
            (4, None),
        ] {
            if let Some(Observed::Value(issue)) =
                observations.issues.get_mut(&reference(&format!("o/r#{n}")))
            {
                issue.state = IssueState::Closed;
                issue.state_reason = reason.map(str::to_owned);
            }
        }
        let outcome = plan(&parameters(&["o/r#9"]), &RecordedForge::new(&observations));
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        let reasons: Vec<(String, &str)> = graph
            .close_reasons
            .iter()
            .map(|(id, reason)| (id.to_string(), reason.as_str()))
            .collect();
        assert_eq!(
            reasons,
            [
                ("o/r#1".to_owned(), "completed"),
                ("o/r#2".to_owned(), "not_planned"),
                ("o/r#3".to_owned(), "unrecognised"),
                ("o/r#4".to_owned(), "unrecognised"),
            ]
        );
    }

    #[test]
    fn the_graph_keeps_the_order_the_closure_read_references_in() {
        // The root container o/r#9 names o/r#2 before o/r#1; both are plain.
        let container = "```yaml\n.dag: issue-dag/2\n.id: o/r#9\n.kind: container\n.children: [o/r#2, o/r#1]\n```\n";
        let observations = tasks(vec![
            (9, container.to_owned()),
            (1, "Plain body.".to_owned()),
            (2, "Plain body.".to_owned()),
        ]);
        let outcome = plan(&parameters(&["o/r#9"]), &RecordedForge::new(&observations));
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert_eq!(
            graph.visit_order,
            vec![reference("o/r#9"), reference("o/r#2"), reference("o/r#1")]
        );
    }

    #[test]
    fn an_opaque_node_carries_the_documents_that_name_it_in_the_order_read() {
        // The root container o/r#9 names o/r#1 and o/r#2; o/r#1 waits on o/r#2,
        // which has no frontmatter. o/r#9 is read before o/r#1.
        let container = "```yaml\n.dag: issue-dag/2\n.id: o/r#9\n.kind: container\n.children: [o/r#1, o/r#2]\n```\n";
        let observations = tasks(vec![
            (9, container.to_owned()),
            (1, task(1, &[2])),
            (2, "Plain body.".to_owned()),
        ]);
        let outcome = plan(&parameters(&["o/r#9"]), &RecordedForge::new(&observations));
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        assert_eq!(
            graph.nodes[&reference("o/r#2")].named_by,
            vec![reference("o/r#9"), reference("o/r#1")]
        );
        assert_eq!(graph.nodes[&reference("o/r#1")].named_by, Vec::new());
    }

    #[test]
    fn an_opaque_node_has_no_type_and_no_size() {
        let observations = tasks(vec![(1, "Plain body.".to_owned())]);
        let outcome = plan(&parameters(&["o/r#1"]), &RecordedForge::new(&observations));
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        let node = &graph.nodes[&reference("o/r#1")];
        assert_eq!((node.task_type, node.size_hours), (None, None));
        assert_eq!(node.pull_requests, Vec::new());
    }

    #[test]
    fn v3_holds_deferred_tasks_even_with_linked_prs_and_removes_declared_ranking_bonuses() {
        let with_status = |number, state| {
            task(number, &[]).replace(
                ".blocked_by: []",
                &format!(".blocked_by: []\n.status: {state}"),
            )
        };
        let deferred = task(2, &[])
            .replace("issue-dag/2", "issue-dag/3")
            .replace(".blocked_by: []", ".blocked_by: []\n.deferred: Waiting");
        let mut observations = tasks(vec![
            (1, with_status(1, "blocked")),
            (2, deferred),
            (3, with_status(3, "active")),
            (4, with_status(4, "parked")),
            (5, task(5, &[2])),
        ]);
        let draft = pull("o/r#1", Observed::Value(true));
        let mut ready = pull("o/r#2", Observed::Value(false));
        ready.number = 9;
        observations.home_open_pull_requests = Some(Observed::Value(vec![draft, ready]));
        let repo = Repo::parse("o/r").expect("repo");
        observations.permissions.insert(
            repo,
            BTreeMap::from([("o".to_owned(), Observed::Value(Some("admin".to_owned())))]),
        );
        let params = parameters(&["o/r#1", "o/r#2", "o/r#3", "o/r#4", "o/r#5"]);
        let profile =
            super::PlanningProfile::named("issue-dag-planning/3").expect("version-three profile");
        let outcome =
            super::plan_with_profile(&params, &RecordedForge::new(&observations), profile);
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a mixed-version plan, got {outcome:?}");
        };
        for id in [reference("o/r#1"), reference("o/r#2")] {
            assert_eq!(graph.nodes[&id].status, Some(NodeStatus::Blocked));
            assert_eq!(graph.nodes[&id].pull_requests.len(), 1);
            assert!(graph.ready.contains(&id));
        }
        assert!(!graph.ready.contains(&reference("o/r#5")));
        // The node keeps the decoded reason; a task without one has none.
        assert_eq!(
            graph.nodes[&reference("o/r#2")].deferred.as_deref(),
            Some("Waiting")
        );
        assert_eq!(graph.nodes[&reference("o/r#1")].deferred, None);
        let ranking = crate::rank_with_profile(&graph, profile).expect("acyclic graph");
        assert_eq!(ranking.terms[&reference("o/r#3")].in_flight, 0);
        assert_eq!(ranking.terms[&reference("o/r#4")].parked, 0);
        assert_eq!(
            crate::select(&graph, &ranking, &params.capacities).selected,
            [reference("o/r#3"), reference("o/r#4")]
        );
    }

    #[test]
    fn s2_a_node_carries_the_admitted_pull_requests_that_close_it() {
        let mut observations = tasks(vec![(1, task(1, &[])), (2, task(2, &[]))]);
        let mut ready = pull("o/r#1", Observed::Value(false));
        ready.number = 9;
        let draft = pull("o/r#1", Observed::Value(true));
        observations.home_open_pull_requests = Some(Observed::Value(vec![draft, ready]));
        let mut owner = BTreeMap::new();
        owner.insert("o".to_owned(), Observed::Value(Some("admin".to_owned())));
        observations
            .permissions
            .insert(Repo::parse("o/r").expect("repo"), owner);
        let outcome = plan(
            &parameters(&["o/r#1", "o/r#2"]),
            &RecordedForge::new(&observations),
        );
        let Ok(Outcome::Planned { graph, .. }) = outcome else {
            panic!("expected a plan, got {outcome:?}");
        };
        let one = &graph.nodes[&reference("o/r#1")];
        assert_eq!(
            one.pull_requests,
            vec![
                LinkedPullRequest {
                    repository: Repo::parse("o/r").expect("repo"),
                    number: 8,
                    draft: true
                },
                LinkedPullRequest {
                    repository: Repo::parse("o/r").expect("repo"),
                    number: 9,
                    draft: false
                },
            ]
        );
        assert_eq!(one.status, Some(NodeStatus::InReview));
        assert_eq!(graph.nodes[&reference("o/r#2")].pull_requests, Vec::new());
    }
}
