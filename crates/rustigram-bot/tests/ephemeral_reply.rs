//! `ctx.reply_ephemeral` reaches the user who pressed the button, and nobody else.
//!
//! The reply is private only because of what the request says, and Telegram
//! reports no error if a private message goes to a whole chat. So these tests
//! read the request, not the builder.

mod dispatch_support;

use dispatch_support::{client, message, sent_for, text_update, user};
use rustigram_api::methods::sending::SendMessage;
use rustigram_api::Error;
use rustigram_bot::error::BotError;
use rustigram_bot::Context;
use rustigram_types::message::Message;
use rustigram_types::update::{CallbackQuery, Update, UpdateKind};
use serde_json::json;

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

fn secret(ctx: &Context) -> SendMessage {
    ctx.reply_ephemeral("secret")
        .expect("the update is a callback query")
}

/// The reply names the button press and no chat, whether or not the query has a
/// message.
///
/// A press on an inline message has none, so there is no chat to name.
#[tokio::test]
async fn a_reply_needs_only_the_callback_query() {
    for message in [None, Some(message("press me"))] {
        let had_message = message.is_some();
        let sent = sent_for(press(message), secret).await;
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
    let (_, body) = sent_for(press(None), |ctx| secret(ctx).receiver_user_id(7)).await;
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
