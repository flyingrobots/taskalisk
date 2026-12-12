//! The journal's git calls: an argument list, never a shell, and a fixed
//! environment.
//!
//! Every inherited `GIT_*` variable is removed, so neither a hook's
//! environment nor a caller's `GIT_CONFIG_*` chooses the repository or its
//! configuration. The user's own configuration still applies, because a
//! real remote needs its credential helper; the signing and verification
//! settings that decide trust are always passed on the command line.
//!
//! A call that reaches the remote ([`run_by`]) ends by a deadline the
//! caller sets (flyingrobots/taskalisk#515).

use std::io::{Read, Write as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// What one git call produced.
pub(crate) struct Output {
    pub(crate) success: bool,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: Vec<u8>,
}

impl Output {
    /// The standard output as text, without its final line break.
    pub(crate) fn text(&self) -> Result<String, String> {
        String::from_utf8(self.stdout.clone())
            .map(|text| text.trim_end_matches('\n').to_owned())
            .map_err(|_| "git printed text that is not UTF-8".to_owned())
    }

    /// The standard error as text, for a diagnostic.
    pub(crate) fn diagnostic(&self) -> String {
        String::from_utf8_lossy(&self.stderr).trim_end().to_owned()
    }
}

/// The command for one call against `git_dir`, with `config` as `-c`
/// settings and `env` set after the inherited `GIT_*` variables are removed.
fn command(git_dir: &Path, config: &[String], args: &[&str], env: &[(&str, String)]) -> Command {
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
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// One call against `git_dir`, with `config` as `-c` settings, `input` on
/// standard input and `env` set after the inherited `GIT_*` variables are
/// removed.
pub(crate) fn run(
    git_dir: &Path,
    config: &[String],
    args: &[&str],
    input: Option<&[u8]>,
    env: &[(&str, String)],
) -> Result<Output, String> {
    let mut command = command(git_dir, config, args, env);
    command.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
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

/// How often a call to the remote is checked against its deadline.
const POLL_INTERVAL: Duration = Duration::from_millis(5);

/// One call that reaches the remote and must end by `deadline`.
///
/// Git runs in its own process group, as the runner runs its children.
/// When the deadline passes first, the whole group is killed, so a
/// transport helper or `ssh` that Git started cannot keep the call open,
/// and the call fails. Its output is not read after the deadline, even if
/// a process that left the group still holds it open.
pub(super) fn run_by(git_dir: &Path, args: &[&str], deadline: Instant) -> Result<Output, String> {
    let failed = |why: &dyn std::fmt::Display| format!("git {}: {why}", args.join(" "));
    let late = || failed(&"the remote did not answer before the deadline");
    let mut command = command(git_dir, &[], args, &[]);
    command.stdin(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn().map_err(|error| failed(&error))?;
    let stdout = read_all(child.stdout.take());
    let stderr = read_all(child.stderr.take());
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => {
                stop(&mut child);
                return Err(failed(&error));
            }
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            stop(&mut child);
            return Err(late());
        }
        std::thread::sleep(remaining.min(POLL_INTERVAL));
    };
    let mut collect = |output: mpsc::Receiver<std::io::Result<Vec<u8>>>| {
        let remaining = deadline.saturating_duration_since(Instant::now());
        output.recv_timeout(remaining).map_or_else(
            |_| {
                // Git exited, but a process it started still holds the pipe.
                stop(&mut child);
                Err(late())
            },
            |read| read.map_err(|error| failed(&error)),
        )
    };
    let stdout = collect(stdout)?;
    let stderr = collect(stderr)?;
    Ok(Output {
        success: status.success(),
        stdout,
        stderr,
    })
}

/// Reads `pipe` to its end on another thread.
fn read_all(pipe: Option<impl Read + Send + 'static>) -> mpsc::Receiver<std::io::Result<Vec<u8>>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let read = pipe.map_or(Ok(0), |mut pipe| pipe.read_to_end(&mut bytes));
        let _ = sender.send(read.map(|_| bytes));
    });
    receiver
}

/// Kills the child's process group, then the child, and reaps it. The group
/// is signalled before the child is reaped, while the child's process ID
/// still pins the group ID.
fn stop(child: &mut Child) {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let group = rustix::process::Pid::from_child(child);
        let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// One call that must succeed; returns its standard output as text.
pub(crate) fn text(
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
