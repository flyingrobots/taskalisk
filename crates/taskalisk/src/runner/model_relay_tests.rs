//! Local wire tests for the host Responses relay.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;

use super::{CodexResponsesRelay, SeatbeltBroker, SeatbeltGrant};
use std::path::PathBuf;

use super::AgentTarget;

const HOST_KEY: &str = "fixture_upstream_only";

#[test]
fn the_model_relay_admits_one_route_and_streams_without_disclosing_the_host_key() {
    let upstream = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("upstream fixture");
    upstream.set_nonblocking(true).expect("bounded accept");
    let url = format!(
        "http://{}/v1/responses",
        upstream.local_addr().expect("provider URL")
    );
    let relay = CodexResponsesRelay::new_at("fixture-model", HOST_KEY, &url).expect("host relay");
    let (release, wait) = mpsc::channel();
    let upstream = thread::spawn(move || {
        let mut wire = accept(&upstream);
        let request = read_head(&mut wire);
        assert!(
            request.starts_with("POST /v1/responses HTTP/1.1"),
            "{request}"
        );
        let headers = request.to_ascii_lowercase();
        assert!(headers.contains("authorization: bearer fixture_upstream_only"));
        assert!(!headers.contains("x-agent-header"));
        let length: usize = headers
            .lines()
            .find_map(|line| line.strip_prefix("content-length: "))
            .expect("provider body length")
            .parse()
            .expect("body length");
        let mut payload = vec![0; length];
        wire.read_exact(&mut payload)
            .expect("provider request body");
        let body: serde_json::Value = serde_json::from_slice(&payload).expect("request JSON");
        assert_eq!(body["model"], "fixture-model");
        assert_eq!(body["store"], false);

        let wire = wire.get_mut();
        wire.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n",
        )
        .expect("provider response");
        wire.write_all(b"event: response.created\ndata: fixture\n\n")
            .expect("first SSE event");
        wire.flush().expect("forward first event immediately");
        wait.recv_timeout(Duration::from_secs(3))
            .expect("first event reached the agent");
        wire.write_all(b"event: response.completed\ndata: fixture\n\n")
            .expect("last SSE event");
    });
    relay
        .with_session(|endpoint| {
            let local = endpoint.listener().local_addr().expect("relay address");
            let body = json!({"model":"fixture-model","input":"hello","stream":true,
                          "tools":[{"type":"function","name":"local_command"}]})
            .to_string();
            assert_relay_refusals(local, endpoint.token(), &body);

            let mut wire = post(local, "/v1/responses", endpoint.token(), &body);
            let headers = read_head(&mut wire);
            assert!(headers.starts_with("HTTP/1.1 200"));
            assert!(
                headers
                    .to_ascii_lowercase()
                    .contains("content-type: text/event-stream")
            );
            assert!(!headers.contains(HOST_KEY));
            let mut first = String::new();
            while !first.contains("event: response.created") {
                assert_ne!(wire.read_line(&mut first).expect("streamed first event"), 0);
            }
            assert!(!first.contains(HOST_KEY));
            release.send(()).expect("allow upstream to finish");
            let mut last = String::new();
            wire.read_to_string(&mut last)
                .expect("streamed final event");
            assert!(last.contains("event: response.completed"));
        })
        .expect("relay session");
    upstream.join().expect("one forwarded request");
}

#[test]
fn the_relay_accepts_supported_media_types_in_any_case_and_refuses_the_rest() {
    let cases = [
        ("text/event-stream", 200, "text/event-stream"),
        ("TEXT/EVENT-STREAM", 200, "text/event-stream"),
        ("text/event-stream; charset=utf-8", 200, "text/event-stream"),
        ("Text/Event-Stream; charset=utf-8", 200, "text/event-stream"),
        (
            "Text/Event-Stream ; charset=utf-8",
            200,
            "text/event-stream",
        ),
        ("Application/JSON", 200, "application/json"),
        ("APPLICATION/JSON", 200, "application/json"),
        ("Application/JSON; charset=utf-8", 200, "application/json"),
        ("Application/JSON ; charset=utf-8", 200, "application/json"),
        ("text/plain", 502, ""),
    ];
    for (content_type, expected_status, forwarded) in cases {
        let content_type = content_type.to_owned();
        let upstream = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("upstream fixture");
        upstream.set_nonblocking(true).expect("bounded accept");
        let url = format!(
            "http://{}/v1/responses",
            upstream.local_addr().expect("provider URL")
        );
        let relay =
            CodexResponsesRelay::new_at("fixture-model", HOST_KEY, &url).expect("host relay");
        let provider_content_type = content_type.clone();
        let provider = thread::spawn(move || {
            let mut wire = accept(&upstream);
            let request = read_head(&mut wire);
            let headers = request.to_ascii_lowercase();
            let length: usize = headers
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .expect("provider body length")
                .parse()
                .expect("body length");
            wire.read_exact(&mut vec![0; length])
                .expect("provider body");
            wire.get_mut()
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {provider_content_type}\r\nConnection: close\r\n\r\n"
                    )
                    .as_bytes(),
                )
                .expect("provider response");
        });
        relay
            .with_session(|endpoint| {
                let mut wire = post(
                    endpoint.listener().local_addr().expect("relay address"),
                    "/v1/responses",
                    endpoint.token(),
                    r#"{"model":"fixture-model","input":"fixture"}"#,
                );
                let head = read_head(&mut wire);
                assert!(
                    head.starts_with(&format!("HTTP/1.1 {expected_status}")),
                    "{content_type}: {head}"
                );
                if expected_status == 200 {
                    assert!(
                        head.lines().any(|line| {
                            line.split_once(':').is_some_and(|(name, value)| {
                                name.eq_ignore_ascii_case("content-type")
                                    && value.trim() == forwarded
                            })
                        }),
                        "{content_type}: {head}"
                    );
                    let mut body = String::new();
                    wire.read_to_string(&mut body).expect("relay body");
                }
            })
            .expect("relay session");
        provider.join().expect("upstream responded");
    }
}

fn assert_relay_refusals(local: SocketAddr, bearer: &str, body: &str) {
    assert_status(local, "/v1/responses", "wrong", body, 401);
    assert_status(local, "/v1/responses?other=1", bearer, body, 404);
    assert_status(local, "/v1/files", bearer, body, 404);
    assert_status(
        local,
        "/v1/responses",
        bearer,
        &body.replace("fixture-model", "other-model"),
        400,
    );
    assert_status(
        local,
        "/v1/responses",
        bearer,
        &body.replace("function", "web_search"),
        400,
    );

    assert_status(
        local, "/v1/responses", bearer,
        &json!({"model":"fixture-model","input":[{"type":"input_image","image_url":"https://outside.invalid/image"}]}).to_string(),
        400,
    );
    assert_status(
        local, "/v1/responses", bearer,
        &json!({"model":"fixture-model","input":"hello","tools":[{"type":"namespace","tools":[{"type":"web_search"}]}]}).to_string(),
        400,
    );
}

#[test]
fn ending_the_session_cancels_the_provider_stream() {
    let upstream = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("upstream fixture");
    upstream.set_nonblocking(true).expect("bounded accept");
    let url = format!(
        "http://{}/v1/responses",
        upstream.local_addr().expect("provider URL")
    );
    let relay = CodexResponsesRelay::new_at("fixture-model", HOST_KEY, &url).expect("relay");
    let provider = thread::spawn(move || {
        let mut wire = accept(&upstream);
        let request = read_head(&mut wire).to_ascii_lowercase();
        let length: usize = request
            .lines()
            .find_map(|line| line.strip_prefix("content-length: "))
            .expect("provider body length")
            .parse()
            .expect("body length");
        wire.read_exact(&mut vec![0; length])
            .expect("provider body");
        wire.get_mut()
            .write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\ndata: fixture\n\n",
            )
            .expect("start upstream stream");
        assert_eq!(
            wire.read(&mut [0_u8; 16])
                .expect("upstream closed before timeout"),
            0
        );
    });
    let mut wire = relay
        .with_session(|endpoint| {
            let mut wire = post(
                endpoint.listener().local_addr().expect("relay address"),
                "/v1/responses",
                endpoint.token(),
                r#"{"model":"fixture-model","input":"fixture","stream":true}"#,
            );
            assert!(read_head(&mut wire).starts_with("HTTP/1.1 200"));
            wire
        })
        .expect("relay session");
    let mut ending = String::new();
    wire.read_to_string(&mut ending)
        .expect("local connection closed before timeout");
    provider.join().expect("upstream canceled");
}

#[test]
fn the_relay_does_not_pass_provider_error_text_to_the_agent() {
    let upstream = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("upstream fixture");
    upstream.set_nonblocking(true).expect("bounded accept");
    let url = format!(
        "http://{}/v1/responses",
        upstream.local_addr().expect("provider URL")
    );
    let relay = CodexResponsesRelay::new_at("fixture-model", HOST_KEY, &url).expect("host relay");
    let provider = thread::spawn(move || {
        let mut wire = accept(&upstream);
        let request = read_head(&mut wire).to_ascii_lowercase();
        let length: usize = request
            .lines()
            .find_map(|line| line.strip_prefix("content-length: "))
            .expect("provider body length")
            .parse()
            .expect("body length");
        wire.read_exact(&mut vec![0; length])
            .expect("provider request");
        let body = format!("Provider diagnostic mentioning {HOST_KEY}");
        write!(wire.get_mut(), "HTTP/1.1 429 Too Many Requests\r\nContent-Length: {}\r\nRetry-After: 2\r\nConnection: close\r\n\r\n{body}", body.len())
            .expect("provider error");
    });
    relay
        .with_session(|endpoint| {
            let mut wire = post(
                endpoint.listener().local_addr().expect("relay address"),
                "/v1/responses",
                endpoint.token(),
                r#"{"model":"fixture-model","input":"fixture"}"#,
            );
            let headers = read_head(&mut wire);
            assert!(headers.starts_with("HTTP/1.1 429"));
            assert!(headers.to_ascii_lowercase().contains("retry-after: 2"));
            let mut body = String::new();
            wire.read_to_string(&mut body).expect("relay error body");
            assert!(
                !body.contains(HOST_KEY),
                "provider credential appeared in the agent response"
            );
        })
        .expect("relay session");
    provider.join().expect("upstream responded");
}

fn accept(upstream: &TcpListener) -> BufReader<TcpStream> {
    let deadline = Instant::now() + Duration::from_secs(10);
    let socket = loop {
        match upstream.accept() {
            Ok((socket, _)) => break socket,
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("expected upstream connection: {error}"),
        }
    };
    socket
        .set_nonblocking(false)
        .expect("blocking fixture connection");
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .expect("bounded provider read");
    BufReader::new(socket)
}

fn post(local: SocketAddr, path: &str, bearer: &str, body: &str) -> BufReader<TcpStream> {
    let mut socket =
        TcpStream::connect_timeout(&local, Duration::from_secs(2)).expect("local relay");
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .expect("bounded client read");
    write!(socket, "POST {path} HTTP/1.1\r\nHost: {local}\r\nAuthorization: Bearer {bearer}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nX-Agent-Header: do-not-forward\r\n\r\n{body}", body.len()).expect("agent request");
    BufReader::new(socket)
}

fn read_head(wire: &mut BufReader<TcpStream>) -> String {
    let mut headers = String::new();
    loop {
        let mut line = String::new();
        assert_ne!(
            wire.read_line(&mut line).expect("read headers"),
            0,
            "incomplete headers"
        );
        if line == "\r\n" {
            return headers;
        }
        headers.push_str(&line);
    }
}

fn assert_status(local: SocketAddr, path: &str, bearer: &str, body: &str, code: u16) {
    let mut wire = post(local, path, bearer, body);
    let head = read_head(&mut wire);
    assert!(head.starts_with(&format!("HTTP/1.1 {code}")), "{head}");
}

struct FixtureIssueBroker(PathBuf);
impl SeatbeltBroker for FixtureIssueBroker {
    fn verify(&self, _: &AgentTarget<'_>) -> std::io::Result<()> {
        Ok(())
    }

    fn grant(&self, _: &AgentTarget<'_>, timeout: Duration) -> std::io::Result<SeatbeltGrant> {
        Ok(SeatbeltGrant {
            socket: self.0.clone(),
            credential_valid_until: Instant::now() + timeout + Duration::from_secs(5),
        })
    }
}

#[test]
#[ignore = "requires native Seatbelt and TASKALISK_TEST_CODEX pointing to the installed CLI"]
fn native_codex_completes_a_turn_through_the_host_relay() {
    use std::fs;
    use std::num::NonZeroUsize;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;

    use issue_dag_core::{IssueRef, Repo};

    use super::{
        AgentOutcome, AgentRun, AgentRunner, AgentSettings, OperatorSettings, SeatbeltSandbox,
    };

    let codex =
        PathBuf::from(std::env::var_os("TASKALISK_TEST_CODEX").expect("installed CLI path"))
            .canonicalize()
            .expect("installed binary");
    let fixture = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in("/tmp")
        .expect("private fixture");
    let worktree = fixture.path().join("worktree");
    fs::create_dir_all(worktree.join(".git/objects")).expect("standalone fixture");
    let broker = FixtureIssueBroker(fixture.path().join("issues.sock"));
    let _issue_endpoint = UnixListener::bind(&broker.0).expect("session issue socket");
    let upstream = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("upstream fixture");
    upstream
        .set_nonblocking(true)
        .expect("bounded provider accept");
    let url = format!(
        "http://{}/v1/responses",
        upstream.local_addr().expect("provider URL")
    );
    let relay = CodexResponsesRelay::new_at("gpt-5.4", HOST_KEY, &url).expect("host relay");

    let provider = thread::spawn(move || synthetic_responses_stream(&upstream));
    let output = worktree.join("last.txt");
    let outcome = relay
        .with_session(|endpoint| {
            let sandbox =
                SeatbeltSandbox::new(&broker, [codex.clone(), PathBuf::from("/bin/bash")])
                    .expect("native sandbox")
                    .with_codex_model_endpoint(endpoint);
            let runner = AgentRunner::new(OperatorSettings {
                agents: vec![AgentSettings {
                    name: "Codex fixture".into(),
                    argv: vec![
                        "/bin/bash".into(),
                        "-c".into(),
                        r#"exec "$@" 2>codex.stderr"#.into(),
                        "fixture".into(),
                        codex.to_str().expect("CLI path").into(),
                        "exec".into(),
                        "--skip-git-repo-check".into(),
                        "--ephemeral".into(),
                        "--sandbox".into(),
                        "read-only".into(),
                        "--strict-config".into(),
                        "--output-last-message".into(),
                        output.to_str().expect("output path").into(),
                        "{prompt}".into(),
                    ],
                    timeout: Duration::from_secs(15),
                }],
                trust: Vec::new(),
                max_concurrent_agents: NonZeroUsize::MIN,
                seatbelt: None,
                github_broker: None,
                disk: None,
                ignored_repository_settings: false,
            });
            let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("task identity");
            runner.run(
                Some(&sandbox),
                &AgentRun {
                    target: AgentTarget {
                        issue: &issue,
                        worktree: &worktree,
                        repositories: &std::iter::once(Repo::of(&issue)).collect(),
                    },
                    prompt: "Respond with the synthetic model reply.",
                },
            )
        })
        .expect("relay lifecycle")
        .expect("native runner");
    assert!(
        matches!(outcome, AgentOutcome::Exited(status) if status.success()),
        "{outcome:?}\n{}",
        fs::read_to_string(worktree.join("codex.stderr")).unwrap_or_default()
    );
    provider.join().expect("stock Codex reached the relay");
    assert_eq!(
        fs::read_to_string(output)
            .expect("confined Codex output")
            .trim(),
        "fixture model reply"
    );
}

fn synthetic_responses_stream(upstream: &TcpListener) {
    let mut wire = accept(upstream);
    let headers = read_head(&mut wire).to_ascii_lowercase();
    assert!(headers.starts_with("post /v1/responses http/1.1"));
    assert!(headers.contains("authorization: bearer fixture_upstream_only"));
    let length: usize = headers
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .expect("provider body length")
        .parse()
        .expect("body length");
    let mut body = vec![0; length];
    wire.read_exact(&mut body).expect("provider body");
    let body: serde_json::Value = serde_json::from_slice(&body).expect("provider request");
    assert_eq!(body["model"], "gpt-5.4");
    assert_eq!(body["stream"], true);
    assert_eq!(body["store"], false);
    let item = json!({"id":"msg_fixture","type":"message","role":"assistant","status":"completed",
                      "content":[{"type":"output_text","text":"fixture model reply","annotations":[]}]});
    let response = |status, output| {
        json!({"id":"resp_fixture","object":"response","created_at":0,
                         "status":status,"model":"gpt-5.4","output":output,
                         "usage":{"input_tokens":1,"output_tokens":1,"total_tokens":2}})
    };
    let events = [
        json!({"type":"response.created","response":response("in_progress", json!([]))}),
        json!({"type":"response.output_item.done","output_index":0,"item":item}),
        json!({"type":"response.completed","response":response("completed", json!([item]))}),
    ];
    let stream = wire.get_mut();
    stream
        .write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n",
        )
        .expect("provider event stream");
    for event in events {
        writeln!(
            stream,
            "event: {}\ndata: {event}\n",
            event["type"].as_str().expect("event type")
        )
        .expect("Responses event");
    }
}
