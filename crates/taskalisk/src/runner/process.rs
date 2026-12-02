//! Supervision for one process group started by the trusted sandbox adapter.

use std::io;
use std::process::{Command, ExitStatus};
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
enum Completion {
    Exited(ExitStatus),
    TimedOut,
}

fn supervise(command: &mut Command, _timeout: Duration) -> io::Result<Completion> {
    command.status().map(Completion::Exited)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{Completion, supervise};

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
        assert_eq!(completion, Completion::TimedOut);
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
        assert!(matches!(completion, Completion::Exited(status) if status.code() == Some(23)));
    }
}
