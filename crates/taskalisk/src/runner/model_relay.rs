//! Host-side relay for authenticated, session-scoped model requests.

use std::convert::Infallible;
use std::io;
use std::net::TcpListener;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderValue, RETRY_AFTER};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse as _, Response};
use futures_util::StreamExt as _;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use reqwest::{Client, Url, redirect};
use serde_json::Value;
use subtle::ConstantTimeEq as _;
use tokio::sync::{Semaphore, oneshot};

use super::CodexModelEndpoint;

const PATH: &str = "/v1/responses";
const OPENAI_RESPONSES: &str = "https://api.openai.com/v1/responses";
const MAX_REQUEST_BYTES: usize = 16 * 1024 * 1024;
const MAX_CONNECTIONS: usize = 16;
const REQUEST_INPUT_TIMEOUT: Duration = Duration::from_secs(15);

/// Relays one approved `OpenAI` model for a confined Codex session.
///
/// The upstream credential is held by the operator's host. The child receives
/// only the local session bearer and loopback address.
pub struct CodexResponsesRelay {
    model: String,
    upstream: Url,
    authorization: HeaderValue,
}

struct Session {
    model: String,
    upstream: Url,
    provider_authorization: HeaderValue,
    local_authorization: String,
    client: Client,
    in_flight: Arc<Semaphore>,
}

impl CodexResponsesRelay {
    /// Configure a relay for the given model at the `OpenAI` Responses endpoint.
    /// # Errors
    /// Refuses a missing model or an invalid bearer credential.
    pub fn new(model: &str, api_key: &str) -> io::Result<Self> {
        Self::new_at(model, api_key, OPENAI_RESPONSES)
    }

    pub(super) fn new_at(model: &str, api_key: &str, upstream: &str) -> io::Result<Self> {
        if model.trim().is_empty()
            || api_key.is_empty()
            || !api_key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the model relay needs an operator model and bearer credential",
            ));
        }
        let mut authorization = HeaderValue::from_str(&format!("Bearer {api_key}"))
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid model bearer"))?;
        authorization.set_sensitive(true);
        let upstream =
            Url::parse(upstream).map_err(|_| io::Error::other("invalid model upstream"))?;
        Ok(Self {
            model: model.to_owned(),
            upstream,
            authorization,
        })
    }

    /// Serve the endpoint while the callback runs, then close the relay and active streams.
    ///
    /// The callback may pass the endpoint to the native sandbox.
    /// # Errors
    /// Returns an error if the loopback listener or relay worker fails.
    pub fn with_session<T>(&self, run: impl FnOnce(&CodexModelEndpoint) -> T) -> io::Result<T> {
        let endpoint = CodexModelEndpoint::bind_for_model(Some(&self.model))?;
        let listener = endpoint.listener().try_clone()?;
        listener.set_nonblocking(true)?;
        let client = Client::builder()
            .no_proxy()
            .redirect(redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(60))
            .build()
            .map_err(|_| io::Error::other("could not initialize the model transport"))?;
        let session = Session {
            model: self.model.clone(),
            upstream: self.upstream.clone(),
            provider_authorization: self.authorization.clone(),
            local_authorization: format!("Bearer {}", endpoint.token()),
            client,
            in_flight: Arc::new(Semaphore::new(1)),
        };
        let session = Arc::new(session);
        thread::scope(|scope| {
            let (stop, stopped) = oneshot::channel();
            let (ready, started) = mpsc::sync_channel(1);
            let worker = thread::Builder::new()
                .spawn_scoped(scope, move || serve(listener, &session, stopped, &ready))?;
            started
                .recv()
                .map_err(|_| io::Error::other("model relay failed to start"))?;
            let result = run(&endpoint);
            drop(stop);
            worker
                .join()
                .map_err(|_| io::Error::other("model relay worker panicked"))??;
            Ok(result)
        })
    }
}

fn serve(
    listener: TcpListener,
    session: &Arc<Session>,
    mut stopped: oneshot::Receiver<()>,
    ready: &mpsc::SyncSender<()>,
) -> io::Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let listener = tokio::net::TcpListener::from_std(listener)?;
            ready
                .send(())
                .map_err(|_| io::Error::other("model relay startup abandoned"))?;
            let connections = Arc::new(Semaphore::new(MAX_CONNECTIONS));
            loop {
                let stream = tokio::select! {
                    biased;
                    _ = &mut stopped => return Ok(()),
                    result = listener.accept() => result?.0,
                };
                let Ok(connection) = connections.clone().try_acquire_owned() else {
                    continue;
                };
                let session = Arc::clone(session);
                tokio::spawn(async move {
                    let _connection = connection;
                    let service = service_fn(move |request| {
                        let session = Arc::clone(&session);
                        async move {
                            Ok::<_, Infallible>(forward(&session, request.map(Body::new)).await)
                        }
                    });
                    let _ = http1::Builder::new()
                        .keep_alive(false)
                        .max_headers(32)
                        .max_buf_size(32 * 1024)
                        .timer(TokioTimer::new())
                        .header_read_timeout(Duration::from_secs(5))
                        .serve_connection(TokioIo::new(stream), service)
                        .await;
                });
            }
        })
}

async fn forward(session: &Session, request: Request) -> Response {
    if request.method() != Method::POST
        || request.uri().path() != PATH
        || request.uri().query().is_some()
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !authorized(request.headers(), &session.local_authorization) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Ok(permit) = session.in_flight.clone().try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let body = match tokio::time::timeout(
        REQUEST_INPUT_TIMEOUT,
        to_bytes(request.into_body(), MAX_REQUEST_BYTES),
    )
    .await
    {
        Ok(Ok(body)) => body,
        Ok(Err(_)) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
        Err(_) => return StatusCode::REQUEST_TIMEOUT.into_response(),
    };
    let Some(body) = scoped_request(&body, &session.model) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let response = session
        .client
        .post(session.upstream.clone())
        .header(AUTHORIZATION, session.provider_authorization.clone())
        .header(CONTENT_TYPE, "application/json")
        .header(ACCEPT, "application/json, text/event-stream")
        .body(body)
        .send()
        .await;
    let Ok(response) = response else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let status = response.status();
    let retry_after = response
        .headers()
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    if !status.is_success() {
        let mut reply = if status.is_client_error() || status.is_server_error() {
            (status, "upstream model request failed").into_response()
        } else {
            StatusCode::BAD_GATEWAY.into_response()
        };
        if let Some(seconds) = retry_after {
            reply
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from(seconds));
        }
        return reply;
    }
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(|value| value.trim_matches([' ', '\t']));
    let content_type = match content_type {
        Some(value) if value.eq_ignore_ascii_case("text/event-stream") => {
            HeaderValue::from_static("text/event-stream")
        }
        Some(value) if value.eq_ignore_ascii_case("application/json") => {
            HeaderValue::from_static("application/json")
        }
        _ => return StatusCode::BAD_GATEWAY.into_response(),
    };
    let stream = response.bytes_stream().map(move |chunk| {
        let _ = &permit; // Released only after the stream closes.
        chunk.map_err(|_| io::Error::other("upstream model stream failed"))
    });
    let mut reply = Response::new(Body::from_stream(stream));
    *reply.status_mut() = status;
    reply.headers_mut().insert(CONTENT_TYPE, content_type);
    reply
}

fn authorized(headers: &HeaderMap, expected: &str) -> bool {
    let headers = headers.get_all(AUTHORIZATION);
    let mut values = headers.iter();
    values.next().is_some_and(|header| {
        bool::from(header.as_bytes().ct_eq(expected.as_bytes())) && values.next().is_none()
    })
}

fn scoped_request(payload: &[u8], model: &str) -> Option<String> {
    let mut request: Value = serde_json::from_slice(payload).ok()?;
    let body = request.as_object_mut()?;
    if body.get("model")?.as_str()? != model
        || ["conversation", "previous_response_id", "prompt"]
            .iter()
            .any(|key| body.get(*key).is_some_and(|value| !value.is_null()))
        || body.get("background").is_some_and(|value| value != false)
        || body.get("tools").is_some_and(|tools| {
            tools
                .as_array()
                .is_none_or(|tools| !tools.iter().all(is_local_tool))
        })
        || body.get("input").is_some_and(has_hosted_input)
    {
        return None;
    }
    body.insert("store".to_owned(), Value::Bool(false));
    serde_json::to_string(&request).ok()
}

fn is_local_tool(tool: &Value) -> bool {
    match tool["type"].as_str() {
        Some("function" | "custom") => true,
        Some("namespace") => tool["tools"]
            .as_array()
            .is_some_and(|tools| tools.iter().all(is_local_tool)),
        _ => false,
    }
}

fn has_hosted_input(input: &Value) -> bool {
    match input {
        Value::Array(items) => items.iter().any(has_hosted_input),
        Value::Object(item) => {
            item.get("type").and_then(Value::as_str) == Some("item_reference")
                || ["file_id", "file_url"]
                    .iter()
                    .any(|key| item.get(*key).is_some_and(|value| !value.is_null()))
                || item.get("image_url").is_some_and(|url| {
                    !url.is_null() && url.as_str().is_none_or(|url| !url.starts_with("data:"))
                })
                || item.values().any(has_hosted_input)
        }
        _ => false,
    }
}
