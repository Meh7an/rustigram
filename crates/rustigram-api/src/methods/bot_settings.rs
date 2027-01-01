use rustigram_types::file::{InputFile, InputProfilePhoto};

use crate::client::BotClient;
use crate::error::Result;
use crate::methods::business::{attach_profile_photo, PHOTO_ATTACHMENT};
use rustigram_types::keyboard::MenuButton;
use rustigram_types::user::{
    BotCommand, BotCommandScope, BotDescription, BotName, BotShortDescription,
    ChatAdministratorRights, ChatId,
};
use serde::Serialize;
use std::future::{Future, IntoFuture};
use std::pin::Pin;

// ─── Helper macro ─────────────────────────────────────────────────────────────

/// Generates an `IntoFuture` impl that calls `BotClient::post_json`.
macro_rules! impl_into_future {
    ($builder:ident, $return_ty:ty, $method:literal) => {
        impl IntoFuture for $builder {
            type Output = Result<$return_ty>;
            type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

            fn into_future(self) -> Self::IntoFuture {
                Box::pin(async move { self.client.post_json($method, &self.params).await })
            }
        }
    };
}

// ─── setMyCommands ────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct SetMyCommandsParams {
    commands: Vec<BotCommand>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<BotCommandScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`setMyCommands`](https://core.telegram.org/bots/api#setmycommands) method.
pub struct SetMyCommands {
    client: BotClient,
    params: SetMyCommandsParams,
}

impl SetMyCommands {
    pub(crate) fn new(client: BotClient, commands: Vec<BotCommand>) -> Self {
        Self {
            client,
            params: SetMyCommandsParams {
                commands,
                scope: None,
                language_code: None,
            },
        }
    }
    /// Restricts these commands to a specific scope (chat type or individual chat).
    pub fn scope(mut self, s: BotCommandScope) -> Self {
        self.params.scope = Some(s);
        self
    }
    /// Sets the language code for localised command lists (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(SetMyCommands, bool, "setMyCommands");

// ─── deleteMyCommands ─────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct DeleteMyCommandsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<BotCommandScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`deleteMyCommands`](https://core.telegram.org/bots/api#deletemycommands) method.
///
/// Deletes the bot's command list for the given scope and language.
/// After deletion, higher-level commands will be shown to affected users.
pub struct DeleteMyCommands {
    client: BotClient,
    params: DeleteMyCommandsParams,
}

impl DeleteMyCommands {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Restricts deletion to a specific scope.
    pub fn scope(mut self, s: BotCommandScope) -> Self {
        self.params.scope = Some(s);
        self
    }
    /// Restricts deletion to a specific language code (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(DeleteMyCommands, bool, "deleteMyCommands");

// ─── getMyCommands ────────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct GetMyCommandsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<BotCommandScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`getMyCommands`](https://core.telegram.org/bots/api#getmycommands) method.
pub struct GetMyCommands {
    client: BotClient,
    params: GetMyCommandsParams,
}

impl GetMyCommands {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Restricts the list of retrieved commands to a specific scope (chat type or individual chat).
    pub fn scope(mut self, s: BotCommandScope) -> Self {
        self.params.scope = Some(s);
        self
    }
    /// The language code for localised command lists (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(GetMyCommands, Vec<BotCommand>, "getMyCommands");

// ─── setMyName ────────────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct SetMyNameParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`setMyName`](https://core.telegram.org/bots/api#setmyname) method.
pub struct SetMyName {
    client: BotClient,
    params: SetMyNameParams,
}

impl SetMyName {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Sets the new bot name (up to 64 characters).
    pub fn name(mut self, n: impl Into<String>) -> Self {
        self.params.name = Some(n.into());
        self
    }
    /// Sets the language code for localised bot names (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(SetMyName, bool, "setMyName");

// ─── getMyName ────────────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct GetMyNameParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`getMyName`](https://core.telegram.org/bots/api#getmyname) method.
pub struct GetMyName {
    client: BotClient,
    params: GetMyNameParams,
}

impl GetMyName {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// The language code for the localised bot name to retrieve (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(GetMyName, BotName, "getMyName");

// ─── setMyDescription ─────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct SetMyDescriptionParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`setMyDescription`](https://core.telegram.org/bots/api#setmydescription) method.
pub struct SetMyDescription {
    client: BotClient,
    params: SetMyDescriptionParams,
}

impl SetMyDescription {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Sets the new bot description shown on the profile page (up to 512 characters).
    pub fn description(mut self, d: impl Into<String>) -> Self {
        self.params.description = Some(d.into());
        self
    }
    /// Sets the language code for localised bot descriptions (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(SetMyDescription, bool, "setMyDescription");

// ─── getMyDescription ─────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct GetMyDescriptionParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`getMyDescription`](https://core.telegram.org/bots/api#getmydescription) method.
pub struct GetMyDescription {
    client: BotClient,
    params: GetMyDescriptionParams,
}

impl GetMyDescription {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// The language code for the localised bot description to retrieve (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(GetMyDescription, BotDescription, "getMyDescription");

// ─── setMyShortDescription ────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct SetMyShortDescriptionParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    short_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`setMyShortDescription`](https://core.telegram.org/bots/api#setmyshortdescription) method.
///
/// The short description is shown on the bot's profile page and sent with
/// sharing links. Up to 120 characters; omit to remove the localised value.
pub struct SetMyShortDescription {
    client: BotClient,
    params: SetMyShortDescriptionParams,
}

impl SetMyShortDescription {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Sets the short description (0–120 characters). Omit to remove the dedicated value.
    pub fn short_description(mut self, d: impl Into<String>) -> Self {
        self.params.short_description = Some(d.into());
        self
    }
    /// Sets the language code for the localised short description (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(SetMyShortDescription, bool, "setMyShortDescription");

// ─── getMyShortDescription ────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct GetMyShortDescriptionParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    language_code: Option<String>,
}

/// Builder for the [`getMyShortDescription`](https://core.telegram.org/bots/api#getmyshortdescription) method.
pub struct GetMyShortDescription {
    client: BotClient,
    params: GetMyShortDescriptionParams,
}

impl GetMyShortDescription {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// The language code for the localised short description to retrieve (IETF tag, e.g. `"en"`).
    pub fn language_code(mut self, lc: impl Into<String>) -> Self {
        self.params.language_code = Some(lc.into());
        self
    }
}

impl_into_future!(
    GetMyShortDescription,
    BotShortDescription,
    "getMyShortDescription"
);

// ─── setMySettings ────────────────────────────────────────────────────────────

/// How the bot receives [`CallbackQuery`](rustigram_types::update::CallbackQuery)
/// updates for buttons on its own messages.
///
/// Without a `message` in the query, `ctx.chat_id()` and `ctx.reply(..)` in
/// `rustigram-bot` return `None`. `ctx.reply_ephemeral(..)` still works, because
/// it needs no chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum CallbackQueryMode {
    /// The query always has a `message`, even one the bot cannot access.
    Default,
    /// The query has an `inline_message_id` instead of a `message` the bot cannot
    /// access. A message that has just been deleted can still arrive as a
    /// `message`.
    Auto,
    /// The query always has an `inline_message_id` and never a `message`.
    Inline,
}

#[derive(Serialize, Default)]
struct SetMySettingsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    supports_inline_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inline_query_placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    needs_inline_query_location: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inline_feedback_share_denominator: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    can_join_groups: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    can_read_all_group_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    can_connect_to_business: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    can_manage_bots: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    supports_guest_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    supports_join_request_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_topics_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allows_users_to_create_topics: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_topic_sidebar: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    can_communicate_with_bots: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    callback_query_mode: Option<CallbackQueryMode>,
}

/// Builder for the [`setMySettings`](https://core.telegram.org/bots/api#setmysettings) method.
///
/// Changes only the settings that are set here. The rest stay as they are.
///
/// `getMe` returns the current value of most of them, but not of
/// `inline_feedback_share_denominator`, `can_communicate_with_bots` and
/// `callback_query_mode`.
///
/// ```rust,no_run
/// # async fn configure(client: rustigram_api::BotClient) -> rustigram_api::Result<()> {
/// client
///     .set_my_settings()
///     .supports_inline_queries(true)
///     .inline_query_placeholder("Search for a song")
///     .await?;
/// # Ok(())
/// # }
/// ```
pub struct SetMySettings {
    client: BotClient,
    params: SetMySettingsParams,
}

impl SetMySettings {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Turns inline mode on or off.
    pub fn supports_inline_queries(mut self, v: bool) -> Self {
        self.params.supports_inline_queries = Some(v);
        self
    }
    /// Sets the placeholder shown in the input field after the bot's username.
    /// An empty string restores the default one.
    pub fn inline_query_placeholder(mut self, p: impl Into<String>) -> Self {
        self.params.inline_query_placeholder = Some(p.into());
        self
    }
    /// Sets whether every inline query asks for the user's location.
    pub fn needs_inline_query_location(mut self, v: bool) -> Self {
        self.params.needs_inline_query_location = Some(v);
        self
    }
    /// Sets how many chosen inline results the bot receives: 1 out of `v`.
    ///
    /// Must be `1`, `10`, `100` or `1000`, or `0` to receive none.
    pub fn inline_feedback_share_denominator(mut self, v: u32) -> Self {
        self.params.inline_feedback_share_denominator = Some(v);
        self
    }
    /// Sets whether the bot can be added to groups.
    pub fn can_join_groups(mut self, v: bool) -> Self {
        self.params.can_join_groups = Some(v);
        self
    }
    /// Pass `true` to turn privacy mode off, or `false` to turn it on.
    pub fn can_read_all_group_messages(mut self, v: bool) -> Self {
        self.params.can_read_all_group_messages = Some(v);
        self
    }
    /// Sets whether users can connect the bot to their account to manage it.
    pub fn can_connect_to_business(mut self, v: bool) -> Self {
        self.params.can_connect_to_business = Some(v);
        self
    }
    /// Sets whether other bots can be created for this bot to control.
    pub fn can_manage_bots(mut self, v: bool) -> Self {
        self.params.can_manage_bots = Some(v);
        self
    }
    /// Sets whether the bot gets guest queries from chats it is not a member of.
    pub fn supports_guest_queries(mut self, v: bool) -> Self {
        self.params.supports_guest_queries = Some(v);
        self
    }
    /// Sets whether the bot can be assigned to process join request queries.
    pub fn supports_join_request_queries(mut self, v: bool) -> Self {
        self.params.supports_join_request_queries = Some(v);
        self
    }
    /// Turns forum topics in private chats with the bot on or off.
    pub fn has_topics_enabled(mut self, v: bool) -> Self {
        self.params.has_topics_enabled = Some(v);
        self
    }
    /// Sets whether users can create and delete topics in private chats with the bot.
    pub fn allows_users_to_create_topics(mut self, v: bool) -> Self {
        self.params.allows_users_to_create_topics = Some(v);
        self
    }
    /// Sets whether topics in private chats with the bot are shown in a sidebar.
    pub fn has_topic_sidebar(mut self, v: bool) -> Self {
        self.params.has_topic_sidebar = Some(v);
        self
    }
    /// Sets whether the bot can communicate with other bots in groups, private
    /// chats and through business accounts.
    pub fn can_communicate_with_bots(mut self, v: bool) -> Self {
        self.params.can_communicate_with_bots = Some(v);
        self
    }
    /// Sets how the bot receives callback queries from buttons on its own messages.
    ///
    /// With [`Auto`](CallbackQueryMode::Auto) and [`Inline`](CallbackQueryMode::Inline),
    /// a query can arrive without a `message`, and so without a chat. Handlers
    /// that read one have to expect that. See [`CallbackQueryMode`].
    pub fn callback_query_mode(mut self, mode: CallbackQueryMode) -> Self {
        self.params.callback_query_mode = Some(mode);
        self
    }
}

impl_into_future!(SetMySettings, bool, "setMySettings");

// ─── setMyDefaultAdministratorRights ─────────────────────────────────────────

#[derive(Serialize, Default)]
struct SetMyDefaultAdministratorRightsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    rights: Option<ChatAdministratorRights>,
    #[serde(skip_serializing_if = "Option::is_none")]
    for_channels: Option<bool>,
}

/// Builder for the [`setMyDefaultAdministratorRights`](https://core.telegram.org/bots/api#setmydefaultadministratorrights) method.
///
/// Sets the default administrator rights suggested to users when the bot is
/// added as an administrator. Pass `None` rights to clear the defaults.
pub struct SetMyDefaultAdministratorRights {
    client: BotClient,
    params: SetMyDefaultAdministratorRightsParams,
}

impl SetMyDefaultAdministratorRights {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Sets the new default administrator rights. Omit to clear the current defaults.
    pub fn rights(mut self, r: ChatAdministratorRights) -> Self {
        self.params.rights = Some(r);
        self
    }
    /// Pass `true` to change defaults for channels; otherwise changes group/supergroup defaults.
    pub fn for_channels(mut self, v: bool) -> Self {
        self.params.for_channels = Some(v);
        self
    }
}

impl_into_future!(
    SetMyDefaultAdministratorRights,
    bool,
    "setMyDefaultAdministratorRights"
);

// ─── getMyDefaultAdministratorRights ─────────────────────────────────────────

#[derive(Serialize, Default)]
struct GetMyDefaultAdministratorRightsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    for_channels: Option<bool>,
}

/// Builder for the [`getMyDefaultAdministratorRights`](https://core.telegram.org/bots/api#getmydefaultadministratorrights) method.
pub struct GetMyDefaultAdministratorRights {
    client: BotClient,
    params: GetMyDefaultAdministratorRightsParams,
}

impl GetMyDefaultAdministratorRights {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Pass `true` to get default administrator rights for channels;
    /// otherwise returns defaults for groups and supergroups.
    pub fn for_channels(mut self, v: bool) -> Self {
        self.params.for_channels = Some(v);
        self
    }
}

impl_into_future!(
    GetMyDefaultAdministratorRights,
    ChatAdministratorRights,
    "getMyDefaultAdministratorRights"
);

// ─── getChatMenuButton ────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct GetChatMenuButtonParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
}

/// Builder for the [`getChatMenuButton`](https://core.telegram.org/bots/api#getchatmenubutton) method.
pub struct GetChatMenuButton {
    client: BotClient,
    params: GetChatMenuButtonParams,
}

impl GetChatMenuButton {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Restricts the menu button query to a specific private chat.
    pub fn chat_id(mut self, id: impl Into<ChatId>) -> Self {
        self.params.chat_id = Some(id.into());
        self
    }
}

impl_into_future!(GetChatMenuButton, MenuButton, "getChatMenuButton");

// ─── setChatMenuButton ────────────────────────────────────────────────────────

#[derive(Serialize, Default)]
struct SetChatMenuButtonParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    menu_button: Option<MenuButton>,
}

/// Builder for the [`setChatMenuButton`](https://core.telegram.org/bots/api#setchatmenubutton) method.
///
/// Changes the bot's menu button in a private chat, or the default menu button.
/// Omit `chat_id` to change the default; omit `menu_button` to reset to `MenuButtonDefault`.
pub struct SetChatMenuButton {
    client: BotClient,
    params: SetChatMenuButtonParams,
}

impl SetChatMenuButton {
    pub(crate) fn new(client: BotClient) -> Self {
        Self {
            client,
            params: Default::default(),
        }
    }
    /// Targets a specific private chat. Omit to change the default menu button.
    pub fn chat_id(mut self, id: i64) -> Self {
        self.params.chat_id = Some(id);
        self
    }
    /// Sets the new menu button. Omit to reset to `MenuButtonDefault`.
    pub fn menu_button(mut self, btn: MenuButton) -> Self {
        self.params.menu_button = Some(btn);
        self
    }
}

impl_into_future!(SetChatMenuButton, bool, "setChatMenuButton");

// ─── logOut ───────────────────────────────────────────────────────────────────

/// Builder for the [`logOut`](https://core.telegram.org/bots/api#logout) method.
///
/// Logs out from the cloud Bot API server. Must be called before running the
/// bot locally. After a successful call the bot cannot log back in to the cloud
/// server for 10 minutes.
pub struct LogOut {
    client: BotClient,
}

impl LogOut {
    pub(crate) fn new(client: BotClient) -> Self {
        Self { client }
    }
}

impl IntoFuture for LogOut {
    type Output = Result<bool>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_json("logOut", &serde_json::json!({}))
                .await
        })
    }
}

// ─── close ────────────────────────────────────────────────────────────────────

/// Builder for the [`close`](https://core.telegram.org/bots/api#close) method.
///
/// Closes the bot instance before moving it to another local server. Delete
/// the webhook before calling this to prevent the bot from restarting.
/// Returns error 429 in the first 10 minutes after launch.
pub struct Close {
    client: BotClient,
}

impl Close {
    pub(crate) fn new(client: BotClient) -> Self {
        Self { client }
    }
}

impl IntoFuture for Close {
    type Output = Result<bool>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move { self.client.post_json("close", &serde_json::json!({})).await })
    }
}

// ─── setMyProfilePhoto ────────────────────────────────────────────────────────

#[derive(Serialize)]
struct SetMyProfilePhotoParams {
    photo: InputProfilePhoto,
}

/// Builder for the [`setMyProfilePhoto`](https://core.telegram.org/bots/api#setmyprofilephoto) method (Bot API 9.4).
///
/// Changes the profile photo of the bot. The photo has to be a new file, added
/// with [`upload`](Self::upload).
pub struct SetMyProfilePhoto {
    client: BotClient,
    params: SetMyProfilePhotoParams,
    upload: Option<InputFile>,
}

impl SetMyProfilePhoto {
    pub(crate) fn new(client: BotClient, photo: InputProfilePhoto) -> Self {
        Self {
            client,
            params: SetMyProfilePhotoParams { photo },
            upload: None,
        }
    }

    /// The photo's own bytes.
    ///
    /// Profile photos cannot be reused, so Telegram refuses a `file_id` or an
    /// HTTP URL. The [`InputProfilePhoto`] given to the constructor says whether
    /// the photo is static or animated, and its reference is rewritten to point
    /// at this upload.
    #[must_use]
    pub fn upload(mut self, file: InputFile) -> Self {
        self.params.photo = attach_profile_photo(self.params.photo);
        self.upload = Some(file);
        self
    }
}

impl IntoFuture for SetMyProfilePhoto {
    type Output = Result<bool>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            match self.upload {
                Some(file) => {
                    let form =
                        crate::multipart::form_with_file(&self.params, PHOTO_ATTACHMENT, file)?;
                    self.client.post_multipart("setMyProfilePhoto", form).await
                }
                None => {
                    self.client
                        .post_json("setMyProfilePhoto", &self.params)
                        .await
                }
            }
        })
    }
}

// ─── removeMyProfilePhoto ─────────────────────────────────────────────────────

/// Builder for the [`removeMyProfilePhoto`](https://core.telegram.org/bots/api#removemyprofilephoto) method (Bot API 9.4).
///
/// Removes the current profile photo of the bot. Requires no parameters.
pub struct RemoveMyProfilePhoto {
    client: BotClient,
}

impl RemoveMyProfilePhoto {
    pub(crate) fn new(client: BotClient) -> Self {
        Self { client }
    }
}

impl IntoFuture for RemoveMyProfilePhoto {
    type Output = Result<bool>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_json("removeMyProfilePhoto", &serde_json::json!({}))
                .await
        })
    }
}

// ─── replaceManagedBotToken ───────────────────────────────────────────────────

#[derive(Serialize)]
struct ReplaceManagedBotTokenParams {
    user_id: i64,
}

/// Builder for the [`replaceManagedBotToken`](https://core.telegram.org/bots/api#replacemanagedbottoken) method (Bot API 9.6).
///
/// Revokes the current token of a managed bot and generates a new one.
/// Returns the new token as a `String`.
pub struct ReplaceManagedBotToken {
    client: BotClient,
    params: ReplaceManagedBotTokenParams,
}

impl ReplaceManagedBotToken {
    pub(crate) fn new(client: BotClient, user_id: i64) -> Self {
        Self {
            client,
            params: ReplaceManagedBotTokenParams { user_id },
        }
    }
}

impl_into_future!(ReplaceManagedBotToken, String, "replaceManagedBotToken");

// ─── getManagedBotToken ───────────────────────────────────────────────────────

#[derive(Serialize)]
struct GetManagedBotTokenParams {
    user_id: i64,
}

/// Builder for the [`getManagedBotToken`](https://core.telegram.org/bots/api#getmanagedbottoken) method (Bot API 9.6).
pub struct GetManagedBotToken {
    client: BotClient,
    params: GetManagedBotTokenParams,
}

impl GetManagedBotToken {
    pub(crate) fn new(client: BotClient, user_id: i64) -> Self {
        Self {
            client,
            params: GetManagedBotTokenParams { user_id },
        }
    }
}

impl_into_future!(GetManagedBotToken, String, "getManagedBotToken");

// ─── getManagedBotAccessSettings ─────────────────────────────────────────────

#[derive(serde::Serialize)]
struct GetManagedBotAccessSettingsParams {
    user_id: i64,
}

/// Builder for the [`getManagedBotAccessSettings`](https://core.telegram.org/bots/api#getmanagedbotaccesssettings) method (Bot API 9.7).
///
/// Returns the access settings of a managed bot.
pub struct GetManagedBotAccessSettings {
    client: BotClient,
    params: GetManagedBotAccessSettingsParams,
}

impl GetManagedBotAccessSettings {
    pub(crate) fn new(client: BotClient, user_id: i64) -> Self {
        Self {
            client,
            params: GetManagedBotAccessSettingsParams { user_id },
        }
    }
}

impl IntoFuture for GetManagedBotAccessSettings {
    type Output = crate::error::Result<rustigram_types::user::BotAccessSettings>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_json("getManagedBotAccessSettings", &self.params)
                .await
        })
    }
}

// ─── setManagedBotAccessSettings ─────────────────────────────────────────────

#[derive(serde::Serialize)]
struct SetManagedBotAccessSettingsParams {
    user_id: i64,
    is_access_restricted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    added_user_ids: Option<Vec<i64>>,
}

/// Builder for the [`setManagedBotAccessSettings`](https://core.telegram.org/bots/api#setmanagedbotaccesssettings) method (Bot API 9.7).
///
/// Changes the access settings of a managed bot.
pub struct SetManagedBotAccessSettings {
    client: BotClient,
    params: SetManagedBotAccessSettingsParams,
}

impl SetManagedBotAccessSettings {
    pub(crate) fn new(client: BotClient, user_id: i64, is_access_restricted: bool) -> Self {
        Self {
            client,
            params: SetManagedBotAccessSettingsParams {
                user_id,
                is_access_restricted,
                added_user_ids: None,
            },
        }
    }

    /// Up to 10 user IDs who will have access to the bot in addition to its owner.
    /// Ignored if `is_access_restricted` is `false`.
    pub fn added_user_ids(mut self, ids: Vec<i64>) -> Self {
        self.params.added_user_ids = Some(ids);
        self
    }
}

impl IntoFuture for SetManagedBotAccessSettings {
    type Output = crate::error::Result<bool>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_json("setManagedBotAccessSettings", &self.params)
                .await
        })
    }
}
