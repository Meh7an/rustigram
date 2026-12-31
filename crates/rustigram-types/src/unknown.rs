use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// An object of a kind this version of rustigram does not know.
///
/// Telegram adds kinds to its tagged objects faster than this crate can release
/// support for them. The enums that keep growing hold such an object in their
/// `Unknown` variant, so a new kind costs a bot that one part of a message
/// instead of the whole message.
///
/// The object is kept as Telegram sent it and serialises back unchanged. Only a
/// kind that is not recognised ends up here: a known kind that cannot be decoded
/// is still an error.
///
/// ```rust
/// use rustigram_types::rich_message::RichBlock;
///
/// let block: RichBlock = serde_json::from_str(r#"{"type":"hologram","depth":3}"#)?;
/// if let RichBlock::Unknown(unknown) = &block {
///     assert_eq!(unknown.kind(), "hologram");
/// }
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct UnknownKind {
    #[serde(skip)]
    kind: String,
    payload: Value,
}

impl UnknownKind {
    pub(crate) fn new(kind: String, payload: Value) -> Self {
        Self { kind, payload }
    }

    /// The `type` Telegram sent.
    pub fn kind(&self) -> &str {
        &self.kind
    }
}

/// Reads a tagged object, returning its `type` and the whole object.
pub(crate) fn read_tagged<'de, D>(deserializer: D) -> Result<(String, Value), D::Error>
where
    D: Deserializer<'de>,
{
    let payload = Value::deserialize(deserializer)?;
    let kind = payload
        .get("type")
        .ok_or_else(|| D::Error::missing_field("type"))
        .and_then(|kind| String::deserialize(kind).map_err(D::Error::custom))?;
    Ok((kind, payload))
}

/// Implements `Deserialize` for a tagged enum with an `Unknown(UnknownKind)`
/// variant, from a list of `"type" => Variant` pairs.
///
/// `#[serde(untagged)]` on the fallback variant would do this without a list,
/// but serde then tries the fallback after *any* failure. A known kind with a
/// broken payload would come back as unknown, and the reason would be lost.
/// `#[serde(other)]` does not have that problem, but it discards the object.
///
/// A variant missing from the list decodes as unknown. The conformance tests
/// fail when that happens to a kind Telegram documents.
macro_rules! deserialize_by_type {
    (@variant $payload:ident, $variant:ident) => {
        serde::Deserialize::deserialize($payload).map(Self::$variant)
    };
    (@variant $payload:ident, $variant:ident { $($field:ident: $ty:ty),+ }) => {{
        #[derive(serde::Deserialize)]
        struct Fields {
            $($field: $ty),+
        }
        <Fields as serde::Deserialize>::deserialize($payload)
            .map(|Fields { $($field),+ }| Self::$variant { $($field),+ })
    }};
    ($name:ident {
        $($tag:literal => $variant:ident $({ $($field:ident: $ty:ty),+ $(,)? })?),+ $(,)?
    }) => {
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let (kind, payload) = $crate::unknown::read_tagged(deserializer)?;
                match kind.as_str() {
                    $($tag => $crate::unknown::deserialize_by_type!(
                        @variant payload, $variant $({ $($field: $ty),+ })?
                    ),)+
                    _ => Ok(Self::Unknown($crate::unknown::UnknownKind::new(kind, payload))),
                }
                .map_err(<D::Error as serde::de::Error>::custom::<serde_json::Error>)
            }
        }
    };
}

pub(crate) use deserialize_by_type;
