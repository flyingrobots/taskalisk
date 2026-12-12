//! Broker scope tests over real local Unix sockets.

#![cfg(target_os = "macos")]

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::{
    fs::{MetadataExt, PermissionsExt},
    net::{UnixListener, UnixStream},
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use issue_dag_core::{IssueRef, Repo};
use serde_json::{Value, json};
use taskalisk::runner::{
    AgentTarget, BROKER_FRAME_LIMIT, SeatbeltBroker, SeatbeltGrant, UnixBrokerIssueService,
    UnixBrokerTarget, UnixSeatbeltBroker, UnixSeatbeltBrokerProvider, UnixSeatbeltBrokerService,
    read_broker_issue,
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
            for (index, (operation, response)) in [
                ("verify", json!({"worktree":identity,"repositories":response_scope})),
                ("grant", valid.clone()),
                ("grant", json!({"worktree":{"device":metadata.dev(),"inode":0},"repositories":response_scope,"socket":data,"valid_for_ms":10_000})),
                ("grant", json!({"worktree":identity,"repositories":["flyingrobots/taskalisk","wrong/repo"],"socket":data,"valid_for_ms":10_000})),
                ("grant", json!({"worktree":identity,"repositories":response_scope,"socket":control,"valid_for_ms":10_000})),
                ("verify", json!({"repositories":response_scope})),
                ("verify", json!({"worktree":identity,"repositories":response_scope})),
            ].into_iter().enumerate() {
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
                if index == 6 {
                    fs::rename(&worktree, fixture.path().join("retained-client-checkout"))
                        .expect("move the checkout before replying");
                    fs::create_dir(&worktree).expect("replace the client checkout");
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
        for _ in 0..2 {
            assert_eq!(
                broker
                    .verify(&target)
                    .expect_err("refuse unbound readiness")
                    .kind(),
                ErrorKind::PermissionDenied,
            );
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

/// The issue body that makes a `read` reply frame exactly `frame` bytes long,
/// newline included. Key order does not change the encoded length.
fn issue_with_reply_frame_length(reference: &IssueRef, frame: usize) -> Value {
    let reply = |body: &str| json!({"status":"read","issue":reference.to_string(),"data":{"title":"Large issue","body":body}});
    let empty = serde_json::to_vec(&reply("")).expect("encode reply").len() + 1;
    let body = "x".repeat(frame - empty);
    assert_eq!(
        serde_json::to_vec(&reply(&body))
            .expect("encode reply")
            .len()
            + 1,
        frame
    );
    json!({"title":"Large issue","body":body})
}

#[test]
fn issue_replies_fit_the_frame_limit_or_return_a_typed_too_large_result() {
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
    let at_limit = IssueRef::parse("flyingrobots/taskalisk#1").expect("issue at the limit");
    let over_limit = IssueRef::parse("flyingrobots/taskalisk#2").expect("issue over the limit");
    let repos = BTreeSet::from([Repo::of(&at_limit)]);
    let target = AgentTarget {
        worktree: &worktree,
        issue: &at_limit,
        repositories: &repos,
    };
    let grant = SeatbeltGrant {
        socket,
        credential_valid_until: Instant::now() + Duration::from_secs(20),
    };
    let fitting = issue_with_reply_frame_length(&at_limit, BROKER_FRAME_LIMIT);
    let oversized = issue_with_reply_frame_length(&over_limit, BROKER_FRAME_LIMIT + 1);
    let reader = |reference: &IssueRef| {
        Ok(if reference == &at_limit {
            fitting.clone()
        } else {
            oversized.clone()
        })
    };
    let service =
        UnixBrokerIssueService::new(&target, &grant, &reader).expect("bound issue service");

    thread::scope(|thread| {
        let serve = thread.spawn(|| {
            let mut results = Vec::new();
            for _ in 0..3 {
                let deadline = Instant::now() + Duration::from_secs(5);
                results.push(loop {
                    let result = service.serve_next(&listener);
                    if !matches!(&result, Err(error) if error.kind() == ErrorKind::WouldBlock)
                        || Instant::now() >= deadline
                    {
                        break result;
                    }
                    thread::sleep(Duration::from_millis(5));
                });
            }
            results
        });

        assert_eq!(
            read_broker_issue(&grant.socket, &at_limit).expect("reply at the frame limit"),
            fitting
        );

        let mut raw = UnixStream::connect(&grant.socket).expect("raw data client");
        writeln!(raw, "{}", json!({"issue": over_limit.to_string()})).expect("raw request");
        raw.set_read_timeout(Some(Duration::from_secs(5)))
            .expect("bounded raw read");
        let mut wire = Vec::new();
        raw.read_to_end(&mut wire).expect("raw reply");
        assert_eq!(
            String::from_utf8(wire).expect("UTF-8 reply"),
            "{\"status\":\"too_large\"}\n",
            "an oversized reply is one typed frame with no issue text"
        );

        let error = read_broker_issue(&grant.socket, &over_limit).expect_err("oversized reply");
        assert_eq!(error.kind(), ErrorKind::FileTooLarge, "{error}");

        let results = serve.join().expect("serve fixture data requests");
        assert!(results[0].is_ok(), "{:?}", results[0]);
        for result in &results[1..] {
            assert!(
                matches!(result, Err(error) if error.kind() == ErrorKind::FileTooLarge),
                "{result:?}"
            );
        }
    });
}

struct FixtureGrantProvider {
    socket: PathBuf,
    grants: AtomicUsize,
}

impl UnixSeatbeltBrokerProvider for FixtureGrantProvider {
    fn verify(&self, target: &UnixBrokerTarget<'_>) -> std::io::Result<()> {
        assert!(target.worktree.metadata()?.is_dir());
        Ok(())
    }

    fn grant(
        &self,
        target: &UnixBrokerTarget<'_>,
        _timeout: Duration,
    ) -> std::io::Result<SeatbeltGrant> {
        self.verify(target)?;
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
                let result = serve_control_request(&service, &listener);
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

fn serve_control_request(
    service: &UnixSeatbeltBrokerService<'_>,
    listener: &UnixListener,
) -> std::io::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match service.serve_next(listener) {
            Err(error) if error.kind() == ErrorKind::WouldBlock && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(5));
            }
            result => return result,
        }
    }
}

struct MovingCheckoutProvider<'a> {
    checkout: &'a Path,
    calls: AtomicUsize,
}

impl UnixSeatbeltBrokerProvider for MovingCheckoutProvider<'_> {
    fn verify(&self, target: &UnixBrokerTarget<'_>) -> std::io::Result<()> {
        let original = self.checkout.metadata()?.ino();
        self.calls.fetch_add(1, Ordering::Relaxed);
        assert_eq!(target.worktree.metadata()?.ino(), original);
        fs::rename(self.checkout, self.checkout.with_extension("retained"))?;
        fs::create_dir(self.checkout)?;
        assert_ne!(self.checkout.metadata()?.ino(), original);
        assert_eq!(target.worktree.metadata()?.ino(), original);
        Ok(())
    }

    fn grant(&self, _: &UnixBrokerTarget<'_>, _: Duration) -> std::io::Result<SeatbeltGrant> {
        panic!("a readiness request cannot grant any authority");
    }
}

#[test]
fn broker_provider_keeps_the_original_checkout_and_refuses_readiness_after_replacement() {
    let fixture = tempfile::tempdir_in("/tmp").expect("private socket directory");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let control = fixture.path().join("control.sock");
    let listener = UnixListener::bind(&control).expect("control socket");
    listener
        .set_nonblocking(true)
        .expect("bounded fixture accept");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let target = AgentTarget {
        issue: &issue,
        repositories: &repositories,
        worktree: &worktree,
    };
    let provider = MovingCheckoutProvider {
        checkout: &worktree,
        calls: AtomicUsize::new(0),
    };
    let service = UnixSeatbeltBrokerService::new(&target, &provider, Duration::from_secs(3))
        .expect("configure trusted broker");
    let client = UnixSeatbeltBroker::new(&control).expect("client");

    thread::scope(|threads| {
        let server = threads.spawn(|| {
            for _ in 0..2 {
                assert_eq!(
                    serve_control_request(&service, &listener)
                        .unwrap_err()
                        .kind(),
                    ErrorKind::PermissionDenied,
                );
            }
        });
        for _ in 0..2 {
            assert_eq!(
                client.verify(&target).unwrap_err().kind(),
                ErrorKind::PermissionDenied
            );
        }
        server.join().expect("serve both rejected requests");
    });
    assert_eq!(provider.calls.load(Ordering::Relaxed), 1);
}

/// The control protocol carries durations in whole milliseconds, so both
/// sides accept exactly the durations it can encode: one millisecond or more,
/// with no fraction of a millisecond. A sub-millisecond cap or request is
/// refused before any socket traffic, never rounded into a value the other
/// side would judge differently.
#[test]
fn broker_service_accepts_only_whole_millisecond_caps() {
    let fixture = tempfile::tempdir_in("/tmp").expect("private socket directory");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("task");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let approved = AgentTarget {
        issue: &issue,
        worktree: &worktree,
        repositories: &repositories,
    };
    let provider = FixtureGrantProvider {
        socket: fixture.path().join("data.sock"),
        grants: AtomicUsize::new(0),
    };
    assert!(UnixSeatbeltBrokerService::new(&approved, &provider, Duration::from_millis(1)).is_ok());
    for cap in [
        Duration::ZERO,
        Duration::from_micros(999),
        Duration::from_micros(1_500),
        Duration::from_nanos(2_000_001),
    ] {
        let Err(error) = UnixSeatbeltBrokerService::new(&approved, &provider, cap) else {
            panic!("broker service accepted an unencodable cap of {cap:?}");
        };
        assert_eq!(
            error.kind(),
            ErrorKind::PermissionDenied,
            "{cap:?}: {error}"
        );
    }
}

#[test]
fn broker_client_refuses_unencodable_timeouts_before_contacting_the_broker() {
    let fixture = tempfile::tempdir_in("/tmp").expect("private socket directory");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let control = fixture.path().join("control.sock");
    let listener = UnixListener::bind(&control).expect("control listener");
    listener
        .set_nonblocking(true)
        .expect("observe connections without blocking");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("fixture worktree");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("task");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let target = AgentTarget {
        issue: &issue,
        worktree: &worktree,
        repositories: &repositories,
    };
    let client = UnixSeatbeltBroker::new(&control).expect("client");
    for timeout in [
        Duration::ZERO,
        Duration::from_micros(999),
        Duration::from_micros(1_500),
        Duration::from_nanos(2_000_001),
    ] {
        let Err(error) = client.grant(&target, timeout) else {
            panic!("broker client sent an unencodable timeout of {timeout:?}");
        };
        assert_eq!(error.kind(), ErrorKind::InvalidData, "{timeout:?}: {error}");
        assert_eq!(
            listener
                .accept()
                .expect_err("no request reaches the broker")
                .kind(),
            ErrorKind::WouldBlock,
            "{timeout:?}",
        );
    }
}

#[test]
fn broker_grants_a_request_at_the_smallest_accepted_duration() {
    let fixture = tempfile::tempdir_in("/tmp").expect("private socket directory");
    fs::set_permissions(fixture.path(), fs::Permissions::from_mode(0o700))
        .expect("private broker directory");
    let control = fixture.path().join("control.sock");
    let data = fixture.path().join("data.sock");
    let worktree = fixture.path().join("worktree");
    fs::create_dir(&worktree).expect("fixture worktree");
    let listener = UnixListener::bind(&control).expect("control listener");
    listener
        .set_nonblocking(true)
        .expect("bounded fixture accept");
    let _data_listener = UnixListener::bind(&data).expect("data listener");
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("task");
    let repositories = BTreeSet::from([Repo::of(&issue)]);
    let approved = AgentTarget {
        issue: &issue,
        worktree: &worktree,
        repositories: &repositories,
    };
    let provider = FixtureGrantProvider {
        socket: data,
        grants: AtomicUsize::new(0),
    };
    let smallest = Duration::from_millis(1);
    let service = UnixSeatbeltBrokerService::new(&approved, &provider, smallest)
        .expect("the smallest encodable cap is accepted");
    let client = UnixSeatbeltBroker::new(&control).expect("client");

    thread::scope(|thread| {
        let server = thread.spawn(|| {
            for admitted in [true, false] {
                let result = serve_control_request(&service, &listener);
                assert_eq!(result.is_ok(), admitted, "{result:?}");
            }
        });
        client
            .grant(&approved, smallest)
            .expect("a request equal to the smallest cap is granted");
        let Err(error) = client.grant(&approved, smallest + Duration::from_millis(1)) else {
            panic!("one millisecond over the cap was granted");
        };
        assert_eq!(error.kind(), ErrorKind::PermissionDenied, "{error}");
        server.join().expect("serve both fixture requests");
    });
    assert_eq!(provider.grants.load(Ordering::Relaxed), 1);
}
