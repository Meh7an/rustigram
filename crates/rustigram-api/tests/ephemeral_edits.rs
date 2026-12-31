//! Editing an ephemeral message sends the new content, and new files with it.
//!
//! The media of an edit is a JSON object that refers to an uploaded file by
//! name. A file that stays behind, or arrives under another name, leaves
//! Telegram with a reference to nothing. So these tests read the request.

mod mock;

use mock::fixtures;
use rustigram_api::methods::editing::EditEphemeralMessageMedia;
use rustigram_api::{BotClient, Error};
use rustigram_types::file::{InputFile, InputMedia};
use serde_json::{json, Value};
use wiremock::Request;

fn media(value: Value) -> InputMedia {
    serde_json::from_value(value).expect("the media decodes")
}

fn file(filename: &str, content: &str) -> InputFile {
    InputFile::Bytes {
        filename: filename.to_owned(),
        data: content.as_bytes().to_vec(),
        mime_type: "application/octet-stream".to_owned(),
    }
}

fn edit(client: &BotClient, media: InputMedia) -> EditEphemeralMessageMedia {
    client.edit_ephemeral_message_media(-1001, 42, 7, media)
}

/// The filename and content of an uploaded file, by the name it was sent under.
fn uploaded(request: &Request, name: &str) -> Option<(String, String)> {
    let body = String::from_utf8_lossy(&request.body);
    let (_, part) = body.split_once(&format!("; name=\"{name}\"; filename=\""))?;
    let (filename, rest) = part.split_once('"')?;
    let (_, content) = rest.split_once("\r\n\r\n")?;
    let (content, _) = content.split_once("\r\n--")?;
    Some((filename.to_owned(), content.to_owned()))
}

/// Every attached file is uploaded under the name the media refers to, next to
/// the parameters.
#[tokio::test]
async fn an_edit_with_an_upload_sends_the_files() {
    let (server, client) = mock::spawn().await;
    mock::mount_ok(&server, "editEphemeralMessageMedia", json!(true)).await;
    let video = json!({
        "type": "video",
        "media": "attach://clip",
        "cover": "attach://front",
        "caption": "New",
    });

    let edited = edit(&client, media(video.clone()))
        .attach("clip", file("clip.mp4", "moving pictures"))
        .attach("front", file("front.jpg", "one picture"))
        .reply_markup(fixtures::inline_keyboard())
        .await
        .expect("the edit succeeds");
    assert!(edited);

    let request = mock::only_request(&server).await;
    mock::assert_multipart_fields(
        &request,
        &[
            "chat_id",
            "receiver_user_id",
            "ephemeral_message_id",
            "media",
            "reply_markup",
            "clip",
            "front",
        ],
    );
    for (field, expected) in [
        ("chat_id", json!(-1001)),
        ("receiver_user_id", json!(42)),
        ("ephemeral_message_id", json!(7)),
        ("media", video),
    ] {
        let text = mock::multipart_text(&request, field).expect("the field is text");
        let sent: Value = serde_json::from_str(&text).expect("the field is JSON");
        assert_eq!(sent, expected, "`{field}`");
    }
    let pair = |filename: &str, content: &str| Some((filename.to_owned(), content.to_owned()));
    assert_eq!(
        uploaded(&request, "clip"),
        pair("clip.mp4", "moving pictures")
    );
    assert_eq!(
        uploaded(&request, "front"),
        pair("front.jpg", "one picture")
    );
}

/// Media that is already on Telegram, or on the web, goes as JSON.
#[tokio::test]
async fn an_edit_without_an_upload_stays_json() {
    for existing in ["test-file-id", "https://example.test/photo.jpg"] {
        let (server, client) = mock::spawn().await;
        mock::mount_ok(&server, "editEphemeralMessageMedia", json!(true)).await;
        let photo = json!({ "type": "photo", "media": existing });

        let edited = edit(&client, media(photo.clone())).await;
        assert!(edited.expect("the edit succeeds"));

        let body = mock::json_body(&mock::only_request(&server).await);
        assert_eq!(
            body,
            json!({
                "chat_id": -1001,
                "receiver_user_id": 42,
                "ephemeral_message_id": 7,
                "media": photo,
            })
        );
    }
}

/// A reference without a file, or a file without a reference, sends nothing.
///
/// Checked for every field that can refer to a file, because one the check does
/// not know would be let through, or would reject a correct call.
#[tokio::test]
async fn a_name_that_does_not_match_is_refused_before_sending() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    for (kind, field) in [
        ("photo", "media"),
        ("live_photo", "photo"),
        ("video", "thumbnail"),
        ("video", "cover"),
    ] {
        let mut wrong = json!({ "type": kind, "media": "test-file-id", "photo": "test-file-id" });
        wrong[field] = json!("attach://wanted");

        let missing = edit(&client, media(wrong.clone())).await;
        assert_refused(field, missing, "`attach://wanted`");

        let misnamed = edit(&client, media(wrong.clone()))
            .attach("wanted", file("a", "a"))
            .attach("spare", file("b", "b"))
            .await;
        assert_refused(field, misnamed, "`spare`");
    }

    let sent = mock::requests(&server).await;
    assert!(sent.is_empty(), "{} request(s) left anyway", sent.len());
}

/// The call failed because of the name, and the error quotes it.
fn assert_refused(field: &str, result: rustigram_api::Result<bool>, name: &str) {
    match result {
        Err(Error::Serialization(error)) => {
            assert!(error.to_string().contains(name), "`{field}`: {error}");
        }
        other => panic!("`{field}`: expected a refusal naming {name}, got {other:?}"),
    }
}

/// An edit carries text or rich content, never both and never neither.
#[tokio::test]
async fn a_text_edit_carries_exactly_one_kind_of_content() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    let _ = client
        .edit_ephemeral_message_text(-1001, 42, 7, "plain")
        .await;
    let _ = client
        .edit_ephemeral_message_rich_text(-1001, 42, 7, fixtures::rich_message())
        .await;

    let sent: Vec<Value> = mock::requests(&server)
        .await
        .iter()
        .map(mock::json_body)
        .collect();
    let target = |content: &str, value: Value| {
        json!({
            "chat_id": -1001,
            "receiver_user_id": 42,
            "ephemeral_message_id": 7,
            content: value,
        })
    };
    let rich = serde_json::to_value(fixtures::rich_message()).expect("the fixture serialises");
    assert_eq!(
        sent,
        [target("text", json!("plain")), target("rich_message", rich)]
    );
}
