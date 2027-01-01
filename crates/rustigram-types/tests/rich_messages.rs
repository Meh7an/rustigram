//! The rich message kinds added in Bot API 10.3 to 10.5, with real content.
//!
//! The conformance suites build each kind alone, from the smallest content that
//! fits. Here the kinds are combined the way a message combines them, and read
//! through the variants a bot matches on.

mod common;

use common::payload::round_trip;
use rustigram_types::message::Message;
use rustigram_types::rich_message::{
    InputRichBlock, RichBlock, RichMessageButtonStyle, RichText, RichTextNode,
};
use serde_json::{json, Value};

/// An expandable quotation around `list` and a table, in the shape both the
/// received and the sent block share.
fn quote_around(list: &Value) -> Value {
    json!({
        "type": "expandable_blockquote",
        "blocks": [
            { "type": "list", "items": [list] },
            {
                "type": "table",
                "cells": [[{ "text": "42 ms", "align": "right", "valign": "top" }]],
                "is_compact": true,
            },
        ],
        "credit": { "type": "bold", "text": "The Author" },
    })
}

fn paragraph(text: &str) -> Value {
    json!({ "type": "paragraph", "text": text })
}

/// A quotation that holds other blocks comes back unchanged, in both directions.
///
/// Bot API 10.3 gave it a `text` instead. That form was never added, so a quote
/// without `blocks` is an error and not an empty quote.
#[test]
fn an_expandable_quote_holds_a_list_and_a_table() {
    let received = quote_around(&json!({ "label": "1.", "blocks": [paragraph("first")] }));
    assert_eq!(round_trip::<RichBlock>(&received), Ok(received.clone()));

    let sent = quote_around(&json!({ "blocks": [paragraph("first")] }));
    assert_eq!(round_trip::<InputRichBlock>(&sent), Ok(sent.clone()));

    let RichBlock::ExpandableBlockquote(quote) =
        serde_json::from_value(received).expect("the quote decodes")
    else {
        panic!("an expandable quote decoded as another block");
    };
    let [RichBlock::List(list), RichBlock::Table(table)] = quote.blocks.as_slice() else {
        panic!("the quote holds something else: {:?}", quote.blocks);
    };
    assert!(matches!(
        list.items[0].blocks[..],
        [RichBlock::Paragraph(_)]
    ));
    assert_eq!(table.is_compact, Some(true));

    let old_form = json!({ "type": "expandable_blockquote", "text": "x" });
    assert!(serde_json::from_value::<RichBlock>(old_form).is_err());
}

/// A received message names each new kind, and its content is readable.
#[test]
fn a_message_with_every_new_kind_is_readable() {
    let message: Message = serde_json::from_value(json!({
        "message_id": 1,
        "date": 1_700_000_000,
        "chat": { "id": 42, "type": "private" },
        "quote": {
            "text": "",
            "position": 3,
            "rich_texts": ["plain", { "type": "italic", "text": "slanted" }],
        },
        "rich_message": { "blocks": [
            { "type": "paragraph", "text": [
                { "type": "ton_address", "text": "EQ..", "address": "EQabc" },
                { "type": "button", "button": {
                    "text": "More", "style": "link", "callback_data": "more",
                } },
            ] },
            { "type": "buttons", "align": "center", "buttons": [
                { "text": "Sold out", "disabled": {} },
            ] },
            { "type": "document", "document": {
                "file_id": "file", "file_unique_id": "unique", "file_name": "q1.pdf",
            } },
        ] },
    }))
    .expect("the message decodes");

    let quoted = message.quote.and_then(|quote| quote.rich_texts);
    let Some([RichText::Plain(plain), RichText::Node(styled)]) = quoted.as_deref() else {
        panic!("the quote is not readable: {quoted:?}");
    };
    assert_eq!(plain, "plain");
    assert!(matches!(**styled, RichTextNode::Italic(_)));

    let blocks = message.rich_message.expect("it is a rich message").blocks;
    let [RichBlock::Paragraph(paragraph), RichBlock::Buttons(row), RichBlock::Document(file)] =
        blocks.as_slice()
    else {
        panic!("a block decoded as another kind: {blocks:?}");
    };
    assert_eq!(row.align.as_deref(), Some("center"));
    assert!(row.buttons[0].disabled.is_some());
    assert_eq!(file.document.file_name.as_deref(), Some("q1.pdf"));

    let RichText::Array(parts) = &paragraph.text else {
        panic!("the paragraph lost its parts: {:?}", paragraph.text);
    };
    let [RichText::Node(address), RichText::Node(button)] = parts.as_slice() else {
        panic!("a part is not formatted: {parts:?}");
    };
    assert!(matches!(&**address, RichTextNode::TonAddress(ton) if ton.address == "EQabc"));
    let RichTextNode::Button(inline) = &**button else {
        panic!("the button decoded as another kind: {button:?}");
    };
    assert_eq!(inline.button.style, Some(RichMessageButtonStyle::Link));
    assert_eq!(inline.button.callback_data.as_deref(), Some("more"));
}
