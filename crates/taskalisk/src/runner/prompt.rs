//! Private storage for the prompt supplied by the task lifecycle.

use std::fs::{DirBuilder, Permissions};
use std::io::{self, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use tempfile::Builder;

/// The prompt and its private temporary directory, owned for one run.
pub struct PromptFile {
    path: PathBuf,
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
        // The adapter can write inside runtime. Its owner directory remains
        // outside the sandbox, which keeps the cleanup anchor stable.
        let runtime = directory.path().join("runtime");
        DirBuilder::new().mode(0o700).create(&runtime)?;
        let cleanup = PromptCleanup::start(directory.path())?;
        let _ = directory.keep();
        let (mut file, path) = Builder::new()
            .prefix("prompt-")
            .permissions(Permissions::from_mode(0o600))
            .tempfile_in(runtime)?
            .keep()?;
        file.write_all(prompt.as_bytes())?;
        Ok(Self { path, cleanup })
    }

    /// The prompt path supplied to the sandbox and the argument renderer.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn cleanup_lease(&self) -> io::Result<OwnedFd> {
        self.cleanup
            .0
            .as_ref()
            .and_then(|child| child.stdin.as_ref())
            .ok_or_else(|| io::Error::other("private runtime cleanup is unavailable"))?
            .as_fd()
            .try_clone_to_owned()
    }

    /// Removes the prompt directory and reports any cleanup failure.
    ///
    /// # Errors
    /// Returns an I/O error if the directory cannot be removed.
    pub fn close(mut self) -> io::Result<()> {
        self.cleanup.finish()
    }
}

struct PromptCleanup(Option<Child>);

impl PromptCleanup {
    fn start(directory: &Path) -> io::Result<Self> {
        let absolute = directory.canonicalize()?;
        // Traverse from the opened original directory and avoid glob expansion.
        // The sandbox cannot rename the owner or write to its parent. Check
        // the identity before removing the entry in case the host moved it.
        // The watcher signals any agent writers before it releases the pipe.
        let cleanup = r#"
            while IFS= read -r unused; do :; done
            for attempt in 1 2 3 4 5 6 7 8 9 10; do
                if /usr/bin/find -P . -depth ! -name . -delete; then
                    [ "$1" -ef . ] || exit 1
                    if /bin/rmdir -- "$1"; then exit 0; fi
                fi
                /bin/sleep 0.05
            done
            exit 1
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

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::{Duration, Instant};

    use super::PromptFile;

    #[test]
    fn the_supervision_pipe_holds_the_runtime_after_the_owner_closes() {
        let root = tempfile::tempdir().expect("fixture root");
        let mut prompt = PromptFile::new(root.path(), "fixture prompt").expect("create prompt");
        let watcher = prompt.cleanup_lease().expect("clone supervision pipe");
        let cleanup = prompt.cleanup.0.as_mut().expect("cleanup process");
        drop(cleanup.stdin.take().expect("runner-owned pipe"));
        let deadline = Instant::now() + Duration::from_millis(100);
        while Instant::now() < deadline {
            assert!(cleanup.try_wait().expect("poll cleanup").is_none());
            thread::sleep(Duration::from_millis(5));
        }
        assert!(prompt.path().exists());
        drop(watcher);
        prompt
            .close()
            .expect("cleanup after watcher released the pipe");
    }
}
