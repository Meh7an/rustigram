//! A rich message uploads the files its media refers to, however deep they are.
//!
//! The media sits in the `media` list of an HTML or Markdown message, or in a
//! block inside other blocks. A reference that the name check does not find
//! refuses a correct call, and one it takes from the user's text does the same.

mod mock;

use mock::fixtures::{self, file};
use rustigram_api::{BotClient, Error, Result};
use rustigram_types::file::InputFile;
use rustigram_types::rich_message::InputRichMessage;
use serde_json::{json, Value};
use wiremock::Request;

const CHAT: i64 = -1001;

fn message(value: &Value) -> InputRichMessage {
    serde_json::from_value(value.clone()).expect("the rich message decodes")
}

/// Text that looks like a reference, next to `block`.
fn with_misleading_text(block: &Value) -> Value {
    json!({ "blocks": [
        { "type": "paragraph", "text": "attach://plain" },
        { "type": "paragraph", "text": [{
            "type": "url", "text": "attach://label", "url": "attach://target",
        }] },
        block,
    ] })
}

/// A document with a thumbnail, inside a quote, inside a list.
fn in_nested_blocks() -> Value {
    with_misleading_text(&json!({ "type": "list", "items": [{ "blocks": [{
        "type": "expandable_blockquote",
        "blocks": [{
            "type": "document",
            "document": {
                "type": "document",
                "media": "attach://report",
                "thumbnail": "attach://preview",
            },
            "caption": { "text": "attach://caption" },
        }],
    }] }] }))
}

/// The same document in the `media` list of a Markdown message.
fn in_media_list() -> Value {
    json!({
        "markdown": "attach://plain\n\n![](tg://document?id=q1)",
        "media": [{ "id": "q1", "media": {
            "type": "document",
            "media": "attach://report",
            "thumbnail": "attach://preview",
        } }],
    })
}

fn report() -> InputFile {
    file("q1.pdf", "all the numbers")
}

fn preview() -> InputFile {
    file("q1.jpg", "one picture")
}

/// Calls the three methods that take new files, with the same ones attached.
async fn send_with_files(client: &BotClient, rich: &Value) {
    let _ = client
        .send_rich_message(CHAT, message(rich))
        .attach("report", report())
        .attach("preview", preview())
        .disable_notification(true)
        .await;
    let _ = client
        .edit_message_rich_text(CHAT, 7, message(rich))
        .attach("report", report())
        .attach("preview", preview())
        .reply_markup(fixtures::inline_keyboard())
        .await;
    let _ = client
        .edit_ephemeral_message_rich_text(CHAT, 42, 7, message(rich))
        .attach("report", report())
        .attach("preview", preview())
        .reply_markup(fixtures::inline_keyboard())
        .await;
}

fn sent_message(request: &Request) -> Value {
    let text = mock::multipart_text(request, "rich_message").expect("the message is text");
    serde_json::from_str(&text).expect("the message is JSON")
}

/// Every attached file is uploaded under the name the media refers to, next to
/// the parameters.
#[tokio::test]
async fn attached_files_travel_with_the_message() {
    for rich in [in_media_list(), in_nested_blocks()] {
        let (server, client) = mock::spawn().await;
        mock::mount_catch_all(&server).await;
        send_with_files(&client, &rich).await;

        let expected = [
            ("sendRichMessage", vec!["disable_notification"]),
            ("editMessageText", vec!["message_id", "reply_markup"]),
            (
                "editEphemeralMessageText",
                vec!["receiver_user_id", "ephemeral_message_id", "reply_markup"],
            ),
        ];
        let requests = mock::requests(&server).await;
        assert_eq!(requests.len(), expected.len(), "for {rich}");
        for (request, (method, mut fields)) in requests.iter().zip(expected) {
            assert_eq!(mock::api_method_of(request), method);
            fields.extend(["chat_id", "rich_message", "report", "preview"]);
            mock::assert_multipart_fields(request, &fields);
            assert_eq!(sent_message(request), rich, "{method}");
            mock::assert_multipart_file(request, "report", "q1.pdf", "all the numbers");
            mock::assert_multipart_file(request, "preview", "q1.jpg", "one picture");
        }
    }
}

/// Media in a block names its own `type`, which the spec requires.
///
/// The `InputMedia` structs leave it to the enum around them, and a block holds
/// the struct without one.
#[tokio::test]
async fn media_in_a_block_carries_its_type() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;
    let kinds = [
        "animation",
        "audio",
        "document",
        "photo",
        "video",
        "voice_note",
    ];
    let blocks: Vec<Value> = kinds
        .iter()
        .map(|kind| json!({ "type": kind, *kind: { "type": kind, "media": "test-file-id" } }))
        .collect();
    let rich = json!({ "blocks": blocks });

    let _ = client.send_rich_message(CHAT, message(&rich)).await;

    let body = mock::json_body(&mock::only_request(&server).await);
    assert_eq!(body, json!({ "chat_id": CHAT, "rich_message": rich }));
}

/// Without a new file the request is JSON, whatever the text looks like.
#[tokio::test]
async fn a_message_without_a_new_file_stays_json() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;
    let rich = with_misleading_text(&json!({
        "type": "photo",
        "photo": { "type": "photo", "media": "test-file-id" },
    }));

    let _ = client.send_rich_message(CHAT, message(&rich)).await;
    let _ = client
        .send_rich_message_draft(CHAT, 9, message(&rich))
        .await;
    let _ = client.edit_message_rich_text(CHAT, 7, message(&rich)).await;
    let _ = client
        .edit_inline_message_rich_text("inline", message(&rich))
        .await;
    let _ = client
        .edit_ephemeral_message_rich_text(CHAT, 42, 7, message(&rich))
        .await;

    let sent: Vec<Value> = mock::requests(&server)
        .await
        .iter()
        .map(mock::json_body)
        .collect();
    assert_eq!(sent.len(), 5);
    for body in sent {
        assert_eq!(body["rich_message"], rich);
    }
}

/// A reference without a file, or a file without a reference, sends nothing.
///
/// A draft and an inline message take no new file at all, so there a reference
/// can never have one. Plain text can never have a reference.
#[tokio::test]
async fn a_name_that_does_not_match_is_refused_before_sending() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    for rich in [in_media_list(), in_nested_blocks()] {
        let send = client
            .send_rich_message(CHAT, message(&rich))
            .attach("report", report());
        assert_refused("sendRichMessage", send.await, "`attach://preview`");

        let edit = client
            .edit_message_rich_text(CHAT, 7, message(&rich))
            .attach("report", report());
        assert_refused("editMessageText", edit.await, "`attach://preview`");

        let ephemeral = client
            .edit_ephemeral_message_rich_text(CHAT, 42, 7, message(&rich))
            .attach("report", report());
        assert_refused(
            "editEphemeralMessageText",
            ephemeral.await,
            "`attach://preview`",
        );

        let draft = client.send_rich_message_draft(CHAT, 9, message(&rich));
        assert_refused("sendRichMessageDraft", draft.await, "`attach://preview`");

        let inline = client.edit_inline_message_rich_text("inline", message(&rich));
        assert_refused("editMessageText", inline.await, "`attach://preview`");
    }

    let text = client
        .edit_message_text(CHAT, 7, "attach://spare")
        .attach("spare", report());
    assert_refused("editMessageText", text.await, "`spare`");

    let sent = mock::requests(&server).await;
    assert!(sent.is_empty(), "{} request(s) left anyway", sent.len());
}

/// The call failed because of the name, and the error quotes it.
fn assert_refused<T: std::fmt::Debug>(method: &str, result: Result<T>, name: &str) {
    match result {
        Err(Error::Serialization(error)) => {
            assert!(error.to_string().contains(name), "{method}: {error}");
        }
        other => panic!("{method}: expected a refusal naming {name}, got {other:?}"),
    }
}
