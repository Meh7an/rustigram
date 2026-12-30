use rustigram_api::methods::updates::GetUpdatesParams;
use rustigram_api::{BotClient, Error};
use rustigram_types::update::Update;
use serde_json::Value;
use tracing::{debug, error};

use crate::error::{BotError, BotResult};

/// Long-polling update source.
///
/// Maintains an internal `offset` so each call to [`LongPoller::next_batch`]
/// only returns unseen updates. Uses a 30-second server-side timeout.
pub struct LongPoller {
    client: BotClient,
    offset: i64,
    timeout: u32,
    limit: u8,
    allowed_updates: Option<Vec<String>>,
}

impl LongPoller {
    /// Creates a new `LongPoller` with sensible defaults.
    pub fn new(client: BotClient) -> Self {
        Self {
            client,
            offset: 0,
            timeout: 30,
            limit: 100,
            allowed_updates: None,
        }
    }

    /// Overrides the long-poll server-side timeout (seconds).
    pub fn timeout(mut self, secs: u32) -> Self {
        self.timeout = secs;
        self
    }

    /// Restricts the update types to receive.
    pub fn allowed_updates(mut self, types: Vec<impl Into<String>>) -> Self {
        self.allowed_updates = Some(types.into_iter().map(Into::into).collect());
        self
    }

    /// Fetches the next batch of updates from the Telegram API.
    ///
    /// This call blocks for up to `timeout` seconds if no updates are
    /// available (long polling). On success, the internal offset is
    /// automatically advanced.
    ///
    /// An update this version cannot decode — typically one using something
    /// from a newer Bot API — is logged as an error, acknowledged, and left out
    /// of the returned batch. The updates around it are returned as usual, so
    /// the batch can be empty even though Telegram delivered something.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, if the response is not valid
    /// JSON, or if no update in a non-empty batch has a readable `update_id`.
    pub async fn next_batch(&mut self) -> BotResult<Vec<Update>> {
        let params = GetUpdatesParams {
            offset: (self.offset != 0).then_some(self.offset),
            limit: Some(self.limit),
            timeout: Some(self.timeout),
            allowed_updates: self.allowed_updates.clone(),
        };

        let raw: Vec<Value> = self
            .client
            .post_json("getUpdates", &params)
            .await
            .map_err(BotError::Api)?;

        if raw.is_empty() {
            return Ok(Vec::new());
        }

        // Taken from the raw batch, so a skipped update is acknowledged too.
        // Without an id there is nothing to acknowledge, and carrying on would
        // fetch the same batch again immediately.
        let last_id = raw.iter().rev().find_map(update_id).ok_or_else(|| {
            BotError::Api(Error::Decode(
                "no update in the batch has a readable update_id".to_owned(),
            ))
        })?;
        self.offset = last_id + 1;

        let received = raw.len();
        let updates: Vec<Update> = raw.into_iter().filter_map(decode_or_skip).collect();
        debug!(
            "Polled {} updates, skipped {}, next offset: {}",
            received,
            received - updates.len(),
            self.offset
        );

        Ok(updates)
    }
}

/// Reads `update_id` from an update that has not been decoded yet.
fn update_id(raw: &Value) -> Option<i64> {
    raw.get("update_id").and_then(Value::as_i64)
}

/// Decodes one update, or logs why it was skipped and returns `None`.
///
/// Only the decode error is logged, not the payload, which can hold a user's
/// message.
fn decode_or_skip(raw: Value) -> Option<Update> {
    let id = update_id(&raw);
    match serde_json::from_value(raw) {
        Ok(update) => Some(update),
        Err(e) => {
            match id {
                Some(id) => error!("Skipped update {}, which could not be decoded: {}", id, e),
                None => error!("Skipped an update without a readable update_id: {}", e),
            }
            None
        }
    }
}
