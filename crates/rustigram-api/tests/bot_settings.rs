//! `setMySettings` changes what the caller asked for, and nothing else.
//!
//! `optional_parameters` sets all fifteen settings in one call, so two setters
//! that write each other's field pass there. Here each one is sent by itself.

mod mock;

use rustigram_api::methods::bot_settings::CallbackQueryMode;
use serde_json::{json, Value};

/// A setting goes out under its own name, with no other setting beside it.
///
/// The booleans are turned off, because `false` is the value that is easy to
/// mistake for "not set". The empty placeholder is the same kind of value: it
/// asks Telegram for the default one.
#[tokio::test]
async fn one_setting_is_sent_on_its_own() {
    let (server, client) = mock::spawn().await;
    mock::mount_ok(&server, "setMySettings", json!(true)).await;
    let set = || client.set_my_settings();

    let cases = [
        (
            set().supports_inline_queries(false),
            json!({ "supports_inline_queries": false }),
        ),
        (
            set().inline_query_placeholder(""),
            json!({ "inline_query_placeholder": "" }),
        ),
        (
            set().needs_inline_query_location(false),
            json!({ "needs_inline_query_location": false }),
        ),
        (
            set().inline_feedback_share_denominator(0),
            json!({ "inline_feedback_share_denominator": 0 }),
        ),
        (
            set().can_join_groups(false),
            json!({ "can_join_groups": false }),
        ),
        (
            set().can_read_all_group_messages(false),
            json!({ "can_read_all_group_messages": false }),
        ),
        (
            set().can_connect_to_business(false),
            json!({ "can_connect_to_business": false }),
        ),
        (
            set().can_manage_bots(false),
            json!({ "can_manage_bots": false }),
        ),
        (
            set().supports_guest_queries(false),
            json!({ "supports_guest_queries": false }),
        ),
        (
            set().supports_join_request_queries(false),
            json!({ "supports_join_request_queries": false }),
        ),
        (
            set().has_topics_enabled(false),
            json!({ "has_topics_enabled": false }),
        ),
        (
            set().allows_users_to_create_topics(false),
            json!({ "allows_users_to_create_topics": false }),
        ),
        (
            set().has_topic_sidebar(false),
            json!({ "has_topic_sidebar": false }),
        ),
        (
            set().can_communicate_with_bots(false),
            json!({ "can_communicate_with_bots": false }),
        ),
        (
            set().callback_query_mode(CallbackQueryMode::Default),
            json!({ "callback_query_mode": "default" }),
        ),
        (
            set().callback_query_mode(CallbackQueryMode::Auto),
            json!({ "callback_query_mode": "auto" }),
        ),
        (
            set().callback_query_mode(CallbackQueryMode::Inline),
            json!({ "callback_query_mode": "inline" }),
        ),
    ];

    let mut expected = Vec::new();
    for (request, body) in cases {
        assert!(request.await.expect("the setting is changed"));
        expected.push(body);
    }
    let sent: Vec<Value> = mock::requests(&server)
        .await
        .iter()
        .map(mock::json_body)
        .collect();
    assert_eq!(sent, expected);
}
