//! Native macOS sandbox checks with a local socket and no provider credentials.

#![cfg(target_os = "macos")]

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener, TcpStream, UdpSocket};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde_json::json;
use taskalisk::runner::{
    AgentOutcome, AgentRun, AgentRunner, AgentSandbox, AgentSettings, AgentTarget,
    CodexModelEndpoint, OperatorSettings, RunError, SandboxCommand, SandboxOperation,
    SeatbeltBroker, SeatbeltGrant, SeatbeltSandbox, UnixBrokerIssueService, UnixBrokerTarget,
    UnixSeatbeltBroker, UnixSeatbeltBrokerProvider, UnixSeatbeltBrokerService,
    load_operator_settings, read_broker_issue,
};

struct LocalBroker {
    socket: PathBuf,
    expires_at: Instant,
    expected_timeout: Duration,
    grant_calls: AtomicUsize,
}

impl LocalBroker {
    fn verify_scope(issue: &IssueRef, repositories: &BTreeSet<Repo>) {
        assert_eq!(repositories, &BTreeSet::from([Repo::of(issue)]));
    }

    fn make_grant(&self, timeout: Duration) -> SeatbeltGrant {
        assert_eq!(timeout, self.expected_timeout);
        self.grant_calls.fetch_add(1, Ordering::Relaxed);
        SeatbeltGrant {
            socket: self.socket.clone(),
            credential_valid_until: self.expires_at,
        }
    }
}

impl SeatbeltBroker for LocalBroker {
    fn verify(&self, target: &AgentTarget<'_>) -> io::Result<()> {
        Self::verify_scope(target.issue, target.repositories);
        Ok(())
    }

    fn grant(&self, target: &AgentTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        SeatbeltBroker::verify(self, target)?;
        Ok(self.make_grant(timeout))
    }
}

impl UnixSeatbeltBrokerProvider for LocalBroker {
    fn verify(&self, target: &UnixBrokerTarget<'_>) -> io::Result<()> {
        Self::verify_scope(target.issue, target.repositories);
        assert!(target.worktree.metadata()?.is_dir());
        Ok(())
    }

    fn grant(&self, target: &UnixBrokerTarget<'_>, timeout: Duration) -> io::Result<SeatbeltGrant> {
        UnixSeatbeltBrokerProvider::verify(self, target)?;
        Ok(self.make_grant(timeout))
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

fn serve_fixture(count: usize, mut serve_next: impl FnMut() -> io::Result<()>) {
    for _ in 0..count {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match serve_next() {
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

fn run_with_fixture_broker(
    runner: &AgentRunner,
    sandbox: &SeatbeltSandbox<'_>,
    request: &AgentRun<'_>,
    provider: &LocalBroker,
    control: &UnixListener,
    data: &UnixListener,
) -> Result<AgentOutcome, RunError> {
    let timeout = Duration::from_mins(1);
    let service = UnixSeatbeltBrokerService::new(&request.target, provider, timeout)
        .expect("trusted broker service");
    let grant = SeatbeltGrant {
        socket: provider.socket.clone(),
        credential_valid_until: provider.expires_at,
    };
    let reader = |reference: &IssueRef| {
        assert_eq!(reference, request.target.issue);
        Ok(json!({"title": "Confined issue lookup"}))
    };
    let issue_service = UnixBrokerIssueService::new(&request.target, &grant, &reader)
        .expect("fixture issue service");
    thread::scope(|thread| {
        let server = thread.spawn(|| serve_fixture(3, || service.serve_next(control)));
        let route = thread.spawn(|| serve_fixture(1, || issue_service.serve_next(data)));
        AgentRunner::verify_sandbox(Some(sandbox), &request.target)
            .expect("verify the configured sandbox");
        assert_eq!(provider.grant_calls.load(Ordering::Relaxed), 0);
        let result = runner.run(Some(sandbox), request);
        server.join().expect("runner connected to control socket");
        assert_eq!(provider.grant_calls.load(Ordering::Relaxed), 1);
        route
            .join()
            .expect("confined child read an issue through the data socket");
        result
    })
}

fn native_operator_settings(
    root: &Path,
    worktree: &Path,
    control: &Path,
    client: &Path,
    git_tool: &Path,
) -> OperatorSettings {
    let git_data = installed_git_data(git_tool);
    let config_directory = root.join("operator");
    fs::create_dir(&config_directory).expect("operator configuration directory");
    fs::write(
        config_directory.join("settings.toml"),
        format!(
            r#"
[seatbelt]
broker_socket = {broker_socket}
tools = {tools}
read_only_files = {data}

[[agent]]
name = "fixture"
argv = {argv}
timeout_minutes = 1
"#,
            broker_socket = json!(control),
            tools = json!([client, git_tool]),
            data = json!([git_data.join("gitconfig"), git_data.join("gitattributes")]),
            argv = json!([
                client.to_str().expect("fixture executable path"),
                "--ignored",
                "--exact",
                "sandboxed_socket_fixture",
            ]),
        ),
    )
    .expect("write operator settings");
    load_operator_settings(&config_directory, worktree).expect("operator settings")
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
    let broker_provider = LocalBroker {
        socket,
        expires_at: Instant::now() + Duration::from_secs(120),
        expected_timeout: Duration::from_mins(1),
        grant_calls: AtomicUsize::default(),
    };
    let control = fixture.path().join("control.sock");
    let listener = UnixListener::bind(&control).expect("control socket");
    listener
        .set_nonblocking(true)
        .expect("bounded fixture accept");
    let settings =
        native_operator_settings(fixture.path(), &worktree, &control, &client, &git_tool);
    let seatbelt = settings.seatbelt.as_ref().expect("native sandbox settings");
    let broker_client =
        UnixSeatbeltBroker::new(&seatbelt.broker_socket).expect("trusted broker client");
    let sandbox = SeatbeltSandbox::from_settings(&broker_client, seatbelt)
        .expect("construct the configured native sandbox");
    let runner = AgentRunner::new(settings);
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let target = AgentTarget {
        issue: &issue,
        worktree: &worktree,
        repositories: &repositories,
    };
    let result = run_with_fixture_broker(
        &runner,
        &sandbox,
        &AgentRun {
            target,
            prompt: "fixture",
        },
        &broker_provider,
        &listener,
        &broker,
    );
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
    assert_denied_connections(&other, &tcp);
}

fn assert_denied_connections(other: &UnixListener, tcp: &TcpListener) {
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
fn sandbox_refuses_a_tool_directory_that_cannot_form_a_path_entry() {
    let fixture = tempfile::tempdir().expect("tool fixture directory");
    let directory = fixture.path().join("invalid:path");
    fs::create_dir(&directory).expect("tool directory");
    let tool = directory.join("agent");
    fs::write(&tool, "#!/bin/sh\nexit 0\n").expect("fixture executable");
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).expect("fixture mode");
    let provider = LocalBroker {
        socket: fixture.path().join("unused.sock"),
        expires_at: Instant::now() + Duration::from_secs(60),
        expected_timeout: Duration::from_secs(5),
        grant_calls: AtomicUsize::default(),
    };
    let result = SeatbeltSandbox::new(&provider, [tool]);
    assert!(matches!(result, Err(error) if error.kind() == ErrorKind::PermissionDenied));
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
        expires_at: Instant::now() + Duration::from_secs(60),
        expected_timeout: Duration::from_secs(5),
        grant_calls: AtomicUsize::default(),
    };
    let sandbox = SeatbeltSandbox::new(&provider, [tool]).expect("native sandbox");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let result = AgentRunner::verify_sandbox(
        Some(&sandbox),
        &AgentTarget {
            worktree: &linked,
            issue: &issue,
            repositories: &repositories,
        },
    );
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
    let socket = PathBuf::from(std::env::var_os("TASKALISK_BROKER_SOCKET").expect("broker socket"));
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("fixture issue");
    assert_eq!(
        read_broker_issue(&socket, &issue).expect("read issue in sandbox"),
        json!({"title": "Confined issue lookup"})
    );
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

#[test]
#[ignore = "requires native Seatbelt outside the outer test sandbox"]
fn configured_model_egress_opens_only_the_owned_ipv4_listener() {
    let fixture = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")
        .expect("private socket fixture");
    let worktree = fixture.path().join("worktree");
    fs::create_dir_all(worktree.join(".git/objects")).expect("standalone fixture layout");
    let socket = fixture.path().join("issue.sock");
    let _issue_listener = UnixListener::bind(&socket).expect("owned issue socket");
    let provider = LocalBroker {
        socket,
        expires_at: Instant::now() + Duration::from_secs(60),
        expected_timeout: Duration::from_secs(5),
        grant_calls: AtomicUsize::default(),
    };
    let endpoint = CodexModelEndpoint::bind().expect("bind the host model socket");
    let unrelated = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("other IPv4 endpoint");
    let same_port_ipv6 =
        TcpListener::bind((Ipv6Addr::LOCALHOST, endpoint.port())).expect("same port on IPv6");
    for listener in [&unrelated, &same_port_ipv6] {
        drop(
            TcpStream::connect(listener.local_addr().expect("listener address"))
                .expect("host can reach the negative control"),
        );
        drop(listener.accept().expect("negative control host connection"));
        listener.set_nonblocking(true).expect("bounded listener");
    }
    let same_port_udp =
        UdpSocket::bind((Ipv4Addr::LOCALHOST, endpoint.port())).expect("same port on UDP");
    let datagram = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("host UDP sender");
    datagram
        .send_to(
            b"host",
            same_port_udp.local_addr().expect("IPv4 UDP address"),
        )
        .expect("host can reach the UDP negative control");
    same_port_udp
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("bounded UDP read");
    let (bytes, _) = same_port_udp
        .recv_from(&mut [0; 16])
        .expect("host UDP packet");
    assert_eq!(bytes, 4);
    same_port_udp
        .set_nonblocking(true)
        .expect("bounded UDP listener");
    fs::write(
        worktree.join("other-port"),
        unrelated
            .local_addr()
            .expect("other address")
            .port()
            .to_string(),
    )
    .expect("record the negative control");
    run_native_model_client(&provider, &endpoint, &worktree);
    endpoint
        .listener()
        .set_nonblocking(true)
        .expect("bounded accept");
    let (mut stream, _) = endpoint
        .listener()
        .accept()
        .expect("admitted model connection");
    stream
        .set_nonblocking(false)
        .expect("blocking accepted stream");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("bounded bearer read");
    let mut observed = String::new();
    stream
        .read_to_string(&mut observed)
        .expect("read session bearer");
    assert!(
        observed == endpoint.token(),
        "confined client used a different session token"
    );
    assert_eq!(
        same_port_udp
            .recv_from(&mut [0; 16])
            .expect_err("UDP endpoint is denied")
            .kind(),
        ErrorKind::WouldBlock
    );
    for listener in [&unrelated, &same_port_ipv6] {
        assert_eq!(
            listener.accept().expect_err("endpoint is denied").kind(),
            ErrorKind::WouldBlock
        );
    }
}

fn run_native_model_client(provider: &LocalBroker, endpoint: &CodexModelEndpoint, worktree: &Path) {
    let client = std::env::current_exe().expect("test agent executable");
    let sandbox = SeatbeltSandbox::new(provider, [client.clone()])
        .expect("sandbox")
        .with_codex_model_endpoint(endpoint);
    let runner = AgentRunner::new(OperatorSettings {
        agents: vec![AgentSettings {
            name: "fixture".into(),
            argv: vec![
                client.to_str().expect("UTF-8 test executable").into(),
                "--ignored".into(),
                "--exact".into(),
                "confined_model_client_fixture".into(),
            ],
            timeout: Duration::from_secs(5),
        }],
        trust: Vec::new(),
        max_concurrent_agents: std::num::NonZeroUsize::MIN,
        seatbelt: None,
        github_broker: None,
        disk: None,
        ignored_repository_settings: false,
    });
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let outcome = runner
        .run(
            Some(&sandbox),
            &AgentRun {
                target: AgentTarget {
                    issue: &issue,
                    worktree,
                    repositories: &repositories,
                },
                prompt: "Use the approved localhost test endpoint.",
            },
        )
        .expect("native agent using the model endpoint");
    assert!(
        matches!(outcome, AgentOutcome::Exited(status) if status.success()),
        "{outcome:?}\n{}",
        fs::read_to_string(worktree.join("child-panic")).unwrap_or_default()
    );
}

#[test]
#[ignore = "child fixture launched by the native model egress test"]
fn confined_model_client_fixture() {
    std::panic::set_hook(Box::new(|panic| {
        let _ = fs::write("child-panic", panic.to_string());
    }));
    let home = PathBuf::from(std::env::var_os("CODEX_HOME").expect("owned Codex home"));
    let task_temp = home.parent().expect("task-owned temporary directory");
    let ancestor = task_temp.parent().expect("host ancestor");
    assert!(fs::metadata(ancestor).is_ok(), "canonicalization metadata");
    assert!(
        fs::read_dir(ancestor).is_err(),
        "no directory listing above the task"
    );
    let config_text = fs::read_to_string(home.join("config.toml")).expect("model config");
    let config: toml::Value = toml::from_str(&config_text).expect("valid Codex configuration");
    let provider = config["model_provider"]
        .as_str()
        .expect("configured model provider");
    let provider = &config["model_providers"][provider];
    let address = provider["base_url"]
        .as_str()
        .expect("trusted model endpoint");
    let address = address
        .strip_prefix("http://127.0.0.1:")
        .and_then(|value| value.strip_suffix("/v1"))
        .expect("fixed loopback URL");
    let port: u16 = address.parse().expect("loopback port");
    assert_eq!(provider["supports_websockets"].as_bool(), Some(false));
    let env_key = provider["env_key"]
        .as_str()
        .expect("session credential variable");
    let token = std::env::var(env_key).expect("local session token");
    assert!(!config_text.contains(&token));
    assert!(std::env::var_os("OPENAI_API_KEY").is_none());
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("approved loopback");
    stream
        .write_all(token.as_bytes())
        .expect("send model session credential");
    let other: u16 = fs::read_to_string("other-port")
        .expect("other port")
        .parse()
        .expect("port");
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, other)).is_err());
    assert!(TcpStream::connect((Ipv6Addr::LOCALHOST, port)).is_err());
    assert!(
        UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
            .and_then(|socket| socket.send_to(b"confined", (Ipv4Addr::LOCALHOST, port)))
            .is_err()
    );
}

#[test]
#[ignore = "requires native Seatbelt outside the outer test sandbox"]
fn probe_skips_an_executable_whose_interpreter_cannot_launch() {
    let fixture = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")
        .expect("private fixture");
    let worktree = fixture.path().join("worktree");
    fs::create_dir_all(worktree.join(".git/objects")).expect("standalone fixture");
    let unavailable = fixture.path().join("unlaunchable-agent");
    let missing_interpreter = fixture.path().join("missing-interpreter");
    fs::write(
        &unavailable,
        format!("#!{}\n", missing_interpreter.display()),
    )
    .expect("fixture with an unavailable interpreter");
    fs::set_permissions(&unavailable, fs::Permissions::from_mode(0o700))
        .expect("candidate looks executable");
    let socket = fixture.path().join("issues.sock");
    let _listener = UnixListener::bind(&socket).expect("fixture broker socket");
    let provider = LocalBroker {
        socket,
        expires_at: Instant::now() + Duration::from_secs(60),
        expected_timeout: Duration::from_secs(5),
        grant_calls: AtomicUsize::default(),
    };
    let healthy = std::env::current_exe().expect("usable test executable");
    let launcher = fixture.path().join("usable-agent");
    let interpreter = fixture.path().join("taskalisk-fixture-interpreter");
    fs::write(&launcher, "#!/usr/bin/env taskalisk-fixture-interpreter\n")
        .expect("launcher requires the allowlisted PATH");
    fs::write(
        &interpreter,
        "#!/bin/bash\nshift\nif test \"$1\" = --help; then exit 0; fi\nexec \"$@\"\n",
    )
    .expect("fixture interpreter");
    for executable in [&launcher, &interpreter] {
        fs::set_permissions(executable, fs::Permissions::from_mode(0o700))
            .expect("allowlisted fixture executable");
    }
    let sandbox = SeatbeltSandbox::new(
        &provider,
        [
            unavailable.clone(),
            launcher.clone(),
            interpreter,
            healthy.clone(),
            PathBuf::from("/bin/bash"),
        ],
    )
    .expect("native sandbox");
    let runner = AgentRunner::new(OperatorSettings {
        agents: vec![
            AgentSettings {
                name: "unlaunchable".into(),
                argv: vec![unavailable.to_string_lossy().into_owned()],
                timeout: Duration::from_secs(5),
            },
            AgentSettings {
                name: "usable".into(),
                argv: vec![
                    launcher.to_string_lossy().into_owned(),
                    healthy.to_string_lossy().into_owned(),
                    "--ignored".into(),
                    "--exact".into(),
                    "usable_agent_fixture".into(),
                ],
                timeout: Duration::from_secs(5),
            },
        ],
        trust: Vec::new(),
        max_concurrent_agents: std::num::NonZeroUsize::MIN,
        seatbelt: None,
        github_broker: None,
        disk: None,
        ignored_repository_settings: false,
    });
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let outcome = runner
        .run(
            Some(&sandbox),
            &AgentRun {
                target: AgentTarget {
                    issue: &issue,
                    worktree: &worktree,
                    repositories: &BTreeSet::from([Repo::of(&issue)]),
                },
                prompt: "Run the local agent selection fixture.",
            },
        )
        .expect("agent selection");
    assert!(
        matches!(outcome, AgentOutcome::Exited(status) if status.success()),
        "{outcome:?}"
    );
    assert!(worktree.join("usable-agent-invoked").is_file());
}

#[test]
#[ignore = "child fixture launched by the native agent selection test"]
fn usable_agent_fixture() {
    fs::write("usable-agent-invoked", "").expect("observable agent work");
}

fn alias_fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let fixture = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")
        .expect("private alias fixture");
    let releases = fixture.path().join("releases");
    let bin = fixture.path().join("bin");
    fs::create_dir(&releases).expect("release directory");
    fs::create_dir(&bin).expect("alias directory");
    let canonical = releases.join("agent-v2");
    fs::write(&canonical, "#!/bin/sh\nexit 0\n").expect("canonical executable");
    fs::set_permissions(&canonical, fs::Permissions::from_mode(0o700)).expect("executable mode");
    let alias = bin.join("agent");
    std::os::unix::fs::symlink(&canonical, &alias).expect("configured alias");
    let canonical = canonical.canonicalize().expect("canonical target");
    (fixture, alias, canonical)
}

fn unused_broker(directory: &Path) -> LocalBroker {
    LocalBroker {
        socket: directory.join("unused.sock"),
        expires_at: Instant::now() + Duration::from_secs(60),
        expected_timeout: Duration::from_secs(5),
        grant_calls: AtomicUsize::default(),
    }
}

fn prepared_probe(sandbox: &SeatbeltSandbox<'_>, worktree: &Path, name: &str) -> SandboxCommand {
    let issue = IssueRef::parse("flyingrobots/taskalisk#293").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    sandbox
        .prepare(
            &AgentTarget {
                issue: &issue,
                worktree,
                repositories: &repositories,
            },
            SandboxOperation::Probe {
                executable: std::ffi::OsStr::new(name),
            },
        )
        .expect("prepare the probe")
}

fn probed_executable(command: &SandboxCommand) -> Option<PathBuf> {
    match command.arguments.as_slice() {
        [.., tool, help] if help == "--help" => Some(PathBuf::from(tool)),
        _ => None,
    }
}

fn path_entries(command: &SandboxCommand) -> Vec<PathBuf> {
    let (_, path) = command
        .environment
        .iter()
        .find(|(key, _)| key == "PATH")
        .expect("sandbox PATH");
    std::env::split_paths(path).collect()
}

#[test]
fn configured_alias_resolves_to_its_canonical_executable() {
    let (fixture, alias, canonical) = alias_fixture();
    let provider = unused_broker(fixture.path());
    let sandbox = SeatbeltSandbox::new(&provider, [alias.clone()]).expect("sandbox");
    let worktree = fixture.path().join("worktree");
    for name in ["agent", "agent-v2"] {
        let probe = prepared_probe(&sandbox, &worktree, name);
        assert_eq!(probed_executable(&probe), Some(canonical.clone()), "{name}");
    }
    let probe = prepared_probe(&sandbox, &worktree, alias.to_str().expect("alias path"));
    assert_eq!(probed_executable(&probe), Some(canonical));
    let path = path_entries(&probe);
    assert!(
        path.contains(&alias.parent().expect("alias directory").to_path_buf()),
        "{path:?}"
    );
}

#[test]
fn alias_name_shared_by_two_executables_is_ambiguous() {
    let (fixture, alias, _) = alias_fixture();
    let other = fixture.path().join("other");
    fs::create_dir(&other).expect("second directory");
    let second = other.join("agent");
    fs::write(&second, "#!/bin/sh\nexit 0\n").expect("second executable");
    fs::set_permissions(&second, fs::Permissions::from_mode(0o700)).expect("executable mode");
    let provider = unused_broker(fixture.path());
    let sandbox = SeatbeltSandbox::new(&provider, [alias, second]).expect("sandbox");
    let probe = prepared_probe(&sandbox, &fixture.path().join("worktree"), "agent");
    assert_eq!(probed_executable(&probe), None);
}

#[test]
fn two_aliases_of_one_executable_are_not_ambiguous() {
    let (fixture, alias, canonical) = alias_fixture();
    let provider = unused_broker(fixture.path());
    let sandbox = SeatbeltSandbox::new(&provider, [alias, canonical.clone()]).expect("sandbox");
    let worktree = fixture.path().join("worktree");
    for name in ["agent", "agent-v2"] {
        let probe = prepared_probe(&sandbox, &worktree, name);
        assert_eq!(probed_executable(&probe), Some(canonical.clone()), "{name}");
    }
}

#[test]
#[ignore = "requires native Seatbelt outside the outer test sandbox"]
fn configured_alias_runs_directly_and_through_subprocess_lookup() {
    let fixture = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")
        .expect("private fixture");
    let worktree = fixture.path().join("worktree");
    fs::create_dir_all(worktree.join(".git/objects")).expect("standalone fixture");
    let bin = fixture.path().join("bin");
    fs::create_dir(&bin).expect("alias directory");
    let alias = bin.join("agent");
    let canonical = std::env::current_exe()
        .expect("test executable")
        .canonicalize()
        .expect("canonical test executable");
    assert_ne!(canonical.file_name(), alias.file_name());
    std::os::unix::fs::symlink(&canonical, &alias).expect("configured alias");
    let socket = fixture.path().join("issues.sock");
    let _listener = UnixListener::bind(&socket).expect("fixture broker socket");
    let provider = LocalBroker {
        socket,
        expires_at: Instant::now() + Duration::from_secs(60),
        expected_timeout: Duration::from_secs(5),
        grant_calls: AtomicUsize::default(),
    };
    let sandbox = SeatbeltSandbox::new(&provider, [alias]).expect("native sandbox");
    let runner = AgentRunner::new(OperatorSettings {
        agents: vec![AgentSettings {
            name: "alias".into(),
            argv: vec![
                "agent".into(),
                "--ignored".into(),
                "--exact".into(),
                "alias_agent_fixture".into(),
            ],
            timeout: Duration::from_secs(5),
        }],
        trust: Vec::new(),
        max_concurrent_agents: std::num::NonZeroUsize::MIN,
        seatbelt: None,
        github_broker: None,
        disk: None,
        ignored_repository_settings: false,
    });
    let issue = IssueRef::parse("flyingrobots/taskalisk#293").expect("issue");
    let outcome = runner.run(
        Some(&sandbox),
        &AgentRun {
            target: AgentTarget {
                issue: &issue,
                worktree: &worktree,
                repositories: &BTreeSet::from([Repo::of(&issue)]),
            },
            prompt: "Run the alias fixture.",
        },
    );
    assert!(
        matches!(outcome, Ok(AgentOutcome::Exited(status)) if status.success()),
        "{outcome:?}\n{}",
        fs::read_to_string(worktree.join("child-panic")).unwrap_or_default()
    );
    assert!(worktree.join("usable-agent-invoked").is_file());
}

#[test]
#[ignore = "child fixture launched by the native alias test"]
fn alias_agent_fixture() {
    std::panic::set_hook(Box::new(|panic| {
        let _ = fs::write("child-panic", panic.to_string());
    }));
    let status = Command::new("agent")
        .args(["--ignored", "--exact", "usable_agent_fixture"])
        .status()
        .expect("find the configured alias on PATH");
    assert!(status.success(), "{status}");
}

#[test]
fn alias_directory_inside_the_worktree_is_refused() {
    let (fixture, _, canonical) = alias_fixture();
    let worktree = fixture.path().join("worktree");
    fs::create_dir_all(worktree.join(".git/objects")).expect("standalone fixture");
    let planted = worktree.join("agent");
    std::os::unix::fs::symlink(&canonical, &planted).expect("alias in the worktree");
    let provider = unused_broker(fixture.path());
    let sandbox = SeatbeltSandbox::new(&provider, [planted]).expect("sandbox");
    let issue = IssueRef::parse("flyingrobots/taskalisk#293").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let result = AgentSandbox::verify(
        &sandbox,
        &AgentTarget {
            issue: &issue,
            worktree: &worktree,
            repositories: &repositories,
        },
    );
    let error = result.expect_err("alias directory in the worktree");
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    assert_eq!(
        error.to_string(),
        "Seatbelt tools and their data files must be outside the writable worktree"
    );
}

#[test]
fn every_link_in_an_alias_chain_is_admitted_for_lookup_only() {
    let (fixture, alias, canonical) = alias_fixture();
    let outer = fixture.path().join("outer");
    fs::create_dir(&outer).expect("outer alias directory");
    let chained = outer.join("agent-latest");
    std::os::unix::fs::symlink(&alias, &chained).expect("chained alias");
    let provider = unused_broker(fixture.path());
    let sandbox = SeatbeltSandbox::new(&provider, [chained]).expect("sandbox");
    let probe = prepared_probe(&sandbox, &fixture.path().join("worktree"), "agent-latest");
    assert_eq!(probed_executable(&probe), Some(canonical));
    let resolved = fixture.path().canonicalize().expect("resolved fixture");
    let mut expected = BTreeSet::from([
        resolved.join("bin/agent"),
        resolved.join("outer/agent-latest"),
    ]);
    let mut arguments = probe.arguments.iter();
    let profile = arguments.nth(1).expect("profile source").to_string_lossy();
    for parameter in arguments.filter_map(|argument| argument.to_str()) {
        if let Some((key, value)) = parameter.split_once('=')
            && key.starts_with("ALIAS")
        {
            assert!(
                profile.contains(&format!(
                    "(allow file-read-metadata (literal (param \"{key}\")))"
                )),
                "{profile}"
            );
            assert!(!profile.contains(&format!(
                "process-exec file-read* file-map-executable (literal (param \"{key}\"))"
            )));
            assert!(expected.remove(Path::new(value)), "{value}");
        }
    }
    assert!(expected.is_empty(), "{expected:?}");
}
