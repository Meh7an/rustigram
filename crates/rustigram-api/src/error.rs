use thiserror::Error;

/// Errors that can occur when interacting with the Telegram Bot API.
#[derive(Debug, Error)]
pub enum Error {
    /// The Telegram API returned `ok: false`.
    #[error("Telegram API error {error_code}: {description}")]
    Api {
        /// The HTTP error code returned by Telegram.
        error_code: u16,
        /// Human-readable description of the error, as the server sent it.
        ///
        /// If the server repeated the bot token, its secret part is replaced
        /// with `[REDACTED]`.
        description: String,
        /// If set, the group was migrated to a supergroup with this ID.
        migrate_to_chat_id: Option<i64>,
        /// If set, retry the request after this many seconds.
        retry_after: Option<u32>,
    },

    /// HTTP transport or network error.
    ///
    /// The request URL is removed from the inner error, because every Bot API
    /// URL contains the bot token. [`reqwest::Error::url`] returns `None`.
    #[error("HTTP error: {0}")]
    Http(#[source] reqwest::Error),

    /// Failed to serialise the request body.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// The response body could not be decoded.
    #[error("Response decode error: {0}")]
    Decode(String),

    /// Rate limit hit — caller should wait `retry_after` seconds before retrying.
    #[error("Rate limited: retry after {retry_after}s")]
    RateLimit {
        /// Number of seconds to wait before retrying.
        retry_after: u32,
    },

    /// The provided token format is invalid.
    #[error("Invalid bot token format")]
    InvalidToken,

    /// A required parameter was missing.
    #[error("Missing required parameter: {0}")]
    MissingParam(&'static str),
}

/// Describes a decode error without the value that caused it.
///
/// serde quotes a value it did not expect in full, as in
/// `invalid type: string "hello", expected i64`. Only its type is kept. The name
/// of an unknown variant stays, because Telegram chose it rather than a user,
/// and it says what this crate is missing.
///
/// Public only for `rustigram-bot`, which logs the updates it skips with it.
#[doc(hidden)]
#[must_use]
pub fn decode_reason(error: &serde_json::Error) -> String {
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

/// Written by hand rather than derived with `#[from]`, which would keep the
/// request URL and with it the bot token. Convert with `?` or this, never with
/// `Error::Http` directly.
impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error.without_url())
    }
}

impl Error {
    /// Builds [`Error::Decode`] from a `reqwest` error, without the request URL
    /// and the bot token in it.
    ///
    /// The text of a `reqwest` error does not include its cause, and only the cause
    /// says which field is wrong.
    pub(crate) fn decode(error: reqwest::Error) -> Self {
        let error = error.without_url();
        let cause = std::error::Error::source(&error).and_then(|e| e.downcast_ref());
        Self::Decode(cause.map_or_else(|| error.to_string(), decode_reason))
    }

    /// Returns `true` if this is a flood-control error (429).
    #[must_use]
    pub fn is_rate_limit(&self) -> bool {
        matches!(
            self,
            Self::RateLimit { .. }
                | Self::Api {
                    error_code: 429,
                    ..
                }
        )
    }

    /// Extracts the `retry_after` value if available.
    #[must_use]
    pub fn retry_after(&self) -> Option<u32> {
        match self {
            Self::RateLimit { retry_after } => Some(*retry_after),
            Self::Api { retry_after, .. } => *retry_after,
            _ => None,
        }
    }

    /// Returns `true` if the bot is blocked by the user.
    #[must_use]
    pub fn is_blocked(&self) -> bool {
        matches!(self, Self::Api { error_code: 403, description, .. }
            if description.contains("bot was blocked"))
    }

    /// Returns `true` if the chat was not found.
    #[must_use]
    pub fn is_chat_not_found(&self) -> bool {
        matches!(self, Self::Api { error_code: 400, description, .. }
            if description.contains("chat not found"))
    }
}

/// A specialised `Result` type for rustigram API operations.
pub type Result<T> = std::result::Result<T, Error>;
