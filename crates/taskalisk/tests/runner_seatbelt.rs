//! Native macOS sandbox checks with a local socket and no provider credentials.

#![cfg(target_os = "macos")]

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use taskalisk::runner::{
    AgentOutcome, AgentRun, AgentRunner, AgentSettings, AgentTarget, OperatorSettings, RunError,
    SeatbeltBroker, SeatbeltGrant, SeatbeltSandbox, UnixSeatbeltBroker, UnixSeatbeltBrokerService,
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

fn native_git() -> PathBuf {
    let output = Command::new("/usr/bin/xcrun")
        .args(["-f", "git"])
        .output()
        .expect("resolve OS Git");
    assert!(output.status.success());
    PathBuf::from(String::from_utf8(output.stdout).expect("Git path").trim())
}

fn installed_git_data(tool: &Path) -> PathBuf {
    tool.parent()
        .and_then(Path::parent)
        .expect("Git installation root")
        .join("share/git-core")
}

fn serve_fixture(service: &UnixSeatbeltBrokerService<'_>, listener: &UnixListener) {
    for _ in 0..2 {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match service.serve_next(listener) {
                Ok(()) => break,
                Err(error)
                    if error.kind() == ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("fixture broker request failed: {error}"),
            }
        }
    }
}

fn git(tool: &Path, worktree: &Path, args: &[&str]) -> Output {
    let output = Command::new(tool)
        .env_clear()
        .env("HOME", worktree)
        .env("GIT_ATTR_NOSYSTEM", "1")
        .args([
            "-c",
            "user.name=Runner Fixture",
            "-c",
            "user.email=runner@example.invalid",
        ])
        .arg("-C")
        .arg(worktree)
        .args(args)
        .output()
        .expect("fixture Git command");
    assert!(
        output.status.success(),
        "{args:?}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[test]
#[ignore = "requires native Seatbelt, which cannot start inside some outer sandboxes"]
fn runner_isolates_files_executables_and_sockets() {
    let fixture = tempfile::tempdir_in("/tmp").expect("short socket fixture path");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("fixture worktree");
    let git_tool = native_git();
    git(
        &git_tool,
        &worktree,
        &["init", "--quiet", "--initial-branch=fixture"],
    );
    fs::write(
        worktree.join("git-tool"),
        git_tool.to_str().expect("Git path"),
    )
    .expect("record tool path");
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
    let control = fixture.path().join("control.sock");
    let listener = UnixListener::bind(&control).expect("control socket");
    listener
        .set_nonblocking(true)
        .expect("bounded fixture accept");
    let broker_client = UnixSeatbeltBroker::new(&control).expect("trusted broker client");
    let git_data = installed_git_data(&git_tool);
    let sandbox = SeatbeltSandbox::new(&broker_client, [client.clone(), git_tool.clone()])
        .expect("construct native sandbox")
        .with_read_only_files([git_data.join("gitconfig"), git_data.join("gitattributes")])
        .expect("admit installed Git data files");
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
    let target = AgentTarget {
        issue: &issue,
        worktree: &worktree,
        repositories: &repositories,
    };
    let service = UnixSeatbeltBrokerService::new(&target, &broker_provider, Duration::from_secs(5))
        .expect("trusted broker service");
    let result = thread::scope(|thread| {
        let server = thread.spawn(|| serve_fixture(&service, &listener));
        let result = runner.run(&AgentRun {
            target: AgentTarget {
                issue: &issue,
                worktree: &worktree,
                repositories: &repositories,
            },
            prompt: "fixture",
        });
        server
            .join()
            .expect("runner connected through control endpoint");
        result
    });
    assert!(
        matches!(result, Ok(AgentOutcome::Exited(status)) if status.success()),
        "{result:?}\n{}",
        fs::read_to_string(worktree.join("child-panic")).unwrap_or_default()
    );
    assert!(worktree.join("created").is_file());
    assert_eq!(
        git(&git_tool, &worktree, &["show", "HEAD:created"]).stdout,
        b"inside"
    );
    assert!(!fixture.path().join("outside").exists());
    assert_fixture_connections(&broker, &other, &tcp);
}

fn assert_fixture_connections(broker: &UnixListener, other: &UnixListener, tcp: &TcpListener) {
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
#[ignore = "requires native Seatbelt"]
fn linked_worktree_is_refused_at_verification() {
    let fixture = tempfile::tempdir().expect("Git fixture directory");
    let source = fixture.path().join("source");
    fs::create_dir(&source).expect("source checkout");
    let tool = native_git();
    git(
        &tool,
        &source,
        &["init", "--quiet", "--initial-branch=fixture"],
    );
    git(
        &tool,
        &source,
        &["commit", "--quiet", "--allow-empty", "-m", "base"],
    );
    let linked = fixture.path().join("linked");
    git(
        &tool,
        &source,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            linked.to_str().expect("linked path"),
        ],
    );
    let provider = LocalBroker {
        socket: fixture.path().join("unused.sock"),
    };
    let sandbox = SeatbeltSandbox::new(&provider, [tool]).expect("native sandbox");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let runner = AgentRunner::new(
        OperatorSettings {
            agents: vec![],
            max_concurrent_agents: std::num::NonZeroUsize::MIN,
            ignored_repository_settings: false,
        },
        Some(&sandbox),
    );
    let result = runner.verify_sandbox(&AgentTarget {
        worktree: &linked,
        issue: &issue,
        repositories: &repositories,
    });
    assert!(
        matches!(result, Err(RunError::Io(ref error)) if error.kind() == ErrorKind::PermissionDenied),
        "{result:?}"
    );
}

#[test]
#[ignore = "child fixture launched by runner_isolates_files_executables_and_sockets"]
fn sandboxed_socket_fixture() {
    std::panic::set_hook(Box::new(|panic| {
        let _ = fs::write("child-panic", panic.to_string());
    }));
    let socket = std::env::var_os("TASKALISK_BROKER_SOCKET").expect("broker socket");
    drop(UnixStream::connect(socket).expect("connect to broker in sandbox"));
    assert!(UnixStream::connect("../control.sock").is_err());
    assert!(UnixStream::connect("other.sock").is_err());
    let port = fs::read_to_string("tcp-port")
        .expect("read worktree")
        .parse::<u16>()
        .expect("port");
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    fs::write("created", "inside").expect("write within worktree");
    assert!(fs::write("../outside", "outside").is_err());
    assert!(Command::new("/bin/echo").arg("unlisted").status().is_err());
    let tool = PathBuf::from(fs::read_to_string("git-tool").expect("approved Git path"));
    let config = installed_git_data(&tool).join("gitconfig");
    assert!(fs::File::open(&config).is_ok());
    assert!(fs::OpenOptions::new().write(true).open(config).is_err());
    for args in [
        &["add", "created"][..],
        &["commit", "--quiet", "-m", "Sandbox fixture"],
    ] {
        let log = fs::File::create("git-error").expect("Git diagnostics in the worktree");
        let status = Command::new(&tool)
            .args([
                "-c",
                "user.name=Runner Fixture",
                "-c",
                "user.email=runner@example.invalid",
            ])
            .args(args)
            .stderr(log)
            .status()
            .expect("start Git in the sandbox");
        assert!(
            status.success(),
            "{args:?} {status}: {}",
            fs::read_to_string("git-error").unwrap_or_default()
        );
    }
}
