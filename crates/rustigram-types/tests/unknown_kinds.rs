//! A kind the crate does not know costs a message nothing but itself.
//!
//! Telegram adds entity kinds, rich blocks and button styles between releases of
//! this crate. Before 0.14.0 one of them anywhere inside a message made the
//! whole message undecodable, so a user could silence a bot by typing a card
//! number.
//!
//! # The two halves
//!
//! An unknown kind has to survive, and a *known* kind that is broken must not
//! hide behind the same door. This crate has had types that could not decode
//! what Telegram sends (`RichBlockMap`, `RichTextReference`), and a fallback that
//! swallowed those would have turned a loud bug into a quiet one. Every enum
//! with a fallback is therefore tested both ways.

mod common;

use common::payload::{decode, decode_by_name, payload, Fill, EXCLUDED};
use common::Spec;
use rustigram_types::background::{BackgroundFill, BackgroundType};
use rustigram_types::message::{Message, MessageEntity, MessageEntityKind, MessageOrigin};
use rustigram_types::payments::PaidMedia;
use rustigram_types::rich_message::{RichBlock, RichText, RichTextNode};
use rustigram_types::share_theme::{ChatShareTheme, EmojiType};
use rustigram_types::widget::WidgetQueryType;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// A kind no Bot API version has, so these tests outlive the next one.
const INVENTED: &str = "kind_no_bot_api_version_has";

/// A private text message with `extra` merged into it.
fn message_with(extra: Value) -> Value {
    let mut message = json!({
        "message_id": 1,
        "date": 1_700_000_000,
        "chat": { "id": 42, "type": "private" },
        "text": "4242 4242 4242 4242 is bold"
    });
    for (field, value) in extra.as_object().expect("extra fields are an object") {
        message[field] = value.clone();
    }
    message
}

fn decode_message(json: &Value) -> Message {
    serde_json::from_value(json.clone())
        .unwrap_or_else(|e| panic!("the message was lost: {e}\n  {json}"))
}

// ─── Entities ────────────────────────────────────────────────────────────────

/// Each 10.4 entity kind has a variant, and the rest of the message is intact.
#[test]
fn a_message_with_a_new_entity_kind_keeps_its_text_and_entities() {
    for (kind, expected) in [
        ("bank_card_number", MessageEntityKind::BankCardNumber),
        ("ton_address", MessageEntityKind::TonAddress),
        (INVENTED, MessageEntityKind::Unknown(INVENTED.to_owned())),
    ] {
        let message = decode_message(&message_with(json!({
            "entities": [
                { "type": kind, "offset": 0, "length": 19 },
                { "type": "bold", "offset": 23, "length": 4 }
            ]
        })));

        assert_eq!(message.text.as_deref(), Some("4242 4242 4242 4242 is bold"));
        let kinds: Vec<MessageEntityKind> = message
            .entities
            .expect("the entities survive")
            .into_iter()
            .map(|entity| entity.kind)
            .collect();
        assert_eq!(kinds, vec![expected, MessageEntityKind::Bold], "for {kind}");
    }
}

/// An unknown entity can be copied into a message the bot sends.
#[test]
fn an_invented_entity_kind_is_sent_back_under_its_own_name() {
    let sent = json!({ "type": INVENTED, "offset": 0, "length": 19 });
    let entity: MessageEntity = serde_json::from_value(sent.clone()).expect("the entity decodes");
    assert_eq!(serde_json::to_value(&entity).unwrap(), sent);
}

// ─── Rich messages ───────────────────────────────────────────────────────────

/// An unknown block and an unknown text node leave their neighbours readable.
#[test]
fn an_invented_rich_block_does_not_cost_the_message() {
    let rich = json!({
        "blocks": [
            { "type": "paragraph", "text": ["before ", { "type": INVENTED, "text": "inside" }] },
            { "type": INVENTED, "blocks": [{ "type": "paragraph", "text": "nested" }], "depth": 3 },
            { "type": "paragraph", "text": "after" }
        ]
    });
    let message = decode_message(&message_with(json!({ "rich_message": rich.clone() })));
    let decoded = message.rich_message.expect("the rich message survives");

    let [RichBlock::Paragraph(first), RichBlock::Unknown(block), RichBlock::Paragraph(last)] =
        decoded.blocks.as_slice()
    else {
        panic!("unexpected blocks: {:?}", decoded.blocks)
    };
    assert_eq!(block.kind(), INVENTED);
    assert!(matches!(&last.text, RichText::Plain(text) if text == "after"));

    let RichText::Array(parts) = &first.text else {
        panic!("unexpected text: {:?}", first.text)
    };
    let RichText::Node(node) = &parts[1] else {
        panic!("unexpected text part: {:?}", parts[1])
    };
    assert!(matches!(&**node, RichTextNode::Unknown(node) if node.kind() == INVENTED));

    assert_eq!(serde_json::to_value(&decoded).unwrap(), rich);
}

/// An unknown object is sent back exactly as it arrived.
///
/// Compared as text. Writing the variant's own tag next to the original one
/// produces an object with two `type` keys, and parsing that keeps the last, so
/// a comparison of parsed values cannot see it.
#[test]
fn an_unknown_object_is_sent_back_unchanged() {
    fn resend<T: serde::de::DeserializeOwned + serde::Serialize>(json: &Value) -> String {
        let value: T = serde_json::from_value(json.clone())
            .unwrap_or_else(|e| panic!("the object was lost: {e}\n  {json}"));
        serde_json::to_string(&value).expect("the object re-encodes")
    }

    let sent = json!({ "type": INVENTED, "text": "inside", "parts": [{ "depth": 3 }] });
    for (name, resent) in [
        ("RichBlock", resend::<RichBlock>(&sent)),
        ("RichTextNode", resend::<RichTextNode>(&sent)),
        ("MessageOrigin", resend::<MessageOrigin>(&sent)),
        ("PaidMedia", resend::<PaidMedia>(&sent)),
        ("BackgroundType", resend::<BackgroundType>(&sent)),
        ("BackgroundFill", resend::<BackgroundFill>(&sent)),
        ("ChatShareTheme", resend::<ChatShareTheme>(&sent)),
        ("EmojiType", resend::<EmojiType>(&sent)),
        ("WidgetQueryType", resend::<WidgetQueryType>(&sent)),
    ] {
        assert_eq!(resent, sent.to_string(), "{name} changed the object");
    }
}

// ─── Everything else inside a message ────────────────────────────────────────

/// Every type the spec lets appear inside `root`, `root` included.
fn reachable_from(spec: &Spec, root: &str) -> BTreeSet<String> {
    let mut reached = BTreeSet::new();
    let mut queue = vec![root.to_owned()];
    while let Some(name) = queue.pop() {
        if !reached.insert(name.clone()) {
            continue;
        }
        let members = spec.unions.get(&name).into_iter().flatten().cloned();
        let field_types = spec
            .types
            .get(&name)
            .into_iter()
            .flat_map(|fields| fields.values())
            .flat_map(|field| field.kind().split(' '))
            .filter(|word| spec.types.contains_key(*word) || spec.unions.contains_key(*word))
            .map(str::to_owned);
        queue.extend(members.chain(field_types));
    }
    reached
}

/// Each place inside a message where Telegram could send a new kind, as the type
/// that holds it, the field, and an object that has the invented kind there.
fn places_for_a_new_kind(spec: &Spec) -> Vec<(String, String, Value)> {
    let mut places = Vec::new();
    for name in reachable_from(spec, "Message") {
        if let Some(tag) = spec
            .unions
            .get(&name)
            .and_then(|members| spec.discriminant_fields.get(members.first()?))
        {
            places.push((name.clone(), tag.clone(), json!({ tag.as_str(): INVENTED })));
        }
        if EXCLUDED.iter().any(|(excluded, _)| *excluded == name) {
            continue;
        }
        for (field, spec_field) in spec.types.get(&name).into_iter().flatten() {
            let is_open = spec_field.kind() == "String"
                && spec.enum_values.contains_key(&format!("{name}.{field}"))
                && spec.discriminant_fields.get(&name) != Some(field);
            if is_open {
                let mut object = payload(spec, &name, Fill::Required, 0)
                    .unwrap_or_else(|why| panic!("could not build a `{name}`: {why}"));
                object[field] = json!(INVENTED);
                places.push((name.clone(), field.clone(), object));
            }
        }
    }
    places
}

/// No enum inside a message can cost the message.
///
/// The list of places comes from the spec rather than from this file, so a type
/// added to `Message` later is held to the same rule without anyone remembering
/// to extend a table.
#[test]
fn no_new_kind_inside_a_message_can_cost_the_message() {
    let places = places_for_a_new_kind(&common::load());
    let mut failures = Vec::new();
    let mut kept_as_unknown = 0;

    for (name, field, object) in &places {
        match decode_by_name(name, object) {
            Err(why) => failures.push(format!("  {name}.{field}: {why}")),
            Ok(decoded) if decoded.encoded[field] != INVENTED => failures.push(format!(
                "  {name}.{field}: came back as {}",
                decoded.encoded
            )),
            Ok(decoded) => kept_as_unknown += usize::from(decoded.used_fallback),
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {} places inside a message lose the message when Telegram adds a kind:\n{}",
        failures.len(),
        places.len(),
        failures.join("\n")
    );
    // The rest are plain strings in the crate. This is the floor that shows the
    // walk reached the enums at all.
    assert!(
        kept_as_unknown >= 12,
        "only {kept_as_unknown} of {} places used a fallback",
        places.len()
    );
}

/// The same, for one real message with an unknown kind in many places at once.
#[test]
fn a_message_full_of_invented_kinds_still_arrives() {
    let extra = json!({
        "chat": { "id": 42, "type": INVENTED },
        "forward_origin": { "type": INVENTED, "date": 1 },
        "paid_media": { "star_count": 5, "paid_media": [{ "type": INVENTED, "hue": "blue" }] },
        "chat_background_set": { "type": { "type": INVENTED, "speed": 2 } },
        "reply_markup": { "inline_keyboard": [[
            { "text": "Go", "callback_data": "go", "style": INVENTED }
        ]] },
        "sticker": {
            "file_id": "f", "file_unique_id": "u", "type": INVENTED,
            "width": 512, "height": 512, "is_animated": false, "is_video": false,
            "mask_position": { "point": INVENTED, "x_shift": 0.5, "y_shift": 0.5, "scale": 1.5 }
        }
    });
    let message = decode_message(&message_with(extra.clone()));
    assert_eq!(message.text.as_deref(), Some("4242 4242 4242 4242 is bold"));

    let encoded = serde_json::to_value(&message).expect("the message re-encodes");
    for (field, sent) in extra.as_object().unwrap() {
        assert_eq!(
            &encoded[field], sent,
            "`{field}` changed on the way through"
        );
    }
}

// ─── Known but broken ────────────────────────────────────────────────────────

/// A known kind with a broken payload is an error, and the error says why.
#[test]
fn a_known_kind_that_cannot_be_decoded_is_not_unknown() {
    fn error<T: serde::de::DeserializeOwned + serde::Serialize + std::fmt::Debug>(
        json: Value,
    ) -> String {
        match decode::<T>(&json) {
            Err(why) => why,
            Ok(decoded) => panic!("{json} decoded, as {}", decoded.encoded),
        }
    }

    let wrong_type = "invalid type: string \"high\"";
    for (why, expected) in [
        (
            error::<RichBlock>(json!({
                "type": "map", "location": { "latitude": 41.0, "longitude": 29.0 },
                "zoom": "high", "width": 640, "height": 480
            })),
            wrong_type,
        ),
        (
            error::<RichTextNode>(json!({ "type": "date_time", "text": "now",
                "unix_time": "high", "date_time_format": "r" })),
            wrong_type,
        ),
        (
            error::<BackgroundFill>(json!({ "type": "solid", "color": "high" })),
            wrong_type,
        ),
        (
            error::<PaidMedia>(json!({ "type": "preview", "width": "high" })),
            wrong_type,
        ),
        (
            error::<BackgroundType>(json!({ "type": "chat_theme" })),
            "missing field `theme_name`",
        ),
        (
            error::<MessageOrigin>(json!({ "type": "hidden_user", "date": 1 })),
            "missing field `sender_user_name`",
        ),
        (
            error::<ChatShareTheme>(json!({
                "type": "emoji", "emojis": [], "background_backdrop_id": "high"
            })),
            wrong_type,
        ),
        (
            error::<EmojiType>(json!({ "type": "custom_emoji" })),
            "missing field `custom_emoji_id`",
        ),
        (
            error::<WidgetQueryType>(json!({ "type": "sent_transaction", "msg_hash": "h" })),
            "missing field `wallet`",
        ),
    ] {
        assert!(why.contains(expected), "expected `{expected}` in: {why}");
    }
}

/// An object with no usable `type` is broken, not unknown.
#[test]
fn an_object_without_a_kind_is_an_error() {
    for json in [
        json!({ "text": "hi" }),
        json!({ "type": 5, "text": "hi" }),
        json!("hi"),
    ] {
        assert!(
            decode::<RichBlock>(&json).is_err(),
            "{json} decoded as a block"
        );
    }
    let not_a_name = json!({ "type": 5, "offset": 0, "length": 1 });
    assert!(decode::<MessageEntity>(&not_a_name).is_err());
}
