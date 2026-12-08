//! The task's own Git checkout (flyingrobots/taskalisk#10).
//!
//! Each task gets a standalone clone of the origin under the operator's
//! checkout root, at `ROOT/owner/repo/N`, on a new task branch cut from the
//! origin's `main`. A standalone clone keeps the Git metadata and objects
//! inside the checkout, as the native sandbox requires (C8): it refuses
//! linked worktrees and alternates. An existing checkout is never reused.
//!
//! Hooks are not disabled (C11). The executor never checks out a branch it
//! did not create (C10), and the agent instruction files are read from the
//! origin's `main` as the clone fetched it, never from the task branch.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use issue_dag_core::IssueRef;

use super::{InstructionFile, Workspace};

/// The instruction files the prompt reads from `main`, in order.
pub const INSTRUCTION_FILES: [&str; 2] = ["CLAUDE.md", "AGENTS.md"];

/// Standalone checkouts of one repository under a root directory.
pub struct GitWorkspace {
    root: PathBuf,
    origin: OsString,
    base: String,
    environment: Vec<(OsString, OsString)>,
}

impl GitWorkspace {
    /// Checkouts of `origin`'s `base` branch under `root`. `environment`
    /// is added to every Git command, for example the operator's Git
    /// configuration and commit identity.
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

    fn git(&self, directory: &Path) -> Command {
        let mut command = Command::new("git");
        command
            .current_dir(directory)
            .envs(self.environment.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::null());
        command
    }

    fn base_ref(&self) -> String {
        format!("refs/remotes/origin/{}", self.base)
    }
}

fn checked(output: io::Result<Output>) -> io::Result<String> {
    let output = output?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    String::from_utf8(output.stdout).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && !name.contains(['\0', '\n', '\r', ' '])
}

impl Workspace for GitWorkspace {
    fn create(&self, task: &IssueRef, branch: &str) -> io::Result<PathBuf> {
        if !valid_name(branch) || !valid_name(&self.base) {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let parent = self.root.join(task.owner()).join(task.repo());
        fs::create_dir_all(&parent)?;
        let checkout = parent.join(task.number().to_string());
        if fs::symlink_metadata(&checkout).is_ok() {
            return Err(io::Error::from(io::ErrorKind::AlreadyExists));
        }
        checked(
            self.git(&parent)
                .args(["clone", "--quiet", "--no-hardlinks", "--branch"])
                .arg(&self.base)
                .arg("--")
                .arg(&self.origin)
                .arg(&checkout)
                .output(),
        )?;
        checked(
            self.git(&checkout)
                .args(["switch", "--quiet", "--no-track", "-c", branch])
                .arg(self.base_ref())
                .output(),
        )?;
        Ok(checkout)
    }

    fn instructions(&self, checkout: &Path) -> io::Result<Vec<InstructionFile>> {
        let mut files = Vec::new();
        for name in INSTRUCTION_FILES {
            let object = format!("{}:{name}", self.base_ref());
            let kind = self
                .git(checkout)
                .args(["cat-file", "-t", "--end-of-options", &object])
                .output()?;
            if !kind.status.success() {
                continue;
            }
            if kind.stdout != b"blob\n" {
                return Err(io::Error::from(io::ErrorKind::InvalidData));
            }
            let text = checked(
                self.git(checkout)
                    .args(["cat-file", "blob", &object])
                    .output(),
            )?;
            files.push(InstructionFile {
                name: name.to_owned(),
                text,
            });
        }
        Ok(files)
    }

    fn commit_empty(&self, checkout: &Path, message: &str) -> io::Result<String> {
        let mut child = self
            .git(checkout)
            .args(["commit", "--quiet", "--allow-empty", "--file", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("commit message pipe"))?
            .write_all(message.as_bytes())?;
        checked(child.wait_with_output())?;
        self.head(checkout)
    }

    fn head(&self, checkout: &Path) -> io::Result<String> {
        let head = checked(
            self.git(checkout)
                .args(["rev-parse", "--verify", "HEAD^{commit}"])
                .output(),
        )?;
        Ok(head.trim().to_owned())
    }
}
