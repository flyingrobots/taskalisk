//! The decoded record of a valid document (format rule M4).

use std::collections::BTreeSet;

use crate::carrier::{Parse, Slot, Value};
use crate::reference::IssueRef;

/// The version every record of this format carries.
pub const VERSION: &str = "issue-dag/2";

/// `.kind` (rule V4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// `task`
    Task,
    /// `container`
    Container,
}

impl Kind {
    /// Reads the value as written, or `None` for any other text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "task" => Some(Self::Task),
            "container" => Some(Self::Container),
            _ => None,
        }
    }

    /// The value as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Container => "container",
        }
    }
}

/// `.type` (rule V5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TaskType {
    /// `feature`
    Feature,
    /// `bug`
    Bug,
    /// `decision`
    Decision,
    /// `research`
    Research,
    /// `investigation`
    Investigation,
    /// `spike`
    Spike,
    /// `task`
    Task,
}

impl TaskType {
    /// Reads the value as written, or `None` for any other text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "feature" => Some(Self::Feature),
            "bug" => Some(Self::Bug),
            "decision" => Some(Self::Decision),
            "research" => Some(Self::Research),
            "investigation" => Some(Self::Investigation),
            "spike" => Some(Self::Spike),
            "task" => Some(Self::Task),
            _ => None,
        }
    }

    /// The value as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Feature => "feature",
            Self::Bug => "bug",
            Self::Decision => "decision",
            Self::Research => "research",
            Self::Investigation => "investigation",
            Self::Spike => "spike",
            Self::Task => "task",
        }
    }
}

/// `.status` (rule V8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    /// `active`
    Active,
    /// `parked`
    Parked,
    /// `blocked`
    Blocked,
}

impl Status {
    /// Reads the value as written, or `None` for any other text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "active" => Some(Self::Active),
            "parked" => Some(Self::Parked),
            "blocked" => Some(Self::Blocked),
            _ => None,
        }
    }

    /// The value as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Parked => "parked",
            Self::Blocked => "blocked",
        }
    }
}

/// A meter claim `name` or `name*N` (rule L3).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MeterClaim {
    /// The meter's name.
    pub name: String,
    /// The slots claimed; 1 when the claim has no `*N`.
    pub slots: u32,
}

impl MeterClaim {
    /// Reads a meter claim, or `None` when the text is not one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (name, slots) = match text.split_once('*') {
            Some((name, n)) => (name, crate::reference::parse_number(n)?),
            None => (text, 1),
        };
        let name_ok = !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'/' | b'-'));
        name_ok.then(|| Self {
            name: name.to_owned(),
            slots,
        })
    }
}

/// A document format and the latest format a reader is prepared to judge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FormatVersion {
    /// The published version-two format.
    V2,
    /// Version three, which adds the optional deferral reason.
    V3,
    /// Version four, which restricts resource keys.
    V4,
}

impl FormatVersion {
    pub(crate) fn declared(parsed: &Parse) -> Option<Self> {
        let Parse::Block(block) = parsed else {
            return None;
        };
        match block.slot(".dag") {
            Slot::One(Value::String(text)) => Self::named(text),
            _ => None,
        }
    }

    /// Resolves a published document format by its exact declaration.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        [Self::V2, Self::V3, Self::V4]
            .into_iter()
            .find(|version| version.as_str() == name)
    }

    /// The published format names a reader for this format admits.
    #[must_use]
    pub const fn admitted(self) -> &'static [&'static str] {
        match self {
            Self::V2 => &[VERSION],
            Self::V3 => &[VERSION, "issue-dag/3"],
            Self::V4 => &[VERSION, "issue-dag/3", "issue-dag/4"],
        }
    }

    /// The exact version declared in a document.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V2 => VERSION,
            Self::V3 => "issue-dag/3",
            Self::V4 => "issue-dag/4",
        }
    }
}

/// The record a valid document decodes to (rules M4 and M6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub(crate) format: FormatVersion,
    /// `.id`, in canonical form.
    pub id: IssueRef,
    /// `.kind`.
    pub kind: Kind,
    /// `.type`, or none when absent.
    pub task_type: Option<TaskType>,
    /// For a task, its prerequisites in written order, duplicates kept; none for a container.
    pub blocked_by: Option<Vec<IssueRef>>,
    /// For a container, its children in written order, duplicates kept; none for a task.
    pub children: Option<Vec<IssueRef>>,
    /// `.size_hours`, or none when absent.
    pub size_hours: Option<u32>,
    /// The set of `.holds` keys; empty when absent.
    pub holds: BTreeSet<String>,
    /// The `.meters` claims in written order; empty when absent.
    pub meters: Vec<MeterClaim>,
    /// `.status`, or none when absent.
    pub status: Option<Status>,
    /// The decoded deferral reason, when present in a version-three body.
    pub deferred: Option<String>,
}

impl Record {
    /// The record's declared format version.
    #[must_use]
    pub const fn version(&self) -> &'static str {
        self.format.as_str()
    }
}
