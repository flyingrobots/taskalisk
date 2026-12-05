//! The edge edit (flyingrobots/taskalisk#1): the forge write port, the checks
//! an edit passes before any write, and the final reread (edge-edit
//! contract, rules E1 to E10).
//!
//! The write replaces the whole issue body (decision 0001, section 2): a
//! narrow logical edit does not narrow its effect. GitHub documents no
//! conditional update of an issue, so the reread before the write is an
//! optimistic check, not a lock (E8): an edit made between the reread and
//! the write can be lost, and a change to another issue after the checks
//! can make the graph invalid; the next plan reports it. Nothing restores
//! a body after a write, and a failed write is never retried (E9).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::admission::{Admission, Undecided, lookup};
use crate::carrier::{Parse, Slot, Value, parse};
use crate::finding::{Code, Finding, Rule, Severity};
use crate::forge::Forge;
use crate::observation::{
    Actor, Body, Cause, CodeownersFile, Issue, IssueState, Lookup, Missing, NotFound, Observed,
    Parameters, PullRequest, Repo,
};
use crate::plan::{Outcome, PlanningProfile, Rejection, plan_with_profile};
use crate::record::Kind;
use crate::reference::IssueRef;
use crate::repository_aliases::{
    AliasEvaluation, AliasRefusal, RepositoryAliasForge, RepositoryAliasInputs,
    plan_with_repository_aliases,
};
use crate::rewrite::{
    EdgeEdit, Refusal, Rewrite, rewrite_blocked_by_through, rewrite_resolved_blocked_by,
};

mod incomplete_baseline;
#[cfg(test)]
mod removal_sweep;

/// The forge write port: the one write an edge edit makes, and the account
/// it is made as.
pub trait ForgeWrite {
    /// Why a write failed. A failed write may still have been applied: the
    /// caller reports it and never retries or restores (E9).
    type Error;

    /// The account a write is made as (E7). Unavailable when it cannot be
    /// identified, such as for a token that cannot read its own account.
    fn writer(&self) -> Observed<Actor>;

    /// Replaces the whole body of `issue` with `body`, in one request.
    ///
    /// # Errors
    ///
    /// [`ForgeWrite::Error`] when the request failed or its answer was
    /// lost; whether the body changed is then unknown.
    fn replace_body(&self, issue: &IssueRef, body: &str) -> Result<(), Self::Error>;
}

/// What the final reread observed changed since the checks (E7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// The child no longer resolves to the issue it was: it is unavailable
    /// at its address, a pull request, or transferred.
    Address,
    /// Its body differs from the body the checks validated.
    Body,
    /// Its author or an editor of its body is no longer admitted.
    Trust,
}

/// Why an edge edit is refused. In every case nothing was written (E10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditRefusal {
    /// A reference the edit needs in the read scope is outside it (E2).
    OutOfScope(IssueRef),
    /// The child is a pull request (E3).
    PullRequest,
    /// The child was transferred to this address (E3).
    Transferred(IssueRef),
    /// The child, its author or an editor of its body, is not admitted
    /// (E3).
    Untrusted,
    /// The child's body cannot take the edit (E1, E3, E3a, E4).
    Document(Refusal),
    /// The edit closes a cycle (E6, E6a): the nodes of the plan with the
    /// edit that a cycle newly reaches.
    Cycle(Vec<IssueRef>),
    /// The plan with the edit has violations, references outside the
    /// scope or unknown prerequisites that the plan without it lacks (E6a).
    NewFindings(Vec<Finding>),
    /// The plan without the edit is incomplete, so there is no plan to
    /// compare with, and these error findings of the plan with the edit are
    /// not shown to be there already (E6). Whether the edit brings them in
    /// is not known.
    Uncompared(Vec<Finding>),
    /// The final reread observed a change (E7).
    Conflict(Conflict),
    /// An observation the checks need is unavailable (E10): the outcome is
    /// incomplete.
    Incomplete {
        /// Why, as the forge recorded it.
        unavailable: String,
        /// Which part of a reference was not found, when recorded, with
        /// that reference.
        cause: Option<Cause>,
    },
    /// An observation was not recorded (bundle rule OB5).
    Missing(Missing),
    /// A run parameter is invalid (profile rule I2).
    Rejected(Rejection),
}

impl From<Undecided> for EditRefusal {
    fn from(undecided: Undecided) -> Self {
        match undecided {
            Undecided::Unavailable(unavailable) => Self::Incomplete {
                unavailable,
                cause: None,
            },
            Undecided::NotFound(unavailable, cause) => Self::Incomplete {
                unavailable,
                cause: Some(cause),
            },
            Undecided::Missing(missing) => Self::Missing(missing),
        }
    }
}

impl From<Missing> for EditRefusal {
    fn from(missing: Missing) -> Self {
        Self::Missing(missing)
    }
}

/// An edit that passed the checks before the write (E1 to E6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    /// The child.
    pub child: IssueRef,
    /// The child's body as the checks read and validated it.
    pub body: Body,
    /// The new body; when it is unchanged nothing is written (E5).
    pub rewrite: Rewrite,
}

/// A forge that answers the child's body with a proposed text, and
/// otherwise as the forge it wraps: the closure with the edit applied in
/// memory (E6). Every body it answers is kept, for the cycle check.
pub struct Proposed<'a, F: Forge + ?Sized> {
    inner: &'a F,
    child: IssueRef,
    body: Option<String>,
    seed: bool,
    served: RefCell<BTreeMap<IssueRef, Body>>,
}

impl<'a, F: Forge + ?Sized> Proposed<'a, F> {
    /// The forge `inner` with the child's body replaced by `body`, or
    /// unchanged when `body` is `None`.
    #[must_use]
    pub fn new(inner: &'a F, child: &IssueRef, body: Option<String>) -> Self {
        Self {
            inner,
            child: child.clone(),
            body,
            seed: false,
            served: RefCell::new(BTreeMap::new()),
        }
    }

    /// Lists the child among the open home issues, so a run without roots
    /// reaches it even when the listing does not (E6).
    #[must_use]
    pub const fn seeding(mut self) -> Self {
        self.seed = true;
        self
    }

    /// Every body answered so far, by reference.
    fn served(&self) -> BTreeMap<IssueRef, Body> {
        self.served.borrow().clone()
    }
}

impl<F: RepositoryAliasForge + ?Sized> RepositoryAliasForge for Proposed<'_, F> {
    fn home_binding(&self) -> (&Repo, Option<std::num::NonZeroU64>) {
        self.inner.home_binding()
    }
}

impl<F: Forge + ?Sized> Forge for Proposed<'_, F> {
    fn home_open_issues(&self) -> Lookup<Vec<IssueRef>> {
        let mut slot = self.inner.home_open_issues()?;
        if let Observed::Value(listing) = &mut slot
            && self.seed
            && !listing.contains(&self.child)
        {
            listing.push(self.child.clone());
        }
        Ok(slot)
    }

    fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>> {
        self.inner.home_open_pull_requests()
    }

    fn repository_open_pull_requests(&self, repo: &Repo) -> Lookup<Vec<PullRequest>> {
        self.inner.repository_open_pull_requests(repo)
    }

    fn prepare_issues(&self, references: &[IssueRef]) {
        self.inner.prepare_issues(references);
    }

    fn prepare_bodies(&self, references: &[IssueRef]) {
        self.inner.prepare_bodies(references);
    }

    fn issue(&self, reference: &IssueRef) -> Lookup<Issue> {
        self.inner.issue(reference)
    }

    fn not_found(&self, reference: &IssueRef) -> Option<NotFound> {
        self.inner.not_found(reference)
    }

    fn body(&self, reference: &IssueRef) -> Lookup<Body> {
        let mut slot = self.inner.body(reference)?;
        if let Observed::Value(body) = &mut slot {
            if *reference == self.child
                && let Some(text) = &self.body
            {
                text.clone_into(&mut body.text);
            }
            self.served
                .borrow_mut()
                .insert(reference.clone(), body.clone());
        }
        Ok(slot)
    }

    fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>> {
        self.inner.permission(repo, login)
    }

    fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>> {
        self.inner.codeowners(repo)
    }
}

fn admission<'a, F: Forge + ?Sized>(parameters: &'a Parameters, forge: &'a F) -> Admission<'a, F> {
    Admission::new(
        forge,
        &parameters.read_scope,
        &parameters.trust.logins,
        parameters.trust.codeowners,
    )
}

/// The child's issue, read and admitted (E3), and its body.
fn admitted_child<F: Forge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    child: &IssueRef,
) -> Result<(Issue, Result<Body, EditRefusal>), EditRefusal> {
    let issue = match forge.issue(child)? {
        Observed::Value(issue) => issue,
        Observed::Unavailable(unavailable) => {
            return Err(EditRefusal::Incomplete {
                unavailable,
                cause: forge.not_found(child).map(|not_found| Cause {
                    not_found,
                    reference: child.clone(),
                }),
            });
        }
    };
    if issue.pull_request {
        return Err(EditRefusal::PullRequest);
    }
    if issue.address != *child {
        return Err(EditRefusal::Transferred(issue.address));
    }
    let repo = Repo::of(child);
    let mut admission = admission(parameters, forge);
    let author = issue.author.as_ref();
    if !admission.trusted(author, &repo, issue.author_association.as_deref())? {
        return Ok((issue, Err(EditRefusal::Untrusted)));
    }
    // C15: the body is read only once the author is admitted.
    let body = lookup(forge.body(child))?;
    if !admission.editors_trusted(author, &body, &repo)? {
        return Ok((issue, Err(EditRefusal::Untrusted)));
    }
    Ok((issue, Ok(body)))
}

/// Checks an edge edit of `child` before any write (E1 to E6).
///
/// It checks the scope, the child's issue, its admission and its body, the
/// rewrite, and, when the body changes, the plan with the edit against the
/// plan without it, with the child among the seeds even when the roots do
/// not reach it.
///
/// # Errors
///
/// An [`EditRefusal`]: nothing is to be written.
pub fn check_edit<F: Forge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    child: &IssueRef,
    edit: &EdgeEdit,
) -> Result<Checked, EditRefusal> {
    check_edit_with_profile(parameters, forge, child, edit, PlanningProfile::V2)
}

/// Checks an edit using the same profile for the child rewrite and both graph evaluations.
///
/// # Errors
/// Returns [`EditRefusal`] before any write when the edit cannot be validated.
pub fn check_edit_with_profile<F: Forge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    child: &IssueRef,
    edit: &EdgeEdit,
    profile: PlanningProfile,
) -> Result<Checked, EditRefusal> {
    // E2: removing a reference outside the scope is how it is repaired, so
    // only an added parent must be in the scope.
    let mut needed = vec![child];
    if let EdgeEdit::Add(parent) = edit {
        needed.push(parent);
    }
    if let Some(outside) = needed
        .into_iter()
        .find(|r| !parameters.read_scope.contains(&Repo::of(r)))
    {
        return Err(EditRefusal::OutOfScope(outside.clone()));
    }
    let (_, body) = admitted_child(parameters, forge, child)?;
    let body = body?;
    let rewrite = rewrite_blocked_by_through(&body.text, child, edit, profile.latest_format())
        .map_err(EditRefusal::Document)?;
    let checked = Checked {
        child: child.clone(),
        body,
        rewrite,
    };
    if !checked.rewrite.changed {
        // E5: nothing is written, so there is nothing to validate.
        return Ok(checked);
    }
    validate(parameters, forge, &checked, edit, profile)?;
    Ok(checked)
}

/// An edge edit refused under the repository-alias planning profile.
#[derive(Debug)]
pub enum AliasEditRefusal {
    /// The repository bindings or required alias observations could not be verified.
    Aliases(AliasRefusal),
    /// The child, prerequisite scope, or edit did not pass admission.
    Edit(EditRefusal),
    /// The graph before or after the edit does not support alias writes.
    Graph,
}

/// Checks a candidate edge edit using verified repository identity.
///
/// The preview supports an open child in a valid complete graph. Both graphs
/// use one forge and the same verified bindings. Only the child's prerequisite
/// line is rewritten. A removed prerequisite matches either spelling.
///
/// # Errors
/// Refuses an unverified reference, an inadmissible edit or an invalid graph.
pub fn check_alias_edit<F: RepositoryAliasForge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    aliases: &RepositoryAliasInputs,
    child: &IssueRef,
    edit: &EdgeEdit,
) -> Result<Checked, AliasEditRefusal> {
    let aliases_evaluation = AliasEvaluation::verify(aliases, &parameters.read_scope)
        .map_err(AliasEditRefusal::Aliases)?;
    let canonical = |reference: &IssueRef| aliases_evaluation.canonical_issue(reference);
    let child = canonical(child);
    let edit = match edit {
        EdgeEdit::Add(parent) => EdgeEdit::Add(canonical(parent)),
        EdgeEdit::Remove(parent) => EdgeEdit::Remove(canonical(parent)),
    };
    if !parameters.read_scope.contains(&Repo::of(&child)) {
        return Err(AliasEditRefusal::Edit(EditRefusal::OutOfScope(child)));
    }
    if let EdgeEdit::Add(parent) = &edit
        && !parameters.read_scope.contains(&Repo::of(parent))
    {
        return Err(AliasEditRefusal::Edit(EditRefusal::OutOfScope(
            parent.clone(),
        )));
    }
    let seeded = seeded(parameters, &child);
    let baseline = Proposed::new(forge, &child, None).seeding();
    let before = plan_with_repository_aliases(&seeded, &baseline, aliases)
        .map_err(AliasEditRefusal::Aliases)?;
    if !matches!(before.outcome, Outcome::Planned { graph, .. }
        if graph.nodes.get(&child).is_some_and(|node| !node.complete && !node.opaque && !node.untrusted))
    {
        return Err(AliasEditRefusal::Graph);
    }
    let (_, body) = admitted_child(parameters, forge, &child).map_err(AliasEditRefusal::Edit)?;
    let body = body.map_err(AliasEditRefusal::Edit)?;
    let rewrite = rewrite_resolved_blocked_by(
        &body.text,
        &child,
        &edit,
        PlanningProfile::V4.latest_format(),
        None,
        canonical,
    )
    .map_err(|refusal| AliasEditRefusal::Edit(EditRefusal::Document(refusal)))?;
    if rewrite.changed {
        let proposal = Proposed::new(forge, &child, Some(rewrite.body.clone())).seeding();
        let after = plan_with_repository_aliases(&seeded, &proposal, aliases)
            .map_err(AliasEditRefusal::Aliases)?;
        if !matches!(after.outcome, Outcome::Planned { ref graph, .. }
            if graph.nodes.get(&child).is_some_and(|node| !node.complete && !node.opaque && !node.untrusted))
            || findings(&after.outcome).any(|finding| finding.severity() == Severity::Error)
        {
            return Err(AliasEditRefusal::Graph);
        }
    }
    Ok(Checked {
        child,
        body,
        rewrite,
    })
}

/// E6 and E6a: the plan with the edit against the plan without it.
fn validate<F: Forge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    checked: &Checked,
    edit: &EdgeEdit,
    profile: PlanningProfile,
) -> Result<(), EditRefusal> {
    let child = &checked.child;
    let seeded = seeded(parameters, child);
    let without = Proposed::new(forge, child, None).seeding();
    let with = Proposed::new(forge, child, Some(checked.rewrite.body.clone())).seeding();
    // E6: only the plan with the edit must be complete.
    let after = settled(plan_with_profile(&seeded, &with, profile)?)?;
    let errors = findings(&after).filter(|f| f.severity() == Severity::Error);
    let known: BTreeSet<(IssueRef, Code, Option<IssueRef>)> =
        match plan_with_profile(&seeded, &without, profile)? {
            Outcome::Rejected(rejection) => return Err(EditRefusal::Rejected(rejection)),
            Outcome::Incomplete { .. } => {
                let errors = errors.cloned().collect();
                return without_a_baseline(parameters, &with, child, edit, errors);
            }
            before => findings(&before).map(identity).collect(),
        };
    let new: Vec<Finding> = errors
        .filter(|f| !known.contains(&identity(f)))
        .cloned()
        .collect();
    let mut cyclic: Vec<IssueRef> = new
        .iter()
        .filter(|f| f.code() == Rule::G4.code())
        .map(|f| f.subject.clone())
        .collect();
    if let EdgeEdit::Add(parent) = edit
        && closes_cycle(parameters, &with, child, parent)?
        && cyclic.is_empty()
    {
        cyclic = vec![parent.clone(), child.clone()];
    }
    if !cyclic.is_empty() {
        cyclic.sort();
        cyclic.dedup();
        return Err(EditRefusal::Cycle(cyclic));
    }
    if !new.is_empty() {
        return Err(EditRefusal::NewFindings(new));
    }
    Ok(())
}

/// The run's parameters with the child among its roots, when it has roots
/// (E6): both plans include the child even when the roots do not reach it.
fn seeded(parameters: &Parameters, child: &IssueRef) -> Parameters {
    let mut seeded = parameters.clone();
    if !seeded.roots.is_empty()
        && !seeded
            .roots
            .iter()
            .any(|r| IssueRef::parse(r).as_ref() == Some(child))
    {
        seeded.roots.push(child.to_string());
    }
    seeded
}

/// E6 and E6a when the plan without the edit is incomplete: the plan with
/// the edit is complete, with the error findings `errors`, and there is no
/// plan to compare it with. A cycle is refused only when reachability shows
/// that an add closes it (E6a); a finding refuses only when it is not shown
/// to be there already ([`incomplete_baseline::not_shown_present`]), and
/// the refusal then says that it was not compared, not that it is new.
fn without_a_baseline<F: Forge + ?Sized>(
    parameters: &Parameters,
    with: &Proposed<'_, F>,
    child: &IssueRef,
    edit: &EdgeEdit,
    errors: Vec<Finding>,
) -> Result<(), EditRefusal> {
    if let EdgeEdit::Add(parent) = edit
        && closes_cycle(parameters, with, child, parent)?
    {
        let mut cyclic = vec![parent.clone(), child.clone()];
        cyclic.sort();
        return Err(EditRefusal::Cycle(cyclic));
    }
    let unshown = incomplete_baseline::not_shown_present(errors, child, edit);
    if unshown.is_empty() {
        Ok(())
    } else {
        Err(EditRefusal::Uncompared(unshown))
    }
}

/// An outcome that has findings, or why the run has none (E10).
fn settled(outcome: Outcome) -> Result<Outcome, EditRefusal> {
    match outcome {
        Outcome::Rejected(rejection) => Err(EditRefusal::Rejected(rejection)),
        Outcome::Incomplete { unavailable, cause } => {
            Err(EditRefusal::Incomplete { unavailable, cause })
        }
        outcome => Ok(outcome),
    }
}

fn findings(outcome: &Outcome) -> impl Iterator<Item = &Finding> {
    match outcome {
        Outcome::Invalid { findings, .. } | Outcome::Planned { findings, .. } => Some(findings),
        Outcome::Rejected(_) | Outcome::Incomplete { .. } => None,
    }
    .into_iter()
    .flatten()
}

/// A finding's identity (E6a): the issue that receives it, its rule, and
/// the reference it concerns. Its message is not part of it.
fn identity(finding: &Finding) -> (IssueRef, Code, Option<IssueRef>) {
    (
        finding.subject.clone(),
        finding.code(),
        finding.concerns.clone(),
    )
}

/// E6a: whether the parent is reachable from the child in the graph of the
/// plan with the edit, that one edge left out. The edges are those of the
/// admitted open tasks whose bodies that plan read, between open issues.
fn closes_cycle<F: Forge + ?Sized>(
    parameters: &Parameters,
    with: &Proposed<'_, F>,
    child: &IssueRef,
    parent: &IssueRef,
) -> Result<bool, EditRefusal> {
    let served = with.served();
    let mut admission = admission(parameters, with);
    let mut open = BTreeSet::new();
    // Each prerequisite, and the tasks that wait on it.
    let mut dependents: BTreeMap<IssueRef, Vec<IssueRef>> = BTreeMap::new();
    for (reference, body) in &served {
        let Observed::Value(issue) = with.issue(reference)? else {
            continue;
        };
        if issue.state != IssueState::Open || issue.pull_request || issue.address != *reference {
            continue;
        }
        let repo = Repo::of(reference);
        let author = issue.author.as_ref();
        if !admission.trusted(author, &repo, issue.author_association.as_deref())?
            || !admission.editors_trusted(author, body, &repo)?
        {
            continue;
        }
        open.insert(reference.clone());
        for prerequisite in blocked_by(&body.text, reference) {
            if reference == child && prerequisite == *parent {
                continue;
            }
            dependents
                .entry(prerequisite)
                .or_default()
                .push(reference.clone());
        }
    }
    let mut seen = BTreeSet::from([child.clone()]);
    let mut queue = VecDeque::from([child.clone()]);
    while let Some(node) = queue.pop_front() {
        if !open.contains(&node) {
            continue;
        }
        for next in dependents.get(&node).into_iter().flatten() {
            if next == parent {
                return Ok(true);
            }
            if seen.insert(next.clone()) {
                queue.push_back(next.clone());
            }
        }
    }
    Ok(false)
}

/// The `.blocked_by` references of a task document, without its own
/// address, read whether or not the document is valid (profile rule D8).
fn blocked_by(text: &str, address: &IssueRef) -> Vec<IssueRef> {
    let Parse::Block(block) = parse(text) else {
        return Vec::new();
    };
    let is_task = matches!(
        block.slot(".kind"),
        Slot::One(Value::String(kind)) if Kind::parse(kind) == Some(Kind::Task)
    );
    match block.slot(".blocked_by") {
        Slot::One(Value::List(items)) if is_task => items
            .iter()
            .filter_map(|i| IssueRef::parse(i))
            .filter(|r| r != address)
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether the account a write is made as is admitted in the child's
/// repository under the run's trust policy (E7). An account with no login
/// is not.
///
/// # Errors
///
/// [`Undecided`] when a lookup the policy reaches cannot be made.
pub fn writer_admitted<F: Forge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    child: &IssueRef,
    writer: &Actor,
) -> Result<bool, Undecided> {
    writer_admitted_in(parameters, forge, &Repo::of(child), writer)
}

/// Whether the account a write is made as is admitted in the target repository.
///
/// # Errors
/// [`Undecided`] when a lookup the policy reaches cannot be made.
pub fn writer_admitted_in<F: Forge + ?Sized>(
    parameters: &Parameters,
    forge: &F,
    repository: &Repo,
    writer: &Actor,
) -> Result<bool, Undecided> {
    if writer.login.trim().is_empty() {
        return Ok(false);
    }
    admission(parameters, forge).trusted(Some(writer), repository, None)
}

/// The final reread (E7).
///
/// It reads the child again through `fresh`, a forge that has not read it
/// yet, and refuses when its address, its body, or the admission of its
/// author and editors differs from what [`check_edit`] validated. A child
/// that now resolves to nothing, with a recorded cause, has a changed
/// address.
///
/// # Errors
///
/// [`EditRefusal::Conflict`] for an observed change, or why the reread
/// could not be made.
pub fn recheck<F: Forge + ?Sized>(
    parameters: &Parameters,
    fresh: &F,
    checked: &Checked,
) -> Result<(), EditRefusal> {
    let (_, body) = reread_edit_body(parameters, fresh, &checked.child)?;
    if body.text != checked.body.text {
        return Err(EditRefusal::Conflict(Conflict::Body));
    }
    Ok(())
}

/// Rereads the issue and body together, requiring current author and editor admission.
///
/// # Errors
/// Refuses changed addresses, untrusted edits or unavailable observations.
pub fn reread_edit_body<F: Forge + ?Sized>(
    parameters: &Parameters,
    fresh: &F,
    child: &IssueRef,
) -> Result<(Issue, Body), EditRefusal> {
    match admitted_child(parameters, fresh, child) {
        Ok((issue, Ok(body))) => Ok((issue, body)),
        Ok((_, Err(_))) => Err(EditRefusal::Conflict(Conflict::Trust)),
        Err(
            EditRefusal::PullRequest
            | EditRefusal::Transferred(_)
            | EditRefusal::Incomplete { cause: Some(_), .. },
        ) => Err(EditRefusal::Conflict(Conflict::Address)),
        Err(other) => Err(other),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Checked, Conflict, EditRefusal, Proposed, check_edit, recheck, writer_admitted};
    use crate::finding::Rule;
    use crate::forge::{Forge, Observations, RecordedForge};
    use crate::observation::{
        Actor, Body, Cause, Issue, IssueState, NotFound, Observed, Parameters, ReadScope, Repo,
        TRUST_POLICY, TrustParameters,
    };
    use crate::reference::IssueRef;
    use crate::rewrite::{EdgeEdit, Refusal};

    pub(super) fn r(text: &str) -> IssueRef {
        IssueRef::parse(text).expect("a reference")
    }

    fn actor(login: &str) -> Actor {
        Actor {
            login: login.to_owned(),
            actor_type: "User".to_owned(),
        }
    }

    pub(super) fn task(id: &str, blocked_by: &[&str]) -> String {
        format!(
            "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: task\n.type: feature\n.blocked_by: [{}]\n```\n\n## Outcome\n\nText.\n",
            blocked_by.join(", ")
        )
    }

    /// A backlog of `o/r`: each issue open, by the owner, with its body.
    pub(super) fn backlog(issues: &[(&str, String)]) -> Observations {
        let mut observations = Observations {
            home_open_issues: Some(Observed::Value(
                issues
                    .iter()
                    .map(|(id, _)| r(id))
                    .filter(|id| id.owner() == "o" && id.repo() == "r")
                    .collect(),
            )),
            home_open_pull_requests: Some(Observed::Value(Vec::new())),
            ..Observations::default()
        };
        for (id, body) in issues {
            put(&mut observations, id, body, &["owner"]);
        }
        observations
    }

    pub(super) fn put(observations: &mut Observations, id: &str, body: &str, editors: &[&str]) {
        let reference = r(id);
        observations.issues.insert(
            reference.clone(),
            Observed::Value(Issue {
                address: reference.clone(),
                pull_request: false,
                state: IssueState::Open,
                state_reason: None,
                author: Some(actor("owner")),
                author_association: Some("OWNER".to_owned()),
            }),
        );
        observations.bodies.insert(
            reference,
            Observed::Value(Body {
                text: body.to_owned(),
                editors: editors.iter().map(|e| Some(actor(e))).collect(),
            }),
        );
    }

    pub(super) fn parameters(roots: &[&str]) -> Parameters {
        Parameters {
            home: Repo::parse("o/r").expect("a repository"),
            roots: roots.iter().map(|&s| s.to_owned()).collect(),
            read_scope: ReadScope {
                owners: ["o".to_owned()].into(),
                repositories: [].into(),
            },
            trust: TrustParameters {
                policy: TRUST_POLICY.to_owned(),
                logins: Vec::new(),
                codeowners: false,
            },
            capacities: BTreeMap::new(),
        }
    }

    pub(super) fn add(parent: &str) -> EdgeEdit {
        EdgeEdit::Add(r(parent))
    }

    pub(super) fn remove(parent: &str) -> EdgeEdit {
        EdgeEdit::Remove(r(parent))
    }

    /// 1 <- 2 <- 3 (2 waits on 1, 3 on 2), and 5 alone.
    pub(super) fn chain() -> Observations {
        backlog(&[
            ("o/r#1", task("o/r#1", &[])),
            ("o/r#2", task("o/r#2", &["o/r#1"])),
            ("o/r#3", task("o/r#3", &["o/r#2"])),
            ("o/r#5", task("o/r#5", &[])),
        ])
    }

    pub(super) fn check(
        observations: &Observations,
        roots: &[&str],
        child: &str,
        edit: &EdgeEdit,
    ) -> Result<Checked, EditRefusal> {
        check_edit(
            &parameters(roots),
            &RecordedForge::new(observations),
            &r(child),
            edit,
        )
    }

    #[test]
    fn an_edit_that_closes_a_cycle_is_refused() {
        let refused = check(&chain(), &[], "o/r#1", &add("o/r#3"));
        assert!(
            matches!(&refused, Err(EditRefusal::Cycle(nodes)) if nodes.contains(&r("o/r#1"))),
            "{refused:?}"
        );
    }

    #[test]
    fn a_cycle_is_refused_when_the_roots_do_not_reach_the_child() {
        let refused = check(&chain(), &["o/r#5"], "o/r#1", &add("o/r#3"));
        assert!(matches!(refused, Err(EditRefusal::Cycle(_))), "{refused:?}");
    }

    #[test]
    fn a_cycle_downstream_of_an_existing_cycle_is_still_refused() {
        // 8 and 9 wait on each other; 1 waits on 8, 2 on 1. Every one of
        // them is already a G4 node, so only reachability (E6a) shows that
        // 2 -> 1 closes a new cycle.
        let observations = backlog(&[
            ("o/r#8", task("o/r#8", &["o/r#9"])),
            ("o/r#9", task("o/r#9", &["o/r#8"])),
            ("o/r#1", task("o/r#1", &["o/r#8"])),
            ("o/r#2", task("o/r#2", &["o/r#1"])),
        ]);
        let refused = check(&observations, &[], "o/r#1", &add("o/r#2"));
        assert!(matches!(refused, Err(EditRefusal::Cycle(_))), "{refused:?}");
    }

    #[test]
    fn an_edit_that_leaves_an_existing_problem_unchanged_passes() {
        // 6 names a repository outside the scope (D3) before and after.
        let mut observations = chain();
        put(
            &mut observations,
            "o/r#6",
            &task("o/r#6", &["x/y#1"]),
            &["owner"],
        );
        if let Some(Observed::Value(listing)) = &mut observations.home_open_issues {
            listing.push(r("o/r#6"));
        }
        let checked = check(&observations, &[], "o/r#5", &add("o/r#1")).expect("passes");
        assert!(checked.rewrite.changed);
        assert!(checked.rewrite.body.contains(".blocked_by: [o/r#1]"));
    }

    #[test]
    fn a_violation_the_edit_brings_into_the_plan_is_refused() {
        // 7 is invalid and outside the plan until 5 names it.
        let mut observations = chain();
        put(
            &mut observations,
            "o/r#7",
            "```yaml\n.dag: issue-dag/2\n.id: o/r#7\n.kind: task\n```\n",
            &["owner"],
        );
        let refused = check(&observations, &["o/r#5"], "o/r#5", &add("o/r#7"));
        match refused {
            Err(EditRefusal::NewFindings(findings)) => {
                assert!(
                    findings.iter().all(|f| f.subject == r("o/r#7")),
                    "{findings:?}"
                );
            }
            other => panic!("expected new findings, got {other:?}"),
        }
    }

    #[test]
    fn an_unknown_prerequisite_the_edit_adds_is_refused() {
        // 4 is a pull request: neither a node nor a container (X3).
        let mut observations = chain();
        put(&mut observations, "o/r#4", "", &["owner"]);
        if let Some(Observed::Value(issue)) = observations.issues.get_mut(&r("o/r#4")) {
            issue.pull_request = true;
        }
        let refused = check(&observations, &[], "o/r#5", &add("o/r#4"));
        assert!(
            matches!(&refused, Err(EditRefusal::NewFindings(f)) if f.iter().any(|f| f.code() == Rule::X3.code())),
            "{refused:?}"
        );
    }

    #[test]
    fn a_lookup_the_plan_with_the_edit_needs_makes_the_edit_incomplete() {
        let mut observations = chain();
        observations
            .issues
            .insert(r("o/r#40"), Observed::Unavailable("HTTP 502".to_owned()));
        let refused = check(&observations, &[], "o/r#5", &add("o/r#40"));
        assert_eq!(
            refused,
            Err(EditRefusal::Incomplete {
                unavailable: "HTTP 502".to_owned(),
                cause: None
            })
        );
    }

    #[test]
    fn a_child_that_cannot_be_read_is_incomplete_with_its_cause() {
        let mut observations = chain();
        observations
            .issues
            .insert(r("o/r#41"), Observed::Unavailable("404".to_owned()));
        observations.not_found.insert(r("o/r#41"), NotFound::Number);
        let refused = check(&observations, &[], "o/r#41", &add("o/r#1"));
        assert_eq!(
            refused,
            Err(EditRefusal::Incomplete {
                unavailable: "404".to_owned(),
                cause: Some(Cause {
                    not_found: NotFound::Number,
                    reference: r("o/r#41"),
                })
            })
        );
    }

    #[test]
    fn scope_is_checked_for_the_child_and_for_an_added_parent_only() {
        let observations = chain();
        assert_eq!(
            check(&observations, &[], "x/y#1", &add("o/r#1")),
            Err(EditRefusal::OutOfScope(r("x/y#1")))
        );
        assert_eq!(
            check(&observations, &[], "o/r#5", &add("x/y#1")),
            Err(EditRefusal::OutOfScope(r("x/y#1")))
        );
    }

    #[test]
    fn remove_repairs_a_reference_outside_the_scope() {
        let mut observations = chain();
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &["x/y#1", "o/r#1"]),
            &["owner"],
        );
        let checked = check(&observations, &[], "o/r#5", &remove("x/y#1")).expect("passes");
        assert!(checked.rewrite.body.contains(".blocked_by: [o/r#1]"));
    }

    /// `chain`, with 5 waiting on each of `missing` and then on 1; no
    /// `missing` issue exists (HTTP 404, in a repository of the scope).
    pub(super) fn five_waits_on_missing(missing: &[&str]) -> Observations {
        let mut observations = chain();
        let mut blocked_by = missing.to_vec();
        blocked_by.push("o/r#1");
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &blocked_by),
            &["owner"],
        );
        for id in missing {
            observations
                .issues
                .insert(r(id), Observed::Unavailable("404".to_owned()));
            observations.not_found.insert(r(id), NotFound::Number);
        }
        observations
    }

    #[test]
    fn remove_repairs_a_reference_that_makes_the_plan_without_the_edit_incomplete() {
        // Oracle: edge-edit contract E6. Only the plan with the edit must be
        // complete; a problem already there does not refuse the edit that
        // removes it.
        let observations = five_waits_on_missing(&["o/r#99"]);
        let checked = check(&observations, &[], "o/r#5", &remove("o/r#99"));
        let checked = checked.expect("E6: the plan with the edit is complete, so the edit passes");
        assert!(checked.rewrite.changed);
        assert!(
            checked.rewrite.body.contains(".blocked_by: [o/r#1]"),
            "{}",
            checked.rewrite.body
        );
    }

    #[test]
    fn remove_is_incomplete_while_the_plan_with_the_edit_still_is() {
        // Oracle: E6 and E10. 98 is still unavailable after 99 is removed.
        let observations = five_waits_on_missing(&["o/r#99", "o/r#98"]);
        let refused = check(&observations, &[], "o/r#5", &remove("o/r#99"));
        assert_eq!(
            refused,
            Err(EditRefusal::Incomplete {
                unavailable: "404".to_owned(),
                cause: Some(Cause {
                    not_found: NotFound::Number,
                    reference: r("o/r#98"),
                })
            })
        );
    }

    #[test]
    fn a_no_op_passes_unchanged() {
        let checked = check(&chain(), &[], "o/r#2", &add("o/r#1")).expect("passes");
        assert!(!checked.rewrite.changed);
    }

    #[test]
    fn the_child_must_be_an_admitted_issue_with_a_task_document() {
        let mut observations = chain();
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &[]),
            &["owner", "mallory"],
        );
        observations
            .permissions
            .entry(Repo::parse("o/r").expect("a repository"))
            .or_default()
            .insert("mallory".to_owned(), Observed::Value(None));
        assert_eq!(
            check(&observations, &[], "o/r#5", &add("o/r#1")),
            Err(EditRefusal::Untrusted)
        );
        let mut observations = chain();
        put(&mut observations, "o/r#5", "No frontmatter.\n", &["owner"]);
        assert_eq!(
            check(&observations, &[], "o/r#5", &add("o/r#1")),
            Err(EditRefusal::Document(Refusal::NoDocument))
        );
        let mut observations = chain();
        if let Some(Observed::Value(issue)) = observations.issues.get_mut(&r("o/r#5")) {
            issue.pull_request = true;
        }
        assert_eq!(
            check(&observations, &[], "o/r#5", &add("o/r#1")),
            Err(EditRefusal::PullRequest)
        );
        let mut observations = chain();
        if let Some(Observed::Value(issue)) = observations.issues.get_mut(&r("o/r#5")) {
            issue.address = r("o/s#5");
        }
        assert_eq!(
            check(&observations, &[], "o/r#5", &add("o/r#1")),
            Err(EditRefusal::Transferred(r("o/s#5")))
        );
    }

    #[test]
    fn a_cycle_in_a_trusted_other_repository_is_refused_without_roots() {
        // p/q is in the scope by --trust-repo, so the home listing never
        // reaches it: only seeding the child does (M-F-1).
        let observations = backlog(&[
            ("o/r#1", task("o/r#1", &[])),
            ("p/q#1", task("p/q#1", &[])),
            ("p/q#2", task("p/q#2", &["p/q#1"])),
        ]);
        let mut parameters = parameters(&[]);
        parameters
            .read_scope
            .repositories
            .insert(Repo::parse("p/q").expect("a repository"));
        let refused = check_edit(
            &parameters,
            &RecordedForge::new(&observations),
            &r("p/q#1"),
            &add("p/q#2"),
        );
        assert!(
            matches!(&refused, Err(EditRefusal::Cycle(nodes)) if nodes.contains(&r("p/q#1"))),
            "{refused:?}"
        );
    }

    #[test]
    fn a_cycle_the_edit_brings_into_the_plan_is_a_cycle() {
        // 8 and 9 wait on each other, outside the plan of root 5 until 5
        // names 8. 8 is not reachable from 5, so only the new G4 findings
        // show the cycle (M-F-2).
        let mut observations = chain();
        put(
            &mut observations,
            "o/r#8",
            &task("o/r#8", &["o/r#9"]),
            &["owner"],
        );
        put(
            &mut observations,
            "o/r#9",
            &task("o/r#9", &["o/r#8"]),
            &["owner"],
        );
        let refused = check(&observations, &["o/r#5"], "o/r#5", &add("o/r#8"));
        assert!(
            matches!(&refused, Err(EditRefusal::Cycle(nodes))
                if nodes.contains(&r("o/r#8")) && nodes.contains(&r("o/r#9"))),
            "{refused:?}"
        );
    }

    fn checked_five() -> (Observations, Checked) {
        let observations = chain();
        let checked = check(&observations, &[], "o/r#5", &add("o/r#1")).expect("passes");
        (observations, checked)
    }

    #[test]
    fn the_final_reread_passes_an_unchanged_child() {
        let (observations, checked) = checked_five();
        assert_eq!(
            recheck(
                &parameters(&[]),
                &RecordedForge::new(&observations),
                &checked
            ),
            Ok(())
        );
    }

    #[test]
    fn the_final_reread_refuses_a_changed_body() {
        let (mut observations, checked) = checked_five();
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &["o/r#2"]),
            &["owner"],
        );
        assert_eq!(
            recheck(
                &parameters(&[]),
                &RecordedForge::new(&observations),
                &checked
            ),
            Err(EditRefusal::Conflict(Conflict::Body))
        );
    }

    #[test]
    fn the_final_reread_refuses_a_newly_untrusted_editor() {
        let (mut observations, checked) = checked_five();
        put(
            &mut observations,
            "o/r#5",
            &checked.body.text,
            &["owner", "mallory"],
        );
        observations
            .permissions
            .entry(Repo::parse("o/r").expect("a repository"))
            .or_default()
            .insert(
                "mallory".to_owned(),
                Observed::Value(Some("read".to_owned())),
            );
        assert_eq!(
            recheck(
                &parameters(&[]),
                &RecordedForge::new(&observations),
                &checked
            ),
            Err(EditRefusal::Conflict(Conflict::Trust))
        );
    }

    #[test]
    fn the_final_reread_refuses_a_moved_child_and_reports_a_failed_read() {
        let (mut observations, checked) = checked_five();
        if let Some(Observed::Value(issue)) = observations.issues.get_mut(&r("o/r#5")) {
            issue.address = r("o/s#5");
        }
        assert_eq!(
            recheck(
                &parameters(&[]),
                &RecordedForge::new(&observations),
                &checked
            ),
            Err(EditRefusal::Conflict(Conflict::Address))
        );
        observations
            .bodies
            .insert(r("o/r#5"), Observed::Unavailable("HTTP 502".to_owned()));
        if let Some(Observed::Value(issue)) = observations.issues.get_mut(&r("o/r#5")) {
            issue.address = r("o/r#5");
        }
        assert_eq!(
            recheck(
                &parameters(&[]),
                &RecordedForge::new(&observations),
                &checked
            ),
            Err(EditRefusal::Incomplete {
                unavailable: "HTTP 502".to_owned(),
                cause: None
            })
        );
    }

    #[test]
    fn the_writer_is_judged_under_the_same_policy() {
        let mut observations = chain();
        let repo = Repo::parse("o/r").expect("a repository");
        let table = observations.permissions.entry(repo).or_default();
        table.insert("dev".to_owned(), Observed::Value(Some("write".to_owned())));
        table.insert("mallory".to_owned(), Observed::Value(None));
        let forge = RecordedForge::new(&observations);
        let child = r("o/r#5");
        let mut with_bot = parameters(&[]);
        with_bot.trust.logins = vec!["helper[bot]".to_owned()];
        let bot = Actor {
            login: "helper".to_owned(),
            actor_type: "Bot".to_owned(),
        };
        assert_eq!(
            writer_admitted(&parameters(&[]), &forge, &child, &actor("dev")),
            Ok(true)
        );
        assert_eq!(
            writer_admitted(&parameters(&[]), &forge, &child, &actor("mallory")),
            Ok(false)
        );
        assert_eq!(
            writer_admitted(&parameters(&[]), &forge, &child, &actor("")),
            Ok(false)
        );
        assert_eq!(
            writer_admitted(&parameters(&[]), &forge, &child, &bot),
            Ok(false)
        );
        assert_eq!(writer_admitted(&with_bot, &forge, &child, &bot), Ok(true));
        assert!(writer_admitted(&parameters(&[]), &forge, &child, &actor("nobody")).is_err());
    }

    #[test]
    fn the_proposed_forge_answers_the_childs_body_and_lists_it() {
        let mut observations = chain();
        observations
            .issues
            .insert(r("o/r#41"), Observed::Unavailable("404".to_owned()));
        observations.not_found.insert(r("o/r#41"), NotFound::Owner);
        put(&mut observations, "o/s#2", &task("o/s#2", &[]), &["owner"]);
        let forge = RecordedForge::new(&observations);
        let proposed = Proposed::new(&forge, &r("o/s#2"), Some("new".to_owned())).seeding();
        assert_eq!(
            proposed.body(&r("o/s#2")).map(|b| match b {
                Observed::Value(body) => body.text,
                Observed::Unavailable(why) => why,
            }),
            Ok("new".to_owned())
        );
        assert!(matches!(
            proposed.home_open_issues(),
            Ok(Observed::Value(listing)) if listing.contains(&r("o/s#2"))
        ));
        assert_eq!(proposed.not_found(&r("o/r#41")), Some(NotFound::Owner));
        let unchanged = Proposed::new(&forge, &r("o/s#2"), None);
        assert_eq!(unchanged.body(&r("o/r#1")), forge.body(&r("o/r#1")));
        assert!(matches!(
            unchanged.home_open_issues(),
            Ok(Observed::Value(listing)) if !listing.contains(&r("o/s#2"))
        ));
    }
}
