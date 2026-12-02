//! Private storage for the prompt supplied by the task lifecycle.

use std::io;
use std::path::{Path, PathBuf};

/// The prompt and its private temporary directory, owned for one run.
pub struct PromptFile(PathBuf);

impl PromptFile {
    /// Creates the prompt inside a new directory under the runner's temp root.
    ///
    /// # Errors
    /// Returns an I/O error if the directory or file cannot be created or written.
    pub fn new(_temp_root: &Path, _prompt: &str) -> io::Result<Self> {
        Err(io::ErrorKind::Unsupported.into())
    }

    /// The prompt path supplied to the sandbox and the argument renderer.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}
