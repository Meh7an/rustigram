//! The upload paths that are not media sends.
//!
//! `media_send_paths` covers the ten builders that take an `InputFile` as their
//! subject and can send it either way. A few more methods build a multipart form
//! and are not media sends at all — profile photos and stories have to be
//! uploaded, `setStickerSetThumbnail` and `setWebhook` upload only when given
//! bytes — and nothing exercised any of them.
//!
//! That is the same unlit space the two multipart defects came from: seven
//! builders dropping `protect_content` and `reply_parameters`, then
//! `send_live_photo` dropping `has_spoiler`. Each was hand-written form-building
//! code that no test had ever run.
//!
//! These are small surfaces, so the tests are correspondingly small. The point
//! is that the code executes at all, and that what the caller sets arrives.

mod mock;

use mock::fixtures;
use rustigram_types::file::{InputFile, InputProfilePhoto};
use rustigram_types::story::InputStoryContent;
use serde_json::{json, Value};

/// Profile photos and stories are uploaded with the object that describes them,
/// and the object refers to the file.
///
/// Telegram takes nothing but a new file here. `setMyProfilePhoto` used to send
/// the object without one, and the test it had looked only at the field names.
#[tokio::test]
async fn a_file_that_has_to_be_new_is_uploaded_with_its_description() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;
    let file = || fixtures::file("new.bin", "new content");
    let photo = |value: Value| -> InputProfilePhoto {
        serde_json::from_value(value).expect("the photo decodes")
    };
    let story = |value: Value| -> InputStoryContent {
        serde_json::from_value(value).expect("the story decodes")
    };
    let still = json!({ "type": "static", "photo": "" });
    let animated = json!({ "type": "animated", "animation": "", "main_frame_timestamp": 1.5 });
    let picture = json!({ "type": "photo", "photo": "" });
    let video = json!({ "type": "video", "video": "", "duration": 2.5 });

    for value in [&still, &animated] {
        let photo = || photo(value.clone());
        let _ = client.set_my_profile_photo(photo()).upload(file()).await;
        let _ = client
            .set_business_account_profile_photo("x", photo())
            .upload(file())
            .await;
    }
    for value in [&picture, &video] {
        let story = || story(value.clone());
        let _ = client.post_story("x", story(), 21_600).upload(file()).await;
        let _ = client.edit_story("x", 1, story()).upload(file()).await;
    }

    let expected = [
        ("setMyProfilePhoto", "photo", "photo", &still),
        ("setBusinessAccountProfilePhoto", "photo", "photo", &still),
        ("setMyProfilePhoto", "photo", "animation", &animated),
        (
            "setBusinessAccountProfilePhoto",
            "photo",
            "animation",
            &animated,
        ),
        ("postStory", "content", "photo", &picture),
        ("editStory", "content", "photo", &picture),
        ("postStory", "content", "video", &video),
        ("editStory", "content", "video", &video),
    ];
    let requests = mock::requests(&server).await;
    assert_eq!(requests.len(), expected.len());
    for (request, (method, field, reference, described)) in requests.iter().zip(expected) {
        assert_eq!(mock::api_method_of(request), method);
        mock::assert_multipart_file(request, field, "new.bin", "new content");

        let mut described = described.clone();
        described[reference] = json!(format!("attach://{field}"));
        let text = mock::multipart_text(request, field).expect("the description is text");
        let sent: Value = serde_json::from_str(&text).expect("the description is JSON");
        assert_eq!(sent, described, "{method}");
    }
}

/// A sticker set thumbnail sent as bytes takes the multipart path.
#[tokio::test]
async fn a_sticker_set_thumbnail_uploads_its_bytes() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    let _ = client
        .set_sticker_set_thumbnail("set_name", 7, "static")
        .thumbnail(fixtures::uploaded_file())
        .await;

    let request = mock::only_request(&server).await;
    let fields = mock::multipart_field_names(&request);
    for expected in ["name", "user_id", "format", "thumbnail"] {
        assert!(
            fields.iter().any(|f| f == expected),
            "`{expected}` never reached the form: {fields:?}"
        );
    }
}

/// The same thumbnail sent by `file_id` takes the JSON path, carrying the same
/// fields.
///
/// Both paths exist, so both can drift — the property that failed for every
/// media builder.
#[tokio::test]
async fn a_sticker_set_thumbnail_by_file_id_carries_the_same_fields() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    let _ = client
        .set_sticker_set_thumbnail("set_name", 7, "static")
        .thumbnail(fixtures::input_file())
        .await;

    let body = mock::json_body(&mock::only_request(&server).await);
    for expected in ["name", "user_id", "format", "thumbnail"] {
        assert!(
            body.get(expected).is_some(),
            "`{expected}` is missing from the JSON body: {body}"
        );
    }
}

/// A webhook certificate uploaded as bytes reaches the form, with the options.
///
/// `setWebhook` builds its form by hand and carries options beside the
/// certificate — `secret_token` among them, which is the one that silently
/// never reached the server once already.
#[tokio::test]
async fn a_webhook_certificate_uploads_with_its_options() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    let _ = client
        .set_webhook("https://example.test/hook")
        .certificate(InputFile::Bytes {
            filename: "cert.pem".to_owned(),
            data: b"-----BEGIN CERTIFICATE-----".to_vec(),
            mime_type: "application/x-pem-file".to_owned(),
        })
        .secret_token("s3cret")
        .max_connections(40)
        .drop_pending_updates(true)
        .await;

    let request = mock::only_request(&server).await;
    let content_type = request
        .headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(
        content_type.starts_with("multipart/form-data"),
        "a certificate upload must go out as multipart, got `{content_type}`"
    );

    let fields = mock::multipart_field_names(&request);
    for expected in [
        "url",
        "certificate",
        "secret_token",
        "max_connections",
        "drop_pending_updates",
    ] {
        assert!(
            fields.iter().any(|f| f == expected),
            "`{expected}` was set on the builder and never reached the form: {fields:?}"
        );
    }
}

/// `setWebhook` without a certificate stays on the JSON path and keeps its
/// options.
#[tokio::test]
async fn a_webhook_without_a_certificate_carries_the_same_options() {
    let (server, client) = mock::spawn().await;
    mock::mount_catch_all(&server).await;

    let _ = client
        .set_webhook("https://example.test/hook")
        .secret_token("s3cret")
        .max_connections(40)
        .drop_pending_updates(true)
        .await;

    let body = mock::json_body(&mock::only_request(&server).await);
    for expected in [
        "url",
        "secret_token",
        "max_connections",
        "drop_pending_updates",
    ] {
        assert!(
            body.get(expected).is_some(),
            "`{expected}` is missing from the JSON body: {body}"
        );
    }
}
