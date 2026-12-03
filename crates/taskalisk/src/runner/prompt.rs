//! Private storage for the prompt supplied by the task lifecycle.

use std::fs::Permissions;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use tempfile::{Builder, NamedTempFile};

/// The prompt and its private temporary directory, owned for one run.
pub struct PromptFile {
    file: NamedTempFile,
    cleanup: PromptCleanup,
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
        // Establish cleanup before writing the prompt or admitting a runtime.
        let cleanup = PromptCleanup::start(directory.path())?;
        let directory = directory.keep();
        let mut file = Builder::new()
            .prefix("prompt-")
            .permissions(Permissions::from_mode(0o600))
            .tempfile_in(directory)?;
        file.write_all(prompt.as_bytes())?;
        Ok(Self { file, cleanup })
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
        let Self { file, mut cleanup } = self;
        drop(file);
        cleanup.finish()
    }
}

struct PromptCleanup(Option<Child>);

impl PromptCleanup {
    fn start(directory: &Path) -> io::Result<Self> {
        let absolute = directory.canonicalize()?;
        // Recursive removal stays anchored to the original directory, even if
        // the path gets replaced. The absolute path is only used with rmdir.
        let cleanup = r#"
            IFS= read -r unused || :
            /bin/rm -rf -- ./* ./.[!.]* ./..?* || exit 1
            exec /bin/rmdir -- "$1"
        "#;
        let child = Command::new("/bin/sh")
            .env_clear()
            .current_dir(&absolute)
            .args(["-c", cleanup, "taskalisk-prompt-cleanup"])
            .arg(&absolute)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        Ok(Self(Some(child)))
    }

    fn finish(&mut self) -> io::Result<()> {
        let Some(mut child) = self.0.take() else {
            return Ok(());
        };
        // Closing the pipe also starts cleanup if the runner is killed.
        if child.wait()?.success() {
            Ok(())
        } else {
            Err(io::Error::other("private runtime could not be removed"))
        }
    }
}

impl Drop for PromptCleanup {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}
