//! Addressing Telegram's dedicated test environment.
//!
//! The test environment is a separate instance of Telegram — its own
//! datacenter, accounts, and bots — reached by inserting a `test/` segment
//! after the bot token:
//!
//! ```text
//! https://api.telegram.org/bot<token>/test/sendMessage
//! https://api.telegram.org/file/bot<token>/test/<file_path>
//! ```
//!
//! The segment falls *after* the token, so `api_base_url` cannot express it —
//! which is why this needed a flag of its own rather than a different base URL.
//!
//! # Why these assert on the wire
//!
//! A test that builds the expected URL with the same logic as the code under
//! test proves only that the logic equals itself. Every assertion here reads the
//! path the mock server actually received.

mod mock;

use rustigram_api::{BotClient, ClientConfig};
use serde_json::json;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A client pointed at `server`, with the test environment on or off.
fn client_for(server: &MockServer, test_environment: bool) -> BotClient {
    let config = ClientConfig::new(mock::TOKEN)
        .expect("the test token is well-formed")
        .api_base_url(server.uri())
        .test_environment(test_environment);
    BotClient::new(config).expect("client builds")
}

/// The path a call lands on, read from the server.
async fn observed_path(test_environment: bool) -> String {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok": true,
            "result": { "message_id": 1, "date": 1, "chat": { "id": 1, "type": "private" } }
        })))
        .mount(&server)
        .await;

    let _ = client_for(&server, test_environment)
        .send_message(1_i64, "hi")
        .await;

    mock::only_request(&server).await.url.path().to_owned()
}

/// Off by default, and the path is exactly what it has always been.
///
/// The whole change has to be inert for existing users. This is the assertion
/// that says so.
#[tokio::test]
async fn the_default_is_production_and_the_path_is_unchanged() {
    let (server, client) = mock::spawn().await;
    mock::mount_ok(
        &server,
        "sendMessage",
        json!({ "message_id": 1, "date": 1, "chat": { "id": 1, "type": "private" } }),
    )
    .await;

    let _ = client.send_message(1_i64, "hi").await;

    assert_eq!(
        mock::only_request(&server).await.url.path(),
        format!("/bot{}/sendMessage", mock::TOKEN),
        "a default client must address production exactly as before"
    );
}

/// Enabling it puts `test/` between the token and the method.
#[tokio::test]
async fn the_test_environment_segment_follows_the_token() {
    assert_eq!(
        observed_path(true).await,
        format!("/bot{}/test/sendMessage", mock::TOKEN),
        "the segment belongs after the token and before the method"
    );
}

/// And leaving it off does not.
#[tokio::test]
async fn production_carries_no_test_segment() {
    let path = observed_path(false).await;
    assert!(
        !path.contains("/test/"),
        "a production client must never carry the test segment, got `{path}`"
    );
}

/// File downloads take the segment too.
///
/// The two URL builders have drifted apart once already — `download_file`
/// lacked a status check that the JSON path had, and returned Telegram's error
/// page as file contents. Anything that changes one must change the other.
#[tokio::test]
async fn file_downloads_carry_the_segment_as_well() {
    use wiremock::matchers::path_regex;

    for test_environment in [true, false] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(".*"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"bytes".to_vec()))
            .mount(&server)
            .await;

        let _ = client_for(&server, test_environment)
            .download_file("photos/x.jpg")
            .await;

        let observed = mock::only_request(&server).await.url.path().to_owned();
        let expected = if test_environment {
            format!("/file/bot{}/test/photos/x.jpg", mock::TOKEN)
        } else {
            format!("/file/bot{}/photos/x.jpg", mock::TOKEN)
        };
        assert_eq!(
            observed, expected,
            "download URL with test_environment({test_environment})"
        );
    }
}

/// The flag composes with a custom base URL rather than replacing it.
///
/// A local Bot API server serves the test environment on the same path, so the
/// two are orthogonal. Someone reading only `api_base_url`'s documentation might
/// reasonably expect it to be the way to reach the test environment; this pins
/// that it is not, and that both apply at once.
#[tokio::test]
async fn a_custom_base_url_and_the_test_segment_compose() {
    let path = observed_path(true).await;
    assert!(
        path.starts_with(&format!("/bot{}/test/", mock::TOKEN)),
        "the mock server sets its own base URL, and the segment still applies: {path}"
    );
}
