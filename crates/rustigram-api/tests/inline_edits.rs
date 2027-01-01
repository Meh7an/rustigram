//! Editing an inline message returns `true`, and editing a chat message returns it.
//!
//! Telegram does not send an inline message back after editing it. Both kinds of
//! edit go to the same method, so nothing in the request shows which answer will
//! come, and a wrong return type fails only after the message was changed.

mod mock;

use mock::fixtures;
use rustigram_api::{BotClient, Result};
use rustigram_types::message::Message;
use serde_json::json;
use std::future::{Future, IntoFuture};
use std::pin::Pin;

/// A call that resolves to `T`, with the method it goes to.
type Call<T> = (
    &'static str,
    Pin<Box<dyn Future<Output = Result<T>> + Send>>,
);

fn inline_edits(client: &BotClient) -> [Call<bool>; 7] {
    let rich = fixtures::rich_message();
    let media = fixtures::input_media();
    let text = client.edit_inline_message_text("inline", "x");
    let rich = client.edit_inline_message_rich_text("inline", rich);
    let caption = client.edit_inline_message_caption("inline");
    let media = client.edit_inline_message_media("inline", media);
    let markup = client.edit_inline_message_reply_markup("inline");
    let location = client.edit_inline_message_live_location("inline", 41.0, 29.0);
    let stop = client.stop_inline_message_live_location("inline");
    [
        ("editMessageText", text.into_future()),
        ("editMessageText", rich.into_future()),
        ("editMessageCaption", caption.into_future()),
        ("editMessageMedia", media.into_future()),
        ("editMessageReplyMarkup", markup.into_future()),
        ("editMessageLiveLocation", location.into_future()),
        ("stopMessageLiveLocation", stop.into_future()),
    ]
}

fn chat_edits(client: &BotClient) -> [Call<Message>; 7] {
    let rich = fixtures::rich_message();
    let media = fixtures::input_media();
    let text = client.edit_message_text(42_i64, 7, "x");
    let rich = client.edit_message_rich_text(42_i64, 7, rich);
    let caption = client.edit_message_caption(42_i64, 7);
    let media = client.edit_message_media(42_i64, 7, media);
    let markup = client.edit_message_reply_markup(42_i64, 7);
    let location = client.edit_message_live_location(42_i64, 7, 41.0, 29.0);
    let stop = client.stop_message_live_location(42_i64, 7);
    [
        ("editMessageText", text.into_future()),
        ("editMessageText", rich.into_future()),
        ("editMessageCaption", caption.into_future()),
        ("editMessageMedia", media.into_future()),
        ("editMessageReplyMarkup", markup.into_future()),
        ("editMessageLiveLocation", location.into_future()),
        ("stopMessageLiveLocation", stop.into_future()),
    ]
}

/// All seven calls for inline messages accept the answer Telegram gives.
#[tokio::test]
async fn an_inline_edit_returns_true() {
    let (server, client) = mock::spawn().await;
    for (method, call) in inline_edits(&client) {
        server.reset().await;
        mock::mount_ok(&server, method, json!(true)).await;
        match call.await {
            Ok(edited) => assert!(edited, "{method}"),
            Err(error) => panic!("{method}: {error}"),
        }

        let body = mock::json_body(&mock::only_request(&server).await);
        mock::assert_field(&body, "inline_message_id", json!("inline"));
        mock::assert_absent(&body, "chat_id");
        mock::assert_absent(&body, "message_id");
    }
}

/// The same methods still return the message when it is in a chat.
#[tokio::test]
async fn a_chat_edit_returns_the_message() {
    let (server, client) = mock::spawn().await;
    let message = json!({
        "message_id": 7,
        "date": 1_700_000_000,
        "chat": { "id": 42, "type": "private" }
    });
    for (method, call) in chat_edits(&client) {
        server.reset().await;
        mock::mount_ok(&server, method, message.clone()).await;
        match call.await {
            Ok(edited) => assert_eq!(edited.message_id, 7, "{method}"),
            Err(error) => panic!("{method}: {error}"),
        }

        let body = mock::json_body(&mock::only_request(&server).await);
        mock::assert_field(&body, "chat_id", json!(42));
        mock::assert_field(&body, "message_id", json!(7));
        mock::assert_absent(&body, "inline_message_id");
    }
}
