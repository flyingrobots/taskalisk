//! Broker scope tests over real local Unix sockets.

#![cfg(target_os = "macos")]

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::{fs::PermissionsExt, net::UnixListener};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde_json::{Value, json};
use taskalisk::runner::{AgentTarget, SeatbeltBroker, UnixSeatbeltBroker};

#[test]
fn broker_replies_are_bound_to_the_requested_scope_and_a_separate_socket() {
    let fixture = tempfile::tempdir_in("/tmp").expect("short private fixture path");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let control = fixture.path().join("control.sock");
    let data = fixture.path().join("data.sock");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("fixture worktree");
    let authority = UnixListener::bind(&control).expect("control socket");
    authority
        .set_nonblocking(true)
        .expect("bounded fixture accept");
    let _data = UnixListener::bind(&data).expect("data socket");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let repositories = BTreeSet::from([
        Repo::of(&issue),
        Repo::parse("flyingrobots/dependency").expect("dependency"),
    ]);
    let target = AgentTarget {
        issue: &issue,
        worktree: &worktree,
        repositories: &repositories,
    };
    let broker = UnixSeatbeltBroker::new(&control).expect("trusted control endpoint");
    let response_scope = json!(["flyingrobots/dependency", "flyingrobots/taskalisk"]);
    let valid = json!({"repositories":response_scope,"socket":data,"valid_for_ms":10_000});
    let timeout = Duration::from_secs(2);

    thread::scope(|thread| {
        let server = thread.spawn(|| {
            for (operation, response) in [
                ("verify", json!({"repositories":response_scope})),
                ("grant", valid.clone()),
                ("grant", json!({"repositories":["flyingrobots/taskalisk","wrong/repo"],"socket":data,"valid_for_ms":10_000})),
                ("grant", json!({"repositories":response_scope,"socket":control,"valid_for_ms":10_000})),
            ] {
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut stream = loop {
                    match authority.accept() {
                        Ok((stream, _)) => break stream,
                        Err(error) if error.kind() == ErrorKind::WouldBlock && Instant::now() < deadline => {
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(error) => panic!("missing broker request: {error}"),
                    }
                };
                stream.set_read_timeout(Some(Duration::from_secs(2))).expect("bounded fixture read");
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).expect("request frame");
                let request: Value = serde_json::from_str(&line).expect("request JSON");
                assert_eq!(request["operation"], operation);
                assert_eq!(request["issue"], "flyingrobots/taskalisk#13");
                assert_eq!(request["repositories"], response_scope);
                if operation == "grant" {
                    assert_eq!(request["timeout_ms"], 2000);
                } else {
                    assert!(request.get("timeout_ms").is_none());
                }
                writeln!(stream, "{response}").expect("broker reply");
            }
        });

        broker.verify(&target).expect("verify exact scope");
        let begin = Instant::now();
        let grant = broker.grant(&target, timeout).expect("grant exact scope");
        assert_eq!(
            grant.socket,
            data.canonicalize().expect("canonical data socket")
        );
        assert!(grant.credential_valid_until > begin + timeout);
        for _ in 0..2 {
            let Err(error) = broker.grant(&target, timeout) else {
                panic!("broker accepted an unauthorized grant");
            };
            assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        }
        server.join().expect("broker fixture assertions");
    });
}
