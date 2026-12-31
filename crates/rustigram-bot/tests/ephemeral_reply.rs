//! `ctx.reply_ephemeral` reaches the user who pressed the button, and nobody else.
//!
//! The reply is private only because of what the request says, and Telegram
//! reports no error if a private message goes to a whole chat. So these tests
//! read the request, not the builder.

mod dispatch_support;

use dispatch_support::{client, client_for, message, text_update, user};
use rustigram_api::methods::sending::SendMessage;
use rustigram_api::Error;
use rustigram_bot::error::BotError;
use rustigram_bot::Context;
use rustigram_types::message::Message;
use rustigram_types::update::{CallbackQuery, Update, UpdateKind};
use serde_json::{json, Value};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A button press, on a message the bot can see or on one it cannot.
fn press(message: Option<Message>) -> Update {
    let query = CallbackQuery {
        id: "query".into(),
        from: user(),
        message,
        inline_message_id: None,
        chat_instance: "instance".into(),
        data: Some("reveal".into()),
        game_short_name: None,
    };
    Update {
        update_id: 1,
        kind: UpdateKind::CallbackQuery(Box::new(query)),
    }
}

/// Sends `reply_ephemeral("secret")`, changed by `setters`, and returns the
/// method path and body Telegram would receive.
async fn sent_after(
    update: Update,
    setters: impl FnOnce(SendMessage) -> SendMessage,
) -> (String, Value) {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "result": {} })))
        .mount(&server)
        .await;

    let ctx = Context::new(update, client_for(&server.uri()));
    let reply = ctx
        .reply_ephemeral("secret")
        .expect("the update is a callback query");
    let _ = setters(reply).await;

    let requests = server
        .received_requests()
        .await
        .expect("the mock records requests");
    assert_eq!(requests.len(), 1, "one reply is one request");
    let method = requests[0].url.path().rsplit('/').next();
    (
        method.unwrap_or_default().to_owned(),
        serde_json::from_slice(&requests[0].body).expect("the body is JSON"),
    )
}

/// The reply names the button press and no chat, whether or not the query has a
/// message.
///
/// A press on an inline message has none, so there is no chat to name.
#[tokio::test]
async fn a_reply_needs_only_the_callback_query() {
    for message in [None, Some(message("press me"))] {
        let had_message = message.is_some();
        let sent = sent_after(press(message), |reply| reply).await;
        assert_eq!(
            sent,
            (
                "sendMessage".to_owned(),
                json!({
                    "text": "secret",
                    "ephemeral_message_parameters": { "callback_query_id": "query" },
                })
            ),
            "query with a message: {had_message}"
        );
    }
}

/// No setter called afterwards can put a chat in the request.
///
/// The chat would be made up, and a message with a receiver is sent to it.
#[tokio::test]
async fn a_receiver_does_not_bring_in_a_chat() {
    let (_, body) = sent_after(press(None), |reply| reply.receiver_user_id(7)).await;
    assert_eq!(body.get("chat_id"), None, "sent: {body}");
}

/// Outside a callback query there is nobody to reply to, and the error says why.
#[test]
fn a_reply_outside_a_callback_query_is_an_error() {
    let ctx = Context::new(text_update("hi"), client());
    let error = ctx
        .reply_ephemeral("secret")
        .err()
        .expect("a text message is not a callback query");
    assert!(
        matches!(error, BotError::Api(Error::MissingParam(_))),
        "got {error:?}"
    );
    assert!(
        error.to_string().contains("not a callback query"),
        "{error}"
    );
}
