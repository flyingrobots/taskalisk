//! The shared prompt builder (C7, C11; flyingrobots/taskalisk#10).
//!
//! STUB: replaced in the GREEN step.

use std::collections::BTreeSet;

use issue_dag_core::IssueRef;

use super::{BlockerReading, CiState, CommentReading, InstructionFile};

/// The rules every executor prompt gives the agent.
pub const AGENT_RULES: &[&str] = &[];

/// Builds one prompt from executor-owned text and delimited data blocks.
#[derive(Debug, Default)]
pub struct Builder {
    text: String,
}

impl Builder {
    /// Starts a prompt with its purpose.
    #[must_use]
    pub fn new(purpose: &str) -> Self {
        let _ = purpose;
        Self::default()
    }

    /// Adds the rules the agent must follow.
    #[must_use]
    pub fn rules(self, rules: &[&str]) -> Self {
        let _ = rules;
        self
    }

    /// Adds one executor fact, such as the branch or the CI result.
    #[must_use]
    pub fn fact(self, label: &str, value: &str) -> Self {
        let _ = (label, value);
        self
    }

    /// Adds one repository instruction file read from `main`.
    #[must_use]
    pub fn instructions(self, file: &InstructionFile) -> Self {
        let _ = file;
        self
    }

    /// Adds text from GitHub as a delimited data block.
    #[must_use]
    pub fn data(self, source: &str, text: &str) -> Self {
        let _ = (source, text);
        self
    }

    /// The prompt.
    #[must_use]
    pub fn build(self) -> String {
        self.text
    }
}

/// One delimited data block.
#[must_use]
pub fn data_block(source: &str, text: &str) -> String {
    let _ = source;
    text.to_owned()
}

/// What the start prompt is built from.
pub struct StartInputs<'a> {
    /// The canonical task.
    pub task: &'a IssueRef,
    /// The approved issue body.
    pub body: &'a str,
    /// The task's prerequisites and their fresh reads.
    pub blockers: &'a [(IssueRef, BlockerReading)],
    /// The issue's comments; only trusted authors' enter.
    pub comments: &'a [CommentReading],
    /// Logins whose comments may enter, as data.
    pub trusted: &'a BTreeSet<String>,
    /// The repository's agent instructions from `main`.
    pub instructions: &'a [InstructionFile],
    /// The task branch.
    pub branch: &'a str,
    /// The branch head.
    pub head: &'a str,
    /// The latest CI result of the head.
    pub ci: CiState,
}

/// The prompt that starts work on a task.
#[must_use]
pub fn start(inputs: &StartInputs<'_>) -> String {
    let _ = inputs;
    String::new()
}
