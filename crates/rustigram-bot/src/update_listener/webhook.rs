use std::fmt;
use std::net::SocketAddr;

use axum::extract::{FromRequestParts, Json, State};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::routing::post;
use axum::Router;
use tracing::{debug, warn};

use super::raw::{decode_or_skip, update_id, RawUpdate};
use crate::dispatcher::Dispatcher;
use crate::error::{BotError, BotResult};

/// Shared server state passed into each Axum handler.
#[derive(Clone)]
struct AppState {
    dispatcher: Dispatcher,
    /// Optional secret token to validate the `X-Telegram-Bot-Api-Secret-Token` header.
    secret_token: Option<String>,
}

/// Configuration for the webhook server.
///
/// Exists so the secret token has an obvious home. [`Dispatcher::webhook`]
/// accepts anything that converts into one, and [`SocketAddr`] does, so the
/// bare-address form still works for deployments that rely on network isolation
/// instead of the token.
///
/// The `Debug` output shows whether a secret token is set, but not the token
/// itself, so logging a config does not log the secret.
///
/// [`Dispatcher::webhook`]: crate::dispatcher::Dispatcher::webhook
///
/// ```rust,ignore
/// // network isolation only
/// dispatcher.webhook("0.0.0.0:8443".parse()?).await?;
///
/// // validated against the token registered with setWebhook
/// dispatcher
///     .webhook(WebhookConfig::new(addr).secret_token(&secret))
///     .await?;
/// ```
#[derive(Clone)]
pub struct WebhookConfig {
    /// Address to bind the server to.
    pub addr: SocketAddr,
    /// Secret token Telegram must send in `X-Telegram-Bot-Api-Secret-Token`.
    ///
    /// Must match the value passed to
    /// [`set_webhook`](rustigram_api::BotClient::set_webhook). When `None`, the
    /// header is not checked at all.
    pub secret_token: Option<String>,
}

/// Written by hand rather than derived, which would print the webhook secret.
impl fmt::Debug for WebhookConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Destructured without `..`, so that a new field does not compile until
        // someone decides whether it can be printed.
        let Self { addr, secret_token } = self;
        f.debug_struct("WebhookConfig")
            .field("addr", addr)
            .field("secret_token", &secret_token.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

impl WebhookConfig {
    /// Creates a configuration bound to `addr` with no secret token.
    #[must_use]
    pub fn new(addr: SocketAddr) -> Self {
        Self {
            addr,
            secret_token: None,
        }
    }

    /// Sets the secret token Telegram must include in each webhook request.
    #[must_use]
    pub fn secret_token(mut self, token: impl Into<String>) -> Self {
        self.secret_token = Some(token.into());
        self
    }
}

impl From<SocketAddr> for WebhookConfig {
    fn from(addr: SocketAddr) -> Self {
        Self::new(addr)
    }
}

/// An HTTPS webhook server that feeds incoming updates into a [`Dispatcher`].
pub struct WebhookServer {
    addr: SocketAddr,
    dispatcher: Dispatcher,
    secret_token: Option<String>,
}

impl WebhookServer {
    /// Creates a new `WebhookServer` bound to `addr`.
    pub fn new(addr: SocketAddr, dispatcher: Dispatcher) -> Self {
        Self {
            addr,
            dispatcher,
            secret_token: None,
        }
    }

    /// Sets the secret token Telegram must include in each webhook request.
    ///
    /// Must match the value passed to `BotClient::set_webhook`.
    #[must_use]
    pub fn secret_token(mut self, token: impl Into<String>) -> Self {
        self.secret_token = Some(token.into());
        self
    }

    /// Starts the HTTP server and processes incoming updates until the process
    /// is shut down.
    ///
    /// An update this version cannot decode — typically one using something
    /// from a newer Bot API — is logged as an error and answered with 200, so
    /// Telegram does not send it again. No handler sees it. A request that is
    /// not JSON or has no readable `update_id` is rejected.
    ///
    /// # Errors
    /// Returns an error if the TCP listener cannot be bound.
    pub async fn serve(self) -> BotResult<()> {
        let state = AppState {
            dispatcher: self.dispatcher,
            secret_token: self.secret_token,
        };

        if state.secret_token.is_none() {
            // The gap this warning exists to surface: without a token the
            // endpoint accepts anything that can reach it.
            tracing::warn!(
                "Webhook server starting without a secret token — incoming requests are not authenticated"
            );
        }

        let app = router(state);

        let listener = tokio::net::TcpListener::bind(self.addr)
            .await
            .map_err(BotError::Io)?;

        tracing::info!("Webhook server listening on {}", self.addr);

        axum::serve(listener, app).await.map_err(BotError::Io)?;

        Ok(())
    }
}

/// Builds the router. Separated from [`WebhookServer::serve`] so the request
/// handling can be tested without binding a port.
fn router(state: AppState) -> Router {
    Router::new()
        .route("/", post(webhook_handler))
        .with_state(state)
}

/// Extracted only from a request that carries the configured secret token, or
/// from any request when none is configured.
///
/// An extractor rather than a check in the handler, because axum runs extractors
/// in order. A request that fails here is answered before its body is read, so
/// nothing in the body can change the answer or what is logged.
struct SecretVerified;

impl FromRequestParts<AppState> for SecretVerified {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(expected) = &state.secret_token {
            let received = parts
                .headers
                .get("X-Telegram-Bot-Api-Secret-Token")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");

            if received != expected {
                warn!("Webhook: invalid or missing secret token");
                return Err(StatusCode::UNAUTHORIZED);
            }
        }
        Ok(Self)
    }
}

/// Axum handler that receives a webhook POST from Telegram.
async fn webhook_handler(
    _: SecretVerified,
    State(state): State<AppState>,
    Json(raw): Json<RawUpdate>,
) -> StatusCode {
    if update_id(&raw).is_none() {
        warn!("Webhook: rejected a body without a readable update_id");
        return StatusCode::UNPROCESSABLE_ENTITY;
    }

    // A skipped update is answered with 200 too. Telegram sends anything else
    // again, and it would fail to decode every time.
    if let Some(update) = decode_or_skip(raw) {
        debug!("Webhook received update {}", update.update_id);
        state.dispatcher.dispatch(update).await;
    }
    StatusCode::OK
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use rustigram_api::BotClient;
    use std::cell::RefCell;
    use std::future::Future;
    use std::io;
    use std::sync::Once;
    use tower::ServiceExt;

    const SECRET: &str = "s3cret";

    fn app(secret: Option<&str>) -> Router {
        let client = BotClient::from_token("123456:test-token-for-unit-tests").unwrap();
        router(AppState {
            dispatcher: Dispatcher::builder(client).build(),
            secret_token: secret.map(str::to_owned),
        })
    }

    fn update_request(header: Option<&str>) -> Request<Body> {
        let mut req = Request::builder().uri("/").method("POST");
        if let Some(token) = header {
            req = req.header("X-Telegram-Bot-Api-Secret-Token", token);
        }
        req.header("content-type", "application/json")
            .body(Body::from(
                r#"{"update_id":1,"message":{"message_id":1,"date":0,
                    "chat":{"id":1,"type":"private"},"text":"hi"}}"#,
            ))
            .unwrap()
    }

    #[tokio::test]
    async fn correct_token_is_accepted() {
        let status = app(Some(SECRET))
            .oneshot(update_request(Some(SECRET)))
            .await
            .unwrap()
            .status();
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn missing_header_is_rejected() {
        let status = app(Some(SECRET))
            .oneshot(update_request(None))
            .await
            .unwrap()
            .status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn wrong_token_is_rejected() {
        let status = app(Some(SECRET))
            .oneshot(update_request(Some("wrong")))
            .await
            .unwrap()
            .status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    /// Deployments that rely on network isolation rather than the token must
    /// keep working — configuring no secret means the header is not checked.
    #[tokio::test]
    async fn no_configured_secret_accepts_any_request() {
        let status = app(None)
            .oneshot(update_request(None))
            .await
            .unwrap()
            .status();
        assert_eq!(status, StatusCode::OK);
    }

    /// The regression this test exists to prevent: `Dispatcher::webhook`
    /// used to drop the secret entirely, leaving the check above unreachable.
    #[test]
    fn socket_addr_and_config_both_reach_the_server() {
        let addr: SocketAddr = "127.0.0.1:8443".parse().unwrap();

        let bare: WebhookConfig = addr.into();
        assert!(bare.secret_token.is_none());

        let configured = WebhookConfig::new(addr).secret_token(SECRET);
        assert_eq!(configured.secret_token.as_deref(), Some(SECRET));
        assert_eq!(configured.addr, addr);
    }

    /// Anyone who reads the secret in a log can forge webhook requests.
    ///
    /// Whether one is set must still show: `None` means requests are not
    /// authenticated, which is worth seeing in that same log.
    #[test]
    fn a_webhook_config_prints_whether_a_secret_is_set_but_not_the_secret() {
        let addr: SocketAddr = "127.0.0.1:8443".parse().unwrap();

        let configured = WebhookConfig::new(addr).secret_token(SECRET);
        assert_eq!(
            format!("{configured:?}"),
            "WebhookConfig { addr: 127.0.0.1:8443, secret_token: Some(\"[REDACTED]\") }"
        );

        let bare = WebhookConfig::new(addr);
        assert_eq!(
            format!("{bare:?}"),
            "WebhookConfig { addr: 127.0.0.1:8443, secret_token: None }"
        );
    }

    /// A handler that reports through a channel, so a test can prove an update
    /// arrived rather than only that the status code was right.
    fn reporting_dispatcher(
        client: BotClient,
        tx: tokio::sync::mpsc::UnboundedSender<&'static str>,
    ) -> Dispatcher {
        Dispatcher::builder(client)
            .on(
                crate::filter::filters::message(),
                crate::handler::handler_fn(move |_ctx| {
                    let tx = tx.clone();
                    async move {
                        let _ = tx.send("dispatched");
                        Ok(())
                    }
                }),
            )
            .build()
    }

    /// A valid webhook body, as the literal JSON Telegram would POST.
    const A_MESSAGE_UPDATE: &str = r#"{"update_id":10,"message":{
        "message_id":1,"date":1700000000,
        "chat":{"id":42,"type":"private"},
        "from":{"id":7,"is_bot":false,"first_name":"T"},
        "text":"hi"}}"#;

    /// A valid POST reaches a handler, not just a 200.
    ///
    /// The secret-token tests above assert the status code. A webhook that
    /// answers `200` and drops every body satisfies all of them and looks
    /// entirely healthy to Telegram, which retries nothing because nothing
    /// failed.
    #[tokio::test]
    async fn a_valid_post_reaches_a_handler() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let client = BotClient::from_token("123456:test-token-for-unit-tests").unwrap();
        let app = router(AppState {
            dispatcher: reporting_dispatcher(client, tx),
            secret_token: None,
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/")
                    .header("content-type", "application/json")
                    .body(Body::from(A_MESSAGE_UPDATE))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let arrived = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
            .await
            .expect("a handler should have run within five seconds");
        assert_eq!(
            arrived,
            Some("dispatched"),
            "the webhook answered 200 but the update never reached a handler"
        );
    }

    /// A body that is not an `Update` is rejected and dispatches nothing.
    #[tokio::test]
    async fn a_malformed_body_is_rejected_and_dispatches_nothing() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let client = BotClient::from_token("123456:test-token-for-unit-tests").unwrap();
        let app = router(AppState {
            dispatcher: reporting_dispatcher(client, tx),
            secret_token: None,
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"not":"an update"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_ne!(
            response.status(),
            StatusCode::OK,
            "a body that is not an Update must not be accepted"
        );

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert!(rx.try_recv().is_err(), "a malformed body reached a handler");
    }

    /// A rejected token dispatches nothing, not merely returns 401.
    ///
    /// The consequence rather than the status: an unauthorised caller must not
    /// be able to drive the bot, whatever they are told.
    #[tokio::test]
    async fn a_rejected_token_dispatches_nothing() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let client = BotClient::from_token("123456:test-token-for-unit-tests").unwrap();
        let app = router(AppState {
            dispatcher: reporting_dispatcher(client, tx),
            secret_token: Some("expected".to_owned()),
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/")
                    .header("content-type", "application/json")
                    .header("X-Telegram-Bot-Api-Secret-Token", "wrong")
                    .body(Body::from(A_MESSAGE_UPDATE))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert!(
            rx.try_recv().is_err(),
            "an unauthorised request still drove the dispatcher"
        );
    }

    // ─── Updates that cannot be decoded ──────────────────────────────────────

    /// An update no version of this crate can decode, but whose id is readable.
    ///
    /// A required field has the wrong type. An unknown kind would not do: the
    /// crate keeps those, and the update would be delivered.
    const AN_UNDECODABLE_UPDATE: &str = r#"{"update_id":11,"message":{
        "message_id":1,"date":"not a timestamp",
        "chat":{"id":42,"type":"private"},
        "from":{"id":7,"is_bot":false,"first_name":"T"},
        "text":"hi"}}"#;

    /// JSON that is not an update, because no id can be read from it.
    const BODIES_WITHOUT_AN_ID: [&str; 4] = [
        r#"{"message":{"message_id":1}}"#,
        r#"{"update_id":"11"}"#,
        r#"{"update_id":null}"#,
        "[]",
    ];

    const BROKEN_JSON: &str = r#"{"update_id":11,"#;

    thread_local! {
        static LOG: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }

    /// Writes to the log buffer of the current thread.
    struct ThreadLog;

    impl io::Write for ThreadLog {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            LOG.with_borrow_mut(|log| log.write(buf))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// Runs `work` and returns its output with everything it logged.
    ///
    /// One subscriber serves the whole process, and each test reads its own
    /// thread's buffer. A subscriber per test would be flaky: tracing caches
    /// whether a call site is enabled, so a test without a subscriber could
    /// reach one first and turn it off for the others.
    async fn logged<T>(work: impl Future<Output = T>) -> (T, String) {
        static SUBSCRIBER: Once = Once::new();
        SUBSCRIBER.call_once(|| {
            tracing_subscriber::fmt()
                .with_writer(|| ThreadLog)
                .with_ansi(false)
                .init();
        });

        LOG.take();
        let output = work.await;
        let log = String::from_utf8(LOG.take()).expect("the log is UTF-8");
        (output, log)
    }

    /// An app with one message handler, and the channel it reports through.
    fn reporting_app(
        secret: Option<&str>,
    ) -> (Router, tokio::sync::mpsc::UnboundedReceiver<&'static str>) {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let client = BotClient::from_token("123456:test-token-for-unit-tests").unwrap();
        let app = router(AppState {
            dispatcher: reporting_dispatcher(client, tx),
            secret_token: secret.map(str::to_owned),
        });
        (app, rx)
    }

    /// Posts `body` as JSON and returns the status and what was logged.
    async fn post_json(app: &Router, secret: Option<&str>, body: &str) -> (StatusCode, String) {
        let mut request = Request::builder()
            .method("POST")
            .uri("/")
            .header("content-type", "application/json");
        if let Some(token) = secret {
            request = request.header("X-Telegram-Bot-Api-Secret-Token", token);
        }
        let request = request.body(Body::from(body.to_owned())).unwrap();
        let (response, log) = logged(app.clone().oneshot(request)).await;
        (response.unwrap().status(), log)
    }

    /// An undecodable update is acknowledged and logged by its id.
    ///
    /// Any status but 200 makes Telegram send the update again. The log line is
    /// then the only sign that something was lost, and it must not quote what a
    /// user wrote.
    #[tokio::test]
    async fn an_undecodable_update_is_acknowledged_and_logged() {
        let (app, _rx) = reporting_app(Some(SECRET));

        let (status, log) = post_json(&app, Some(SECRET), AN_UNDECODABLE_UPDATE).await;

        assert_eq!(status, StatusCode::OK);
        assert!(
            log.contains("ERROR") && log.contains("Skipped update 11,"),
            "the skip should be logged as an error with the update_id, got: {log:?}"
        );
        assert!(
            !log.contains("not a timestamp"),
            "the rejected value must stay out of the log, got: {log:?}"
        );
    }

    /// An undecodable update costs only itself.
    ///
    /// Both are messages, so exactly one report means the first reached no
    /// handler and the second did.
    #[tokio::test]
    async fn the_update_after_an_undecodable_one_is_delivered() {
        let (app, mut rx) = reporting_app(None);

        post_json(&app, None, AN_UNDECODABLE_UPDATE).await;
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert!(
            rx.try_recv().is_err(),
            "the undecodable update reached a handler"
        );

        let (status, _) = post_json(&app, None, A_MESSAGE_UPDATE).await;
        assert_eq!(status, StatusCode::OK);
        let arrived = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
            .await
            .expect("a handler should have run within five seconds");
        assert_eq!(arrived, Some("dispatched"));
    }

    /// A body with no readable `update_id` is rejected and says so in the log.
    ///
    /// Nothing shows that it is an update at all, so it must not be
    /// acknowledged the way an undecodable update is.
    #[tokio::test]
    async fn a_body_without_a_readable_update_id_is_rejected_and_logged() {
        let (app, _rx) = reporting_app(None);

        for body in BODIES_WITHOUT_AN_ID {
            let (status, log) = post_json(&app, None, body).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "for {body}");
            assert_eq!(
                log.matches("rejected a body without a readable update_id")
                    .count(),
                1,
                "expected one warning for {body}, got: {log:?}"
            );
            assert!(
                !log.contains("Skipped"),
                "{body} was rejected, not skipped, but the log says: {log:?}"
            );
        }
    }

    /// Broken JSON is rejected, even though a readable id comes first in it.
    #[tokio::test]
    async fn broken_json_is_rejected() {
        let (app, _rx) = reporting_app(None);
        let (status, log) = post_json(&app, None, BROKEN_JSON).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(log, "", "nothing was skipped");
    }

    /// A wrong secret is answered with 401 whatever the body holds.
    ///
    /// The body must not decide the answer, and a caller without the secret must
    /// not be able to fill the log with skipped updates.
    #[tokio::test]
    async fn a_wrong_secret_is_rejected_before_the_body_is_considered() {
        let (app, _rx) = reporting_app(Some(SECRET));
        let bodies = [AN_UNDECODABLE_UPDATE, BROKEN_JSON, A_MESSAGE_UPDATE]
            .into_iter()
            .chain(BODIES_WITHOUT_AN_ID);

        for body in bodies {
            for secret in [Some("wrong"), None] {
                let (status, log) = post_json(&app, secret, body).await;
                assert_eq!(
                    status,
                    StatusCode::UNAUTHORIZED,
                    "for the secret {secret:?} and the body {body}"
                );
                assert_eq!(
                    log.lines().count(),
                    1,
                    "only the failed check should be logged for {body}, got: {log:?}"
                );
                assert!(log.contains("invalid or missing secret token"));
            }
        }
    }
}
