//! Pressing the stop button on a draft reaches the bot, and the bot can answer.
//!
//! The update has no message and no user, which most of `Context` is built on.
//! It is decoded from the JSON Telegram sends, because a name that does not match
//! the wire would drop the update before any handler could miss it.

mod dispatch_support;

use dispatch_support::{
    assert_no_further_reports, client, next_report, reporting, reports, sent_for, text_update,
};
use rustigram_bot::filter::filters;
use rustigram_bot::{Context, Dispatcher};
use rustigram_types::update::Update;
use rustigram_types::user::ChatId;
use serde_json::{json, Value};

/// The user with ID 42 stopped draft 7, in a topic or outside of any.
fn stop(thread_id: Option<i64>) -> Update {
    let mut stopped = json!({ "chat": { "id": 42, "type": "private" }, "draft_id": 7 });
    if let Some(id) = thread_id {
        stopped["message_thread_id"] = json!(id);
    }
    serde_json::from_value(json!({ "update_id": 1, "stopped_message_generation": stopped }))
        .expect("the update decodes")
}

/// The filter passes this update and no other.
#[tokio::test]
async fn a_stopped_draft_reaches_its_handler() {
    let (tx, mut rx) = reports();
    let dispatcher = Dispatcher::builder(client())
        .on(
            filters::stopped_message_generation(),
            reporting(&tx, "stopped"),
        )
        .fallback(reporting(&tx, "fallback"))
        .build();

    dispatcher.dispatch(stop(None)).await;
    assert_eq!(next_report(&mut rx).await, "stopped");

    dispatcher.dispatch(text_update("hello")).await;
    assert_eq!(next_report(&mut rx).await, "fallback");
    assert_no_further_reports(&mut rx).await;
}

/// The handler learns which draft to stop, and for whom.
#[test]
fn a_stopped_draft_names_the_draft_and_the_chat() {
    let ctx = Context::new(stop(Some(9)), client());
    let stopped = ctx
        .stopped_message_generation()
        .expect("the update is a stopped draft");
    assert_eq!(stopped.draft_id, 7);
    assert_eq!(stopped.message_thread_id, Some(9));
    assert_eq!(ctx.chat_id(), Some(ChatId::Id(42)));
    assert_eq!(ctx.from_id(), None, "the update names no user");

    let other = Context::new(text_update("hello"), client());
    assert!(other.stopped_message_generation().is_none());
}

/// A reply goes to the topic the draft was in, and has no message to quote.
#[tokio::test]
async fn a_reply_to_a_stopped_draft_stays_in_its_topic() {
    let partial = |ctx: &Context| ctx.reply("so far").expect("the update has a chat");

    let in_topic = sent_for(stop(Some(9)), partial).await;
    let outside = sent_for(stop(None), partial).await;

    let send = |body: Value| ("sendMessage".to_owned(), body);
    assert_eq!(
        in_topic,
        send(json!({ "chat_id": 42, "text": "so far", "message_thread_id": 9 }))
    );
    assert_eq!(outside, send(json!({ "chat_id": 42, "text": "so far" })));
}
