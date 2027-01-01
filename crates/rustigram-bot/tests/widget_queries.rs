//! A query from a widget reaches the handler written for it, and no other.
//!
//! Every query has `data`, also one that carries a signature or a transaction. A
//! filter that looked at `data` alone would hand those to the handler of a plain
//! button, which has no reason to check a wallet.
//!
//! The updates are decoded from the JSON Telegram sends, because a name that does
//! not match the wire would drop the update before any handler could miss it.

mod dispatch_support;

use dispatch_support::{client, next_report, reporting, reports, sent_for, text_update};
use rustigram_api::Error;
use rustigram_bot::error::BotError;
use rustigram_bot::filter::{filters, Filter};
use rustigram_bot::{Context, Dispatcher};
use rustigram_types::update::Update;
use rustigram_types::user::ChatId;
use rustigram_types::widget::WidgetQueryType;
use serde_json::{json, Value};

const DATA: &str = "buy:42";

const QUERY_ID: &str = "query";

/// A type no Bot API version has, so these tests outlive the next one.
const INVENTED: &str = "kind_no_bot_api_version_has";

// ─── Queries ─────────────────────────────────────────────────────────────────

fn plain() -> Value {
    json!({ "type": "data" })
}

fn signature() -> Value {
    json!({ "type": "sign_data", "wallet": wallet(), "sign_data": "{\"text\":\"ok\"}" })
}

fn transaction() -> Value {
    json!({ "type": "sent_transaction", "wallet": wallet(), "msg_hash": "b5ee9c72" })
}

fn invented() -> Value {
    json!({ "type": INVENTED, "depth": 3 })
}

fn wallet() -> Value {
    json!({
        "address": "EQD0-wallet",
        "amount": "98765432109876543210987654321",
        "public_key": "c0ffee",
        "state_init": "te6cckEBAQEA",
    })
}

fn update(name: &str, kind: &Value, rest: Value) -> Update {
    let mut query = json!({
        "id": QUERY_ID,
        "from": { "id": 7, "is_bot": false, "first_name": "Test" },
        "type": kind,
        "data": DATA,
    });
    for (field, value) in rest.as_object().expect("the rest is an object") {
        query[field] = value.clone();
    }
    serde_json::from_value(json!({ "update_id": 1, name: query }))
        .unwrap_or_else(|e| panic!("the update was lost: {e}\n  {kind}"))
}

/// From a widget in message 5 of chat 42.
fn from_message(kind: &Value) -> Update {
    let chat = json!({ "id": 42, "type": "private" });
    let rest = json!({ "chat": chat, "message_id": 5, "chat_instance": "c" });
    update("widget_query", kind, rest)
}

/// From a widget in an inline message, for which Telegram names no chat.
fn from_inline_message(kind: &Value) -> Update {
    let rest = json!({ "inline_message_id": "i", "chat_instance": "c", "chat_type": "sender" });
    update("widget_query", kind, rest)
}

/// From a shared widget in a forwarded message, which never has a chat.
fn from_forwarded_message(kind: &Value) -> Update {
    update("shared_widget_query", kind, json!({ "widget_id": "w" }))
}

fn context(update: Update) -> Context {
    Context::new(update, client())
}

// ─── Routing ─────────────────────────────────────────────────────────────────

async fn route_of(update: Update) -> &'static str {
    let (tx, mut rx) = reports();
    Dispatcher::builder(client())
        .on(filters::widget_query(), reporting(&tx, "widget"))
        .on(filters::shared_widget_query(), reporting(&tx, "shared"))
        .fallback(reporting(&tx, "fallback"))
        .build()
        .dispatch(update)
        .await;
    next_report(&mut rx).await
}

/// A query of any type reaches its handler, also of a type added later.
#[tokio::test]
async fn every_query_type_reaches_its_handler() {
    for kind in [plain(), signature(), transaction(), invented()] {
        assert_eq!(route_of(from_message(&kind)).await, "widget", "{kind}");
        assert_eq!(
            route_of(from_inline_message(&kind)).await,
            "widget",
            "{kind}"
        );
        assert_eq!(
            route_of(from_forwarded_message(&kind)).await,
            "shared",
            "{kind}"
        );
    }
    assert_eq!(route_of(text_update(DATA)).await, "fallback");
}

/// The data filters pass data from every widget, and nothing else with that data.
#[test]
fn a_signature_or_transaction_never_passes_for_data() {
    for from in [from_message, from_inline_message, from_forwarded_message] {
        let ctx = context(from(&plain()));
        assert_eq!(ctx.widget_data(), Some(DATA));
        assert!(filters::widget_data(DATA).check(&ctx));
        assert!(filters::widget_data_prefix("buy:").check(&ctx));
        assert!(!filters::widget_data("buy:").check(&ctx));
        assert!(!filters::widget_data_prefix("sell:").check(&ctx));
        assert!(!filters::callback_data(DATA).check(&ctx));

        for kind in [signature(), transaction(), invented()] {
            let ctx = context(from(&kind));
            assert_eq!(ctx.widget_data(), None, "{kind}");
            assert!(!filters::widget_data(DATA).check(&ctx), "{kind}");
            assert!(!filters::widget_data_prefix("buy:").check(&ctx), "{kind}");
        }
    }
}

// ─── Reading ─────────────────────────────────────────────────────────────────

/// A handler can read what each type carries, and the data next to it.
#[test]
fn every_query_type_is_readable() {
    let read = |kind: Value| {
        let ctx = context(from_message(&kind));
        let query = ctx.widget_query().expect("it is a widget query").clone();
        assert_eq!(query.data, DATA);
        query.kind
    };

    let card = json!({ "address": "EQD0-card", "amount": "5", "stickers": [] });
    let WidgetQueryType::Data(data) = read(json!({ "type": "data", "wallet_card": card })) else {
        panic!("it is data")
    };
    let card = data.wallet_card.expect("the card was sent along");
    assert_eq!(card.address, "EQD0-card");

    let WidgetQueryType::SignData(signed) = read(signature()) else {
        panic!("it is a signature")
    };
    assert_eq!(signed.sign_data, "{\"text\":\"ok\"}");
    assert_eq!(signed.wallet.address, "EQD0-wallet");
    assert_eq!(signed.wallet.amount, "98765432109876543210987654321");
    assert_eq!(signed.wallet.public_key.as_deref(), Some("c0ffee"));
    assert_eq!(signed.wallet.state_init.as_deref(), Some("te6cckEBAQEA"));

    let WidgetQueryType::SentTransaction(sent) = read(transaction()) else {
        panic!("it is a transaction")
    };
    assert_eq!(sent.msg_hash, "b5ee9c72");
    assert_eq!(sent.wallet.address, "EQD0-wallet");

    let WidgetQueryType::Unknown(unknown) = read(invented()) else {
        panic!("it is unknown")
    };
    assert_eq!(unknown.kind(), INVENTED);
}

// ─── Chat and reply ──────────────────────────────────────────────────────────

/// Without a chat, `Context` says so and still names the user.
#[test]
fn a_query_without_a_chat_leaves_nowhere_to_reply() {
    let inline = context(from_inline_message(&plain()));
    assert!(inline.widget_query().is_some());
    assert!(inline.shared_widget_query().is_none());

    let shared = context(from_forwarded_message(&plain()));
    assert!(shared.widget_query().is_none());
    assert!(shared.shared_widget_query().is_some());

    for ctx in [inline, shared] {
        assert_eq!(ctx.chat_id(), None);
        assert!(ctx.reply("Done").is_none());
        assert_eq!(ctx.from_id(), Some(7));
    }
}

/// With a chat, a reply goes to the message that holds the widget.
#[tokio::test]
async fn a_reply_quotes_the_message_with_the_widget() {
    let ctx = context(from_message(&plain()));
    assert_eq!(ctx.chat_id(), Some(ChatId::Id(42)));
    assert_eq!(ctx.from_id(), Some(7));

    let sent = sent_for(from_message(&plain()), |ctx| {
        ctx.reply("Done").expect("the update has a chat")
    })
    .await;
    let body = json!({
        "chat_id": 42,
        "text": "Done",
        "reply_parameters": { "message_id": 5 },
    });
    assert_eq!(sent, ("sendMessage".to_owned(), body));
}

// ─── Answering ───────────────────────────────────────────────────────────────

/// One helper answers every kind of query, wherever the widget is.
///
/// The widget waits for the answer by the ID of the query. A query has other IDs next
/// to it, and with one of those the answer would never arrive.
#[tokio::test]
async fn an_answer_goes_to_the_query_that_was_sent() {
    for from in [from_message, from_inline_message, from_forwarded_message] {
        for kind in [plain(), signature(), transaction(), invented()] {
            let sent = sent_for(from(&kind), |ctx| {
                ctx.answer_widget_query().expect("it is a widget query")
            })
            .await;
            let body = json!({ "widget_query_id": QUERY_ID });
            assert_eq!(sent, ("answerWidgetQuery".to_owned(), body), "{kind}");
        }
    }

    let (_, body) = sent_for(from_message(&plain()), |ctx| {
        ctx.answer_widget_query()
            .expect("it is a widget query")
            .data("43 left")
    })
    .await;
    assert_eq!(
        body,
        json!({ "widget_query_id": QUERY_ID, "data": "43 left" })
    );
}

/// Outside a widget query there is nothing to answer, and the error says why.
#[test]
fn an_answer_outside_a_widget_query_is_an_error() {
    let error = context(text_update(DATA))
        .answer_widget_query()
        .err()
        .expect("a text message is not a widget query");
    assert!(
        matches!(error, BotError::Api(Error::MissingParam(_))),
        "got {error:?}"
    );
    assert!(
        error.to_string().contains("not a query from a widget"),
        "{error}"
    );
}
