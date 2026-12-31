//! An ephemeral message is private whichever method, file form or setter sends it.
//!
//! Telegram decides who sees a message from two fields: `chat_id` and
//! `ephemeral_message_parameters`. If the second one is lost, or sent under a
//! name Telegram no longer documents, the call still succeeds and a message
//! meant for one person is posted to the whole chat. The bot gets no error, which
//! is why these tests read the request.

mod mock;

use mock::fixtures;
use rustigram_api::BotClient;
use rustigram_types::message::EphemeralMessageParameters;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::future::Future;
use wiremock::Request;

#[path = "../../rustigram-types/tests/spec/mod.rs"]
mod snapshot;

const CHAT: i64 = -1001;

/// The methods below that take a file, and those that do not.
const WITH_FILE: usize = 9;
const WITHOUT_FILE: usize = 5;

/// Sends one message with every method that can be ephemeral, with the same
/// setters on each, and returns the requests.
///
/// Methods that take a file send it both by `file_id` and as an upload, because
/// those are written by different code.
macro_rules! send_with_every_method {
    ($($setters:tt)*) => {
        requests_from(|client| async move {
            for file in [fixtures::input_file, fixtures::uploaded_file] {
                let _ = client.send_photo(CHAT, file())$($setters)*.await;
                let _ = client.send_live_photo(CHAT, file(), file())$($setters)*.await;
                let _ = client.send_audio(CHAT, file())$($setters)*.await;
                let _ = client.send_document(CHAT, file())$($setters)*.await;
                let _ = client.send_video(CHAT, file())$($setters)*.await;
                let _ = client.send_animation(CHAT, file())$($setters)*.await;
                let _ = client.send_voice(CHAT, file())$($setters)*.await;
                let _ = client.send_video_note(CHAT, file())$($setters)*.await;
                let _ = client.send_sticker(CHAT, file())$($setters)*.await;
            }
            let _ = client.send_message(CHAT, "x")$($setters)*.await;
            let _ = client.send_location(CHAT, 1.0, 1.0)$($setters)*.await;
            let _ = client.send_contact(CHAT, "x", "x")$($setters)*.await;
            let _ = client.send_venue(CHAT, 1.0, 1.0, "x", "x")$($setters)*.await;
            let _ = client.send_rich_message(CHAT, fixtures::rich_message())$($setters)*.await;
        })
    };
}

/// Asserts who every method says the message is for, given these setters.
macro_rules! assert_recipients {
    ([$($setters:tt)*], $expected:expr) => {
        assert_all_name(
            stringify!($($setters)*),
            &send_with_every_method!($($setters)*),
            &$expected,
        )
    };
}

/// Makes the calls against a mock server, and returns the requests it received.
///
/// On a thread of its own, because this many builders in one async function
/// overflow the stack of a test thread.
fn requests_from<F>(calls: impl FnOnce(BotClient) -> F + Send) -> Vec<Request>
where
    F: Future<Output = ()>,
{
    let run = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a test runtime starts")
            .block_on(async {
                let (server, client) = mock::spawn().await;
                mock::mount_catch_all(&server).await;
                calls(client).await;
                mock::requests(&server).await
            })
    };
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn_scoped(scope, run)
            .expect("the thread starts")
            .join()
            .expect("the calls finish")
    })
}

/// Who a request says the message is for, whichever encoding it used.
///
/// A form carries every value as text, so the values are parsed back. The two
/// encodings then compare equal exactly when Telegram would read them the same.
fn recipients(request: &Request) -> Value {
    let value = |field: &str| {
        if is_upload(request) {
            let text = mock::multipart_text(request, field)?;
            Some(serde_json::from_str(&text).unwrap_or(Value::String(text)))
        } else {
            mock::json_body(request).get(field).cloned()
        }
    };
    [
        "chat_id",
        "ephemeral_message_parameters",
        "receiver_user_id",
        "callback_query_id",
    ]
    .into_iter()
    .filter_map(|field| Some((field.to_owned(), value(field)?)))
    .collect()
}

fn is_upload(request: &Request) -> bool {
    request
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("multipart/form-data"))
}

/// Every method sent its request, and named these recipients and no others.
fn assert_all_name(setters: &str, requests: &[Request], expected: &Value) {
    assert_eq!(
        requests.len(),
        2 * WITH_FILE + WITHOUT_FILE,
        "with `{setters}`, some methods sent no request"
    );
    let wrong: Vec<String> = requests
        .iter()
        .map(|request| (request, recipients(request)))
        .filter(|(_, sent)| sent != expected)
        .map(|(request, sent)| {
            let form = if is_upload(request) { "upload" } else { "JSON" };
            format!("  {} ({form}): {sent}", mock::api_method_of(request))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "`{setters}` should send {expected}. {} request(s) differ, and may reach \
         the wrong people:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The macro above covers every method the spec lets send an ephemeral message.
///
/// Without this, a method added later would be missing from every test here.
#[test]
fn every_ephemeral_method_is_tested_in_every_form() {
    let requests = send_with_every_method!(.receiver_user_id(9));

    let spec = snapshot::implemented();
    let documented: BTreeSet<String> = spec["methods"]
        .as_object()
        .expect("the snapshot has methods")
        .iter()
        .filter(|(_, params)| params.get("ephemeral_message_parameters").is_some())
        .map(|(method, _)| method.clone())
        .collect();
    let sent: BTreeSet<String> = requests.iter().map(mock::api_method_of).collect();
    assert_eq!(sent, documented, "sent here (left), in the spec (right)");
    assert_eq!(sent.len(), WITH_FILE + WITHOUT_FILE);

    let uploads = requests.iter().filter(|r| is_upload(r)).count();
    assert_eq!(
        uploads, WITH_FILE,
        "each method that takes a file uploads one"
    );
}

/// A message without an ephemeral setter goes to the chat and says nothing else.
#[test]
fn an_ordinary_message_names_only_the_chat() {
    assert_recipients!([], json!({ "chat_id": CHAT }));
}

/// The two setters from Bot API 10.2 fill the object that replaced them.
///
/// Written the way existing bots call them, so this also has to compile.
#[test]
fn the_old_setters_fill_the_new_object() {
    assert_recipients!(
        [.receiver_user_id(9)],
        json!({
            "chat_id": CHAT,
            "ephemeral_message_parameters": { "receiver_user_id": 9 },
        })
    );

    let both = json!({
        "chat_id": CHAT,
        "ephemeral_message_parameters": { "receiver_user_id": 9, "callback_query_id": "q" },
    });
    let query = String::from("q");
    assert_recipients!([.receiver_user_id(9).callback_query_id(&query)], both);
    assert_recipients!([.callback_query_id("q").receiver_user_id(9)], both);
}

/// A reply to a button press names neither the chat nor a receiver.
///
/// Telegram ignores the chat in that case. A server too old for the object might
/// not, and would post the message there for everyone.
#[test]
fn a_reply_to_a_button_press_leaves_out_the_chat() {
    let reply = json!({ "ephemeral_message_parameters": { "callback_query_id": "q" } });

    assert_recipients!([.ephemeral_reply("q")], reply);
    assert_recipients!([.receiver_user_id(9).ephemeral_reply("q")], reply);
    assert_recipients!([.callback_query_id("q")], reply);
}

/// Naming a receiver after `.ephemeral_reply` brings the chat back.
///
/// The spec requires a chat for every message that has a receiver.
#[test]
fn a_receiver_set_last_brings_the_chat_back() {
    assert_recipients!(
        [.ephemeral_reply("q").receiver_user_id(9)],
        json!({
            "chat_id": CHAT,
            "ephemeral_message_parameters": { "receiver_user_id": 9, "callback_query_id": "q" },
        })
    );
}

/// A reply built without a chat never names one, whatever is set on it later.
///
/// `send_ephemeral_reply` has no chat to ask for. If it stored a stand-in, a
/// receiver set later would send the message there.
#[test]
fn a_reply_without_a_chat_never_names_one() {
    let requests = requests_from(|client| async move {
        let reply = || client.send_ephemeral_reply("q", "x");
        let _ = reply().await;
        let _ = reply().ephemeral_reply("other").await;
        let _ = reply().receiver_user_id(9).await;
        let _ = reply()
            .ephemeral_message_parameters(EphemeralMessageParameters::new(9))
            .await;
    });

    let sent: Vec<Value> = requests.iter().map(recipients).collect();
    assert_eq!(
        sent,
        [
            json!({ "callback_query_id": "q" }),
            json!({ "callback_query_id": "other" }),
            json!({ "callback_query_id": "q", "receiver_user_id": 9 }),
            json!({ "receiver_user_id": 9 }),
        ]
        .map(|params| json!({ "ephemeral_message_parameters": params }))
    );
}

/// The full setter replaces what was set before it, and can set every field.
#[test]
fn the_full_setter_replaces_the_object() {
    assert_recipients!(
        [.receiver_user_id(9).ephemeral_message_parameters(
            EphemeralMessageParameters::reply("q").replace_callback_query_message(true)
        )],
        json!({
            "ephemeral_message_parameters": {
                "callback_query_id": "q",
                "replace_callback_query_message": true,
            },
        })
    );
}
