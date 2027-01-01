use serde::{Deserialize, Serialize};

use crate::gifts::{UniqueGift, UniqueGiftBackdropColors};
use crate::unknown::{deserialize_by_type, UnknownKind};

/// The theme of the screen for sharing a link to a user or a chat.
///
/// Telegram may add kinds, so a `match` needs a `_` arm.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum ChatShareTheme {
    /// Emoji placed on a background.
    Emoji(ChatShareThemeEmoji),
    /// A unique gift owned by the user or the chat.
    UniqueGift(Box<ChatShareThemeUniqueGift>),
    /// A theme this version of rustigram does not know.
    #[serde(untagged)]
    Unknown(UnknownKind),
}

deserialize_by_type!(ChatShareTheme {
    "emoji" => Emoji,
    "unique_gift" => UniqueGift,
});

/// A share theme with emoji placed on a background.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeEmoji {
    /// The emoji, up to six of them.
    pub emojis: Vec<EmojiType>,
    /// Identifier of the backdrop used as the background; absent if the default
    /// background is used.
    ///
    /// [`getChatShareThemeBackdrops`](https://core.telegram.org/bots/api#getchatsharethemebackdrops)
    /// returns the backdrop with this identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_backdrop_id: Option<i64>,
}

/// A share theme based on a unique gift owned by the user or the chat.
///
/// Sealed without [`Default`] for the same reason as
/// [`GiftInfo`](crate::gifts::GiftInfo).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeUniqueGift {
    /// The gift.
    pub gift: UniqueGift,
}

/// The backdrops that can be the background of a share theme.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeBackdrops {
    /// The list of backdrops.
    pub backdrops: Vec<ChatShareThemeBackdrop>,
}

/// A backdrop that can be the background of a share theme.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatShareThemeBackdrop {
    /// Unique identifier of the backdrop.
    pub id: i64,
    /// Name of the backdrop.
    pub name: String,
    /// Colors of the backdrop.
    pub colors: UniqueGiftBackdropColors,
}

/// A regular or a custom emoji.
///
/// Telegram may add kinds, so a `match` needs a `_` arm.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum EmojiType {
    /// A regular emoji.
    Emoji(EmojiTypeEmoji),
    /// A custom emoji.
    CustomEmoji(EmojiTypeCustomEmoji),
    /// An emoji of a kind this version of rustigram does not know.
    #[serde(untagged)]
    Unknown(UnknownKind),
}

deserialize_by_type!(EmojiType {
    "emoji" => Emoji,
    "custom_emoji" => CustomEmoji,
});

/// A regular emoji.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmojiTypeEmoji {
    /// The emoji.
    pub emoji: String,
}

/// A custom emoji.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmojiTypeCustomEmoji {
    /// Identifier of the custom emoji.
    ///
    /// [`getCustomEmojiStickers`](https://core.telegram.org/bots/api#getcustomemojistickers)
    /// returns the sticker.
    pub custom_emoji_id: String,
}
