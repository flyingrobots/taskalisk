//! Private storage for the prompt supplied by the task lifecycle.

use std::fs::Permissions;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tempfile::{Builder, NamedTempFile, TempDir};

/// The prompt and its private temporary directory, owned for one run.
pub struct PromptFile {
    file: NamedTempFile,
    directory: TempDir,
}

impl PromptFile {
    /// Creates the prompt inside a new directory under the runner's temp root.
    ///
    /// # Errors
    /// Returns an I/O error if the directory or file cannot be created or written.
    pub fn new(temp_root: &Path, prompt: &str) -> io::Result<Self> {
        let directory = Builder::new()
            .prefix("taskalisk-run-")
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in(temp_root)?;
        let mut file = Builder::new()
            .prefix("prompt-")
            .permissions(Permissions::from_mode(0o600))
            .tempfile_in(directory.path())?;
        file.write_all(prompt.as_bytes())?;
        Ok(Self { file, directory })
    }

    /// The prompt path supplied to the sandbox and the argument renderer.
    #[must_use]
    pub fn path(&self) -> &Path {
        self.file.path()
    }

    /// Removes the prompt directory and reports any cleanup failure.
    ///
    /// # Errors
    /// Returns an I/O error if the directory cannot be removed.
    pub fn close(self) -> io::Result<()> {
        drop(self.file);
        self.directory.close()
    }
}
