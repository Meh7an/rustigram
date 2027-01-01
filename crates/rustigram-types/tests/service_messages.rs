//! The service messages added in Bot API 10.3 to 10.5, with real content.
//!
//! The conformance suites build every field from the same placeholder, so two
//! fields read from each other's name would still pass them. Here each message
//! holds values a bot would act on, and is read the way a bot reads it.

mod common;

use common::payload::{payload, round_trip, Fill};
use rustigram_types::message::{Message, MessageEntityKind};
use serde_json::{json, Value};

/// A private message that holds only `field`.
fn service_message(field: &str, value: &Value) -> Value {
    json!({
        "message_id": 7,
        "date": 1_700_000_000,
        "chat": { "id": 42, "type": "private" },
        field: value,
    })
}

/// Decodes a message that holds `value` in `field`, and checks that the same
/// JSON comes back.
fn receive(field: &str, value: &Value) -> Message {
    let sent = service_message(field, value);
    let came_back = round_trip::<Message>(&sent).unwrap_or_else(|why| panic!("{field}: {why}"));
    assert_eq!(
        came_back[field], sent[field],
        "`{field}` changed on the way through"
    );
    serde_json::from_value(sent).expect("the message decoded a moment ago")
}

/// A user who joined from a community, with the community's name.
#[test]
fn a_join_from_a_community_names_the_community() {
    // The only field is required, so there is no smaller form. The identifier
    // does not fit in 32 bits, which the spec warns about.
    let message = receive(
        "community_chat_joined",
        &json!({ "community": { "id": 5_000_000_000_i64, "name": "Rustaceans" } }),
    );

    let joined = message.community_chat_joined.expect("the field is set");
    assert_eq!(joined.community.id, 5_000_000_000);
    assert_eq!(joined.community.name, "Rustaceans");
    assert!(message.community_chat_added.is_none());
}

/// The message has no content, and its presence is the whole signal.
#[test]
fn a_waived_price_is_an_empty_object() {
    let message = receive("paid_messages_waived", &json!({}));
    assert!(message.paid_messages_waived.is_some());
    assert!(message.paid_message_price_changed.is_none());
}

/// An amount stays the string Telegram sent, whatever its sign and size.
#[test]
fn a_ton_transfer_keeps_its_amount_as_text() {
    // More digits than an `i64` or an `f64` can hold.
    let amount = "-123456789012345678901234567890";
    let message = receive(
        "ton_wallet_transfer",
        &json!({
            "transaction_id": "b5ee9c72",
            "peer_address": "EQD0-peer",
            "amount": amount,
            "comment": "for lunch",
        }),
    );
    let sent = message.ton_wallet_transfer.expect("the field is set");
    assert_eq!(sent.transaction_id, "b5ee9c72");
    assert_eq!(sent.peer_address, "EQD0-peer");
    assert_eq!(sent.amount, amount);
    assert_eq!(sent.comment.as_deref(), Some("for lunch"));

    // Not sent yet, and the comment is encrypted or was never there.
    let message = receive(
        "ton_wallet_transfer",
        &json!({ "transaction_id": "", "peer_address": "EQD0-peer", "amount": "2500000000" }),
    );
    let pending = message.ton_wallet_transfer.expect("the field is set");
    assert_eq!(pending.transaction_id, "");
    assert_eq!(pending.amount, "2500000000");
    assert_eq!(pending.comment, None);
}

/// An invited user arrives with the owner who invited them.
#[test]
fn write_access_by_invitation_names_the_inviter() {
    let message = receive(
        "write_access_allowed",
        &json!({ "inviter": { "id": 99, "is_bot": false, "first_name": "Owner" } }),
    );
    let access = message.write_access_allowed.expect("the field is set");
    assert_eq!(access.inviter.map(|owner| owner.id), Some(99));
    assert_eq!(access.from_request, None);

    let message = receive("write_access_allowed", &json!({}));
    let access = message.write_access_allowed.expect("the field is set");
    assert!(access.inviter.is_none());
}

/// The note on a unique gift keeps its formatting and its privacy.
#[test]
fn a_unique_gift_carries_its_note() {
    let gift = payload(&common::load(), "UniqueGift", Fill::Required, 0).expect("a gift");
    let message = receive(
        "unique_gift",
        &json!({
            "gift": gift,
            "origin": "offer",
            "text": "Happy birthday",
            "entities": [{ "type": "bold", "offset": 0, "length": 5 }],
            "is_private": true,
        }),
    );
    let info = message.unique_gift.expect("the field is set");
    assert_eq!(info.origin, "offer");
    assert_eq!(info.text.as_deref(), Some("Happy birthday"));
    assert_eq!(info.is_private, Some(true));
    let entities = info.entities.expect("the note is formatted");
    assert_eq!(entities[0].kind, MessageEntityKind::Bold);

    let message = receive("unique_gift", &json!({ "gift": gift, "origin": "upgrade" }));
    let info = message.unique_gift.expect("the field is set");
    assert!(info.text.is_none() && info.entities.is_none() && info.is_private.is_none());
}
