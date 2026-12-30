//! The bot token must never reach error text.
//!
//! Every Bot API URL contains the token, and `reqwest` puts the request URL in
//! its errors. A bot logs its errors, so an unstripped URL writes the token to
//! the log on an ordinary network failure, and anyone who can read that log can
//! control the bot.
//!
//! Each test makes one kind of failure happen for real and reads everything the
//! resulting error can print: `Display` and `Debug`, on the error itself and on
//! every link of its source chain. A logger may use any of them.

mod mock;

use std::time::Duration;

use rustigram_api::error::Error;
use rustigram_api::{BotClient, ClientConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A client for `base_url` that gives up after `timeout`.
fn client_for(base_url: impl Into<String>, timeout: Duration) -> BotClient {
    let config = ClientConfig::new(mock::TOKEN)
        .expect("the test token is well-formed")
        .api_base_url(base_url)
        .timeout(timeout);
    BotClient::new(config).expect("client builds")
}

/// A base URL on which nothing is listening.
async fn refused_base_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("an ephemeral port is available");
    let address = listener.local_addr().expect("the listener has an address");
    drop(listener);
    format!("http://{address}")
}

/// Asserts that nothing `error` can print contains the token.
///
/// Searches for the part after the colon. The part before it is the bot's
/// public ID, so finding only that would not be a leak.
fn assert_token_absent(error: &Error) {
    let (_, secret) = mock::TOKEN
        .split_once(':')
        .expect("a token is `<id>:<secret>`");

    let mut link: Option<&dyn std::error::Error> = Some(error);
    let mut depth = 0;
    while let Some(current) = link {
        for (format, text) in [
            ("Display", format!("{current}")),
            ("Debug", format!("{current:?}")),
        ] {
            assert!(
                !text.contains(secret),
                "the token is in the {format} output at source depth {depth}: {text}"
            );
        }
        link = current.source();
        depth += 1;
    }
}

// ─── Decode failures ─────────────────────────────────────────────────────────

/// A JSON call whose response body does not parse.
#[tokio::test]
async fn a_decode_failure_does_not_print_the_token() {
    let (server, client) = mock::spawn().await;
    mock::mount_raw(&server, "getUpdates", 200, "<html>502 Bad Gateway</html>").await;

    let error = client.get_updates().await.unwrap_err();

    assert!(matches!(error, Error::Decode(_)), "got {error:?}");
    assert_token_absent(&error);
}

/// An upload whose response body does not parse. Uploads have their own send
/// path, so the JSON case says nothing about this one.
#[tokio::test]
async fn an_upload_decode_failure_does_not_print_the_token() {
    let (server, client) = mock::spawn().await;
    mock::mount_raw(&server, "sendPhoto", 200, "<html>502 Bad Gateway</html>").await;

    let error = client
        .send_photo(42_i64, mock::fixtures::uploaded_file())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Decode(_)), "got {error:?}");
    assert_token_absent(&error);
}

// ─── Transport failures ──────────────────────────────────────────────────────

/// A refused connection, on all three send paths.
///
/// `is_connect` is asserted because the polling loop retries on it. Losing it
/// would turn a brief outage into a fatal error.
#[tokio::test]
async fn a_connection_failure_does_not_print_the_token() {
    let client = client_for(refused_base_url().await, Duration::from_secs(30));

    let errors = [
        client.get_updates().await.unwrap_err(),
        client
            .send_photo(42_i64, mock::fixtures::uploaded_file())
            .await
            .unwrap_err(),
        client.download_file("photos/x.jpg").await.unwrap_err(),
    ];

    for error in &errors {
        assert!(
            matches!(error, Error::Http(e) if e.is_connect()),
            "a refused connection must stay recognisable as one, got {error:?}"
        );
        assert_token_absent(error);
    }
}

/// A server that does not answer in time.
///
/// `is_timeout` is asserted for the same reason as `is_connect` above.
#[tokio::test]
async fn a_timeout_does_not_print_the_token() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(30)))
        .mount(&server)
        .await;
    let client = client_for(server.uri(), Duration::from_millis(100));

    let error = client.get_updates().await.unwrap_err();

    assert!(
        matches!(&error, Error::Http(e) if e.is_timeout()),
        "a timeout must stay recognisable as one, got {error:?}"
    );
    assert_token_absent(&error);
}

/// A redirect that never ends. The error names the URL it stopped at.
#[tokio::test]
async fn a_redirect_loop_does_not_print_the_token() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(
            ResponseTemplate::new(302)
                .insert_header("Location", mock::api_path("getUpdates").as_str()),
        )
        .mount(&server)
        .await;
    let client = client_for(server.uri(), Duration::from_secs(30));

    let error = client.get_updates().await.unwrap_err();

    assert!(
        matches!(&error, Error::Http(e) if e.is_redirect()),
        "got {error:?}"
    );
    assert_token_absent(&error);
}

/// A file download cut off part-way through the body.
#[tokio::test]
async fn a_truncated_download_does_not_print_the_token() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("an ephemeral port is available");
    let address = listener.local_addr().expect("the listener has an address");
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("the client connects");
        let mut request = [0_u8; 1024];
        let _ = socket.read(&mut request).await;
        socket
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\ncut short")
            .await
            .expect("the partial response is written");
    });
    let client = client_for(format!("http://{address}"), Duration::from_secs(30));

    let error = client.download_file("photos/x.jpg").await.unwrap_err();

    assert!(matches!(error, Error::Http(_)), "got {error:?}");
    assert_token_absent(&error);
}

// ─── Failures before anything is sent ────────────────────────────────────────

/// A base URL with its scheme left out, which is an easy mistake to make when
/// pointing at a local Bot API server. It fails while the request is built.
#[tokio::test]
async fn a_base_url_without_a_scheme_does_not_print_the_token() {
    let client = client_for("localhost:8081", Duration::from_secs(30));

    let error = client.get_updates().await.unwrap_err();

    assert!(
        matches!(&error, Error::Http(e) if e.is_builder()),
        "got {error:?}"
    );
    assert_token_absent(&error);
}

/// The conversion itself, which is what `?` uses.
#[test]
fn converting_a_reqwest_error_drops_its_url() {
    let source = reqwest::Client::new()
        .get(format!("localhost:8081/bot{}/getMe", mock::TOKEN))
        .build()
        .expect_err("a URL without a scheme is refused");
    assert!(
        source.url().is_some(),
        "the error carries no URL, so this test would prove nothing"
    );

    assert_token_absent(&Error::from(source));
}
