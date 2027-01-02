//! [`TmaInitData`] Axum extractor implementation.

use axum::{extract::FromRequestParts, http::request::Parts};

use crate::{
    error::{MiniAppError, Result},
    parse::parse_raw,
    types::WebAppInitData,
    validate::{validate_ed25519, validate_hmac, Ed25519ValidateOpts, HmacValidateOpts},
};

use super::{BotToken, InitDataMaxAge};

/// Axum extractor that validates `initData` from the incoming request and
/// provides a typed [`WebAppInitData`] to the handler.
///
/// Reads the raw initData string from — in priority order:
/// 1. `X-Tma-Init-Data` header
/// 2. `Authorization: tma <data>` header
///
/// Validation method is auto-detected: if the raw string contains a
/// `signature` field, Ed25519 is used; otherwise HMAC-SHA256.
///
/// Either way, initData older than 24 hours is refused with `401`. Add
/// [`InitDataMaxAge`] to the router to change that limit or to turn it off.
///
/// Requires [`BotTokenLayer`](super::BotTokenLayer) on the router. Returns `401` on auth failure,
/// `400` on malformed input, `500` if the layer is missing.
///
/// # Example
///
/// ```rust,ignore
/// async fn handler(TmaInitData(data): TmaInitData) {
///     println!("user: {:?}", data.user);
/// }
/// ```
pub struct TmaInitData(pub WebAppInitData);

impl<S> FromRequestParts<S> for TmaInitData
where
    S: Send + Sync,
{
    type Rejection = MiniAppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
        extract(parts, validate_ed25519).map(TmaInitData)
    }
}

/// Validates the initData of a request with the token and age limit from its extensions.
///
/// The Ed25519 validator is an argument because only Telegram can sign for the
/// built-in keys, so a test needs one that checks against a key of its own.
fn extract(
    parts: &Parts,
    validate_signature: impl Fn(&str, i64, Ed25519ValidateOpts) -> Result<WebAppInitData>,
) -> Result<WebAppInitData> {
    let raw = read_init_data_header(parts)?;

    let token = parts
        .extensions
        .get::<BotToken>()
        .ok_or(MiniAppError::MissingBotToken)?;

    let max_age_secs = parts
        .extensions
        .get::<InitDataMaxAge>()
        .copied()
        .unwrap_or_default()
        .as_secs();

    // Auto-detect validation method: Ed25519 when `signature` is present.
    let params = parse_raw(&raw);
    let has_signature = params.iter().any(|(k, _)| k == "signature");

    if has_signature {
        let bot_id = extract_bot_id(&token.0)?;
        let opts = Ed25519ValidateOpts {
            max_age_secs,
            ..Default::default()
        };
        validate_signature(&raw, bot_id, opts)
    } else {
        validate_hmac(&raw, &token.0, HmacValidateOpts { max_age_secs })
    }
}

/// Reads the raw initData string, or reports which headers were expected.
fn read_init_data_header(parts: &Parts) -> Result<String> {
    super::init_data_from_headers(&parts.headers).ok_or_else(|| {
        MiniAppError::MalformedInitData(
            "missing X-Tma-Init-Data header (or Authorization: tma <data>)".into(),
        )
    })
}

/// Extracts the numeric bot ID from the bot token (`123456789:ABC...` → `123456789`).
fn extract_bot_id(token: &str) -> Result<i64> {
    token
        .split(':')
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| MiniAppError::MalformedInitData("cannot extract bot ID from token".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        routing::get,
        Router,
    };
    use base64::Engine;
    use ed25519_dalek::{Signer, SigningKey};
    use form_urlencoded;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use tower::ServiceExt;

    use crate::{
        extract::{layer::BotTokenLayer, BotToken},
        validate::ed25519::validate_with_key,
    };

    type HmacSha256 = Hmac<Sha256>;

    const BOT_TOKEN: &str = "123456789:test-bot-token-for-unit-tests";
    const BOT_ID: i64 = 123456789;

    const MINUTE: u64 = 60;
    const HOUR: u64 = 60 * MINUTE;
    const DAY: u64 = 24 * HOUR;

    const ACCEPTED: (StatusCode, &str) = (StatusCode::OK, "ok");
    const EXPIRED: (StatusCode, &str) = (StatusCode::UNAUTHORIZED, "initData expired");

    async fn handler(_: TmaInitData) -> &'static str {
        "ok"
    }

    /// [`TmaInitData`], except that signatures are checked against [`signing_key`].
    struct SelfSignedInitData;

    impl<S: Send + Sync> FromRequestParts<S> for SelfSignedInitData {
        type Rejection = MiniAppError;

        async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
            let key = signing_key().verifying_key();
            extract(parts, |raw, bot_id, opts| {
                validate_with_key(raw, bot_id, &key, opts.max_age_secs)
            })
            .map(|_| SelfSignedInitData)
        }
    }

    async fn self_signed_handler(_: SelfSignedInitData) -> &'static str {
        "ok"
    }

    fn app_with_layer() -> Router {
        Router::new()
            .route("/tma", get(handler))
            .route("/self-signed", get(self_signed_handler))
            .layer(BotTokenLayer(BotToken(BOT_TOKEN.to_owned())))
    }

    fn signing_key() -> SigningKey {
        SigningKey::from_bytes(&[7; 32])
    }

    fn auth_date_from(age_secs: u64) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        (now - age_secs).to_string()
    }

    fn build_signed_init_data(age_secs: u64) -> String {
        let auth_date = auth_date_from(age_secs);
        let dcs = format!("{BOT_ID}:WebAppData\nauth_date={auth_date}");
        let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(signing_key().sign(dcs.as_bytes()).to_bytes());

        form_urlencoded::Serializer::new(String::new())
            .append_pair("auth_date", &auth_date)
            .append_pair("signature", &signature)
            .append_pair("hash", "placeholder")
            .finish()
    }

    /// Sends initData of the given age down the HMAC path and the Ed25519 path.
    async fn assert_both_paths(app: &Router, age_secs: u64, expected: (StatusCode, &str)) {
        for (uri, raw) in [
            ("/tma", build_valid_init_data(BOT_TOKEN, age_secs)),
            ("/self-signed", build_signed_init_data(age_secs)),
        ] {
            let req = Request::builder()
                .uri(uri)
                .header("x-tma-init-data", raw)
                .body(Body::empty())
                .unwrap();

            let response = app.clone().oneshot(req).await.unwrap();
            let status = response.status();
            let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            let body = std::str::from_utf8(&body).unwrap();
            assert_eq!((status, body), expected, "{uri}, {age_secs} seconds old");
        }
    }

    fn build_valid_init_data(token: &str, age_secs: u64) -> String {
        let auth_date = auth_date_from(age_secs);
        let user_json = r#"{"id":42,"first_name":"Mehran"}"#;

        let mut entries = [
            ("auth_date", auth_date.clone()),
            ("query_id", "test_query_001".to_string()),
            ("user", user_json.to_string()),
        ];
        entries.sort_by_key(|(a, _)| *a);
        let dcs = entries
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\n");

        let mut mac = HmacSha256::new_from_slice(b"WebAppData").unwrap();
        mac.update(token.as_bytes());
        let sk = mac.finalize().into_bytes();
        let mut mac = HmacSha256::new_from_slice(&sk).unwrap();
        mac.update(dcs.as_bytes());
        let hash = hex::encode(mac.finalize().into_bytes());

        form_urlencoded::Serializer::new(String::new())
            .append_pair("auth_date", &auth_date)
            .append_pair("query_id", "test_query_001")
            .append_pair("user", user_json)
            .append_pair("hash", &hash)
            .finish()
    }

    #[tokio::test]
    async fn valid_header_returns_200() {
        let raw = build_valid_init_data(BOT_TOKEN, 0);
        let req = Request::builder()
            .uri("/tma")
            .header("x-tma-init-data", raw)
            .body(Body::empty())
            .unwrap();

        let status = app_with_layer().oneshot(req).await.unwrap().status();
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn authorization_bearer_fallback_works() {
        let raw = build_valid_init_data(BOT_TOKEN, 0);
        let req = Request::builder()
            .uri("/tma")
            .header("authorization", format!("tma {raw}"))
            .body(Body::empty())
            .unwrap();

        let status = app_with_layer().oneshot(req).await.unwrap().status();
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn invalid_hash_returns_401() {
        let req = Request::builder()
            .uri("/tma")
            .header("x-tma-init-data", "auth_date=1234&hash=badhash")
            .body(Body::empty())
            .unwrap();

        let status = app_with_layer().oneshot(req).await.unwrap().status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn missing_header_returns_400() {
        let req = Request::builder().uri("/tma").body(Body::empty()).unwrap();

        let status = app_with_layer().oneshot(req).await.unwrap().status();
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn missing_bot_token_layer_returns_500() {
        let app = Router::new().route("/tma", get(handler));
        let req = Request::builder()
            .uri("/tma")
            .header("x-tma-init-data", "auth_date=1234&hash=abc")
            .body(Body::empty())
            .unwrap();

        let status = app.oneshot(req).await.unwrap().status();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn without_a_limit_set_init_data_expires_after_a_day() {
        let app = app_with_layer();

        assert_both_paths(&app, 0, ACCEPTED).await;
        assert_both_paths(&app, DAY - MINUTE, ACCEPTED).await;
        assert_both_paths(&app, DAY + MINUTE, EXPIRED).await;
    }

    #[tokio::test]
    async fn a_shorter_limit_replaces_the_default() {
        let app = app_with_layer().layer(InitDataMaxAge::from_secs(HOUR));

        assert_both_paths(&app, HOUR - MINUTE, ACCEPTED).await;
        assert_both_paths(&app, HOUR + MINUTE, EXPIRED).await;
    }

    #[tokio::test]
    async fn a_longer_limit_replaces_the_default() {
        let app = app_with_layer().layer(InitDataMaxAge::from_secs(7 * DAY));

        assert_both_paths(&app, 7 * DAY - MINUTE, ACCEPTED).await;
        assert_both_paths(&app, 7 * DAY + MINUTE, EXPIRED).await;
    }

    #[tokio::test]
    async fn unlimited_turns_the_check_off() {
        let app = app_with_layer().layer(InitDataMaxAge::unlimited());

        assert_both_paths(&app, 3650 * DAY, ACCEPTED).await;
    }

    /// The docs say that the order of the two layers does not matter.
    #[tokio::test]
    async fn the_limit_also_works_inside_the_token_layer() {
        let app = Router::new()
            .route("/tma", get(handler))
            .route("/self-signed", get(self_signed_handler))
            .layer(InitDataMaxAge::from_secs(HOUR))
            .layer(BotTokenLayer(BotToken(BOT_TOKEN.to_owned())));

        assert_both_paths(&app, HOUR - MINUTE, ACCEPTED).await;
        assert_both_paths(&app, HOUR + MINUTE, EXPIRED).await;
    }
}
