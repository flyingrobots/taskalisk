//! Native macOS sandbox checks with a local socket and no provider credentials.

#![cfg(target_os = "macos")]

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use taskalisk::runner::{
    AgentOutcome, AgentRun, AgentRunner, AgentSettings, AgentTarget, OperatorSettings,
    SeatbeltBroker, SeatbeltGrant, SeatbeltSandbox,
};

struct LocalBroker {
    socket: PathBuf,
}

impl SeatbeltBroker for LocalBroker {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        assert_eq!(
            target.repositories,
            &BTreeSet::from([Repo::of(target.issue)])
        );
        Ok(())
    }

    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        self.verify(target)?;
        assert_eq!(timeout, Duration::from_secs(5));
        Ok(SeatbeltGrant {
            socket: self.socket.clone(),
            credential_valid_until: Instant::now() + Duration::from_secs(60),
        })
    }
}

#[test]
#[ignore = "requires native Seatbelt, which cannot start inside some outer sandboxes"]
fn runner_isolates_files_executables_and_sockets() {
    let fixture = tempfile::tempdir_in("/tmp").expect("short socket fixture path");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("fixture worktree");
    let socket = fixture.path().join("broker.sock");
    let broker = UnixListener::bind(&socket).expect("broker listener");
    let other_socket = worktree.join("other.sock");
    let other = UnixListener::bind(&other_socket).expect("workspace listener");
    let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("loopback listener");
    let tcp_address = tcp.local_addr().expect("loopback address");
    fs::write(worktree.join("tcp-port"), tcp_address.port().to_string()).expect("fixture port");

    // All listeners are live before the confinement check.
    drop(UnixStream::connect(&socket).expect("broker reachable on host"));
    drop(broker.accept().expect("accept host broker connection"));
    drop(UnixStream::connect(&other_socket).expect("workspace socket reachable on host"));
    drop(other.accept().expect("accept host workspace connection"));
    drop(TcpStream::connect(tcp_address).expect("TCP reachable on host"));
    drop(tcp.accept().expect("accept host TCP connection"));
    broker.set_nonblocking(true).expect("nonblocking broker");
    other
        .set_nonblocking(true)
        .expect("nonblocking workspace socket");
    tcp.set_nonblocking(true).expect("nonblocking TCP");

    let client = std::env::current_exe().expect("fixture executable");
    let broker_provider = LocalBroker { socket };
    let sandbox =
        SeatbeltSandbox::new(&broker_provider, [client.clone()]).expect("construct native sandbox");
    let runner = AgentRunner::new(
        OperatorSettings {
            agents: vec![AgentSettings {
                name: "fixture".into(),
                argv: vec![
                    client.to_str().expect("fixture path").into(),
                    "--ignored".into(),
                    "--exact".into(),
                    "sandboxed_socket_fixture".into(),
                ],
                timeout: Duration::from_secs(5),
            }],
            max_concurrent_agents: std::num::NonZeroUsize::MIN,
            ignored_repository_settings: false,
        },
        Some(&sandbox),
    );
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let result = runner.run(&AgentRun {
        target: AgentTarget {
            issue: &issue,
            worktree: &worktree,
            repositories: &repositories,
        },
        prompt: "fixture",
    });
    assert!(
        matches!(result, Ok(AgentOutcome::Exited(status)) if status.success()),
        "{result:?}"
    );
    assert!(worktree.join("created").is_file());
    assert!(!fixture.path().join("outside").exists());
    drop(broker.accept().expect("accept confined connection"));
    assert_eq!(
        other
            .accept()
            .expect_err("no confined Unix connection")
            .kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(
        tcp.accept().expect_err("no confined TCP connection").kind(),
        ErrorKind::WouldBlock
    );
}

#[test]
#[ignore = "child fixture launched by runner_isolates_files_executables_and_sockets"]
fn sandboxed_socket_fixture() {
    let socket = std::env::var_os("TASKALISK_BROKER_SOCKET").expect("broker socket");
    drop(UnixStream::connect(socket).expect("connect to broker in sandbox"));
    assert!(UnixStream::connect("other.sock").is_err());
    let port = fs::read_to_string("tcp-port")
        .expect("read worktree")
        .parse::<u16>()
        .expect("port");
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    fs::write("created", "inside").expect("write within worktree");
    assert!(fs::write("../outside", "outside").is_err());
    assert!(Command::new("/bin/echo").arg("unlisted").status().is_err());
}
