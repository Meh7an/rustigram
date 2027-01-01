//! A button inside a rich message reaches the bot as a normal callback query.

mod dispatch_support;

use dispatch_support::{assert_no_further_reports, client, next_report, reporting, reports};
use rustigram_bot::filter::filters;
use rustigram_bot::{Context, Dispatcher};
use rustigram_types::rich_message::{RichBlock, RichMessageButton, RichText, RichTextNode};
use rustigram_types::update::Update;
use serde_json::json;

/// The user pressed one of the two buttons of a rich message.
fn press(data: &str) -> Update {
    serde_json::from_value(json!({
        "update_id": 1,
        "callback_query": {
            "id": "query",
            "from": { "id": 42, "is_bot": false, "first_name": "Ada" },
            "chat_instance": "1",
            "data": data,
            "message": {
                "message_id": 7,
                "date": 1_700_000_000,
                "chat": { "id": 42, "type": "private" },
                "rich_message": { "blocks": [
                    { "type": "paragraph", "text": { "type": "button", "button": {
                        "text": "Details", "style": "link", "callback_data": "details:42",
                    } } },
                    { "type": "buttons", "buttons": [
                        { "text": "Buy", "callback_data": "buy:42" },
                    ] },
                ] },
            },
        },
    }))
    .expect("the update decodes")
}

/// Every button of the message the query came from, in the order shown.
fn buttons_of(ctx: &Context) -> Vec<RichMessageButton> {
    let message = ctx
        .callback_query()
        .and_then(|query| query.message.as_ref())
        .expect("the query has its message");
    let rich = message.rich_message.as_ref().expect("it is rich");

    let mut buttons = Vec::new();
    for block in &rich.blocks {
        match block {
            RichBlock::Buttons(row) => buttons.extend(row.buttons.iter().cloned()),
            RichBlock::Paragraph(paragraph) => {
                if let RichText::Node(node) = &paragraph.text {
                    if let RichTextNode::Button(inline) = &**node {
                        buttons.push(inline.button.clone());
                    }
                }
            }
            _ => {}
        }
    }
    buttons
}

/// The callback filters pass it, whether the button is in the text or in a row.
#[tokio::test]
async fn a_press_reaches_the_callback_handler() {
    let (tx, mut rx) = reports();
    let dispatcher = Dispatcher::builder(client())
        .on(filters::callback_data("buy:42"), reporting(&tx, "buy"))
        .on(filters::callback_query(), reporting(&tx, "other"))
        .fallback(reporting(&tx, "fallback"))
        .build();

    dispatcher.dispatch(press("buy:42")).await;
    assert_eq!(next_report(&mut rx).await, "buy");

    dispatcher.dispatch(press("details:42")).await;
    assert_eq!(next_report(&mut rx).await, "other");
    assert_no_further_reports(&mut rx).await;
}

/// The handler can find the pressed button in the message.
#[test]
fn the_pressed_button_is_in_the_message() {
    for data in ["details:42", "buy:42"] {
        let ctx = Context::new(press(data), client());
        let pressed = ctx.callback_query().and_then(|query| query.data.clone());
        assert_eq!(pressed.as_deref(), Some(data));

        let found = buttons_of(&ctx)
            .iter()
            .filter(|button| button.callback_data == pressed)
            .count();
        assert_eq!(found, 1, "`{data}` belongs to one button");
    }
}
