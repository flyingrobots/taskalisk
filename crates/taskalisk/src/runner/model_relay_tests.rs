//! Local wire tests for the host Responses relay.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;

use super::CodexResponsesRelay;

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
            assert_status(local, "/v1/responses", "wrong", &body, 401);
            assert_status(local, "/v1/responses?other=1", endpoint.token(), &body, 404);
            assert_status(local, "/v1/files", endpoint.token(), &body, 404);
            assert_status(
                local,
                "/v1/responses",
                endpoint.token(),
                &body.replace("fixture-model", "other-model"),
                400,
            );
            assert_status(
                local,
                "/v1/responses",
                endpoint.token(),
                &body.replace("function", "web_search"),
                400,
            );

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
            local
        })
        .map(|local| {
            assert!(TcpStream::connect_timeout(&local, Duration::from_secs(1)).is_err());
        })
        .expect("relay session");
    upstream.join().expect("one forwarded request");
}

#[test]
fn ending_the_session_cancels_the_provider_stream() {
    let upstream = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("upstream fixture");
    upstream.set_nonblocking(true).expect("bounded accept");
    let url = format!(
        "http://{}/v1/responses",
        upstream.local_addr().expect("provider URL")
    );
    let relay =
        Arc::new(CodexResponsesRelay::new_at("fixture-model", HOST_KEY, &url).expect("relay"));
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

fn accept(upstream: &TcpListener) -> BufReader<TcpStream> {
    let deadline = Instant::now() + Duration::from_secs(3);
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
