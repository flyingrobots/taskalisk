//! Broker scope tests over real local Unix sockets.

#![cfg(target_os = "macos")]

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::os::unix::{
    fs::{MetadataExt, PermissionsExt},
    net::UnixListener,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde_json::{Value, json};
use taskalisk::runner::{
    AgentTarget, SeatbeltBroker, SeatbeltGrant, UnixBrokerIssueService, UnixSeatbeltBroker,
    UnixSeatbeltBrokerService, read_broker_issue,
};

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
    let metadata = worktree.metadata().expect("checkout metadata");
    let identity = json!({"device": metadata.dev(), "inode": metadata.ino()});
    let valid = json!({"worktree":identity,"repositories":response_scope,"socket":data,"valid_for_ms":10_000});
    let timeout = Duration::from_secs(2);

    thread::scope(|thread| {
        let server = thread.spawn(|| {
            for (operation, response) in [
                ("verify", json!({"worktree":identity,"repositories":response_scope})),
                ("grant", valid.clone()),
                ("grant", json!({"worktree":{"device":metadata.dev(),"inode":0},"repositories":response_scope,"socket":data,"valid_for_ms":10_000})),
                ("grant", json!({"worktree":identity,"repositories":["flyingrobots/taskalisk","wrong/repo"],"socket":data,"valid_for_ms":10_000})),
                ("grant", json!({"worktree":identity,"repositories":response_scope,"socket":control,"valid_for_ms":10_000})),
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
                stream.set_nonblocking(false).expect("blocking fixture connection");
                stream.set_read_timeout(Some(Duration::from_secs(2))).expect("bounded fixture read");
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).expect("request frame");
                let request: Value = serde_json::from_str(&line).expect("request JSON");
                assert_eq!(request["operation"], operation);
                assert_eq!(request["issue"], "flyingrobots/taskalisk#13");
                assert_eq!(request["repositories"], response_scope);
                assert_eq!(request["worktree"], identity);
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
        for _ in 0..3 {
            let Err(error) = broker.grant(&target, timeout) else {
                panic!("broker accepted an unauthorized grant");
            };
            assert_eq!(error.kind(), ErrorKind::PermissionDenied, "{error}");
        }
        server.join().expect("broker fixture assertions");
    });
}

#[test]
fn issue_data_socket_denies_reads_outside_the_grant() {
    let fixture = tempfile::tempdir_in("/tmp").expect("short private fixture path");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let socket = fixture.path().join("issue.sock");
    let listener = UnixListener::bind(&socket).expect("data socket");
    listener
        .set_nonblocking(true)
        .expect("bounded fixture accept");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("target issue");
    let dependency = IssueRef::parse("flyingrobots/dependency#4").expect("authorized dependency");
    let outside = IssueRef::parse("elsewhere/private#4").expect("unauthorized reference");
    let repos = BTreeSet::from([Repo::of(&issue), Repo::of(&dependency)]);
    let target = AgentTarget {
        worktree: &worktree,
        issue: &issue,
        repositories: &repos,
    };
    let grant = SeatbeltGrant {
        socket,
        credential_valid_until: Instant::now() + Duration::from_secs(20),
    };
    let reads = AtomicUsize::new(0);
    let reader = |reference: &IssueRef| {
        assert_eq!(reference, &dependency);
        reads.fetch_add(1, Ordering::Relaxed);
        Ok(json!({"title":"Fixture issue"}))
    };
    let service =
        UnixBrokerIssueService::new(&target, &grant, &reader).expect("bound issue service");

    thread::scope(|thread| {
        let serve = thread.spawn(|| {
            for allowed in [false, true] {
                let deadline = Instant::now() + Duration::from_secs(5);
                let result = loop {
                    let result = service.serve_next(&listener);
                    if !matches!(&result, Err(error) if error.kind() == ErrorKind::WouldBlock)
                        || Instant::now() >= deadline
                    {
                        break result;
                    }
                    thread::sleep(Duration::from_millis(5));
                };
                assert_eq!(result.is_ok(), allowed, "{result:?}");
            }
        });
        let denied = read_broker_issue(&grant.socket, &outside).expect_err("outside grant refused");
        assert_eq!(denied.kind(), ErrorKind::PermissionDenied);
        assert_eq!(
            read_broker_issue(&grant.socket, &dependency).expect("authorized issue read"),
            json!({"title":"Fixture issue"})
        );
        serve.join().expect("serve fixture data requests");
    });
    assert_eq!(reads.load(Ordering::Relaxed), 1);
    let expired = SeatbeltGrant {
        credential_valid_until: Instant::now(),
        ..grant
    };
    assert!(UnixBrokerIssueService::new(&target, &expired, &reader).is_err());
}

struct FixtureGrantProvider {
    socket: PathBuf,
    grants: AtomicUsize,
}

impl SeatbeltBroker for FixtureGrantProvider {
    fn verify(&self, _target: &AgentTarget<'_>) -> std::io::Result<()> {
        Ok(())
    }

    fn grant(
        &self,
        _target: &AgentTarget<'_>,
        _timeout: Duration,
    ) -> std::io::Result<SeatbeltGrant> {
        self.grants.fetch_add(1, Ordering::Relaxed);
        Ok(SeatbeltGrant {
            socket: self.socket.clone(),
            credential_valid_until: Instant::now() + Duration::from_secs(20),
        })
    }
}

#[test]
fn broker_service_issues_grants_only_for_the_approved_task_scope_and_duration() {
    let fixture = tempfile::tempdir_in("/tmp").expect("private socket directory");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let socket = fixture.path().join("control.sock");
    let data = fixture.path().join("data.sock");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("fixture worktree");
    let alternate_worktree = fixture.path().join("alternate-worktree");
    fs::create_dir(&alternate_worktree).expect("alternate fixture worktree");
    let listener = UnixListener::bind(&socket).expect("control listener");
    listener
        .set_nonblocking(true)
        .expect("bounded fixture accept");
    let _data_listener = UnixListener::bind(&data).expect("data listener");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("task");
    let other_issue = IssueRef::parse("flyingrobots/taskalisk#14").expect("other task");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let wider = BTreeSet::from([
        Repo::of(&issue),
        Repo::parse("elsewhere/private").expect("other repo"),
    ]);
    let approved = AgentTarget {
        issue: &issue,
        worktree: &worktree,
        repositories: &repositories,
    };
    let provider = FixtureGrantProvider {
        socket: data,
        grants: AtomicUsize::new(0),
    };
    let service = UnixSeatbeltBrokerService::new(&approved, &provider, Duration::from_secs(3))
        .expect("configure broker service for the trusted task");
    let client = UnixSeatbeltBroker::new(&socket).expect("client");

    thread::scope(|thread| {
        let server = thread.spawn(|| {
            for approved in [true, true, false, false, false, false, false] {
                let deadline = Instant::now() + Duration::from_secs(5);
                let result = loop {
                    let result = service.serve_next(&listener);
                    if !matches!(&result, Err(error) if error.kind() == ErrorKind::WouldBlock)
                        || Instant::now() >= deadline
                    {
                        break result;
                    }
                    thread::sleep(Duration::from_millis(5));
                };
                assert_eq!(result.is_ok(), approved, "{result:?}");
            }
        });
        let results = [
            client.verify(&approved),
            client.grant(&approved, Duration::from_secs(2)).map(|_| ()),
            client
                .grant(
                    &AgentTarget {
                        issue: &other_issue,
                        ..approved
                    },
                    Duration::from_secs(2),
                )
                .map(|_| ()),
            client
                .grant(
                    &AgentTarget {
                        repositories: &wider,
                        ..approved
                    },
                    Duration::from_secs(2),
                )
                .map(|_| ()),
            client.verify(&AgentTarget {
                worktree: &alternate_worktree,
                ..approved
            }),
            client
                .grant(
                    &AgentTarget {
                        worktree: &alternate_worktree,
                        ..approved
                    },
                    Duration::from_secs(2),
                )
                .map(|_| ()),
            client.grant(&approved, Duration::from_secs(4)).map(|_| ()),
        ];
        server.join().expect("serve all fixture requests");
        assert!(results[..2].iter().all(Result::is_ok), "{results:?}");
        for result in &results[2..] {
            assert!(
                matches!(result, Err(error) if error.kind() == ErrorKind::PermissionDenied),
                "{result:?}"
            );
        }
    });
    assert_eq!(provider.grants.load(Ordering::Relaxed), 1);
}
