//! Public claim identities, kept separate from storage paths and credentials.

use std::num::NonZeroU64;

use issue_dag_core::IssueRef;
use serde::{Deserialize, Serialize};

macro_rules! identifier {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
        #[serde(transparent)]
        pub struct $name([u8; 16]);

        impl $name {
            /// Wraps a public, opaque identifier supplied by the caller.
            #[must_use]
            pub const fn from_bytes(bytes: [u8; 16]) -> Self {
                Self(bytes)
            }
        }
    };
}

identifier!(ScopeId, "An operator-approved deployment scope.");
identifier!(
    StoreId,
    "The public identity of the claim authority's store."
);
identifier!(
    AttemptId,
    "The identity of one operation attempt, reused for reconciliation."
);

identifier!(OperationId, "The identity of a logical claim operation.");

/// The digest of the store's exact predecessor, retained for checked mutations.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct StoreRevision([u8; 32]);

impl StoreRevision {
    /// Wraps a digest of the backend revision evidence.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

/// A backend-issued acquisition ID, distinct from a record revision or secret.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct AcquisitionId(String);

impl AcquisitionId {
    /// Accepts a bounded opaque identifier, including Git Locks acquisition IDs.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        (!value.is_empty()
            && value.len() <= 128
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')))
        .then(|| Self(value.to_owned()))
    }

    /// Returns the original case-sensitive identifier for exact backend checks.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AcquisitionId {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value).ok_or("invalid acquisition identity")
    }
}

impl From<AcquisitionId> for String {
    fn from(value: AcquisitionId) -> Self {
        value.0
    }
}

/// The canonical task and explicit deployment and store to which an operation applies.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub(super) scope: ScopeId,
    pub(super) store: StoreId,
    task: TaskIdentity,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum TaskIdentity {
    Local {
        #[serde(with = "canonical_issue")]
        issue: IssueRef,
    },
    GithubCom {
        id: NonZeroU64,
        #[serde(with = "canonical_issue")]
        issue: IssueRef,
    },
}

impl Subject {
    /// Binds a same-host operation to a verified canonical issue address.
    #[must_use]
    pub const fn local(scope: ScopeId, store: StoreId, issue: IssueRef) -> Self {
        Self {
            scope,
            store,
            task: TaskIdentity::Local { issue },
        }
    }

    /// Binds a coordinated operation to a verified GitHub.com issue database ID.
    /// It records the last verified canonical issue address for display.
    #[must_use]
    pub const fn github_com(
        scope: ScopeId,
        store: StoreId,
        id: NonZeroU64,
        issue: IssueRef,
    ) -> Self {
        Self {
            scope,
            store,
            task: TaskIdentity::GithubCom { id, issue },
        }
    }
    /// Returns the bound deployment scope.
    #[must_use]
    pub const fn scope(&self) -> ScopeId {
        self.scope
    }

    /// Returns the expected authority store.
    #[must_use]
    pub const fn store(&self) -> StoreId {
        self.store
    }

    /// Returns the last verified issue address.
    #[must_use]
    pub const fn issue(&self) -> &IssueRef {
        match &self.task {
            TaskIdentity::Local { issue } | TaskIdentity::GithubCom { issue, .. } => issue,
        }
    }

    /// Returns the canonical authority key, independent of the store's path.
    #[must_use]
    pub fn task_key(&self) -> String {
        match &self.task {
            TaskIdentity::Local { issue } => format!("task/{issue}"),
            TaskIdentity::GithubCom { id, .. } => format!("github.com:{id}"),
        }
    }
}

mod canonical_issue {
    use super::IssueRef;
    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(
        issue: &IssueRef,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(issue)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(reader: D) -> Result<IssueRef, D::Error> {
        let value = String::deserialize(reader)?;
        IssueRef::parse(&value)
            .filter(|issue| issue.to_string() == value)
            .ok_or_else(|| serde::de::Error::custom("expected a canonical issue address"))
    }
}
