use rustigram_types::update::Update;
use serde_json::Value;
use tracing::error;

/// An update as Telegram sent it, before it is decoded.
///
/// Both update sources receive this instead of an [`Update`], so that one they
/// cannot decode can still be skipped by its id.
pub(super) type RawUpdate = Value;

/// Reads `update_id` from an update that has not been decoded yet.
pub(super) fn update_id(raw: &RawUpdate) -> Option<i64> {
    raw.get("update_id").and_then(Value::as_i64)
}

/// Decodes one update, or logs why it was skipped and returns `None`.
///
/// Neither the payload nor any value from it is logged, since either can hold a
/// user's message.
pub(super) fn decode_or_skip(raw: RawUpdate) -> Option<Update> {
    let id = update_id(&raw);
    match serde_json::from_value(raw) {
        Ok(update) => Some(update),
        Err(e) => {
            let reason = reason(&e);
            match id {
                Some(id) => error!(
                    "Skipped update {}, which could not be decoded: {}",
                    id, reason
                ),
                None => error!("Skipped an update without a readable update_id: {}", reason),
            }
            None
        }
    }
}

/// Describes a decode error without the value that caused it.
///
/// serde quotes a value it did not expect in full, as in
/// `invalid type: string "hello", expected i64`. Only its type is kept. The name
/// of an unknown variant stays, because Telegram chose it rather than a user,
/// and it says what this crate is missing.
fn reason(error: &serde_json::Error) -> String {
    let message = error.to_string();
    let Some((problem @ ("invalid type" | "invalid value"), detail)) = message.split_once(": ")
    else {
        return message;
    };
    // Split at the last match, because the value can contain this text too.
    let Some((received, expected)) = detail.rsplit_once(", expected ") else {
        return problem.to_owned();
    };
    let received_type = received
        .split(['"', '`'])
        .next()
        .unwrap_or_default()
        .trim_end();
    format!("{problem}: {received_type}, expected {expected}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The logged reason for an update whose message has `field` set to `value`.
    fn reason_for(field: &str, value: Value) -> String {
        let mut raw = json!({
            "update_id": 1,
            "message": {
                "message_id": 1, "date": 1_700_000_000,
                "chat": { "id": 42, "type": "private" }
            }
        });
        raw["message"][field] = value;
        let error = serde_json::from_value::<Update>(raw)
            .expect_err("the field has the wrong type, so the update must not decode");
        reason(&error)
    }

    /// A user's text never reaches the log, whatever it contains.
    ///
    /// The last text imitates the end of serde's own message, which is where the
    /// value is cut out.
    #[test]
    fn a_reason_never_quotes_the_rejected_value() {
        for text in [
            "my secret",
            "my `secret`",
            "my \"secret\"",
            "my secret: here",
            "my secret, expected secret",
        ] {
            assert_eq!(
                reason_for("date", json!(text)),
                "invalid type: string, expected i64",
                "for the text {text:?}"
            );
        }

        assert_eq!(
            reason_for("text", json!(4242)),
            "invalid type: integer, expected a string"
        );
        assert_eq!(
            reason_for("text", json!(42.5)),
            "invalid type: floating point, expected a string"
        );
    }

    /// What is wrong with the update still shows, or the log line is no help.
    #[test]
    fn a_reason_without_a_value_is_kept_whole() {
        assert_eq!(
            reason_for("chat", json!({ "type": "private" })),
            "missing field `id`"
        );
        assert_eq!(
            reason_for("text", json!({ "secret": "my secret" })),
            "invalid type: map, expected a string"
        );
    }
}
