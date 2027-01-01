use serde::{Deserialize, Serialize};

/// Represents a Telegram user or bot.
///
/// `#[non_exhaustive]`: build one with [`Default::default`] and assign the
/// fields you need, so that Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct User {
    /// Unique identifier for this user or bot.
    pub id: i64,

    /// `true` if this user is a bot.
    pub is_bot: bool,

    /// User's or bot's first name.
    pub first_name: String,

    /// User's or bot's last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,

    /// User's or bot's username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// IETF language tag of the user's language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,

    /// `true` if this user is a Telegram Premium user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,

    /// `true` if this user added the bot to the attachment menu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_to_attachment_menu: Option<bool>,
}

impl User {
    /// Returns a human-readable display name, preferring `first_name + last_name`.
    #[must_use]
    pub fn full_name(&self) -> String {
        match &self.last_name {
            Some(last) => format!("{} {}", self.first_name, last),
            None => self.first_name.clone(),
        }
    }

    /// Returns a `@username` mention string if available.
    #[must_use]
    pub fn mention(&self) -> Option<String> {
        at_mention(self.username.as_deref())
    }
}

impl From<BotFullInfo> for User {
    /// Keeps the four fields a [`User`] shares with [`BotFullInfo`] and drops
    /// the rest.
    fn from(bot: BotFullInfo) -> Self {
        Self {
            id: bot.id,
            is_bot: bot.is_bot,
            first_name: bot.first_name,
            username: bot.username,
            ..Self::default()
        }
    }
}

/// Full information about the bot itself, returned by
/// [`getMe`](https://core.telegram.org/bots/api#getme).
///
/// A capability the server does not mention reads as `false`: a local Bot API
/// server that predates a field never sends it.
///
/// `#[non_exhaustive]`: build one with [`Default::default`] and assign the
/// fields you need, so that Bot API field additions stay non-breaking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BotFullInfo {
    /// Unique identifier for this bot.
    pub id: i64,

    /// Always `true`.
    pub is_bot: bool,

    /// Bot's first name.
    pub first_name: String,

    /// Bot's username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// All active usernames of the bot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_usernames: Option<Vec<String>>,

    /// `true` if the bot can be added to groups.
    #[serde(default)]
    pub can_join_groups: bool,

    /// `true` if privacy mode is disabled for the bot.
    #[serde(default)]
    pub can_read_all_group_messages: bool,

    /// `true` if the bot supports guest queries from chats it is not a member of.
    #[serde(default)]
    pub supports_guest_queries: bool,

    /// `true` if the bot supports inline queries.
    #[serde(default)]
    pub supports_inline_queries: bool,

    /// Placeholder for inline queries, shown in the input field after the bot's
    /// username. `None` if the default placeholder is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_query_placeholder: Option<String>,

    /// `true` if the bot requests the location of the user with every inline query.
    #[serde(default)]
    pub needs_inline_query_location: bool,

    /// `true` if the bot can be connected to a user account to manage it.
    #[serde(default)]
    pub can_connect_to_business: bool,

    /// `true` if the bot has a main Web App.
    #[serde(default)]
    pub has_main_web_app: bool,

    /// `true` if the bot has forum topic mode enabled in private chats.
    #[serde(default)]
    pub has_topics_enabled: bool,

    /// `true` if the bot allows users to create and delete topics in private chats.
    #[serde(default)]
    pub allows_users_to_create_topics: bool,

    /// `true` if topics in private chats with the bot are shown in a sidebar.
    #[serde(default)]
    pub has_topic_sidebar: bool,

    /// `true` if other bots can be created to be controlled by the bot.
    #[serde(default)]
    pub can_manage_bots: bool,

    /// `true` if the bot supports join request queries and can be assigned to
    /// process them.
    #[serde(default)]
    pub supports_join_request_queries: bool,
}

impl BotFullInfo {
    /// Returns a `@username` mention string if available.
    #[must_use]
    pub fn mention(&self) -> Option<String> {
        at_mention(self.username.as_deref())
    }
}

impl Default for BotFullInfo {
    /// An unnamed bot with no capabilities. `is_bot` is `true`, as it always is.
    fn default() -> Self {
        Self {
            id: 0,
            is_bot: true,
            first_name: String::new(),
            username: None,
            active_usernames: None,
            can_join_groups: false,
            can_read_all_group_messages: false,
            supports_guest_queries: false,
            supports_inline_queries: false,
            inline_query_placeholder: None,
            needs_inline_query_location: false,
            can_connect_to_business: false,
            has_main_web_app: false,
            has_topics_enabled: false,
            allows_users_to_create_topics: false,
            has_topic_sidebar: false,
            can_manage_bots: false,
            supports_join_request_queries: false,
        }
    }
}

fn at_mention(username: Option<&str>) -> Option<String> {
    username.map(|name| format!("@{name}"))
}

/// Container for a user's profile photos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfilePhotos {
    /// Total number of profile pictures the target user has.
    pub total_count: u32,

    /// Requested profile pictures (in up to 4 sizes each).
    pub photos: Vec<Vec<crate::file::PhotoSize>>,
}

/// Container for a user's profile audios.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfileAudios {
    /// Total number of profile audios.
    pub total_count: u32,

    /// Requested profile audios.
    pub audios: Vec<crate::file::Audio>,
}

/// Bot command scope — defines where a specific list of commands applies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BotCommandScope {
    /// Default scope — used when no more specific scope is applicable.
    Default,
    /// Covers all private chats.
    AllPrivateChats,
    /// Covers all group and supergroup chats.
    AllGroupChats,
    /// Covers all group and supergroup chat administrators.
    AllChatAdministrators,
    /// Covers a specific chat.
    Chat {
        /// Unique identifier or username of the target chat.
        chat_id: ChatId,
    },
    /// Covers all administrators of a specific group or supergroup.
    ChatAdministrators {
        /// Unique identifier or username of the target chat.
        chat_id: ChatId,
    },
    /// Covers a specific member of a group or supergroup.
    ChatMember {
        /// Unique identifier or username of the target chat.
        chat_id: ChatId,
        /// Unique identifier of the target user.
        user_id: i64,
    },
}

/// Represents a bot command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BotCommand {
    /// Text of the command (1–32 characters, lowercase, alphanumeric + underscore).
    pub command: String,
    /// Description of the command (3–256 characters).
    pub description: String,
    /// `true` if the command sends an ephemeral message, visible only to the
    /// sender of the message and the bot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_ephemeral: Option<bool>,
}

/// Flexible chat identifier — either a numeric ID or a `@username`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatId {
    /// Numeric chat ID (can be negative for groups/channels).
    Id(i64),
    /// Chat `@username`.
    Username(String),
}

impl From<i64> for ChatId {
    fn from(id: i64) -> Self {
        Self::Id(id)
    }
}

impl From<&str> for ChatId {
    fn from(username: &str) -> Self {
        Self::Username(username.to_owned())
    }
}

impl From<String> for ChatId {
    fn from(username: String) -> Self {
        Self::Username(username)
    }
}

impl std::fmt::Display for ChatId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Id(id) => write!(f, "{id}"),
            Self::Username(u) => write!(f, "{u}"),
        }
    }
}

/// The bot's display name.
///
/// Returned by [`getMyName`](https://core.telegram.org/bots/api#getmyname).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotName {
    /// The bot's name.
    pub name: String,
}

/// The bot's description shown in the chat when the chat is empty.
///
/// Returned by [`getMyDescription`](https://core.telegram.org/bots/api#getmydescription).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotDescription {
    /// The bot's description.
    pub description: String,
}

/// The bot's short description shown on the profile page and in sharing links.
///
/// Returned by [`getMyShortDescription`](https://core.telegram.org/bots/api#getmyshortdescription).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotShortDescription {
    /// The bot's short description.
    pub short_description: String,
}

/// Represents the rights of an administrator in a chat.
///
/// Used by [`setMyDefaultAdministratorRights`](https://core.telegram.org/bots/api#setmydefaultadministratorrights)
/// and [`getMyDefaultAdministratorRights`](https://core.telegram.org/bots/api#getmydefaultadministratorrights).
///
/// ```rust
/// use rustigram_types::user::ChatAdministratorRights;
///
/// let rights = ChatAdministratorRights::new()
///     .can_delete_messages(true)
///     .can_pin_messages(true);
/// ```
///
/// `#[non_exhaustive]`: build one with [`ChatAdministratorRights::new`], so that
/// Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAdministratorRights {
    /// `true` if the user's presence in the chat is hidden.
    pub is_anonymous: bool,
    /// `true` if the administrator can access the chat event log, boost list, etc.
    pub can_manage_chat: bool,
    /// `true` if the administrator can delete messages of other users.
    pub can_delete_messages: bool,
    /// `true` if the administrator can manage video chats.
    pub can_manage_video_chats: bool,
    /// `true` if the administrator can restrict, ban, or unban chat members.
    pub can_restrict_members: bool,
    /// `true` if the administrator can promote members to administrators.
    pub can_promote_members: bool,
    /// `true` if the user is allowed to change the chat title, photo, and other settings.
    pub can_change_info: bool,
    /// `true` if the user is allowed to invite new users to the chat.
    pub can_invite_users: bool,
    /// `true` if the administrator can post stories to the chat.
    pub can_post_stories: bool,
    /// `true` if the administrator can edit stories posted by other users.
    pub can_edit_stories: bool,
    /// `true` if the administrator can delete stories posted by other users.
    pub can_delete_stories: bool,
    /// `true` if the administrator can post messages in the channel; channels only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_post_messages: Option<bool>,
    /// `true` if the administrator can edit messages of other users and pin messages; channels only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_edit_messages: Option<bool>,
    /// `true` if the user is allowed to pin messages; groups and supergroups only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_pin_messages: Option<bool>,
    /// `true` if the user is allowed to create, rename, close, and reopen forum topics; supergroups only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_topics: Option<bool>,
    /// `true` if the administrator can manage direct messages and decline suggested posts; channels only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_direct_messages: Option<bool>,
    /// `true` if the administrator can edit the tags of regular members; groups and supergroups only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_manage_tags: Option<bool>,
    /// `true` if the administrator can manage chat welcome messages, or directly send them in the case of bots.
    #[serde(default)]
    pub can_send_welcome_messages: bool,
}

impl ChatAdministratorRights {
    /// Creates a set of rights that grants none.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Hides the administrator's presence in the chat.
    #[must_use]
    pub fn is_anonymous(mut self, v: bool) -> Self {
        self.is_anonymous = v;
        self
    }

    /// Allows access to the chat event log, the boost list and similar.
    #[must_use]
    pub fn can_manage_chat(mut self, v: bool) -> Self {
        self.can_manage_chat = v;
        self
    }

    /// Allows deleting messages of other users.
    #[must_use]
    pub fn can_delete_messages(mut self, v: bool) -> Self {
        self.can_delete_messages = v;
        self
    }

    /// Allows managing video chats.
    #[must_use]
    pub fn can_manage_video_chats(mut self, v: bool) -> Self {
        self.can_manage_video_chats = v;
        self
    }

    /// Allows restricting, banning and unbanning members.
    #[must_use]
    pub fn can_restrict_members(mut self, v: bool) -> Self {
        self.can_restrict_members = v;
        self
    }

    /// Allows promoting members to administrators.
    #[must_use]
    pub fn can_promote_members(mut self, v: bool) -> Self {
        self.can_promote_members = v;
        self
    }

    /// Allows changing the chat title, photo and other settings.
    #[must_use]
    pub fn can_change_info(mut self, v: bool) -> Self {
        self.can_change_info = v;
        self
    }

    /// Allows inviting new users.
    #[must_use]
    pub fn can_invite_users(mut self, v: bool) -> Self {
        self.can_invite_users = v;
        self
    }

    /// Allows posting stories.
    #[must_use]
    pub fn can_post_stories(mut self, v: bool) -> Self {
        self.can_post_stories = v;
        self
    }

    /// Allows editing stories posted by other users.
    #[must_use]
    pub fn can_edit_stories(mut self, v: bool) -> Self {
        self.can_edit_stories = v;
        self
    }

    /// Allows deleting stories posted by other users.
    #[must_use]
    pub fn can_delete_stories(mut self, v: bool) -> Self {
        self.can_delete_stories = v;
        self
    }

    /// Allows posting messages; channels only.
    #[must_use]
    pub fn can_post_messages(mut self, v: bool) -> Self {
        self.can_post_messages = Some(v);
        self
    }

    /// Allows editing messages of other users and pinning messages; channels only.
    #[must_use]
    pub fn can_edit_messages(mut self, v: bool) -> Self {
        self.can_edit_messages = Some(v);
        self
    }

    /// Allows pinning messages; groups and supergroups only.
    #[must_use]
    pub fn can_pin_messages(mut self, v: bool) -> Self {
        self.can_pin_messages = Some(v);
        self
    }

    /// Allows managing forum topics; supergroups only.
    #[must_use]
    pub fn can_manage_topics(mut self, v: bool) -> Self {
        self.can_manage_topics = Some(v);
        self
    }

    /// Allows managing direct messages and declining suggested posts; channels only.
    #[must_use]
    pub fn can_manage_direct_messages(mut self, v: bool) -> Self {
        self.can_manage_direct_messages = Some(v);
        self
    }

    /// Allows editing the tags of regular members; groups and supergroups only.
    #[must_use]
    pub fn can_manage_tags(mut self, v: bool) -> Self {
        self.can_manage_tags = Some(v);
        self
    }

    /// Allows managing chat welcome messages, or directly sending them in the case of bots.
    #[must_use]
    pub fn can_send_welcome_messages(mut self, v: bool) -> Self {
        self.can_send_welcome_messages = v;
        self
    }
}

/// Describes the access settings of a bot.
///
/// Returned by [`getManagedBotAccessSettings`](https://core.telegram.org/bots/api#getmanagedbotaccesssettings).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotAccessSettings {
    /// `true` if only selected users can access the bot. The bot's owner can always access it.
    pub is_access_restricted: bool,

    /// The list of other users who have access to the bot if the access is restricted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_users: Option<Vec<User>>,
}
