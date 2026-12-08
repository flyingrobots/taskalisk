//! The containment unit for one supervised run: the supervisor, its process
//! group, and every descendant observed, including one that left the group.
//!
//! A process group bounds a run only while its descendants stay in it. A
//! descendant can call `setsid` or `setpgid` and leave. The unit follows
//! parent links in the process table as well as group membership, so such a
//! descendant stays a member while a link to it can be observed. Teardown
//! first stops every member and repeats until one complete snapshot shows the
//! whole tree stopped, so no member can fork or exit between that snapshot
//! and the kill that follows. A run's slot is released only after the unit
//! reports every member stopped.
//!
//! Residual limit: a descendant whose parent exits before any observation
//! sees it, and which also leaves its group in that window (a fast double
//! fork), has no observable link to the run. The runner observes the tree
//! while the run is live to narrow that window; only kernel containment
//! closes it.

use std::collections::BTreeSet;
use std::io;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, getpgrp, getpid, kill_process};

/// How long teardown may take before the run is refused with its slot held.
pub(super) const TEARDOWN_LIMIT: Duration = Duration::from_secs(10);
const TEARDOWN_INTERVAL: Duration = Duration::from_millis(5);

/// One process in a complete process table snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ProcessRow {
    pub pid: i32,
    pub ppid: i32,
    pub pgid: i32,
    pub state: ProcessState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ProcessState {
    Running,
    Stopped,
    Zombie,
}

/// The process table and signals, separated so teardown can be tested.
pub(super) trait ProcessTable {
    /// Returns a complete snapshot of the process table.
    fn snapshot(&mut self) -> io::Result<Vec<ProcessRow>>;
    /// Sends `signal` to one process. Teardown judges success from the next snapshot.
    fn signal(&mut self, pid: i32, signal: Signal);
}

/// The system process table, read with `/bin/ps`.
pub(super) struct SystemProcesses;

impl ProcessTable for SystemProcesses {
    fn snapshot(&mut self) -> io::Result<Vec<ProcessRow>> {
        let output = Command::new("/bin/ps")
            .env_clear()
            .args([
                "-ax", "-o", "pid=", "-o", "ppid=", "-o", "pgid=", "-o", "stat=",
            ])
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other("could not inspect the process table"));
        }
        let rows = std::str::from_utf8(&output.stdout).map_err(io::Error::other)?;
        let rows = rows
            .lines()
            .map(parse_row)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| io::Error::other("invalid process table observation"))?;
        // A complete snapshot includes the observer.
        let observer = getpid().as_raw_pid();
        if rows.iter().any(|row| row.pid == observer) {
            Ok(rows)
        } else {
            Err(io::Error::other("incomplete process table observation"))
        }
    }

    fn signal(&mut self, pid: i32, signal: Signal) {
        if let Some(pid) = Pid::from_raw(pid) {
            // ESRCH or a zombie's EPERM is settled by the next snapshot.
            let _ = kill_process(pid, signal);
        }
    }
}

fn parse_row(row: &str) -> Option<ProcessRow> {
    let mut fields = row.split_ascii_whitespace();
    let process = fields.next()?.parse().ok()?;
    let parent = fields.next()?.parse().ok()?;
    let group = fields.next()?.parse().ok()?;
    let state = match fields.next()?.as_bytes().first()? {
        b'Z' => ProcessState::Zombie,
        b'T' => ProcessState::Stopped,
        _ => ProcessState::Running,
    };
    Some(ProcessRow {
        pid: process,
        ppid: parent,
        pgid: group,
        state,
    })
}

/// The supervised processes of one run.
pub(super) struct RunTree {
    pids: BTreeSet<i32>,
    groups: BTreeSet<i32>,
    excluded: [i32; 2],
}

impl RunTree {
    /// Contains the supervisor `root` and the process group it was started in.
    pub(super) fn new(root: Pid, group: Pid) -> Self {
        Self::with_observer(
            root.as_raw_pid(),
            group.as_raw_pid(),
            [getpid().as_raw_pid(), getpgrp().as_raw_pid()],
        )
    }

    /// `excluded` names the observer's process and group, which are never members.
    fn with_observer(root: i32, group: i32, excluded: [i32; 2]) -> Self {
        Self {
            pids: BTreeSet::from([root]),
            groups: BTreeSet::from([group]),
            excluded,
        }
    }

    /// Extends the tree from one complete snapshot and returns the members
    /// that have not exited.
    pub(super) fn observe(&mut self, rows: &[ProcessRow]) -> Vec<ProcessRow> {
        let mut grown = true;
        while grown {
            grown = false;
            for row in rows {
                if self.excluded[0] == row.pid
                    || !(self.pids.contains(&row.pid)
                        || self.pids.contains(&row.ppid)
                        || self.groups.contains(&row.pgid))
                {
                    continue;
                }
                grown |= self.pids.insert(row.pid);
                // A member that leads a group created that group.
                if row.pgid == row.pid && !self.excluded.contains(&row.pgid) {
                    grown |= self.groups.insert(row.pgid);
                }
            }
        }
        // Forget exited processes and empty groups so a reused ID never joins.
        self.pids
            .retain(|pid| rows.iter().any(|row| row.pid == *pid));
        self.groups
            .retain(|group| rows.iter().any(|row| row.pgid == *group));
        rows.iter()
            .filter(|row| self.pids.contains(&row.pid) && row.state != ProcessState::Zombie)
            .copied()
            .collect()
    }

    /// Stops every member and returns only when a complete snapshot shows
    /// none alive. Members are frozen first; they are killed only when one
    /// snapshot shows the whole tree stopped, so none can fork unobserved.
    ///
    /// # Errors
    /// Returns an error, and the run's slot must stay held, if the process
    /// table cannot be read or a member is still alive at `deadline`.
    pub(super) fn stop_all(
        &mut self,
        processes: &mut dyn ProcessTable,
        deadline: Instant,
    ) -> io::Result<()> {
        loop {
            let live = self.observe(&processes.snapshot()?);
            if live.is_empty() {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(teardown_unconfirmed());
            }
            let frozen = live.iter().all(|row| row.state == ProcessState::Stopped);
            let signal = if frozen { Signal::KILL } else { Signal::STOP };
            for row in &live {
                processes.signal(row.pid, signal);
            }
            thread::sleep(TEARDOWN_INTERVAL);
        }
    }
}

/// The containment unit could not confirm that every member stopped.
#[derive(Debug)]
pub(super) struct TeardownUnconfirmed;

impl std::fmt::Display for TeardownUnconfirmed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a supervised descendant could not be confirmed stopped")
    }
}

impl std::error::Error for TeardownUnconfirmed {}

pub(super) fn teardown_unconfirmed() -> io::Error {
    io::Error::other(TeardownUnconfirmed)
}

/// Whether `error` reports unconfirmed teardown, which keeps a slot held.
pub(super) fn is_teardown_unconfirmed(error: &io::Error) -> bool {
    matches!(error.get_ref(), Some(inner) if inner.is::<TeardownUnconfirmed>())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::io;
    use std::time::{Duration, Instant};

    use rustix::process::Signal;

    use super::{
        ProcessRow, ProcessState, ProcessTable, RunTree, is_teardown_unconfirmed, parse_row,
    };

    const RUNNER: i32 = 100;
    const ROOT: i32 = 200;

    /// A process table that follows SIGSTOP and SIGKILL, except for `immune`.
    struct FakeTable {
        rows: BTreeMap<i32, ProcessRow>,
        immune: Option<i32>,
        signals: Vec<(i32, Signal)>,
    }

    impl FakeTable {
        fn new(rows: &[(i32, i32, i32)]) -> Self {
            Self {
                rows: rows
                    .iter()
                    .map(|&(pid, ppid, pgid)| {
                        (
                            pid,
                            ProcessRow {
                                pid,
                                ppid,
                                pgid,
                                state: ProcessState::Running,
                            },
                        )
                    })
                    .collect(),
                immune: None,
                signals: Vec::new(),
            }
        }
    }

    impl ProcessTable for FakeTable {
        fn snapshot(&mut self) -> io::Result<Vec<ProcessRow>> {
            Ok(self.rows.values().copied().collect())
        }

        fn signal(&mut self, pid: i32, signal: Signal) {
            self.signals.push((pid, signal));
            if self.immune == Some(pid) {
                return;
            }
            if signal == Signal::KILL {
                self.rows.remove(&pid);
            } else if let Some(row) = self.rows.get_mut(&pid) {
                row.state = ProcessState::Stopped;
            }
        }
    }

    fn tree() -> RunTree {
        RunTree::with_observer(ROOT, ROOT, [RUNNER, RUNNER])
    }

    fn pids(rows: &[ProcessRow]) -> Vec<i32> {
        rows.iter().map(|row| row.pid).collect()
    }

    #[test]
    fn a_descendant_that_left_the_group_remains_a_member() {
        // 300 joined the group; 400 is its child that called setsid; 500 is
        // 400's child in 400's new group, orphaned when 400's parent link
        // was lost. Unrelated processes and another run (600) stay outside.
        let table = FakeTable::new(&[
            (RUNNER, 1, RUNNER),
            (ROOT, RUNNER, ROOT),
            (300, ROOT, ROOT),
            (400, 300, 400),
            (500, 1, 400),
            (600, RUNNER, 600),
            (700, 1, 700),
        ]);
        let mut tree = tree();
        let live = tree.observe(&table.rows.values().copied().collect::<Vec<_>>());
        assert_eq!(pids(&live), [ROOT, 300, 400, 500]);
    }

    #[test]
    fn the_observer_and_its_group_never_become_members() {
        // A descendant moved into the runner's group must not draw the
        // runner, or the group's other processes, into the tree.
        let table = FakeTable::new(&[
            (RUNNER, 1, RUNNER),
            (ROOT, RUNNER, ROOT),
            (300, ROOT, RUNNER),
            (301, RUNNER, RUNNER),
        ]);
        let mut tree = tree();
        let live = tree.observe(&table.rows.values().copied().collect::<Vec<_>>());
        assert_eq!(pids(&live), [ROOT, 300]);
    }

    #[test]
    fn teardown_freezes_the_whole_tree_before_killing_it() {
        let mut table = FakeTable::new(&[
            (RUNNER, 1, RUNNER),
            (ROOT, RUNNER, ROOT),
            (300, ROOT, 300),
            (700, 1, 700),
        ]);
        let deadline = Instant::now() + Duration::from_secs(1);
        tree()
            .stop_all(&mut table, deadline)
            .expect("teardown confirms every member stopped");
        assert_eq!(
            table.signals,
            [
                (ROOT, Signal::STOP),
                (300, Signal::STOP),
                (ROOT, Signal::KILL),
                (300, Signal::KILL),
            ]
        );
        assert!(
            table.rows.contains_key(&700),
            "an unrelated process was signalled"
        );
    }

    #[test]
    fn a_member_that_survives_teardown_is_reported_unconfirmed() {
        let mut table = FakeTable::new(&[(RUNNER, 1, RUNNER), (ROOT, RUNNER, ROOT), (300, 1, 300)]);
        let mut tree = tree();
        tree.observe(
            &FakeTable::new(&[(ROOT, RUNNER, ROOT), (300, ROOT, 300)])
                .rows
                .values()
                .copied()
                .collect::<Vec<_>>(),
        );
        table.immune = Some(300);
        let deadline = Instant::now() + Duration::from_millis(100);
        let error = tree
            .stop_all(&mut table, deadline)
            .expect_err("a surviving member is never reported stopped");
        assert!(is_teardown_unconfirmed(&error), "{error:?}");
    }

    #[test]
    fn process_rows_parse_both_platforms_formats() {
        assert_eq!(
            parse_row("  41     1    41 Ss"),
            Some(ProcessRow {
                pid: 41,
                ppid: 1,
                pgid: 41,
                state: ProcessState::Running,
            })
        );
        assert_eq!(
            parse_row("7 6 5 T+").map(|row| row.state),
            Some(ProcessState::Stopped)
        );
        assert_eq!(
            parse_row("7 6 5 Z").map(|row| row.state),
            Some(ProcessState::Zombie)
        );
        assert_eq!(parse_row("7 6 Z"), None);
    }
}
