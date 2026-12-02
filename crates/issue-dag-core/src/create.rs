//! Issue creation using the reference assigned by the forge.

use crate::carrier::{Parse, Value, parse};
use crate::record::{FormatVersion, Kind};
use crate::validate::decode_through;
use crate::{IssueRef, Judgement, Label, Repo, admit_through};

/// The writes needed to create a task with a self ID.
pub trait ForgeCreate {
    /// Why a request failed.
    type Error;

    /// Create one issue and return the reference assigned by the forge.
    ///
    /// # Errors
    /// The request failed or did not return a usable reference. A failed
    /// request may have created the issue.
    fn create_issue(&self, repo: &Repo, title: &str, body: &str) -> Result<IssueRef, Self::Error>;

    /// Set the body of the new issue if its current body still matches the
    /// draft. The check may be optimistic, depending on the forge.
    ///
    /// # Errors
    /// The draft changed, the request failed, or the write outcome is unknown.
    fn complete_issue(&self, issue: &IssueRef, draft: &str, body: &str) -> Result<(), Self::Error>;
}

/// A validated task draft. Its issue-dag document must lack only the self ID.
pub struct TaskDraft<'a> {
    repo: &'a Repo,
    title: &'a str,
    body: &'a str,
    after_dag: usize,
}

/// A task creation failure. Once a reference is known it is always retained.
#[derive(Debug)]
pub enum CreateFailure<E> {
    /// The create request failed or its response was unusable.
    Unconfirmed(E),
    /// The assigned reference did not match the repository or made the document invalid.
    InvalidAssigned(IssueRef),
    /// The issue exists, but writing its self ID could not be confirmed.
    Incomplete {
        /// The assigned issue reference.
        issue: IssueRef,
        /// The forge's failure.
        error: E,
    },
}

impl<'a> TaskDraft<'a> {
    /// Validate the draft with the existing issue-dag rules, omitting the self ID.
    ///
    /// # Errors
    /// The repository, title, or document is unsuitable for creating a task.
    pub fn new(repo: &'a Repo, title: &'a str, body: &'a str) -> Result<Self, &'static str> {
        if [repo.owner(), repo.name()]
            .into_iter()
            .any(|part| matches!(part, "." | ".."))
        {
            return Err("the repository path has an invalid component");
        }
        if title.trim().is_empty() || title.trim() != title || title.chars().any(char::is_control) {
            return Err("the title must be one nonempty line without outer whitespace");
        }
        let Parse::Block(block) = parse(body) else {
            return Err("the body needs a readable issue-dag frontmatter block");
        };
        if block.entries().iter().any(|entry| entry.key == ".id") {
            return Err("the draft must omit .id so the forge can assign the reference");
        }
        if !matches!(block.value(".kind"), Some(Value::String(value)) if Kind::parse(value) == Some(Kind::Task))
        {
            return Err("the draft must have .kind: task");
        }
        if !decode_through(&block, None, FormatVersion::V2)
            .0
            .violations
            .into_iter()
            .eq([Label::V3])
        {
            return Err("the draft must satisfy the issue-dag rules except for its absent .id");
        }
        let after_dag = block
            .entries()
            .iter()
            .find(|entry| entry.key == ".dag")
            .ok_or("the draft must declare .dag")?
            .line
            .end;
        Ok(Self {
            repo,
            title,
            body,
            after_dag,
        })
    }

    /// Create the issue once and complete its self ID using the returned reference.
    ///
    /// # Errors
    /// The create or completion request failed, or the assigned ID made an invalid task.
    pub fn create<F: ForgeCreate>(&self, forge: &F) -> Result<IssueRef, CreateFailure<F::Error>> {
        let issue = forge
            .create_issue(self.repo, self.title, self.body)
            .map_err(CreateFailure::Unconfirmed)?;
        let (prefix, suffix) = self.body.split_at(self.after_dag);
        let newline = if suffix.starts_with("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let body = format!("{prefix}{newline}.id: {issue}{suffix}");
        if Repo::of(&issue) != *self.repo
            || !matches!(
                admit_through(&body, Some(&issue), FormatVersion::V2),
                Judgement::Valid { .. }
            )
        {
            return Err(CreateFailure::InvalidAssigned(issue));
        }
        forge
            .complete_issue(&issue, self.body, &body)
            .map_err(|error| CreateFailure::Incomplete {
                issue: issue.clone(),
                error,
            })?;
        Ok(issue)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use super::*;
    use crate::admit;

    struct Memory {
        issues: RefCell<BTreeMap<IssueRef, String>>,
        fail_completion: bool,
    }

    impl ForgeCreate for Memory {
        type Error = &'static str;

        fn create_issue(
            &self,
            repo: &Repo,
            _title: &str,
            body: &str,
        ) -> Result<IssueRef, Self::Error> {
            let id = IssueRef::parse(&format!("{repo}#17")).expect("test issue");
            let other = IssueRef::parse(&format!("{repo}#18")).expect("second issue");
            let mut issues = self.issues.borrow_mut();
            issues.insert(id.clone(), body.to_owned());
            issues.insert(other, "concurrent creation".to_owned());
            Ok(id)
        }

        fn complete_issue(
            &self,
            issue: &IssueRef,
            draft: &str,
            body: &str,
        ) -> Result<(), Self::Error> {
            if self.fail_completion {
                return Err("completion failed");
            }
            let mut issues = self.issues.borrow_mut();
            let current = issues.get_mut(issue).expect("issue created");
            assert_eq!(current, draft);
            *current = body.to_owned();
            Ok(())
        }
    }

    const BODY: &str = "```yaml\r\n.dag: issue-dag/2\r\n.kind: task\r\n.type: feature\r\n.blocked_by: []\r\n```\r\n";

    #[test]
    fn creation_keeps_the_version_two_draft_contract() {
        let repo = Repo::parse("example/tasks").expect("repo");
        let draft = BODY.replace("issue-dag/2", "issue-dag/3");
        assert!(TaskDraft::new(&repo, "New task", &draft).is_err());
    }

    #[test]
    fn an_assigned_issue_gets_a_valid_document_with_its_own_reference() {
        let memory = Memory {
            issues: RefCell::default(),
            fail_completion: false,
        };
        let repo = Repo::parse("example/tasks").expect("repo");
        let draft = TaskDraft::new(&repo, "New task", BODY).expect("draft");
        let issue = draft.create(&memory).expect("created");
        let issues = memory.issues.borrow();
        let body = &issues[&issue];
        assert!(
            matches!(admit(body, Some(&issue)), Judgement::Valid { record, .. } if record.id == issue)
        );
        assert_eq!(
            body,
            &BODY.replace(
                ".dag: issue-dag/2",
                ".dag: issue-dag/2\r\n.id: example/tasks#17"
            )
        );
        let other = IssueRef::parse("example/tasks#18").expect("second issue");
        assert_eq!(issues[&other], "concurrent creation");
    }

    #[test]
    fn a_failed_completion_preserves_the_known_reference() {
        let memory = Memory {
            issues: RefCell::default(),
            fail_completion: true,
        };
        let repo = Repo::parse("example/tasks").expect("repo");
        let draft = TaskDraft::new(&repo, "New task", BODY).expect("draft");
        let failure = draft.create(&memory).expect_err("completion failed");
        let CreateFailure::Incomplete { issue, error } = failure else {
            panic!("lost the assigned reference: {failure:?}");
        };
        assert_eq!(issue.to_string(), "example/tasks#17");
        assert_eq!(error, "completion failed");
        assert_eq!(memory.issues.borrow()[&issue], BODY);
    }
}
