//! A runner slot is held until every supervised descendant has stopped,
//! including a descendant that left the supervisor's process group.
//!
//! The isolated supervisor fixture starts a child that starts this test
//! binary as a grandchild. The grandchild calls `setsid`, so a signal to the
//! supervisor's process group cannot reach it. The run must not return, and
//! so must not release its slot, while that grandchild is alive. The tests
//! signal only the grandchild they started, and only to clean up a failure.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use rustix::process::{Pid, Signal, getpgrp, getpid, getsid, kill_process, setsid};
use taskalisk::runner::{
    AgentOutcome, AgentRun, AgentRunner, AgentSandbox, AgentSettings, AgentTarget,
    OperatorSettings, RunError, SandboxCommand, SandboxOperation,
};

const MARKER: &str = "TASKALISK_FIXTURE_MARKER";
const FIXTURE_LIFETIME: Duration = Duration::from_secs(20);

/// The supervisor waits for the detached grandchild, then follows its mode.
const SUPERVISOR: &str = r#"( "$TASKALISK_FIXTURE_EXE" --exact detached_descendant_fixture --ignored --test-threads=1 & wait ) &
attempts=0
while test ! -s "$TASKALISK_FIXTURE_MARKER"; do
    attempts=$((attempts + 1))
    test "$attempts" -lt 1000 || exit 98
    /bin/sleep 0.01
done
test "$TASKALISK_FIXTURE_MODE" = loss && exit 0
exec /bin/sleep 30"#;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Cancellation,
    Timeout,
    SupervisorLoss,
}

struct DetachingSupervisor {
    marker: PathBuf,
    mode: Mode,
}

impl AgentSandbox for DetachingSupervisor {
    fn verify(&self, _target: &AgentTarget<'_>) -> io::Result<()> {
        Ok(())
    }

    fn prepare(
        &self,
        _target: &AgentTarget<'_>,
        operation: SandboxOperation<'_>,
    ) -> io::Result<SandboxCommand> {
        let script = match operation {
            SandboxOperation::Probe { .. } => "exit 0",
            SandboxOperation::Invoke { .. } => SUPERVISOR,
        };
        let mode = match self.mode {
            Mode::SupervisorLoss => "loss",
            Mode::Cancellation | Mode::Timeout => "hold",
        };
        Ok(SandboxCommand {
            executable: "/bin/sh".into(),
            arguments: vec!["-c".into(), script.into()],
            environment: vec![
                (
                    "TASKALISK_FIXTURE_EXE".into(),
                    std::env::current_exe()?.into(),
                ),
                (MARKER.into(), self.marker.clone().into()),
                ("TASKALISK_FIXTURE_MODE".into(), mode.into()),
            ],
            credential_valid_until: Instant::now().checked_add(Duration::from_secs(60)),
        })
    }
}

fn settings(timeout: Duration) -> OperatorSettings {
    OperatorSettings {
        agents: vec![AgentSettings {
            name: "detaching".into(),
            argv: vec!["detaching".into(), "{prompt_file}".into()],
            timeout,
        }],
        trust: Vec::new(),
        max_concurrent_agents: NonZeroUsize::MIN,
        seatbelt: None,
        github_broker: None,
        disk: None,
        ignored_repository_settings: false,
    }
}

/// Runs the fixture in one mode and returns the run result with the detached
/// grandchild's process ID.
fn run_detaching(mode: Mode) -> (Result<AgentOutcome, RunError>, i32) {
    let fixture = tempfile::tempdir().expect("fixture directory");
    let worktree = tempfile::tempdir().expect("fixture worktree");
    let marker = fixture.path().join("detached");
    let issue = IssueRef::parse("flyingrobots/taskalisk#292").expect("issue reference");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let timeout = match mode {
        Mode::Timeout => Duration::from_secs(3),
        Mode::Cancellation | Mode::SupervisorLoss => Duration::from_secs(15),
    };
    let runner = AgentRunner::new(settings(timeout));
    let sandbox = DetachingSupervisor {
        marker: marker.clone(),
        mode,
    };
    let request = AgentRun {
        target: AgentTarget {
            issue: &issue,
            worktree: worktree.path(),
            repositories: &repositories,
        },
        prompt: "fixture prompt",
    };
    let detached = || mode == Mode::Cancellation && detached_pid(&marker).is_some();
    let result = runner.run_until(Some(&sandbox), &request, &detached);
    let pid = detached_pid(&marker).expect("the fixture grandchild detached before the run ended");
    (result, pid)
}

fn detached_pid(marker: &Path) -> Option<i32> {
    fs::read_to_string(marker).ok()?.trim().parse().ok()
}

fn is_live(pid: i32) -> bool {
    let observed = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("observe the fixture grandchild");
    observed.status.success() && observed.stdout.trim_ascii_start().first() != Some(&b'Z')
}

/// Asserts the grandchild had stopped when the run returned its slot.
fn assert_stopped_at_release(pid: i32) {
    if is_live(pid) {
        // This test started the grandchild. Stop it so a failure leaks nothing.
        if let Some(pid) = Pid::from_raw(pid) {
            let _ = kill_process(pid, Signal::KILL);
        }
        panic!("the run released its slot while a detached descendant was alive");
    }
}

#[test]
fn cancellation_holds_the_slot_until_a_detached_descendant_stops() {
    let (result, pid) = run_detaching(Mode::Cancellation);
    assert_stopped_at_release(pid);
    assert!(
        matches!(result, Err(RunError::Io(ref error)) if error.kind() == io::ErrorKind::Interrupted),
        "{result:?}"
    );
}

#[test]
fn timeout_holds_the_slot_until_a_detached_descendant_stops() {
    let (result, pid) = run_detaching(Mode::Timeout);
    assert_stopped_at_release(pid);
    assert!(matches!(result, Ok(AgentOutcome::TimedOut)), "{result:?}");
}

#[test]
fn supervisor_loss_holds_the_slot_until_a_detached_descendant_stops() {
    let (result, pid) = run_detaching(Mode::SupervisorLoss);
    assert_stopped_at_release(pid);
    assert!(
        matches!(result, Ok(AgentOutcome::Exited(status)) if status.success()),
        "{result:?}"
    );
}

#[test]
#[ignore = "subprocess fixture: a descendant that leaves the supervisor's process group"]
fn detached_descendant_fixture() {
    let marker = PathBuf::from(std::env::var_os(MARKER).expect("fixture marker path"));
    setsid().expect("leave the supervisor's session and process group");
    let pid = getpid();
    assert_eq!(getpgrp(), pid, "the fixture leads its own process group");
    assert_eq!(
        getsid(None).expect("session"),
        pid,
        "the fixture leads its own session"
    );
    let partial = marker.with_extension("partial");
    fs::write(&partial, format!("{}\n", pid.as_raw_nonzero())).expect("write fixture marker");
    fs::rename(&partial, &marker).expect("publish fixture marker");
    // Bounded, so a failed run cannot leave the fixture running for long.
    thread::sleep(FIXTURE_LIFETIME);
}
