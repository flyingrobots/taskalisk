//! Supervision for one process group started by the trusted sandbox adapter.

use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, kill_process_group, waitid};

use super::AgentOutcome;

const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub(super) fn supervise(command: &mut Command, timeout: Duration) -> io::Result<AgentOutcome> {
    supervise_until(command, timeout, &|| false)
}

pub(super) fn supervise_until(
    command: &mut Command,
    timeout: Duration,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<AgentOutcome> {
    if cancelled() {
        return Err(cancelled_error());
    }
    wait_for_group(command.process_group(0).spawn()?, timeout, cancelled)
}

fn cancelled_error() -> io::Error {
    io::Error::new(io::ErrorKind::Interrupted, "host operation cancelled")
}

fn wait_for_group(
    mut child: Child,
    timeout: Duration,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<AgentOutcome> {
    let start = Instant::now();
    let group = Pid::from_child(&child);
    let exited = loop {
        if cancelled() {
            break Err(Errno::INTR);
        }
        match waitid(
            WaitId::Pid(group),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        ) {
            Ok(Some(_)) => break Ok(true),
            Ok(None) | Err(Errno::INTR) => (),
            // There is no child left to pin this group ID.
            Err(Errno::CHILD) => return Err(Errno::CHILD.into()),
            Err(error) => break Err(error),
        }
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            break Ok(false);
        }
        thread::sleep(remaining.min(POLL_INTERVAL));
    };
    // Reap only after signalling the group so the leader's PID still pins the group ID.
    let cleanup = kill_process_group(group, Signal::KILL);
    #[cfg(target_os = "macos")]
    let cleanup = if exited == Ok(true)
        && cleanup == Err(Errno::PERM)
        && darwin_group_has_no_live_members(group).unwrap_or(false)
    {
        Ok(())
    } else {
        cleanup
    };
    if matches!(cleanup, Err(error) if error != Errno::SRCH) {
        child.kill()?;
    }
    let status = child.wait()?;
    match cleanup {
        Ok(()) | Err(Errno::SRCH) => (),
        Err(error) => return Err(error.into()),
    }
    if exited == Err(Errno::INTR) {
        return Err(cancelled_error());
    }
    if exited? {
        Ok(AgentOutcome::Exited(status))
    } else {
        Ok(AgentOutcome::TimedOut)
    }
}

/// Capture bounded host-tool stdout and keep request bytes in an anonymous pipe.
#[cfg(target_os = "macos")]
pub(super) fn capture(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: usize,
    timeout: Duration,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<(AgentOutcome, Vec<u8>)> {
    use std::io::{Read, Write};
    use std::process::Stdio;

    if cancelled() {
        return Err(cancelled_error());
    }
    command.stdout(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.process_group(0).spawn()?;
    let input_pipe = child.stdin.take();
    let output_pipe = child.stdout.take();
    thread::scope(|scope| {
        let output = scope.spawn(move || {
            let stream = output_pipe.ok_or_else(|| io::Error::other("missing output pipe"))?;
            let mut bytes = Vec::new();
            stream.take(limit as u64 + 1).read_to_end(&mut bytes)?;
            Ok::<_, io::Error>(bytes)
        });
        let delivery = input.map(|bytes| {
            scope.spawn(move || {
                let mut stream =
                    input_pipe.ok_or_else(|| io::Error::other("missing input pipe"))?;
                stream.write_all(bytes)
            })
        });
        let outcome = wait_for_group(child, timeout, cancelled);
        let bytes = output
            .join()
            .map_err(|_| io::Error::other("output reader panicked"))?;
        let delivered = delivery.map(thread::ScopedJoinHandle::join);
        let outcome = outcome?;
        if let Some(delivered) = delivered {
            delivered.map_err(|_| io::Error::other("input writer panicked"))??;
        }
        let bytes = bytes?;
        if bytes.len() > limit {
            return Err(io::Error::other("host operation output exceeds its limit"));
        }
        Ok((outcome, bytes))
    })
}

/// Darwin reports EPERM for a group containing only an unreaped zombie.
#[cfg(target_os = "macos")]
fn darwin_group_has_no_live_members(group: Pid) -> io::Result<bool> {
    let snapshot = Command::new("/bin/ps")
        .env_clear()
        .args(["-ax", "-o", "pgid=", "-o", "stat="])
        .output()?;
    if !snapshot.status.success() {
        return Err(io::Error::other(
            "could not inspect the child process group",
        ));
    }
    let rows = std::str::from_utf8(&snapshot.stdout).map_err(io::Error::other)?;
    let group = group.as_raw_pid().to_string();
    for row in rows.lines() {
        let mut fields = row.split_ascii_whitespace();
        match (fields.next(), fields.next()) {
            (Some(id), Some(state)) if id != group || state.starts_with('Z') => (),
            (Some(_), Some(_)) => return Ok(false),
            _ => return Err(io::Error::other("invalid process group observation")),
        }
    }
    // The unreaped leader must still appear in a complete snapshot.
    Ok(rows
        .lines()
        .any(|row| row.split_ascii_whitespace().next() == Some(group.as_str())))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{AgentOutcome, supervise};

    #[test]
    fn timeout_stops_the_group_including_a_spawned_child() {
        let fixture = tempfile::tempdir().expect("fixture directory");
        let child_file = fixture.path().join("child-pid");
        let mut command = Command::new("/bin/sh");
        command.args([
            "-c",
            "/bin/sleep 3 &\nprintf '%s\\n' \"$!\" > \"$1\"\nwait",
            "timeout-fixture",
        ]);
        command.arg(&child_file);
        let completion =
            supervise(&mut command, Duration::from_secs(1)).expect("supervise fixture");
        assert_eq!(completion, AgentOutcome::TimedOut);
        let pid = fs::read_to_string(child_file).expect("the fixture started its child");
        let start = Instant::now();
        loop {
            let ps = Command::new("/bin/ps")
                .args(["-o", "stat=", "-p", pid.trim()])
                .output()
                .expect("observe child state");
            if !ps.status.success() || ps.stdout.trim_ascii_start().first() == Some(&b'Z') {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(1),
                "child still running"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_normal_exit_preserves_the_status() {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "exit 23"]);
        let completion =
            supervise(&mut command, Duration::from_secs(2)).expect("supervise fixture");
        assert!(matches!(completion, AgentOutcome::Exited(status) if status.code() == Some(23)));
    }

    #[test]
    fn a_normal_exit_stops_remaining_process_group_members() {
        let fixture = tempfile::tempdir().expect("fixture directory");
        let child_file = fixture.path().join("child-pid");
        let mut command = Command::new("/bin/sh");
        command.args([
            "-c",
            "/bin/sleep 3 &\nprintf '%s\\n' \"$!\" > \"$1\"\nexit 23",
            "exit-fixture",
        ]);
        command.arg(&child_file);
        let completion =
            supervise(&mut command, Duration::from_secs(2)).expect("supervise fixture");
        assert!(matches!(completion, AgentOutcome::Exited(status) if status.code() == Some(23)));

        let pid = fs::read_to_string(child_file).expect("the fixture started its child");
        let start = Instant::now();
        loop {
            let ps = Command::new("/bin/ps")
                .args(["-o", "stat=", "-p", pid.trim()])
                .output()
                .expect("observe child state");
            if !ps.status.success() || ps.stdout.trim_ascii_start().first() == Some(&b'Z') {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(1),
                "child still running after supervisor exit"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }
}
