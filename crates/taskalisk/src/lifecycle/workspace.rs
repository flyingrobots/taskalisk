//! The task's own Git checkout (flyingrobots/taskalisk#10).
//!
//! STUB: replaced in the GREEN step.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use issue_dag_core::IssueRef;

use super::{InstructionFile, Workspace};

/// Standalone checkouts of one repository under a root directory.
pub struct GitWorkspace {
    root: PathBuf,
    origin: OsString,
    base: String,
    environment: Vec<(OsString, OsString)>,
}

impl GitWorkspace {
    /// Checkouts of `origin`'s `base` branch under `root`. `environment`
    /// is added to every Git command.
    #[must_use]
    pub fn new(
        root: PathBuf,
        origin: impl Into<OsString>,
        base: impl Into<String>,
        environment: Vec<(OsString, OsString)>,
    ) -> Self {
        Self {
            root,
            origin: origin.into(),
            base: base.into(),
            environment,
        }
    }
}

impl Workspace for GitWorkspace {
    fn create(&self, task: &IssueRef, branch: &str) -> io::Result<PathBuf> {
        let _ = (
            task,
            branch,
            &self.root,
            &self.origin,
            &self.base,
            &self.environment,
        );
        Err(io::Error::other("unimplemented"))
    }

    fn instructions(&self, checkout: &Path) -> io::Result<Vec<InstructionFile>> {
        let _ = checkout;
        Err(io::Error::other("unimplemented"))
    }

    fn commit_empty(&self, checkout: &Path, message: &str) -> io::Result<String> {
        let _ = (checkout, message);
        Err(io::Error::other("unimplemented"))
    }

    fn head(&self, checkout: &Path) -> io::Result<String> {
        let _ = checkout;
        Err(io::Error::other("unimplemented"))
    }
}
