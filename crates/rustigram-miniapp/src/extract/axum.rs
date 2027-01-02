//! [`TmaInitData`] Axum extractor implementation.

use axum::{extract::FromRequestParts, http::request::Parts};

use crate::{
    error::{MiniAppError, Result},
    types::WebAppInitData,
    validate::{validate_hmac, HmacValidateOpts},
};

use super::{BotToken, InitDataMaxAge};

/// Axum extractor that validates `initData` from the incoming request and
/// provides a typed [`WebAppInitData`] to the handler.
///
/// Reads the raw initData string from — in priority order:
/// 1. `X-Tma-Init-Data` header
/// 2. `Authorization: tma <data>` header
///
/// The `hash` field is checked by HMAC-SHA256 with the bot token. That works for
/// production and for Telegram's test environment without any setting, because a
/// bot has a different token in each.
///
/// The `signature` field is not checked on its own, only as part of the hashed
/// data. It is meant for services that do not have the bot token, and they can use
/// [`validate_ed25519`](crate::validate_ed25519).
///
/// InitData older than 24 hours is refused with `401`. Add [`InitDataMaxAge`] to
/// the router to change that limit or to turn it off.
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

        validate_hmac(&raw, &token.0, HmacValidateOpts { max_age_secs }).map(TmaInitData)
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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        routing::get,
        Router,
    };
    use form_urlencoded;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    use tower::ServiceExt;

    use crate::extract::{layer::BotTokenLayer, BotToken};

    type HmacSha256 = Hmac<Sha256>;

    const BOT_TOKEN: &str = "123456789:test-bot-token-for-unit-tests";

    /// The form of a real signature, 64 bytes, but not made with the production key.
    /// To a check against that key, one from the test environment looks the same.
    const NOT_FROM_PRODUCTION: &str =
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

    const MINUTE: u64 = 60;
    const HOUR: u64 = 60 * MINUTE;
    const DAY: u64 = 24 * HOUR;

    const ACCEPTED: (StatusCode, &str) = (StatusCode::OK, "ok");
    const EXPIRED: (StatusCode, &str) = (StatusCode::UNAUTHORIZED, "initData expired");
    const WRONG_HASH: (StatusCode, &str) = (StatusCode::UNAUTHORIZED, "invalid HMAC hash");

    async fn handler(_: TmaInitData) -> &'static str {
        "ok"
    }

    fn app_with_layer() -> Router {
        Router::new()
            .route("/tma", get(handler))
            .layer(BotTokenLayer(BotToken(BOT_TOKEN.to_owned())))
    }

    fn auth_date_from(age_secs: u64) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        (now - age_secs).to_string()
    }

    async fn assert_response(app: &Router, raw: &str, expected: (StatusCode, &str)) {
        let req = Request::builder()
            .uri("/tma")
            .header("x-tma-init-data", raw)
            .body(Body::empty())
            .unwrap();

        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = std::str::from_utf8(&body).unwrap();
        assert_eq!((status, body), expected, "{raw}");
    }

    /// Sends initData of the given age, once without a `signature` and once with one.
    async fn assert_both_forms(app: &Router, age_secs: u64, expected: (StatusCode, &str)) {
        let unsigned = build_valid_init_data(BOT_TOKEN, age_secs);
        let signed = build_signed_init_data(BOT_TOKEN, age_secs);

        assert_response(app, &unsigned, expected).await;
        assert_response(app, &signed, expected).await;
    }

    fn build_valid_init_data(token: &str, age_secs: u64) -> String {
        hash_init_data(token, age_secs, None)
    }

    /// Like Telegram does, this puts the `signature` into the data that is hashed.
    fn build_signed_init_data(token: &str, age_secs: u64) -> String {
        hash_init_data(token, age_secs, Some(NOT_FROM_PRODUCTION))
    }

    fn hash_init_data(token: &str, age_secs: u64, signature: Option<&str>) -> String {
        let user_json = r#"{"id":42,"first_name":"Mehran"}"#;

        let mut entries = vec![
            ("auth_date", auth_date_from(age_secs)),
            ("query_id", "test_query_001".to_string()),
            ("user", user_json.to_string()),
        ];
        entries.extend(signature.map(|s| ("signature", s.to_string())));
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
            .extend_pairs(&entries)
            .append_pair("hash", &hash)
            .finish()
    }

    /// The `signature` field used to be checked against the production key, so every
    /// Mini App opened in the test environment got a `401`.
    #[tokio::test]
    async fn init_data_signed_outside_production_is_accepted() {
        let raw = build_signed_init_data(BOT_TOKEN, 0);

        assert_response(&app_with_layer(), &raw, ACCEPTED).await;
    }

    #[tokio::test]
    async fn signed_init_data_of_another_bot_is_refused() {
        let raw = build_signed_init_data("123456789:the-token-in-the-other-environment", 0);

        assert_response(&app_with_layer(), &raw, WRONG_HASH).await;
    }

    #[tokio::test]
    async fn a_signature_changed_after_hashing_is_refused() {
        let raw = build_signed_init_data(BOT_TOKEN, 0);
        let changed = raw.replace("signature=A", "signature=B");
        assert_ne!(raw, changed);

        assert_response(&app_with_layer(), &changed, WRONG_HASH).await;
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

        assert_both_forms(&app, 0, ACCEPTED).await;
        assert_both_forms(&app, DAY - MINUTE, ACCEPTED).await;
        assert_both_forms(&app, DAY + MINUTE, EXPIRED).await;
    }

    #[tokio::test]
    async fn a_shorter_limit_replaces_the_default() {
        let app = app_with_layer().layer(InitDataMaxAge::from_secs(HOUR));

        assert_both_forms(&app, HOUR - MINUTE, ACCEPTED).await;
        assert_both_forms(&app, HOUR + MINUTE, EXPIRED).await;
    }

    #[tokio::test]
    async fn a_longer_limit_replaces_the_default() {
        let app = app_with_layer().layer(InitDataMaxAge::from_secs(7 * DAY));

        assert_both_forms(&app, 7 * DAY - MINUTE, ACCEPTED).await;
        assert_both_forms(&app, 7 * DAY + MINUTE, EXPIRED).await;
    }

    #[tokio::test]
    async fn unlimited_turns_the_check_off() {
        let app = app_with_layer().layer(InitDataMaxAge::unlimited());

        assert_both_forms(&app, 3650 * DAY, ACCEPTED).await;
    }

    /// The docs say that the order of the two layers does not matter.
    #[tokio::test]
    async fn the_limit_also_works_inside_the_token_layer() {
        let app = Router::new()
            .route("/tma", get(handler))
            .layer(InitDataMaxAge::from_secs(HOUR))
            .layer(BotTokenLayer(BotToken(BOT_TOKEN.to_owned())));

        assert_both_forms(&app, HOUR - MINUTE, ACCEPTED).await;
        assert_both_forms(&app, HOUR + MINUTE, EXPIRED).await;
    }
}
