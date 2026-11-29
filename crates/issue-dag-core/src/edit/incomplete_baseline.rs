//! This module owns what rule E6 decides when the plan without the edit is
//! incomplete, so that there is no plan to compare the plan with the edit
//! against.
//!
//! E6 refuses an edit for a problem "that the compilation without the edit
//! does not have", and lets a problem that is already there stand, "so one
//! repair can be applied while another problem remains". An incomplete plan
//! has no findings (profile rule F2), so what is already there is worked
//! out from what one edit can change.
//!
//! A *remove* takes one reference `p` out of the `.blocked_by` of one child
//! `c` and changes nothing else. Both plans start from the same seeds, so
//! the plan with the edit visits a subset of what the plan without it
//! visits, and every issue other than `c` is read the same in both. Its
//! graph is therefore a subgraph of the other's. For each rule that gives
//! an error finding:
//!
//! - **G4** (a node on a cycle or downstream of one): a cycle of a subgraph
//!   is a cycle of the graph. A remove never creates one (E6a).
//! - **A document's violation** (the format labels and X1) on an issue
//!   other than `c`: the body is the same with and without the edit.
//! - **D4** (a reference that is a pull request): the visit is the same.
//! - **D3 and D5** (a reference outside the scope, or transferred) to a
//!   document that names the reference: that document names it in both
//!   plans. For `c`, the reference is not `p`, so `c` named it before.
//! - **X2 and X3** (a prerequisite that is a container, or neither a node
//!   nor a container), for a task and one of its references: the task names
//!   the reference in both plans, and what the reference resolves to is the
//!   same. For `c`, the reference is not `p`.
//!
//! Three kinds of finding are not shown to be there already, and refuse:
//!
//! - a finding on `c` that concerns no reference, which is a violation of
//!   `c`'s own document. The edit rewrites that document; a valid task
//!   stays valid, so this is a defence.
//! - a finding on `p` or about `p`. The plan with the edit can be complete
//!   while the other is not only when it no longer reaches `p`, so this is
//!   a defence too, against a forge that answers one lookup two ways.
//! - a D3 or D5 finding that a root receives about itself, because no
//!   document names it. Without the edit, a document reached through `p`
//!   may name that root; the finding would then go to that document, and
//!   by E6a's identity this one would be new. This case can occur.
//!
//! An *add* through an incomplete plan shows nothing: it only appends a
//! reference, so the plan with the edit reads all that the plan without it
//! reads and is incomplete too. Should it be complete all the same, none
//! of its error findings is shown to be there already.

use crate::finding::{Finding, Rule};
use crate::reference::IssueRef;
use crate::rewrite::EdgeEdit;

/// The `errors` of the plan with the edit that are not shown to be in the
/// backlog without it, when the plan without the edit is incomplete.
pub(super) fn not_shown_present(
    errors: Vec<Finding>,
    child: &IssueRef,
    edit: &EdgeEdit,
) -> Vec<Finding> {
    match edit {
        EdgeEdit::Add(_) => errors,
        EdgeEdit::Remove(parent) => errors
            .into_iter()
            .filter(|finding| !there_without_the_removal(finding, child, parent))
            .collect(),
    }
}

/// Whether a finding of the plan with `parent` removed from `child` is
/// shown to be there without the removal (the module's argument).
fn there_without_the_removal(finding: &Finding, child: &IssueRef, parent: &IssueRef) -> bool {
    if finding.code() == Rule::G4.code() {
        return true;
    }
    let concerns = finding.concerns.as_ref();
    let on_the_childs_document = finding.subject == *child && concerns.is_none();
    let names_the_parent = finding.subject == *parent || concerns == Some(parent);
    let on_an_unnamed_root = concerns == Some(&finding.subject);
    !(on_the_childs_document || names_the_parent || on_an_unnamed_root)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::tests::{
        add, check, five_waits_on_missing, parameters, put, r, remove, task,
    };
    use super::super::{Checked, EditRefusal, check_edit};
    use super::not_shown_present;
    use crate::finding::{Finding, Rule};
    use crate::forge::{Forge, Observations, RecordedForge};
    use crate::label::Label;
    use crate::observation::{
        Body, Cause, CodeownersFile, Issue, Lookup, NotFound, Observed, PullRequest, Repo,
    };
    use crate::reference::IssueRef;

    /// Puts an open issue of the owner in the backlog and in the home
    /// listing.
    fn list(observations: &mut Observations, id: &str, body: &str) {
        put(observations, id, body, &["owner"]);
        if let Some(Observed::Value(listing)) = &mut observations.home_open_issues {
            listing.push(r(id));
        }
    }

    /// Oracle: edge-edit contract E6, last sentence. The removal of the one
    /// missing reference passes, and leaves 5 waiting on 1 alone.
    fn assert_repaired(checked: &Result<Checked, EditRefusal>) {
        let checked = checked
            .as_ref()
            .expect("E6: a problem already there does not refuse the removal");
        assert!(checked.rewrite.changed);
        assert!(
            checked.rewrite.body.contains(".blocked_by: [o/r#1]"),
            "{}",
            checked.rewrite.body
        );
    }

    #[test]
    fn a_missing_reference_is_removed_beside_a_cycle_elsewhere() {
        // Oracle: E6a, "A remove never creates one". 8 and 9 wait on each
        // other with and without the edit.
        let mut observations = five_waits_on_missing(&["o/r#99"]);
        list(&mut observations, "o/r#8", &task("o/r#8", &["o/r#9"]));
        list(&mut observations, "o/r#9", &task("o/r#9", &["o/r#8"]));
        assert_repaired(&check(&observations, &[], "o/r#5", &remove("o/r#99")));
    }

    #[test]
    fn a_missing_reference_is_removed_beside_invalid_frontmatter_elsewhere() {
        // 7 has no `.type` and no `.blocked_by` (V5) with and without the
        // edit.
        let mut observations = five_waits_on_missing(&["o/r#99"]);
        list(
            &mut observations,
            "o/r#7",
            "```yaml\n.dag: issue-dag/2\n.id: o/r#7\n.kind: task\n```\n",
        );
        assert_repaired(&check(&observations, &[], "o/r#5", &remove("o/r#99")));
    }

    #[test]
    fn a_missing_reference_is_removed_beside_a_reference_outside_the_scope_elsewhere() {
        // 7 names x/y#1 (D3, X3) with and without the edit.
        let mut observations = five_waits_on_missing(&["o/r#99"]);
        list(&mut observations, "o/r#7", &task("o/r#7", &["x/y#1"]));
        assert_repaired(&check(&observations, &[], "o/r#5", &remove("o/r#99")));
    }

    #[test]
    fn a_missing_reference_is_removed_beside_another_problem_of_the_same_child() {
        // 5 names x/y#1 (D3, X3) with and without the edit: the removal of
        // 99 leaves that reference as it was.
        let mut observations = five_waits_on_missing(&["o/r#99"]);
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &["o/r#99", "x/y#1", "o/r#1"]),
            &["owner"],
        );
        let checked = check(&observations, &[], "o/r#5", &remove("o/r#99"));
        let checked = checked.expect("E6: a problem already there does not refuse the removal");
        assert!(
            checked.rewrite.body.contains(".blocked_by: [x/y#1, o/r#1]"),
            "{}",
            checked.rewrite.body
        );
    }

    #[test]
    fn a_missing_reference_is_removed_from_a_child_that_is_on_a_cycle() {
        // 5 and 6 wait on each other with and without the edit (E6a).
        let mut observations = five_waits_on_missing(&["o/r#99"]);
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &["o/r#99", "o/r#6"]),
            &["owner"],
        );
        list(&mut observations, "o/r#6", &task("o/r#6", &["o/r#5"]));
        let checked = check(&observations, &["o/r#5"], "o/r#5", &remove("o/r#99"));
        let checked = checked.expect("E6a: a remove never creates a cycle");
        assert!(
            checked.rewrite.body.contains(".blocked_by: [o/r#6]"),
            "{}",
            checked.rewrite.body
        );
    }

    /// The refusal of a plan that cannot read 99 (E10).
    fn missing_99() -> EditRefusal {
        EditRefusal::Incomplete {
            unavailable: "404".to_owned(),
            cause: Some(Cause {
                not_found: NotFound::Number,
                reference: r("o/r#99"),
            }),
        }
    }

    #[test]
    fn an_add_to_a_child_with_a_missing_reference_is_incomplete() {
        // Oracle: E6 and E10. An add only appends a reference, so the plan
        // with the edit reads 99 too.
        let mut observations = five_waits_on_missing(&["o/r#99"]);
        list(&mut observations, "o/r#8", &task("o/r#8", &["o/r#9"]));
        list(&mut observations, "o/r#9", &task("o/r#9", &["o/r#8"]));
        let refused = check(&observations, &[], "o/r#5", &add("o/r#2"));
        assert_eq!(refused, Err(missing_99()));
    }

    #[test]
    fn an_add_elsewhere_is_incomplete_while_a_reference_is_missing() {
        // Oracle: E6 and E10. 5 still waits on 99 in the plan with the edit.
        let observations = five_waits_on_missing(&["o/r#99"]);
        let refused = check(&observations, &[], "o/r#3", &add("o/r#1"));
        assert_eq!(refused, Err(missing_99()));
    }

    #[test]
    fn a_root_that_receives_its_own_finding_is_not_shown_to_be_there_already() {
        // The limit this module documents. 20 is a root, transferred, that
        // no document names, so it receives D5 itself. Without the edit a
        // document reached through 99 might name 20 and receive it instead.
        let mut observations = five_waits_on_missing(&["o/r#99"]);
        put(
            &mut observations,
            "o/r#20",
            &task("o/r#20", &[]),
            &["owner"],
        );
        if let Some(Observed::Value(issue)) = observations.issues.get_mut(&r("o/r#20")) {
            issue.address = r("o/s#20");
        }
        let refused = check(
            &observations,
            &["o/r#5", "o/r#20"],
            "o/r#5",
            &remove("o/r#99"),
        );
        let d5 = Finding::new(r("o/r#20"), Rule::D5, Some(r("o/r#20")));
        assert_eq!(refused, Err(EditRefusal::Uncompared(vec![d5])));
    }

    /// A forge that answers the read of one issue once, and is unavailable
    /// for it afterwards: the plan with the edit, made first, reads it, and
    /// the plan without the edit cannot.
    struct ReadableOnce<'a> {
        inner: RecordedForge<'a>,
        issue: IssueRef,
        reads: Cell<usize>,
    }

    impl<'a> ReadableOnce<'a> {
        fn new(observations: &'a Observations, issue: &str) -> Self {
            Self {
                inner: RecordedForge::new(observations),
                issue: r(issue),
                reads: Cell::new(0),
            }
        }
    }

    impl Forge for ReadableOnce<'_> {
        fn home_open_issues(&self) -> Lookup<Vec<IssueRef>> {
            self.inner.home_open_issues()
        }

        fn home_open_pull_requests(&self) -> Lookup<Vec<PullRequest>> {
            self.inner.home_open_pull_requests()
        }

        fn issue(&self, reference: &IssueRef) -> Lookup<Issue> {
            if *reference == self.issue {
                self.reads.set(self.reads.get() + 1);
                if self.reads.get() > 1 {
                    return Ok(Observed::Unavailable("HTTP 502".to_owned()));
                }
            }
            self.inner.issue(reference)
        }

        fn not_found(&self, reference: &IssueRef) -> Option<NotFound> {
            self.inner.not_found(reference)
        }

        fn body(&self, reference: &IssueRef) -> Lookup<Body> {
            self.inner.body(reference)
        }

        fn permission(&self, repo: &Repo, login: &str) -> Lookup<Option<String>> {
            self.inner.permission(repo, login)
        }

        fn codeowners(&self, repo: &Repo) -> Lookup<Option<CodeownersFile>> {
            self.inner.codeowners(repo)
        }
    }

    #[test]
    fn an_add_that_only_the_plan_without_it_cannot_read_is_not_called_a_cycle() {
        // 5 waits on 4; 8 and 9 wait on each other. Only the plan without
        // the edit fails to read 4, so nothing shows that the cycle was
        // there, and nothing shows that the add closes one: 2 is not
        // reachable from 5 (E6a).
        let mut observations = five_waits_on_missing(&[]);
        list(&mut observations, "o/r#4", &task("o/r#4", &[]));
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &["o/r#4"]),
            &["owner"],
        );
        list(&mut observations, "o/r#8", &task("o/r#8", &["o/r#9"]));
        list(&mut observations, "o/r#9", &task("o/r#9", &["o/r#8"]));
        let forge = ReadableOnce::new(&observations, "o/r#4");
        let refused = check_edit(
            &parameters(&["o/r#5", "o/r#8"]),
            &forge,
            &r("o/r#5"),
            &add("o/r#2"),
        );
        let g4 = |id: &str| Finding::new(r(id), Rule::G4, None);
        assert_eq!(
            refused,
            Err(EditRefusal::Uncompared(vec![g4("o/r#8"), g4("o/r#9")]))
        );
    }

    #[test]
    fn a_finding_about_the_removed_parent_is_not_shown_to_be_there_already() {
        // 5 and 7 both wait on 4, a pull request (D4, X3). Only the plan
        // without the edit fails to read 4, so what it would have said of
        // 4 is not known.
        let mut observations = five_waits_on_missing(&[]);
        list(&mut observations, "o/r#4", "");
        if let Some(Observed::Value(issue)) = observations.issues.get_mut(&r("o/r#4")) {
            issue.pull_request = true;
        }
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &["o/r#4", "o/r#1"]),
            &["owner"],
        );
        list(&mut observations, "o/r#7", &task("o/r#7", &["o/r#4"]));
        let forge = ReadableOnce::new(&observations, "o/r#4");
        let refused = check_edit(
            &parameters(&["o/r#5", "o/r#7"]),
            &forge,
            &r("o/r#5"),
            &remove("o/r#4"),
        );
        assert_eq!(
            refused,
            Err(EditRefusal::Uncompared(vec![
                Finding::new(r("o/r#4"), Rule::D4, None),
                Finding::new(r("o/r#7"), Rule::X3, Some(r("o/r#4"))),
            ]))
        );
    }

    #[test]
    fn an_add_that_closes_a_cycle_is_a_cycle_when_only_the_plan_without_it_is_incomplete() {
        // Oracle: E6a. 1 <- 2 <- 3, and 3 is reachable from 1 in the plan
        // with the edit, whatever the plan without it could read.
        let mut observations = five_waits_on_missing(&[]);
        list(&mut observations, "o/r#4", &task("o/r#4", &[]));
        put(
            &mut observations,
            "o/r#5",
            &task("o/r#5", &["o/r#4"]),
            &["owner"],
        );
        let forge = ReadableOnce::new(&observations, "o/r#4");
        let refused = check_edit(&parameters(&[]), &forge, &r("o/r#1"), &add("o/r#3"));
        assert_eq!(
            refused,
            Err(EditRefusal::Cycle(vec![r("o/r#1"), r("o/r#3")]))
        );
    }

    #[test]
    fn a_violation_of_the_childs_own_document_is_not_shown_to_be_there_already() {
        // The child's document is what the edit rewrites.
        let v5 = Finding::new(r("o/r#5"), Rule::Document(Label::V5), None);
        let unshown = not_shown_present(vec![v5.clone()], &r("o/r#5"), &remove("o/r#99"));
        assert_eq!(unshown, vec![v5]);
    }
}
