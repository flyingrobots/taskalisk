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

impl AttemptId {
    pub(crate) const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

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

/// A public fingerprint of a private backend acquisition handle.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct AcquisitionId([u8; 32]);

impl AcquisitionId {
    /// Derives a stable public identity without retaining the backend handle.
    /// The adapter keeps that handle private and compares the full fingerprint
    /// with the digest of the current acquisition inside its write guard.
    #[must_use]
    pub fn from_backend_handle(handle: &[u8]) -> Option<Self> {
        use sha2::{Digest, Sha256};

        if handle.is_empty() {
            return None;
        }
        let mut digest = Sha256::new();
        digest.update(b"taskalisk-claim-acquisition/1\0");
        digest.update(handle);
        Some(Self(digest.finalize().into()))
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

    /// Verifies the authority scope, store, and task key.
    /// A coordinated display-address change needs a separate admission check.
    #[must_use]
    pub fn same_authority_task(&self, other: &Self) -> bool {
        self.scope == other.scope
            && self.store == other.store
            && match (&self.task, &other.task) {
                (TaskIdentity::Local { issue: left }, TaskIdentity::Local { issue: right }) => {
                    left == right
                }
                (
                    TaskIdentity::GithubCom { id: left, .. },
                    TaskIdentity::GithubCom { id: right, .. },
                ) => left == right,
                _ => false,
            }
    }

    /// Returns the verified GitHub.com issue database ID of a coordinated
    /// task, or `None` for a same-host task.
    #[must_use]
    pub const fn github_com_id(&self) -> Option<NonZeroU64> {
        match &self.task {
            TaskIdentity::Local { .. } => None,
            TaskIdentity::GithubCom { id, .. } => Some(*id),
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
