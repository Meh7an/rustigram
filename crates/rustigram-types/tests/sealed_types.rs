//! Sealed types can still be built, and the types Telegram is extending are sealed.
//!
//! A `#[non_exhaustive]` struct cannot be written as a literal outside its own
//! crate, not even with `..Default::default()`. In exchange, a new Bot API field
//! stops being a breaking change. Both halves need checking: a sealed field with
//! no setter is one that nobody can set, and a type left open breaks its users
//! the next time it grows.
//!
//! Integration tests are compiled as a separate crate, so the values below are
//! built with exactly what a user has.

mod common;

use common::rust_source::parse_items;
use common::snapshot::{self, split};
use rustigram_types::*;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn encoded(value: impl Serialize) -> Value {
    serde_json::to_value(value).expect("the value encodes")
}

fn login() -> LoginUrl {
    LoginUrl {
        url: "https://example.com".to_owned(),
        forward_text: None,
        bot_username: None,
        request_write_access: None,
    }
}

fn chosen_chat() -> SwitchInlineQueryChosenChat {
    SwitchInlineQueryChosenChat {
        allow_user_chats: Some(true),
        ..Default::default()
    }
}

/// One button per constructor, under the name of the action it sets.
fn every_button() -> Vec<(&'static str, InlineKeyboardButton)> {
    vec![
        ("callback_data", InlineKeyboardButton::callback("b", "data")),
        ("url", InlineKeyboardButton::url("b", "https://example.com")),
        (
            "web_app",
            InlineKeyboardButton::web_app("b", "https://example.com"),
        ),
        ("login_url", InlineKeyboardButton::login_url("b", login())),
        (
            "switch_inline_query",
            InlineKeyboardButton::switch_inline_query("b", "q"),
        ),
        (
            "switch_inline_query_current_chat",
            InlineKeyboardButton::switch_inline_query_current_chat("b", "q"),
        ),
        (
            "switch_inline_query_chosen_chat",
            InlineKeyboardButton::switch_inline_query_chosen_chat("b", chosen_chat()),
        ),
        ("copy_text", InlineKeyboardButton::copy_text("b", "copied")),
        ("callback_game", InlineKeyboardButton::callback_game("b")),
        ("pay", InlineKeyboardButton::pay("b")),
        ("disabled", InlineKeyboardButton::disabled("b")),
    ]
}

/// [`every_button`], for the buttons of a rich message.
fn every_rich_button() -> Vec<(&'static str, RichMessageButton)> {
    vec![
        ("callback_data", RichMessageButton::callback("b", "data")),
        ("url", RichMessageButton::url("b", "https://example.com")),
        (
            "web_app",
            RichMessageButton::web_app("b", "https://example.com"),
        ),
        ("login_url", RichMessageButton::login_url("b", login())),
        (
            "switch_inline_query",
            RichMessageButton::switch_inline_query("b", "q"),
        ),
        (
            "switch_inline_query_current_chat",
            RichMessageButton::switch_inline_query_current_chat("b", "q"),
        ),
        (
            "switch_inline_query_chosen_chat",
            RichMessageButton::switch_inline_query_chosen_chat("b", chosen_chat()),
        ),
        ("copy_text", RichMessageButton::copy_text("b", "copied")),
        ("disabled", RichMessageButton::disabled("b")),
    ]
}

/// Every field, each with a value of its own, so that two swapped setters show up.
fn widget_content() -> InputWidgetMessageContent {
    InputWidgetMessageContent::new("<b>1</b>")
        .width(300)
        .height(200)
        .public_data("for everyone")
        .chat_data("for this chat")
        .caption("A widget")
        .parse_mode(ParseMode::HTML)
        .caption_entities(vec![MessageEntity::new(MessageEntityKind::Bold, 0, 1)])
        .show_caption_above_media(true)
        .allow_queries(true)
        .is_shared(true)
}

/// [`widget_content`], for a widget that already exists.
fn shared_widget_content() -> InputSharedWidgetMessageContent {
    InputSharedWidgetMessageContent::new("widget-1")
        .chat_data("for this chat")
        .caption("A widget")
        .parse_mode(ParseMode::HTML)
        .caption_entities(vec![MessageEntity::new(MessageEntityKind::Bold, 0, 1)])
        .show_caption_above_media(true)
}

/// Every sealed type that users build, with all of its fields set.
///
/// A type has several values where one cannot hold every field: a button has
/// one action, and a reply names one message.
fn built_in_full() -> Vec<(&'static str, Vec<Value>)> {
    let text = || RichText::Plain("t".to_owned());
    let bold = || MessageEntity::new(MessageEntityKind::Bold, 1, 2);
    let caption = RichBlockCaption {
        text: text(),
        credit: None,
    };
    let cell = json!({ "align": "left", "valign": "top" });
    let cell = serde_json::from_value(cell).expect("a table cell decodes");
    let document = json!({ "media": "test-file-id" });
    let document = serde_json::from_value(document).expect("a document decodes");

    vec![
        (
            "ChatAdministratorRights",
            vec![encoded(
                ChatAdministratorRights::new()
                    .is_anonymous(true)
                    .can_manage_chat(true)
                    .can_delete_messages(true)
                    .can_manage_video_chats(true)
                    .can_restrict_members(true)
                    .can_promote_members(true)
                    .can_change_info(true)
                    .can_invite_users(true)
                    .can_post_stories(true)
                    .can_edit_stories(true)
                    .can_delete_stories(true)
                    .can_post_messages(true)
                    .can_edit_messages(true)
                    .can_pin_messages(true)
                    .can_manage_topics(true)
                    .can_manage_direct_messages(true)
                    .can_manage_tags(true)
                    .can_send_welcome_messages(true),
            )],
        ),
        (
            "EphemeralMessageParameters",
            vec![encoded(
                EphemeralMessageParameters::new(1)
                    .callback_query_id("1")
                    .replace_callback_query_message(true),
            )],
        ),
        (
            "InlineKeyboardButton",
            every_button()
                .into_iter()
                .map(|(_, button)| {
                    encoded(button.style(ButtonStyle::Primary).icon_custom_emoji_id("1"))
                })
                .collect(),
        ),
        (
            "InlineKeyboardMarkup",
            vec![encoded(
                InlineKeyboardMarkup::new()
                    .row(vec![InlineKeyboardButton::pay("b")])
                    .force_reply(true),
            )],
        ),
        (
            "InlineQueryResultArticle",
            vec![encoded(
                InlineQueryResultArticle::new("1", "t", InputTextMessageContent::new("x"))
                    .reply_markup(InlineKeyboardMarkup::new())
                    .url("https://example.com")
                    .description("d")
                    .thumbnail_url("https://example.com/t.jpg")
                    .thumbnail_size(1, 2),
            )],
        ),
        (
            "InputRichBlockButtons",
            vec![encoded(
                InputRichBlockButtons::new(vec![RichMessageButton::disabled("b")]).align("left"),
            )],
        ),
        (
            "InputRichBlockDocument",
            vec![encoded(
                InputRichBlockDocument::new(document).caption(caption.clone()),
            )],
        ),
        (
            "InputRichBlockExpandableBlockQuotation",
            vec![encoded(
                InputRichBlockExpandableBlockQuotation::new(Vec::new()).credit("c"),
            )],
        ),
        (
            "InputRichBlockMap",
            vec![encoded(
                InputRichBlockMap::new(Location::new(41.0, 29.0))
                    .zoom(15)
                    .size(600, 400)
                    .caption(caption),
            )],
        ),
        (
            "InputRichBlockTable",
            vec![encoded(
                InputRichBlockTable::new(vec![vec![cell]])
                    .is_bordered(true)
                    .is_striped(true)
                    .is_compact(true)
                    .caption("c"),
            )],
        ),
        (
            "InputSharedWidgetMessageContent",
            vec![encoded(shared_widget_content())],
        ),
        ("InputWidgetMessageContent", vec![encoded(widget_content())]),
        (
            "Location",
            vec![encoded(
                Location::new(41.0, 29.0)
                    .horizontal_accuracy(1.0)
                    .live_period(60)
                    .heading(90)
                    .proximity_alert_radius(100),
            )],
        ),
        (
            "MessageEntity",
            vec![encoded(
                bold()
                    .url("https://example.com")
                    .user(User::default())
                    .language("rust")
                    .custom_emoji_id("1")
                    .unix_time(1)
                    .date_time_format("r"),
            )],
        ),
        (
            "ReplyKeyboardMarkup",
            vec![encoded(
                ReplyKeyboardMarkup::new()
                    .row(vec![KeyboardButton::text("b")])
                    .is_persistent(true)
                    .resize_keyboard(true)
                    .one_time_keyboard(true)
                    .input_field_placeholder("p")
                    .selective(true)
                    .force_reply(true),
            )],
        ),
        (
            "ReplyParameters",
            vec![
                encoded(ReplyParameters::ephemeral(1)),
                encoded(
                    ReplyParameters::new(1)
                        .chat_id(1)
                        .allow_sending_without_reply(true)
                        .quote("q")
                        .quote_parse_mode(ParseMode::HTML)
                        .quote_entities(vec![bold()])
                        .quote_rich_texts(vec![text()])
                        .quote_position(1)
                        .poll_option_id("1")
                        .checklist_task_id(1),
                ),
            ],
        ),
        (
            "RichMessageButton",
            every_rich_button()
                .into_iter()
                .map(|(_, button)| encoded(button.style(RichMessageButtonStyle::Primary)))
                .collect(),
        ),
        (
            "RichTextButton",
            vec![encoded(RichTextButton::new(RichMessageButton::disabled(
                "b",
            )))],
        ),
        (
            "RichTextTonAddress",
            vec![encoded(RichTextTonAddress::new("t", "a"))],
        ),
    ]
}

/// Every field the spec gives a sealed type can be set from outside the crate.
///
/// A right that stays `false` counts as unset: those fields are always sent, so
/// their presence alone would hide a missing setter.
#[test]
fn every_field_of_a_sealed_type_can_be_set() {
    let spec = common::load();
    let mut wrong = Vec::new();

    for (name, values) in built_in_full() {
        let tag = spec.discriminant_fields.get(name);
        let documented: BTreeSet<&str> = spec.types[name]
            .keys()
            .filter(|field| Some(*field) != tag)
            .map(String::as_str)
            .collect();
        let set: BTreeSet<&str> = values
            .iter()
            .filter_map(Value::as_object)
            .flatten()
            .filter(|(_, value)| **value != json!(false))
            .map(|(field, _)| field.as_str())
            .collect();

        for field in documented.difference(&set) {
            wrong.push(format!("  {name}.{field}: nothing here sets it"));
        }
        for field in set.difference(&documented) {
            wrong.push(format!("  {name}.{field}: sent, and not in the spec"));
        }
    }

    assert!(
        wrong.is_empty(),
        "{} field(s) of a sealed type cannot be set as the spec describes. Add \
         the setter, then call it in `built_in_full`:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// [`built_in_full`] lists every sealed type that has a constructor.
///
/// Without this, a type sealed later would be left out and its missing setters
/// would go unnoticed.
#[test]
fn every_sealed_type_with_a_constructor_is_built_here() {
    let spec = common::load();
    let sources = common::library_sources();
    let has_constructor = |name: &str| {
        sources.iter().any(|(_, text)| {
            text.split(&format!("\nimpl {name} {{"))
                .skip(1)
                .filter_map(|rest| rest.split("\n}").next())
                .any(|body| body.contains("-> Self"))
        })
    };

    let items = parse_items();
    let buildable: BTreeSet<&str> = items
        .iter()
        .filter(|(_, item)| item.sealed && !item.is_enum)
        .map(|(name, _)| name.as_str())
        .filter(|name| spec.types.contains_key(*name) && has_constructor(name))
        .collect();
    let built: BTreeSet<&str> = built_in_full().into_iter().map(|(name, _)| name).collect();

    assert_eq!(
        built, buildable,
        "`built_in_full` (left) must list exactly the sealed types that have a \
         constructor (right)"
    );
}

/// Spec types whose new members are added to a different Rust type.
const MODELLED_BY: [(&str, &str); 2] = [("RichText", "RichTextNode"), ("Update", "UpdateKind")];

/// Nothing on the pending list would change a type that is still open.
///
/// Adding a field to an open struct, or a variant to an open enum, breaks code
/// that uses it. Sealing the type first is what lets a later milestone, or a
/// patch release, add the rest of a Bot API version.
#[test]
fn no_pending_gap_would_change_an_open_type() {
    let pending = snapshot::pending();
    let spec = common::load_full();
    let items = parse_items();

    // Each gap, with the Rust type that closing it would extend.
    let mut extended: Vec<(&str, &str)> = Vec::new();
    for entry in &pending.fields {
        extended.push((entry, split(entry, '.').0));
    }
    for entry in &pending.values {
        let (owner, field) = split(split(entry, '=').0, '.');
        extended.push((entry, &items[owner].fields[field].ty));
    }
    for name in &pending.types {
        for (union, members) in &spec.unions {
            if members.contains(name) && !pending.types.contains(union) {
                extended.push((name, union));
            }
        }
    }
    assert!(
        !extended.is_empty() || pending.is_empty(),
        "no pending gap was matched to a type, so this test checked nothing"
    );

    let open: Vec<String> = extended
        .into_iter()
        .map(|(gap, owner)| {
            let modelled_by = MODELLED_BY
                .iter()
                .find(|(spec_name, _)| *spec_name == owner);
            (gap, modelled_by.map_or(owner, |(_, rust_name)| rust_name))
        })
        .filter(|(_, owner)| !items.get(*owner).is_some_and(|item| item.sealed))
        .map(|(gap, owner)| format!("  {gap} would change `{owner}`"))
        .collect();
    assert!(
        open.is_empty(),
        "{} pending gap(s) would be a breaking change. Mark the type \
         `#[non_exhaustive]` first:\n{}",
        open.len(),
        open.join("\n")
    );
}

/// The shortest way to write each type sets nothing the caller did not ask for.
#[test]
fn a_type_built_with_required_values_only_sends_only_those() {
    let bold = MessageEntity::new(MessageEntityKind::Bold, 0, 5);
    assert_eq!(
        encoded(bold),
        json!({ "type": "bold", "offset": 0, "length": 5 })
    );

    assert_eq!(
        encoded(ReplyParameters::new(42)),
        json!({ "message_id": 42 })
    );
    assert_eq!(
        encoded(ReplyParameters::ephemeral(7)),
        json!({ "ephemeral_message_id": 7 })
    );

    assert_eq!(
        encoded(EphemeralMessageParameters::new(9)),
        json!({ "receiver_user_id": 9 })
    );
    assert_eq!(
        encoded(EphemeralMessageParameters::reply("q")),
        json!({ "callback_query_id": "q" })
    );

    let content = InputTextMessageContent::new("Hello!");
    let article = InlineQueryResultArticle::new("1", "Greeting", content);
    assert_eq!(
        encoded(InlineQueryResult::Article(article)),
        json!({
            "type": "article",
            "id": "1",
            "title": "Greeting",
            "input_message_content": { "message_text": "Hello!" }
        })
    );

    assert_eq!(
        encoded(InputWidgetMessageContent::new("x")),
        json!({ "html": "x" })
    );
    assert_eq!(
        encoded(InputSharedWidgetMessageContent::new("w")),
        json!({ "widget_id": "w" })
    );

    assert_eq!(
        encoded(Location::new(41.0, 29.0)),
        json!({ "latitude": 41.0, "longitude": 29.0 })
    );
    assert_eq!(
        encoded(InlineKeyboardMarkup::new()),
        json!({ "inline_keyboard": [] })
    );
    assert_eq!(
        encoded(ReplyKeyboardMarkup::new()),
        json!({ "keyboard": [] })
    );
}

/// A widget in an inline result says what the caller set, each under its own name.
///
/// Three of the fields are switches, which all encode as `true`, so each of them is
/// also set alone.
#[test]
fn a_widget_in_an_inline_result_is_sent_as_it_was_built() {
    let bold = json!([{ "type": "bold", "offset": 0, "length": 1 }]);
    assert_eq!(
        encoded(InputMessageContent::from(widget_content())),
        json!({
            "html": "<b>1</b>",
            "width": 300,
            "height": 200,
            "public_data": "for everyone",
            "chat_data": "for this chat",
            "caption": "A widget",
            "parse_mode": "HTML",
            "caption_entities": bold,
            "show_caption_above_media": true,
            "allow_queries": true,
            "is_shared": true,
        })
    );
    assert_eq!(
        encoded(InputMessageContent::from(shared_widget_content())),
        json!({
            "widget_id": "widget-1",
            "chat_data": "for this chat",
            "caption": "A widget",
            "parse_mode": "HTML",
            "caption_entities": bold,
            "show_caption_above_media": true,
        })
    );

    let widget = || InputWidgetMessageContent::new("x");
    for (switch, content) in [
        (
            "show_caption_above_media",
            widget().show_caption_above_media(true),
        ),
        ("allow_queries", widget().allow_queries(true)),
        ("is_shared", widget().is_shared(true)),
    ] {
        assert_eq!(encoded(content), json!({ "html": "x", switch: true }));
    }
}

/// Every button constructor sets one action, and the one it is named after.
///
/// Telegram requires exactly one. A constructor that set none, or a neighbour's
/// field, would build a button that only fails once it is sent.
#[test]
fn every_button_has_exactly_one_action() {
    let keyboard = every_button()
        .into_iter()
        .map(|(action, button)| (action, encoded(button)));
    let rich = every_rich_button()
        .into_iter()
        .map(|(action, button)| (action, encoded(button)));

    for (action, json) in keyboard.chain(rich) {
        let set: Vec<&String> = json
            .as_object()
            .expect("a button is an object")
            .keys()
            .filter(|key| *key != "text")
            .collect();
        assert_eq!(set, [action], "the `{action}` button encoded as {json}");
    }
}

/// `DisabledButton` has no fields, and Telegram sends it as `{}`.
///
/// A unit struct would encode as `null`, which decodes back as no button at all.
#[test]
fn a_disabled_button_round_trips_as_an_empty_object() {
    let json = encoded(InlineKeyboardButton::disabled("Sold out"));
    assert_eq!(json, json!({ "text": "Sold out", "disabled": {} }));

    let received: InlineKeyboardButton =
        serde_json::from_value(json.clone()).expect("the button decodes");
    assert!(received.disabled.is_some());
    assert_eq!(encoded(received), json);
}
