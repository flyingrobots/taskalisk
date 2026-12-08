//! The journal's git calls: an argument list, never a shell, and a fixed
//! environment.
//!
//! Every inherited `GIT_*` variable is removed, so neither a hook's
//! environment nor a caller's `GIT_CONFIG_*` chooses the repository or its
//! configuration. The user's own configuration still applies, because a
//! real remote needs its credential helper; the signing and verification
//! settings that decide trust are always passed on the command line.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// What one git call produced.
pub(super) struct Output {
    pub(super) success: bool,
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
}

impl Output {
    /// The standard output as text, without its final line break.
    pub(super) fn text(&self) -> Result<String, String> {
        String::from_utf8(self.stdout.clone())
            .map(|text| text.trim_end_matches('\n').to_owned())
            .map_err(|_| "git printed text that is not UTF-8".to_owned())
    }

    /// The standard error as text, for a diagnostic.
    pub(super) fn diagnostic(&self) -> String {
        String::from_utf8_lossy(&self.stderr).trim_end().to_owned()
    }
}

/// One call against `git_dir`, with `config` as `-c` settings, `input` on
/// standard input and `env` set after the inherited `GIT_*` variables are
/// removed.
pub(super) fn run(
    git_dir: &Path,
    config: &[String],
    args: &[&str],
    input: Option<&[u8]>,
    env: &[(&str, String)],
) -> Result<Output, String> {
    let mut command = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            command.env_remove(name);
        }
    }
    command.arg("--git-dir").arg(git_dir);
    for setting in config {
        command.arg("-c").arg(setting);
    }
    command
        .args(args)
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .envs(env.iter().map(|(name, value)| (name, value)))
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("git {}: {error}", args.join(" ")))?;
    let stdin = child.stdin.take();
    let output = std::thread::scope(|scope| {
        // Write on another thread, so a child that fills its output before
        // reading all its input never deadlocks.
        let writer = scope.spawn(move || match (stdin, input) {
            (Some(mut stdin), Some(input)) => stdin.write_all(input),
            _ => Ok(()),
        });
        let output = child.wait_with_output();
        let written = writer
            .join()
            .unwrap_or_else(|_| Err(std::io::Error::other("the input writer panicked")));
        (output, written)
    });
    let (output, written) = output;
    let output = output.map_err(|error| format!("git {}: {error}", args.join(" ")))?;
    written.map_err(|error| format!("git {}: {error}", args.join(" ")))?;
    Ok(Output {
        success: output.status.success(),
        stdout: output.stdout,
        stderr: output.stderr,
    })
}

/// One call that must succeed; returns its standard output as text.
pub(super) fn text(
    git_dir: &Path,
    config: &[String],
    args: &[&str],
    input: Option<&[u8]>,
    env: &[(&str, String)],
) -> Result<String, String> {
    let output = run(git_dir, config, args, input, env)?;
    if output.success {
        output.text()
    } else {
        Err(format!(
            "git {} failed: {}",
            args.join(" "),
            output.diagnostic()
        ))
    }
}

/// Whether `text` is a full object ID in lower-case hex.
pub(super) fn is_oid(text: &str) -> bool {
    matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
