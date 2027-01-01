//! `ctx.reply` to a business message goes out through its business connection.
//!
//! The chat of a business message can have the same ID as the bot's own chat with
//! that user. Without the connection, Telegram takes the reply for a message in the
//! bot's own chat, so it arrives in the wrong place or fails. Nothing in the builder
//! shows that, so these tests read the request.

mod dispatch_support;

use dispatch_support::{client, sent_for};
use rustigram_bot::Context;
use rustigram_types::update::Update;
use rustigram_types::user::ChatId;
use serde_json::{json, Value};

/// Message 5 in chat 42, which belongs to a business account.
fn business_message() -> Value {
    let mut message = bot_chat_message();
    message["business_connection_id"] = json!("connection");
    message
}

/// Message 5 in chat 42, which is the bot's own chat with the same user.
fn bot_chat_message() -> Value {
    json!({
        "message_id": 5,
        "date": 1_700_000_000,
        "chat": { "id": 42, "type": "private" },
        "from": { "id": 42, "is_bot": false, "first_name": "Customer" },
        "text": "Are you open today?"
    })
}

/// A message that a bot wrote on behalf of the business account.
fn written_by_a_bot() -> Value {
    let mut message = business_message();
    message["sender_business_bot"] = json!({ "id": 123_456, "is_bot": true, "first_name": "Bot" });
    message
}

/// A message that the owner of the business account typed by hand.
fn written_by_the_owner() -> Value {
    let mut message = business_message();
    message["from"] = json!({ "id": 7, "is_bot": false, "first_name": "Owner" });
    message
}

/// A press on a button under `message`.
fn press(message: Value) -> Value {
    json!({
        "id": "query",
        "from": { "id": 42, "is_bot": false, "first_name": "Customer" },
        "message": message,
        "chat_instance": "instance",
        "data": "open"
    })
}

fn update(name: &str, content: Value) -> Update {
    serde_json::from_value(json!({ "update_id": 1, name: content }))
        .unwrap_or_else(|e| panic!("the {name} update was lost: {e}"))
}

/// The request `ctx.reply` sends for the update.
async fn reply_to(name: &str, content: Value) -> Value {
    let (method, body) = sent_for(update(name, content), |ctx| {
        ctx.reply("Until six")
            .expect("there is a message to answer")
    })
    .await;
    assert_eq!(method, "sendMessage");
    body
}

/// A reply reaches the customer who wrote, in the chat of the business account.
///
/// The message under a button is one the bot sent through the connection, and the
/// press on it has to be answered there too.
#[tokio::test]
async fn a_reply_to_a_business_message_carries_its_connection() {
    for (name, content) in [
        ("business_message", business_message()),
        ("edited_business_message", business_message()),
        ("callback_query", press(business_message())),
        ("callback_query", press(written_by_a_bot())),
        ("callback_query", press(written_by_the_owner())),
    ] {
        let sent = reply_to(name, content).await;
        let expected = json!({
            "chat_id": 42,
            "text": "Until six",
            "business_connection_id": "connection",
            "reply_parameters": { "message_id": 5 },
        });
        assert_eq!(sent, expected, "{name}");
    }
}

/// In the bot's own chats there is no connection to name.
#[tokio::test]
async fn any_other_reply_names_no_connection() {
    for (name, content) in [
        ("message", bot_chat_message()),
        ("edited_message", bot_chat_message()),
        ("channel_post", bot_chat_message()),
        ("callback_query", press(bot_chat_message())),
    ] {
        let sent = reply_to(name, content).await;
        let expected = json!({
            "chat_id": 42,
            "text": "Until six",
            "reply_parameters": { "message_id": 5 },
        });
        assert_eq!(sent, expected, "{name}");
    }
}

/// A message that a bot wrote for the business account gets no reply.
///
/// Otherwise a handler that replies to everything could answer its own replies, and
/// keep writing to the customer.
#[test]
fn a_bot_does_not_reply_to_what_a_bot_wrote() {
    for name in ["business_message", "edited_business_message"] {
        let ctx = Context::new(update(name, written_by_a_bot()), client());
        assert!(ctx.reply("Until six").is_none(), "{name}");
        assert_eq!(ctx.chat_id(), Some(ChatId::Id(42)), "{name}");
    }
}

/// What the owner of the business account types by hand gets no reply.
///
/// Telegram sends it to the bot like a message from the customer. Only `from` tells
/// them apart: in a business chat its ID is the chat's ID only for the customer.
#[test]
fn a_bot_does_not_reply_to_the_owner_of_the_account() {
    for name in ["business_message", "edited_business_message"] {
        let ctx = Context::new(update(name, written_by_the_owner()), client());
        assert!(ctx.reply("Until six").is_none(), "{name}");
        assert_eq!(ctx.chat_id(), Some(ChatId::Id(42)), "{name}");
        assert_eq!(ctx.from_id(), Some(7), "{name}");
    }
}
