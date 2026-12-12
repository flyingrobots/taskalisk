//! Supervision for one process group started by the trusted sandbox adapter.

use std::ffi::OsString;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, kill_process_group, waitid};

use super::AgentOutcome;
use super::containment::{ProcessTable, RunTree, SystemProcesses, TEARDOWN_LIMIT};

const POLL_INTERVAL: Duration = Duration::from_millis(10);
/// How often a live run's process tree is observed. Each observation reads
/// the whole process table, so this trades cost against the residual window
/// described in the containment module.
const OBSERVE_INTERVAL: Duration = Duration::from_millis(250);

#[cfg(any(target_os = "macos", test))]
pub(super) fn supervise(command: &mut Command, timeout: Duration) -> io::Result<AgentOutcome> {
    supervise_until(command, timeout, &|| false)
}

#[cfg(any(target_os = "macos", test))]
pub(super) fn supervise_until(
    command: &mut Command,
    timeout: Duration,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<AgentOutcome> {
    if cancelled() {
        return Err(cancelled_error());
    }
    let child = command.process_group(0).spawn()?;
    let group = Pid::from_child(&child);
    wait_for_group(child, group, timeout, cancelled)
}

pub(super) fn supervise_agent(
    program: &Path,
    args: &[OsString],
    environment: &[(OsString, OsString)],
    timeout: Duration,
    cleanup_lease: Option<OwnedFd>,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<AgentOutcome> {
    if cancelled() {
        return Err(cancelled_error());
    }
    // The watcher owns the process group and holds its identity until cleanup.
    // Its input pipe belongs to this runner. The runtime stays owned until
    // the watcher can signal the process group, even if the runner is killed.
    let cleanup_lease = cleanup_lease.map_or_else(Stdio::null, Stdio::from);
    let mut watcher = Command::new("/bin/sh")
        .current_dir("/")
        .env_clear()
        .args(["-c", r#"IFS= read -r unused || kill -KILL "-$$""#])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(cleanup_lease)
        .process_group(0)
        .spawn()?;
    let group = Pid::from_child(&watcher);
    let agent = Command::new(program)
        .current_dir("/")
        .env_clear()
        .envs(environment.iter().cloned())
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(group.as_raw_pid())
        .spawn();
    let outcome = agent.and_then(|child| wait_for_group(child, group, timeout, cancelled));
    // wait closes the runner's pipe even if spawning or waiting for the agent failed.
    let cleanup = watcher.wait();
    let outcome = outcome?;
    cleanup?;
    Ok(outcome)
}

fn cancelled_error() -> io::Error {
    io::Error::new(io::ErrorKind::Interrupted, "host operation cancelled")
}

fn wait_for_group(
    mut child: Child,
    group: Pid,
    timeout: Duration,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<AgentOutcome> {
    let start = Instant::now();
    let pid = Pid::from_child(&child);
    let mut tree = RunTree::new(pid, group);
    let mut observed = start;
    let exited = loop {
        if cancelled() {
            break Err(Errno::INTR);
        }
        if observed.elapsed() >= OBSERVE_INTERVAL {
            // Record descendants while their parent links still exist.
            // Teardown reads the table again and fails closed on error.
            if let Ok(rows) = SystemProcesses.snapshot() {
                tree.observe(&rows);
            }
            observed = Instant::now();
        }
        match waitid(
            WaitId::Pid(pid),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
        ) {
            Ok(Some(_)) => break Ok(true),
            Ok(None) | Err(Errno::INTR) => (),
            // Another reaper consumed the supervised child.
            Err(Errno::CHILD) => return Err(Errno::CHILD.into()),
            Err(error) => break Err(error),
        }
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            break Ok(false);
        }
        thread::sleep(remaining.min(POLL_INTERVAL));
    };
    // Stop the whole tree, including descendants that left the group, before
    // reaping: the unreaped supervisor keeps its parent links and group ID.
    let teardown = tree.stop_all(&mut SystemProcesses, Instant::now() + TEARDOWN_LIMIT);
    // A confirmed teardown leaves no live group member to signal. Otherwise
    // signal the group as well, and reap only after signalling it so the
    // leader's PID still pins the group ID.
    let cleanup = if teardown.is_ok() {
        Ok(())
    } else {
        kill_process_group(group, Signal::KILL)
    };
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
    teardown?;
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
    capture_attempt(command, input, limit, timeout, cancelled).map_err(|failure| failure.error)
}

/// A [`capture`] failure that says whether the host tool was launched.
#[cfg(target_os = "macos")]
pub(super) struct CaptureFailure {
    /// The tool was spawned, so it may have acted before the failure.
    pub(super) started: bool,
    pub(super) error: io::Error,
}

/// [`capture`], reporting whether a failure happened before the tool launched.
#[cfg(target_os = "macos")]
pub(super) fn capture_attempt(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: usize,
    timeout: Duration,
    cancelled: &dyn Fn() -> bool,
) -> Result<(AgentOutcome, Vec<u8>), CaptureFailure> {
    use std::io::{Read, Write};
    use std::process::Stdio;

    let unstarted = |error| CaptureFailure {
        started: false,
        error,
    };
    if cancelled() {
        return Err(unstarted(cancelled_error()));
    }
    command.stdout(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.process_group(0).spawn().map_err(unstarted)?;
    let input_pipe = child.stdin.take();
    let output_pipe = child.stdout.take();
    let started = |error| CaptureFailure {
        started: true,
        error,
    };
    thread::scope(|scope| -> io::Result<_> {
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
        let group = Pid::from_child(&child);
        let outcome = wait_for_group(child, group, timeout, cancelled);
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
    .map_err(started)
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
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::runner::PromptFile;
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{AgentOutcome, Pid, Signal, kill_process_group, supervise, supervise_agent};

    #[test]
    fn killing_the_runner_stops_its_supervised_group() {
        let fixture = tempfile::tempdir().expect("fixture directory");
        let marker = fixture.path().join("process-group");
        let member = fixture.path().join("process-member");
        let runtime = fixture.path().join("runtime-path");
        let mut runner = Command::new(std::env::current_exe().expect("fixture binary"))
            .args([
                "--exact",
                "runner::process::tests::parent_exit_fixture",
                "--ignored",
            ])
            .env("TASKALISK_TEST_GROUP_FILE", &marker)
            .env("TASKALISK_TEST_MEMBER_FILE", &member)
            .env("TASKALISK_TEST_RUNTIME_FILE", &runtime)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the runner fixture");
        let started = Instant::now();
        let (group, child, runtime_path) = loop {
            if let Ok(group) = fs::read_to_string(&marker)
                && let Ok(child) = fs::read_to_string(&member)
                && let Ok(runtime_path) = fs::read_to_string(&runtime)
                && Path::new(&runtime_path).parent() == Some(fixture.path())
                && Path::new(&runtime_path).join("runtime/activity").exists()
                && let Ok(group) = group.trim().parse()
                && let Ok(child) = child.trim().parse::<u32>()
                && let Some(group) = Pid::from_raw(group)
            {
                break (group, child, PathBuf::from(runtime_path));
            }
            if started.elapsed() >= Duration::from_secs(3) {
                let _ = runner.kill();
                runner.wait().expect("reap runner fixture");
                panic!("the sandbox process group did not start");
            }
            thread::sleep(Duration::from_millis(10));
        };
        let live = live_group_members(group);
        assert!(
            live.contains(&child),
            "the fixture descendant never entered the group"
        );
        assert!(
            live.len() >= 3,
            "the group should contain the watcher, agent and descendant"
        );
        runner
            .kill()
            .expect("kill the runner while its group is active");
        runner.wait().expect("reap killed runner");
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if live_group_members(group).is_empty() && !runtime_path.exists() {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let _ = kill_process_group(group, Signal::KILL);
        panic!("runner termination retained a live group member or private runtime");
    }

    fn live_group_members(group: Pid) -> Vec<u32> {
        let observed = Command::new("/bin/ps")
            .args(["-ax", "-o", "pgid=", "-o", "pid=", "-o", "stat="])
            .output()
            .expect("observe the process group");
        assert!(observed.status.success(), "process inspection failed");
        let rows = std::str::from_utf8(&observed.stdout).expect("process inspection is text");
        assert!(!rows.trim().is_empty(), "empty system process inventory");
        rows.lines()
            .filter_map(|row| {
                let mut fields = row.split_ascii_whitespace();
                let observed_group = fields.next()?.parse::<i32>().expect("process group ID");
                let pid = fields
                    .next()
                    .expect("process ID field")
                    .parse::<u32>()
                    .expect("process ID");
                let state = fields.next().expect("process state field");
                (observed_group == group.as_raw_pid() && !state.starts_with('Z')).then_some(pid)
            })
            .collect()
    }

    #[test]
    fn sandbox_supervision_preserves_exact_environment_and_arguments() {
        let fixture = tempfile::tempdir().expect("fixture directory");
        let args = [
            OsString::from("--exact"),
            OsString::from("runner::process::tests::launch_fixture"),
            OsString::from("--ignored"),
            OsString::from("--logfile"),
            fixture.path().join("argument with spaces").into_os_string(),
        ];
        let outcome = supervise_agent(
            &std::env::current_exe().expect("fixture binary"),
            &args,
            &[
                ("PWD".into(), "adapter directory".into()),
                ("SHLVL".into(), "7".into()),
            ],
            Duration::from_secs(2),
            None,
            &|| false,
        )
        .expect("supervise the environment fixture");
        assert!(matches!(outcome, AgentOutcome::Exited(status) if status.success()));
    }

    #[test]
    #[ignore = "subprocess fixture for exact arguments and environment"]
    fn launch_fixture() {
        let mut env: Vec<_> = std::env::vars_os().collect();
        env.sort();
        assert_eq!(
            env,
            [
                ("PWD".into(), "adapter directory".into()),
                ("SHLVL".into(), "7".into()),
            ]
        );
        let last = std::env::args_os()
            .last()
            .expect("fixture log path argument");
        assert_eq!(
            Path::new(&last).file_name().expect("fixture log file"),
            "argument with spaces"
        );
    }

    #[test]
    #[ignore = "subprocess fixture for parent exit"]
    fn parent_exit_fixture() {
        let group = std::env::var_os("TASKALISK_TEST_GROUP_FILE").expect("fixture group path");
        let member = std::env::var_os("TASKALISK_TEST_MEMBER_FILE").expect("fixture member path");
        let runtime =
            PathBuf::from(std::env::var_os("TASKALISK_TEST_RUNTIME_FILE").expect("runtime marker"));
        let directory = runtime.parent().expect("fixture directory");
        let prompt = PromptFile::new(directory, "private process fixture prompt").expect("prompt");
        fs::write(
            runtime,
            prompt
                .path()
                .parent()
                .and_then(Path::parent)
                .expect("private runtime owner")
                .as_os_str()
                .as_encoded_bytes(),
        )
        .expect("write runtime marker");
        let args = [
            OsString::from("-c"),
            OsString::from(
                r#"/bin/sleep 12 &
child=$!
/bin/ps -o pgid= -p "$$" > "$1"
printf '%s\n' "$child" > "$2"
while :; do
    printf '%s\n' active > "$3/activity"
    /bin/sleep 0.01
done"#,
            ),
            OsString::from("process-fixture"),
            group,
            member,
            prompt
                .path()
                .parent()
                .expect("private runtime")
                .as_os_str()
                .to_owned(),
        ];
        supervise_agent(
            Path::new("/bin/sh"),
            &args,
            &[],
            Duration::from_secs(10),
            Some(prompt.cleanup_lease().expect("runtime cleanup lease")),
            &|| false,
        )
        .expect("supervise parent-exit fixture");
        drop(prompt);
    }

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
    fn a_run_cancelled_before_launch_spawns_no_process() {
        // The agent path does not exist: any spawn attempt would fail with
        // NotFound, so Interrupted shows that no spawn was attempted.
        let outcome = supervise_agent(
            Path::new("/nonexistent/taskalisk-agent"),
            &[],
            &[],
            Duration::from_secs(2),
            None,
            &|| true,
        );
        assert!(
            matches!(outcome, Err(ref error) if error.kind() == std::io::ErrorKind::Interrupted),
            "{outcome:?}"
        );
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
