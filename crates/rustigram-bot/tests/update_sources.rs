//! Where updates come from: long polling and the webhook.
//!
//! Both are loops a bot lives inside for months, and both fail quietly. A
//! poller that stops advancing its offset re-delivers the same batch forever; a
//! webhook that answers `200` while dropping the body looks perfectly healthy
//! from Telegram's side. Neither shows up as an error anywhere.
//!
//! # What is asserted
//!
//! For polling, the *requests the server received* — the offset is only real if
//! it appears in the next `getUpdates` call, and a poller that stores it
//! correctly while never sending it behaves exactly like one that never
//! advanced. For the webhook, that the update reaches a handler, not just that
//! the status code was right.

mod dispatch_support;

use dispatch_support::{client_for, client_without_retries, reporting, reports};
use rustigram_api::{BotClient, ClientConfig};
use rustigram_bot::dispatcher::Dispatcher;
use rustigram_bot::error::BotError;
use rustigram_bot::filter::filters;
use rustigram_bot::update_listener::polling::LongPoller;
use serde_json::{json, Value};
use std::time::Duration;
use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

// ─── Mock plumbing ───────────────────────────────────────────────────────────

/// An `ok: true` batch of updates carrying the given ids.
fn batch(ids: &[i64]) -> Value {
    let updates: Vec<Value> = ids
        .iter()
        .map(|id| {
            json!({
                "update_id": id,
                "message": {
                    "message_id": 1, "date": 1_700_000_000,
                    "chat": { "id": 42, "type": "private" },
                    "from": { "id": 7, "is_bot": false, "first_name": "T" },
                    "text": "hi"
                }
            })
        })
        .collect();
    json!({ "ok": true, "result": updates })
}

/// A message update whose text carries one entity of the given kind.
fn update_with_entity(id: i64, kind: &str) -> Value {
    json!({
        "update_id": id,
        "message": {
            "message_id": 1, "date": 1_700_000_000,
            "chat": { "id": 42, "type": "private" },
            "from": { "id": 7, "is_bot": false, "first_name": "T" },
            "text": "4242 4242 4242 4242",
            "entities": [{ "type": kind, "offset": 0, "length": 19 }]
        }
    })
}

/// An update no version of this crate can decode, but whose id is readable.
///
/// A required field has the wrong type. An unknown kind would not do: the crate
/// keeps those, and the update would be delivered.
fn undecodable(id: i64) -> Value {
    let mut update = update_with_entity(id, "bold");
    update["message"]["date"] = json!("not a timestamp");
    update
}

/// Answers `getUpdates` with each body in turn, repeating the last one forever.
///
/// Registration order matters: wiremock prefers the mock mounted first among
/// those still able to respond, so the scripted bodies must be mounted before
/// the one that repeats.
async fn script(bodies: Vec<Value>) -> MockServer {
    let server = MockServer::start().await;
    let (last, rest) = bodies.split_last().expect("at least one body");
    for body in rest {
        Mock::given(method("POST"))
            .and(path_regex(r".*/getUpdates$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body.clone()))
            .up_to_n_times(1)
            .mount(&server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path_regex(r".*/getUpdates$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(last.clone()))
        .mount(&server)
        .await;
    server
}

/// A client that gives up on a request after `timeout`.
fn client_with_timeout(base_url: &str, timeout: Duration) -> BotClient {
    let config = ClientConfig::new("123456:test-token-for-dispatch-tests")
        .expect("the test token is well-formed")
        .api_base_url(base_url.to_owned())
        .timeout(timeout);
    BotClient::new(config).expect("client builds")
}

/// The `offset` each recorded `getUpdates` request carried, `None` if unset.
async fn offsets(server: &MockServer) -> Vec<Option<i64>> {
    server
        .received_requests()
        .await
        .expect("the mock records requests")
        .iter()
        .map(|r: &Request| {
            serde_json::from_slice::<Value>(&r.body)
                .ok()
                .and_then(|b| b.get("offset").and_then(Value::as_i64))
        })
        .collect()
}

// ─── Long polling ────────────────────────────────────────────────────────────

/// The offset advances to `last.update_id + 1` and is sent on the next call.
///
/// Asserted on the wire rather than on the poller's field. An offset stored
/// correctly and never sent produces the same infinite re-delivery as one that
/// never advanced, and from inside the process the two look identical.
#[tokio::test]
async fn the_offset_advances_and_is_sent_on_the_next_call() {
    let server = script(vec![batch(&[10, 11, 12]), batch(&[20])]).await;
    let mut poller = LongPoller::new(client_for(&server.uri()));

    let first = poller.next_batch().await.expect("the first batch arrives");
    assert_eq!(first.len(), 3);

    let second = poller.next_batch().await.expect("the second batch arrives");
    assert_eq!(second.len(), 1);

    assert_eq!(
        offsets(&server).await,
        vec![None, Some(13)],
        "the first call carries no offset and the second must carry \
         last.update_id + 1"
    );
}

/// An empty batch leaves the offset where it was.
///
/// Telegram returns an empty array whenever the long poll times out with
/// nothing to deliver, which is most of the time on a quiet bot. Advancing on
/// that would skip the next real update.
#[tokio::test]
async fn an_empty_batch_does_not_move_the_offset() {
    let server = script(vec![batch(&[10]), batch(&[]), batch(&[])]).await;
    let mut poller = LongPoller::new(client_for(&server.uri()));

    poller.next_batch().await.expect("a batch arrives");
    poller.next_batch().await.expect("an empty batch arrives");
    poller.next_batch().await.expect("another empty batch");

    assert_eq!(
        offsets(&server).await,
        vec![None, Some(11), Some(11)],
        "an empty batch must leave the offset untouched"
    );
}

/// A quiet poll ends with Telegram's answer, not with a timeout.
///
/// Telegram answers a poll without updates only once the wait it was asked for
/// is over. By default that is 30 seconds, and so is the client's own timeout,
/// which therefore has to start after the wait.
#[tokio::test]
async fn a_quiet_poll_outlasts_the_client_timeout() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex(r".*/getUpdates$"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(batch(&[]))
                .set_delay(Duration::from_secs(2)),
        )
        .mount(&server)
        .await;
    let client = client_with_timeout(&server.uri(), Duration::from_secs(1));
    let mut poller = LongPoller::new(client).timeout(2);

    let updates = poller.next_batch().await.expect("the poll is answered");

    assert!(updates.is_empty());
}

/// Out-of-order ids still advance past the last one in the batch.
///
/// The offset follows the batch's final element, not its maximum. Pinned
/// because "the highest id" is the intuitive reading and a different one.
#[tokio::test]
async fn the_offset_follows_the_last_update_in_the_batch() {
    let server = script(vec![batch(&[10, 11, 9]), batch(&[])]).await;
    let mut poller = LongPoller::new(client_for(&server.uri()));

    poller.next_batch().await.expect("a batch arrives");
    poller.next_batch().await.expect("an empty batch arrives");

    assert_eq!(
        offsets(&server).await[1],
        Some(10),
        "the offset should follow the batch's last element"
    );
}

/// One undecodable update costs only itself, not the batch around it.
///
/// Before 0.13.0 the whole batch failed to decode, and the updates either side
/// of the bad one were lost with it.
#[tokio::test]
async fn an_undecodable_update_is_skipped_and_its_neighbours_survive() {
    let mut mixed = batch(&[10, 12]);
    mixed["result"]
        .as_array_mut()
        .expect("the batch is an array")
        .insert(1, undecodable(11));
    let server = script(vec![mixed, batch(&[])]).await;
    let mut poller = LongPoller::new(client_for(&server.uri()));

    let updates = poller.next_batch().await.expect("the batch survives");
    let ids: Vec<i64> = updates.iter().map(|u| u.update_id).collect();
    assert_eq!(ids, vec![10, 12], "only the undecodable update is dropped");

    poller.next_batch().await.expect("an empty batch arrives");
    assert_eq!(offsets(&server).await, vec![None, Some(13)]);
}

/// The offset moves past an undecodable update even when it ends the batch.
///
/// Following the last *decoded* update instead would ask for the bad one again
/// on every call, forever.
#[tokio::test]
async fn the_offset_moves_past_a_trailing_undecodable_update() {
    let server = script(vec![
        json!({ "ok": true, "result": [undecodable(10)] }),
        batch(&[]),
    ])
    .await;
    let mut poller = LongPoller::new(client_for(&server.uri()));

    let updates = poller.next_batch().await.expect("the batch survives");
    assert!(updates.is_empty());

    poller.next_batch().await.expect("an empty batch arrives");
    assert_eq!(
        offsets(&server).await,
        vec![None, Some(11)],
        "the skipped update must be acknowledged"
    );
}

/// A batch with no readable `update_id` is still an error.
///
/// There is nothing to acknowledge, so skipping it would fetch the same batch
/// again immediately and spin.
#[tokio::test]
async fn a_batch_without_any_update_id_is_an_error() {
    let server = script(vec![json!({ "ok": true, "result": [{ "message": {} }] })]).await;
    let mut poller = LongPoller::new(client_for(&server.uri()));

    let outcome = poller.next_batch().await;
    assert!(
        matches!(outcome, Err(BotError::Api(rustigram_api::Error::Decode(_)))),
        "expected a decode error, got {outcome:?}"
    );
}

// ─── The polling loop ────────────────────────────────────────────────────────

/// Runs `polling()` with a deadline, since it only returns on a fatal error.
async fn poll_until_fatal(dispatcher: Dispatcher) -> Result<(), BotError> {
    tokio::time::timeout(Duration::from_secs(10), dispatcher.polling())
        .await
        .expect("polling should have hit its fatal branch and returned")
}

/// A 429 is waited out and polling continues, rather than exiting.
///
/// The rate-limited response comes first and a fatal one second, so the loop
/// terminates and the test can assert it made both calls. Exiting on the 429
/// would leave a bot silently dead after one burst of traffic.
#[tokio::test]
async fn flood_control_during_polling_waits_and_continues() {
    let server = script(vec![
        json!({
            "ok": false, "error_code": 429,
            "description": "Too Many Requests: retry after 0",
            "parameters": { "retry_after": 0 }
        }),
        json!({ "ok": false, "error_code": 400, "description": "Bad Request: fatal" }),
    ])
    .await;

    // A zero-retry client, so the second request can only come from the polling
    // loop rather than from BotClient's own flood-control retry.
    let dispatcher = Dispatcher::builder(client_without_retries(&server.uri())).build();
    let outcome = poll_until_fatal(dispatcher).await;

    assert!(outcome.is_err(), "the fatal error should end the loop");
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        2,
        "polling should have waited out the rate limit and polled again, then \
         stopped on the fatal error"
    );
}

/// A non-transient API error ends the loop rather than spinning forever.
///
/// The branch that must *not* retry. A loop that treated every error as
/// transient would hammer Telegram indefinitely on a revoked token, and the
/// only symptom would be the request rate.
#[tokio::test]
async fn a_fatal_error_ends_the_polling_loop() {
    let server = script(vec![json!({
        "ok": false, "error_code": 401, "description": "Unauthorized"
    })])
    .await;

    let dispatcher = Dispatcher::builder(client_without_retries(&server.uri())).build();
    let outcome = poll_until_fatal(dispatcher).await;

    match outcome {
        Err(BotError::Api(rustigram_api::Error::Api { error_code, .. })) => {
            assert_eq!(error_code, 401);
        }
        other => panic!("expected the 401 to surface, got {other:?}"),
    }
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "a fatal error must not be retried"
    );
}

/// A malformed body is fatal, which is the current behaviour and a real choice.
///
/// A single undecodable update is skipped, but a response that is not JSON says
/// nothing about which updates it held, so there is nothing to skip. Pinned
/// here so that changing it is deliberate rather than accidental.
#[tokio::test]
async fn a_decode_error_is_fatal() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex(r".*/getUpdates$"))
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>gateway</html>"))
        .mount(&server)
        .await;

    let dispatcher = Dispatcher::builder(client_for(&server.uri())).build();
    let outcome = poll_until_fatal(dispatcher).await;

    assert!(
        matches!(outcome, Err(BotError::Api(rustigram_api::Error::Decode(_)))),
        "a body that cannot be decoded must end the loop, got {outcome:?}"
    );
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "a decode error must not be retried"
    );
}

/// A message containing a bank card number reaches a handler.
///
/// Bot API 10.4 added this entity kind. Any user could end the polling loop by
/// typing a card number, and once undecodable updates were skipped, the message
/// was still lost. The invented kind stands for whatever Telegram adds next.
#[tokio::test]
async fn a_message_is_delivered_whatever_its_entity_kinds() {
    let server = script(vec![
        json!({ "ok": true, "result": [update_with_entity(10, "bank_card_number")] }),
        json!({ "ok": true, "result": [
            update_with_entity(11, "kind_no_bot_api_version_has")
        ] }),
        json!({ "ok": false, "error_code": 401, "description": "Unauthorized" }),
    ])
    .await;

    let (tx, mut rx) = reports();
    let dispatcher = Dispatcher::builder(client_without_retries(&server.uri()))
        .on(filters::message(), reporting(&tx, "delivered"))
        .build();
    let outcome = poll_until_fatal(dispatcher).await;

    for delivered in 0..2 {
        let arrived = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap_or_else(|_| panic!("only {delivered} of 2 messages reached a handler"));
        assert_eq!(arrived, Some("delivered"));
    }

    assert!(
        matches!(
            outcome,
            Err(BotError::Api(rustigram_api::Error::Api {
                error_code: 401,
                ..
            }))
        ),
        "only the 401 should end the loop, got {outcome:?}"
    );
    assert_eq!(offsets(&server).await, vec![None, Some(11), Some(12)]);
}

/// Polled updates are dispatched, not merely fetched.
///
/// The join between the two halves of this file. A poller that advances its
/// offset perfectly while nothing reaches a handler is a bot that reads every
/// message and answers none.
#[tokio::test]
async fn polled_updates_reach_a_handler() {
    let server = script(vec![
        batch(&[10]),
        json!({ "ok": false, "error_code": 401, "description": "Unauthorized" }),
    ])
    .await;

    let (tx, mut rx) = reports();
    let dispatcher = Dispatcher::builder(client_for(&server.uri()))
        .on(filters::message(), reporting(&tx, "dispatched"))
        .build();

    let _ = poll_until_fatal(dispatcher).await;

    let arrived = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .expect("a handler should have run within five seconds");
    assert_eq!(
        arrived,
        Some("dispatched"),
        "the polled update never reached a handler"
    );
}
