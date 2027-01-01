//! The widget methods send what the caller set, under the right name.
//!
//! `optional_parameters` sets everything in one call, so two setters that write each
//! other's field pass there. Here each option is sent by itself.

mod mock;

use mock::fixtures;
use rustigram_types::message::{MessageEntity, MessageEntityKind, ParseMode};
use serde_json::{json, Value};
use std::future::IntoFuture;

/// The message Telegram returns for a shared widget.
fn sent_widget() -> Value {
    json!({
        "message_id": 7,
        "date": 1_700_000_000,
        "chat": { "id": 42, "type": "private" },
        "widget": { "id": "widget-1", "html": "<b>1</b>", "chat_data": "d" },
        "has_protected_content": true
    })
}

/// Sends each request and compares its body with `base` plus the one expected option.
async fn each_option_is_sent_alone<B: IntoFuture>(
    method: &str,
    base: Value,
    build: impl Fn(&rustigram_api::BotClient) -> Vec<(B, Value)>,
) {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    let mut expected = vec![];
    for (request, option) in build(&client) {
        let _ = request.await;
        let mut body = base.clone();
        for (name, value) in option.as_object().expect("the option is an object") {
            body[name] = value.clone();
        }
        expected.push((method.to_owned(), body));
    }
    let sent: Vec<(String, Value)> = mock::requests(&server)
        .await
        .iter()
        .map(|request| (mock::api_method_of(request), mock::json_body(request)))
        .collect();
    assert_eq!(sent, expected);
}

// ─── Sending ─────────────────────────────────────────────────────────────────

#[tokio::test]
async fn each_option_of_a_new_widget_is_sent_alone() {
    let base = json!({ "chat_id": 42, "html": "<b>1</b>" });
    each_option_is_sent_alone("sendWidget", base, |client| {
        let send = || client.send_widget(42_i64, "<b>1</b>");
        let bold = vec![MessageEntity::new(MessageEntityKind::Bold, 0, 1)];
        vec![
            (send(), json!({})),
            (
                send().message_thread_id(9),
                json!({ "message_thread_id": 9 }),
            ),
            (send().width(300), json!({ "width": 300 })),
            (send().height(200), json!({ "height": 200 })),
            (send().public_data("p"), json!({ "public_data": "p" })),
            (send().chat_data("d"), json!({ "chat_data": "d" })),
            (send().caption("c"), json!({ "caption": "c" })),
            (
                send().parse_mode(ParseMode::HTML),
                json!({ "parse_mode": "HTML" }),
            ),
            (
                send().caption_entities(bold),
                json!({ "caption_entities": [{ "type": "bold", "offset": 0, "length": 1 }] }),
            ),
            (
                send().show_caption_above_media(true),
                json!({ "show_caption_above_media": true }),
            ),
            (send().allow_queries(true), json!({ "allow_queries": true })),
            (send().is_shared(true), json!({ "is_shared": true })),
            (
                send().disable_notification(true),
                json!({ "disable_notification": true }),
            ),
            (
                send().protect_content(true),
                json!({ "protect_content": true }),
            ),
            (
                send().allow_paid_broadcast(true),
                json!({ "allow_paid_broadcast": true }),
            ),
            (
                send().message_effect_id("e"),
                json!({ "message_effect_id": "e" }),
            ),
            (
                send().reply_parameters(fixtures::reply_to(5)),
                json!({ "reply_parameters": { "message_id": 5 } }),
            ),
            (
                send().reply_markup(fixtures::inline_keyboard()),
                json!({ "reply_markup": fixtures::inline_keyboard() }),
            ),
        ]
    })
    .await;
}

#[tokio::test]
async fn each_option_of_a_shared_widget_is_sent_alone() {
    let base = json!({ "chat_id": 42, "widget_id": "widget-1" });
    each_option_is_sent_alone("sendSharedWidget", base, |client| {
        let send = || client.send_shared_widget(42_i64, "widget-1");
        let bold = vec![MessageEntity::new(MessageEntityKind::Bold, 0, 1)];
        vec![
            (send(), json!({})),
            (
                send().message_thread_id(9),
                json!({ "message_thread_id": 9 }),
            ),
            (send().chat_data("d"), json!({ "chat_data": "d" })),
            (send().caption("c"), json!({ "caption": "c" })),
            (
                send().parse_mode(ParseMode::HTML),
                json!({ "parse_mode": "HTML" }),
            ),
            (
                send().caption_entities(bold),
                json!({ "caption_entities": [{ "type": "bold", "offset": 0, "length": 1 }] }),
            ),
            (
                send().show_caption_above_media(true),
                json!({ "show_caption_above_media": true }),
            ),
            (
                send().disable_notification(true),
                json!({ "disable_notification": true }),
            ),
            (
                send().protect_content(true),
                json!({ "protect_content": true }),
            ),
            (
                send().allow_paid_broadcast(true),
                json!({ "allow_paid_broadcast": true }),
            ),
            (
                send().message_effect_id("e"),
                json!({ "message_effect_id": "e" }),
            ),
            (
                send().reply_parameters(fixtures::reply_to(5)),
                json!({ "reply_parameters": { "message_id": 5 } }),
            ),
            (
                send().reply_markup(fixtures::inline_keyboard()),
                json!({ "reply_markup": fixtures::inline_keyboard() }),
            ),
        ]
    })
    .await;
}

/// The returned message names the shared widget, which is the only way to learn its ID.
#[tokio::test]
async fn a_shared_widget_can_be_sent_again_by_its_id() {
    let (server, client) = mock::spawn().await;
    mock::mount_ok(&server, "sendWidget", sent_widget()).await;
    mock::mount_ok(&server, "sendSharedWidget", sent_widget()).await;

    let first = client
        .send_widget(42_i64, "<b>1</b>")
        .is_shared(true)
        .await
        .expect("the widget is sent");
    let widget = first.widget.expect("the message holds the widget");
    let id = widget.id.expect("the widget is shared");
    client
        .send_shared_widget("@somewhere", &id)
        .await
        .expect("the widget is sent again");

    let again = mock::json_body(&mock::requests(&server).await[1]);
    assert_eq!(
        again,
        json!({ "chat_id": "@somewhere", "widget_id": "widget-1" })
    );
}

// ─── Answering ───────────────────────────────────────────────────────────────

/// An answer without data leaves the field out, and an empty one is still data.
#[tokio::test]
async fn an_answer_names_its_query_and_carries_its_data() {
    let base = json!({ "widget_query_id": "query" });
    each_option_is_sent_alone("answerWidgetQuery", base, |client| {
        let answer = || client.answer_widget_query("query");
        vec![
            (answer(), json!({})),
            (answer().data("43 left"), json!({ "data": "43 left" })),
            (answer().data(""), json!({ "data": "" })),
        ]
    })
    .await;
}

// ─── Editing ─────────────────────────────────────────────────────────────────

/// Data that is not mentioned stays out of the request, and an empty string stays in.
///
/// Telegram keeps the first and removes the second. A builder that dropped empty
/// strings would report success and remove nothing.
#[tokio::test]
async fn an_edit_tells_removed_data_from_kept_data() {
    for (target, in_chat) in [
        (json!({ "chat_id": 42, "message_id": 7 }), true),
        (json!({ "inline_message_id": "inline" }), false),
    ] {
        each_option_is_sent_alone("editMessageWidgetData", target, |client| {
            let edit = || {
                if in_chat {
                    client.edit_message_widget_data(42_i64, 7)
                } else {
                    client.edit_inline_message_widget_data("inline")
                }
            };
            vec![
                (edit(), json!({})),
                (edit().public_data("p"), json!({ "public_data": "p" })),
                (edit().chat_data("d"), json!({ "chat_data": "d" })),
                (edit().public_data(""), json!({ "public_data": "" })),
                (edit().chat_data(""), json!({ "chat_data": "" })),
                (
                    edit().public_data("p").chat_data(""),
                    json!({ "public_data": "p", "chat_data": "" }),
                ),
            ]
        })
        .await;
    }
}

/// Public data is always sent, because Telegram requires it, also when it is empty.
#[tokio::test]
async fn a_shared_widget_edit_always_says_what_the_data_becomes() {
    let base = json!({ "widget_id": "widget-1", "public_data": "" });
    each_option_is_sent_alone("editSharedWidgetData", base, |client| {
        let edit = |data: &str| client.edit_shared_widget_data("widget-1", data);
        vec![
            (edit(""), json!({})),
            (edit("p"), json!({ "public_data": "p" })),
            (edit("").cache_time(10), json!({ "cache_time": 10 })),
        ]
    })
    .await;
}

/// Telegram answers `True` to all of these, also for a message in a chat.
///
/// The other edit methods return the edited message there.
#[tokio::test]
async fn answers_and_edits_return_true() {
    let (server, client) = mock::spawn().await;
    for method in [
        "answerWidgetQuery",
        "editMessageWidgetData",
        "editSharedWidgetData",
    ] {
        mock::mount_ok(&server, method, json!(true)).await;
    }

    let answered = client.answer_widget_query("query").await;
    assert!(answered.expect("the answer is sent"));
    let in_chat = client.edit_message_widget_data(42_i64, 7).await;
    assert!(in_chat.expect("the message is edited"));
    let inline = client.edit_inline_message_widget_data("inline").await;
    assert!(inline.expect("the inline message is edited"));
    let shared = client.edit_shared_widget_data("widget-1", "p").await;
    assert!(shared.expect("the shared widget is edited"));
}
