//! The TON wallet card and the share theme in a `getChat` reply.
//!
//! Both hold types of several levels. The conformance suites build each of them
//! alone, and take the first kind of a union wherever one is nested.

mod common;

use common::payload::{payload, round_trip, Fill};
use rustigram_types::chat::ChatFullInfo;
use rustigram_types::share_theme::{ChatShareTheme, EmojiType};
use serde_json::{json, Value};

/// A kind no Bot API version has, so these tests outlive the next one.
const INVENTED: &str = "kind_no_bot_api_version_has";

fn unique_gift() -> Value {
    payload(&common::load(), "UniqueGift", Fill::Required, 0).expect("a gift can be built")
}

/// A private chat with `theme`, and a wallet card with two stickers.
///
/// The first NFT has every field and the second only the required ones.
fn chat_with(theme: &Value) -> Value {
    let position = json!({
        "x_percentage": 25.5,
        "y_percentage": 40.0,
        "width_percentage": 20.0,
        "height_percentage": 12.5,
        "rotation_angle": 270.0,
        "corner_radius_percentage": 2.0,
    });
    json!({
        "id": 42,
        "type": "private",
        "accent_color_id": 3,
        "max_reaction_count": 11,
        "accepted_gift_types": {
            "unlimited_gifts": true,
            "limited_gifts": true,
            "unique_gifts": true,
            "premium_subscription": false,
            "gifts_from_channels": false,
        },
        "ton_wallet_card": {
            "address": "EQD0-wallet",
            "amount": "98765432109876543210987654321",
            "stickers": [
                {
                    "position": position,
                    "nft": {
                        "address": "EQD0-first",
                        "collection_address": "EQD0-collection",
                        "index": "73786976294838206464",
                        "name": "Plush Pepe #1",
                        "description": "A frog",
                        "attributes": [{ "trait_type": "Backdrop", "value": "Onyx" }],
                        "gift": unique_gift(),
                    },
                },
                {
                    "position": position,
                    "nft": {
                        "address": "EQD0-second",
                        "index": "0",
                        "name": "Untitled",
                        "description": "",
                    },
                },
            ],
            "background_nft_address": "EQD0-first",
        },
        "share_theme": theme,
    })
}

/// Decodes the chat, and checks that the same JSON comes back.
fn receive(theme: &Value) -> ChatFullInfo {
    let sent = chat_with(theme);
    assert_eq!(round_trip::<ChatFullInfo>(&sent), Ok(sent.clone()));
    serde_json::from_value(sent).expect("the chat decoded a moment ago")
}

/// A wallet card is readable down to the NFT of each sticker.
#[test]
fn a_wallet_card_keeps_its_stickers_and_amounts() {
    let chat = receive(&json!({ "type": "emoji", "emojis": [] }));
    let card = chat.ton_wallet_card.expect("the card is set");

    assert_eq!(card.address, "EQD0-wallet");
    assert_eq!(card.amount, "98765432109876543210987654321");
    assert_eq!(card.background_nft_address.as_deref(), Some("EQD0-first"));

    let [first, second] = card.stickers.as_slice() else {
        panic!("unexpected stickers: {:?}", card.stickers)
    };
    assert_eq!(first.position.rotation_angle, 270.0);
    // More than a `u64` can hold.
    assert_eq!(first.nft.index, "73786976294838206464");
    assert_eq!(first.nft.name, "Plush Pepe #1");
    assert_eq!(first.nft.description, "A frog");
    let attributes = first.nft.attributes.as_deref().expect("it has attributes");
    assert_eq!(attributes[0].trait_type, "Backdrop");
    assert_eq!(attributes[0].value, "Onyx");
    assert!(first.nft.gift.is_some());

    assert_eq!(second.nft.address, "EQD0-second");
    assert!(second.nft.collection_address.is_none());
    assert!(second.nft.attributes.is_none());
    assert!(second.nft.gift.is_none());
}

/// Each kind of share theme arrives as its own variant.
#[test]
fn both_kinds_of_share_theme_are_readable() {
    let chat = receive(&json!({
        "type": "emoji",
        "emojis": [
            { "type": "emoji", "emoji": "♥" },
            { "type": "custom_emoji", "custom_emoji_id": "5368324170671202286" },
        ],
        "background_backdrop_id": 9,
    }));
    let Some(ChatShareTheme::Emoji(theme)) = chat.share_theme else {
        panic!("unexpected theme: {:?}", chat.share_theme)
    };
    assert_eq!(theme.background_backdrop_id, Some(9));
    let [EmojiType::Emoji(regular), EmojiType::CustomEmoji(custom)] = theme.emojis.as_slice()
    else {
        panic!("unexpected emoji: {:?}", theme.emojis)
    };
    assert_eq!(regular.emoji, "♥");
    assert_eq!(custom.custom_emoji_id, "5368324170671202286");

    let gift = unique_gift();
    let chat = receive(&json!({ "type": "unique_gift", "gift": gift }));
    let Some(ChatShareTheme::UniqueGift(theme)) = chat.share_theme else {
        panic!("unexpected theme: {:?}", chat.share_theme)
    };
    assert_eq!(theme.gift.name, gift["name"]);
}

/// A theme of a new kind costs the chat nothing but itself.
///
/// Compared as text, here and below. A second `type` key next to the original
/// one is invisible in a parsed value.
#[test]
fn an_invented_share_theme_does_not_cost_the_chat() {
    let theme = json!({ "type": INVENTED, "speed": 2 });
    let chat: ChatFullInfo = serde_json::from_value(chat_with(&theme)).expect("the chat survives");

    assert!(chat.ton_wallet_card.is_some());
    let kept = chat.share_theme.expect("the theme is kept");
    assert!(matches!(&kept, ChatShareTheme::Unknown(unknown) if unknown.kind() == INVENTED));
    assert_eq!(serde_json::to_string(&kept).unwrap(), theme.to_string());
}

/// An emoji of a new kind costs its theme nothing but itself.
#[test]
fn an_invented_emoji_does_not_cost_the_theme() {
    let invented = json!({ "frames": [1, 2], "type": INVENTED });
    let chat: ChatFullInfo = serde_json::from_value(chat_with(&json!({
        "type": "emoji",
        "emojis": [invented, { "type": "emoji", "emoji": "♥" }],
    })))
    .expect("the chat survives");

    let Some(ChatShareTheme::Emoji(theme)) = chat.share_theme else {
        panic!("unexpected theme: {:?}", chat.share_theme)
    };
    let [kept, EmojiType::Emoji(known)] = theme.emojis.as_slice() else {
        panic!("unexpected emoji: {:?}", theme.emojis)
    };
    assert!(matches!(kept, EmojiType::Unknown(unknown) if unknown.kind() == INVENTED));
    assert_eq!(serde_json::to_string(kept).unwrap(), invented.to_string());
    assert_eq!(known.emoji, "♥");
}
