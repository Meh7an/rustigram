//! Albums, paid media and media edits upload the files their items refer to.
//!
//! These methods accepted `attach://` references long before they could send a
//! file, and every other suite passed: the reference was on the wire, and nothing
//! looked for what it refers to. `ephemeral_edits` covers the fourth method that
//! sends media this way.

mod mock;

use mock::fixtures::{self, file};
use rustigram_api::{Error, Result};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

const CHAT: i64 = -1001;

/// The same items as `InputMedia` or as `InputPaidMedia`.
fn decode<T: DeserializeOwned>(items: &Value) -> T {
    serde_json::from_value(items.clone()).expect("the media decodes")
}

/// A photo Telegram already has, and a video that needs two new files.
fn items() -> Value {
    json!([
        { "type": "photo", "media": "test-file-id" },
        { "type": "video", "media": "attach://clip", "thumbnail": "attach://small" },
    ])
}

/// Every attached file is uploaded under the name an item refers to, next to the
/// parameters.
#[tokio::test]
async fn attached_files_travel_with_the_media() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;
    let items = items();
    let clip = || file("clip.mp4", "moving pictures");
    let small = || file("small.jpg", "one picture");

    let _ = client
        .send_media_group(CHAT, decode(&items))
        .attach("clip", clip())
        .attach("small", small())
        .disable_notification(true)
        .await;
    let _ = client
        .send_paid_media(CHAT, 5, decode(&items))
        .attach("clip", clip())
        .attach("small", small())
        .disable_notification(true)
        .await;
    let _ = client
        .edit_message_media(CHAT, 7, decode(&items[1]))
        .attach("clip", clip())
        .attach("small", small())
        .reply_markup(fixtures::inline_keyboard())
        .await;

    let expected = [
        ("sendMediaGroup", vec!["disable_notification"], &items),
        (
            "sendPaidMedia",
            vec!["disable_notification", "star_count"],
            &items,
        ),
        (
            "editMessageMedia",
            vec!["message_id", "reply_markup"],
            &items[1],
        ),
    ];
    let requests = mock::requests(&server).await;
    assert_eq!(requests.len(), expected.len());
    for (request, (method, mut fields, media)) in requests.iter().zip(expected) {
        assert_eq!(mock::api_method_of(request), method);
        fields.extend(["chat_id", "media", "clip", "small"]);
        mock::assert_multipart_fields(request, &fields);

        let text = mock::multipart_text(request, "media").expect("the media is text");
        let sent: Value = serde_json::from_str(&text).expect("the media is JSON");
        assert_eq!(&sent, media, "{method}");

        mock::assert_multipart_file(request, "clip", "clip.mp4", "moving pictures");
        mock::assert_multipart_file(request, "small", "small.jpg", "one picture");
    }
}

/// Two items can show the same file, which is then uploaded once.
#[tokio::test]
async fn two_items_can_share_a_file() {
    let (server, client) = mock::spawn().await;
    mock::mount_ok(&server, "sendMediaGroup", json!([])).await;
    let photo = json!({ "type": "photo", "media": "attach://same" });

    client
        .send_media_group(CHAT, decode(&json!([photo, photo])))
        .attach("same", file("same.jpg", "one picture"))
        .await
        .expect("the album is sent");

    let request = mock::only_request(&server).await;
    mock::assert_multipart_fields(&request, &["chat_id", "media", "same"]);
}

/// Media that is already on Telegram, or on the web, goes as JSON.
#[tokio::test]
async fn media_without_a_new_file_stays_json() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;
    let items = json!([
        { "type": "photo", "media": "test-file-id" },
        { "type": "photo", "media": "https://example.test/photo.jpg" },
    ]);

    let _ = client.send_media_group(CHAT, decode(&items)).await;
    let _ = client.send_paid_media(CHAT, 5, decode(&items)).await;
    let _ = client.edit_message_media(CHAT, 7, decode(&items[1])).await;

    let sent: Vec<Value> = mock::requests(&server)
        .await
        .iter()
        .map(mock::json_body)
        .collect();
    assert_eq!(
        sent,
        [
            json!({ "chat_id": CHAT, "media": items }),
            json!({ "chat_id": CHAT, "star_count": 5, "media": items }),
            json!({ "chat_id": CHAT, "message_id": 7, "media": items[1] }),
        ]
    );
}

/// A reference without a file, or a file without a reference, sends nothing.
///
/// The bad reference is in the second item, so a check that stops at the first
/// one fails here.
#[tokio::test]
async fn every_item_is_checked_before_sending() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;
    let items = items();
    let clip = || file("clip.mp4", "moving pictures");

    let album = client
        .send_media_group(CHAT, decode(&items))
        .attach("clip", clip());
    assert_refused("sendMediaGroup", album.await, "`attach://small`");

    let paid = client
        .send_paid_media(CHAT, 5, decode(&items))
        .attach("clip", clip());
    assert_refused("sendPaidMedia", paid.await, "`attach://small`");

    let edit = client
        .edit_message_media(CHAT, 7, decode(&items[1]))
        .attach("clip", clip());
    assert_refused("editMessageMedia", edit.await, "`attach://small`");

    let spare = client
        .send_media_group(CHAT, decode(&json!([items[0], items[0]])))
        .attach("spare", clip());
    assert_refused("sendMediaGroup", spare.await, "`spare`");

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
