//! A session-bound HTTPS route for a confined GitHub agent.

use std::convert::Infallible;
use std::io::{self, Cursor};
use std::net::{Ipv4Addr, TcpListener};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use axum::http::header::{PROXY_AUTHENTICATE, PROXY_AUTHORIZATION};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse as _, Response};
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use hyper::Request;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use rustls::server::Acceptor;
use subtle::ConstantTimeEq as _;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot};

const MAX_CONNECTIONS: usize = 16;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_CLIENT_HELLO: usize = 64 * 1024;

/// The loopback endpoint and authentication for one admitted run.
pub(super) struct GitHubEgress {
    port: u16,
    password: String,
}

impl GitHubEgress {
    pub(super) const fn port(&self) -> u16 {
        self.port
    }

    pub(super) fn proxy_url(&self) -> String {
        format!("http://taskalisk:{}@127.0.0.1:{}", self.password, self.port)
    }
}

pub(super) fn with_github_egress<T>(run: impl FnOnce(&GitHubEgress) -> T) -> io::Result<T> {
    with_egress(GitHubDial, run)
}

trait Dial: Send + Sync {
    fn connect(&self, host: &'static str) -> impl Future<Output = io::Result<TcpStream>> + Send;
}

struct GitHubDial;

impl Dial for GitHubDial {
    async fn connect(&self, host: &'static str) -> io::Result<TcpStream> {
        TcpStream::connect((host, 443)).await
    }
}

fn with_egress<T>(
    dial: impl Dial + 'static,
    run: impl FnOnce(&GitHubEgress) -> T,
) -> io::Result<T> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    listener.set_nonblocking(true)?;
    let mut entropy = [0; 32];
    getrandom::fill(&mut entropy)
        .map_err(|_| io::Error::other("could not create proxy credentials"))?;
    let endpoint = GitHubEgress {
        port: listener.local_addr()?.port(),
        password: URL_SAFE_NO_PAD.encode(entropy),
    };
    let authorization = format!(
        "Basic {}",
        STANDARD.encode(format!("taskalisk:{}", endpoint.password))
    );
    thread::scope(|scope| {
        let (stop, stopped) = oneshot::channel();
        let (ready, started) = mpsc::sync_channel(1);
        let worker = thread::Builder::new().spawn_scoped(scope, move || {
            serve(listener, dial, authorization, stopped, &ready)
        })?;
        started
            .recv()
            .map_err(|_| io::Error::other("GitHub proxy failed to start"))?;
        let result = run(&endpoint);
        drop(stop);
        worker
            .join()
            .map_err(|_| io::Error::other("GitHub proxy worker panicked"))??;
        Ok(result)
    })
}

fn serve(
    listener: TcpListener,
    dial: impl Dial + 'static,
    authorization: String,
    mut stopped: oneshot::Receiver<()>,
    ready: &mpsc::SyncSender<()>,
) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(async {
        let listener = tokio::net::TcpListener::from_std(listener)?;
        ready
            .send(())
            .map_err(|_| io::Error::other("GitHub proxy startup abandoned"))?;
        let connections = Arc::new(Semaphore::new(MAX_CONNECTIONS));
        let session = Arc::new((dial, authorization));
        loop {
            let stream = tokio::select! {
                biased;
                _ = &mut stopped => return Ok(()),
                result = listener.accept() => result?.0,
            };
            let Ok(connection) = connections.clone().try_acquire_owned() else {
                continue;
            };
            let session = Arc::clone(&session);
            let connection = Arc::new(connection);
            tokio::spawn(async move {
                let service = service_fn(move |request| {
                    let session = Arc::clone(&session);
                    let connection = Arc::clone(&connection);
                    async move {
                        Ok::<_, Infallible>(
                            forward(request, &session.0, &session.1, connection).await,
                        )
                    }
                });
                let _ = http1::Builder::new()
                    .keep_alive(false)
                    .max_headers(16)
                    .max_buf_size(16 * 1024)
                    .timer(TokioTimer::new())
                    .header_read_timeout(HANDSHAKE_TIMEOUT)
                    .serve_connection(TokioIo::new(stream), service)
                    .with_upgrades()
                    .await;
            });
        }
    });
    runtime.shutdown_timeout(HANDSHAKE_TIMEOUT);
    result
}

fn github_host(request: &Request<Incoming>) -> Option<&'static str> {
    if request.method() != Method::CONNECT || request.uri().path_and_query().is_some() {
        return None;
    }
    match request.uri().authority()?.as_str() {
        "github.com:443" => Some("github.com"),
        "api.github.com:443" => Some("api.github.com"),
        _ => None,
    }
}

async fn forward(
    request: Request<Incoming>,
    dial: &impl Dial,
    authorization: &str,
    connection: Arc<OwnedSemaphorePermit>,
) -> Response {
    if !request
        .headers()
        .get(PROXY_AUTHORIZATION)
        .is_some_and(|value| value.as_bytes().ct_eq(authorization.as_bytes()).into())
    {
        return (
            StatusCode::PROXY_AUTHENTICATION_REQUIRED,
            [(PROXY_AUTHENTICATE, "Basic realm=\"Taskalisk\"")],
        )
            .into_response();
    }
    let Some(host) = github_host(&request) else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let Ok(Ok(upstream)) = tokio::time::timeout(HANDSHAKE_TIMEOUT, dial.connect(host)).await else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    tokio::spawn(async move {
        let _connection = connection;
        if let Ok(upgraded) = hyper::upgrade::on(request).await {
            let mut downstream = TokioIo::new(upgraded);
            let mut upstream = upstream;
            if let Ok(Ok(prefix)) =
                tokio::time::timeout(HANDSHAKE_TIMEOUT, read_client_hello(&mut downstream, host))
                    .await
                && upstream.write_all(&prefix).await.is_ok()
            {
                let _ = tokio::io::copy_bidirectional(&mut downstream, &mut upstream).await;
            }
        }
    });
    StatusCode::OK.into_response()
}

async fn read_client_hello(
    downstream: &mut (impl AsyncRead + Unpin),
    expected_host: &str,
) -> io::Result<Vec<u8>> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::PermissionDenied,
            "GitHub tunnel requires matching TLS server name",
        )
    };
    let mut acceptor = Acceptor::default();
    let mut prefix = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        let count = downstream.read(&mut buffer).await?;
        if count == 0 || prefix.len() + count > MAX_CLIENT_HELLO {
            return Err(invalid());
        }
        let mut chunk = Cursor::new(&buffer[..count]);
        while chunk.position() < count as u64 {
            if acceptor.read_tls(&mut chunk)? == 0 {
                return Err(invalid());
            }
        }
        prefix.extend_from_slice(&buffer[..count]);
        match acceptor.accept() {
            Ok(Some(hello)) if hello.client_hello().server_name() == Some(expected_host) => {
                return Ok(prefix);
            }
            Ok(None) => (),
            _ => return Err(invalid()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead as _, BufReader, Read as _, Write as _};
    use std::net::{SocketAddr, TcpStream as BlockingStream};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    struct LocalDial {
        upstream: SocketAddr,
        connections: Arc<AtomicUsize>,
    }

    impl Dial for LocalDial {
        async fn connect(&self, host: &'static str) -> io::Result<TcpStream> {
            assert_eq!(host, "api.github.com");
            self.connections.fetch_add(1, Ordering::Relaxed);
            TcpStream::connect(self.upstream).await
        }
    }

    fn request(
        proxy: &GitHubEgress,
        line: &str,
        authenticated: bool,
    ) -> (String, BufReader<BlockingStream>) {
        let mut stream = BlockingStream::connect((Ipv4Addr::LOCALHOST, proxy.port())).unwrap();
        stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT)).unwrap();
        write!(stream, "{line} HTTP/1.1\r\nHost: example.invalid\r\n").unwrap();
        if authenticated {
            write!(
                stream,
                "Proxy-Authorization: Basic {}\r\n",
                STANDARD.encode(format!("taskalisk:{}", proxy.password))
            )
            .unwrap();
        }
        stream.write_all(b"\r\n").unwrap();
        let mut stream = BufReader::new(stream);
        let mut status = String::new();
        assert_ne!(stream.read_line(&mut status).unwrap(), 0);
        loop {
            let mut line = String::new();
            assert_ne!(stream.read_line(&mut line).unwrap(), 0);
            if line == "\r\n" {
                return (status, stream);
            }
        }
    }

    fn tls_client_hello(host: &'static str) -> Vec<u8> {
        let config = rustls::ClientConfig::builder()
            .with_root_certificates(rustls::RootCertStore::empty())
            .with_no_client_auth();
        let mut tls =
            rustls::ClientConnection::new(Arc::new(config), host.try_into().unwrap()).unwrap();
        let mut client_hello = Vec::new();
        tls.write_tls(&mut client_hello).unwrap();
        client_hello
    }

    #[tokio::test]
    async fn a_tunnel_refuses_cleartext_and_a_different_tls_server_name() {
        for prefix in [
            b"GET / HTTP/1.1\r\n\r\n".to_vec(),
            tls_client_hello("github.com"),
        ] {
            let result = read_client_hello(&mut prefix.as_slice(), "api.github.com").await;
            assert!(result.is_err());
        }
    }

    #[test]
    fn proxy_tunnels_only_an_authenticated_github_https_destination() {
        let upstream = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = upstream.local_addr().unwrap();
        let connections = Arc::new(AtomicUsize::new(0));
        let (mut tunnel, mut server) = with_egress(
            LocalDial {
                upstream: address,
                connections: Arc::clone(&connections),
            },
            |proxy| {
                let (status, _) = request(proxy, "CONNECT api.github.com:443", false);
                assert!(status.starts_with("HTTP/1.1 407"), "{status}");
                for line in [
                    "CONNECT example.invalid:443",
                    "CONNECT api.github.com:80",
                    "CONNECT 127.0.0.1:443",
                    "GET https://api.github.com/",
                ] {
                    let (status, _) = request(proxy, line, true);
                    assert!(status.starts_with("HTTP/1.1 403"), "{status}");
                }
                assert_eq!(connections.load(Ordering::Relaxed), 0);

                let (status, mut tunnel) = request(proxy, "CONNECT api.github.com:443", true);
                assert!(status.starts_with("HTTP/1.1 200"), "{status}");
                assert_eq!(connections.load(Ordering::Relaxed), 1);
                let (mut server, _) = upstream.accept().unwrap();
                server.set_read_timeout(Some(HANDSHAKE_TIMEOUT)).unwrap();
                let client_hello = tls_client_hello("api.github.com");
                tunnel.get_mut().write_all(&client_hello).unwrap();
                let mut from_client = vec![0; client_hello.len()];
                server.read_exact(&mut from_client).unwrap();
                assert_eq!(from_client, client_hello);
                server.write_all(b"server").unwrap();
                let mut from_server = [0; 6];
                tunnel.read_exact(&mut from_server).unwrap();
                assert_eq!(&from_server, b"server");
                (tunnel, server)
            },
        )
        .unwrap();
        // Check the session's actual connections. The OS may already have
        // assigned the released loopback port to a parallel fixture.
        for result in [tunnel.read(&mut [0; 1]), server.read(&mut [0; 1])] {
            assert!(
                matches!(result, Ok(0))
                    || matches!(result, Err(ref error) if error.kind() == io::ErrorKind::ConnectionReset),
                "{result:?}"
            );
        }
        assert_eq!(connections.load(Ordering::Relaxed), 1);
    }
}
