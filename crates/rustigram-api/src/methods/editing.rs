use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::pin::Pin;

use serde::de::DeserializeOwned;
use serde::Serialize;

use rustigram_types::checklist::InputChecklist;
use rustigram_types::file::{InputFile, InputMedia};
use rustigram_types::keyboard::InlineKeyboardMarkup;
use rustigram_types::message::{LinkPreviewOptions, Message, MessageEntity, ParseMode};
use rustigram_types::rich_message::InputRichMessage;
use rustigram_types::user::ChatId;

use crate::client::BotClient;
use crate::error::Result;
use crate::multipart::Attachments;

// ─── Helper macro ─────────────────────────────────────────────────────────────

/// Generates an `IntoFuture` impl that calls `BotClient::post_json`.
macro_rules! impl_into_future {
    ($builder:ty, $return_ty:ty, $method:literal) => {
        impl IntoFuture for $builder {
            type Output = Result<$return_ty>;
            type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

            fn into_future(self) -> Self::IntoFuture {
                Box::pin(async move { self.client.post_json($method, &self.params).await })
            }
        }
    };
}

/// Target identifier for inline message edits.
#[derive(Serialize)]
#[serde(untagged)]
/// Identifies the target message — either a chat message or an inline message.
pub enum EditTarget {
    /// Targets a regular chat message.
    Chat {
        /// The chat containing the message.
        chat_id: ChatId,
        /// Identifier of the message to edit.
        message_id: i64,
    },
    /// Targets an inline message sent via inline mode.
    Inline {
        /// Identifier of the inline message.
        inline_message_id: String,
    },
}

impl EditTarget {
    pub(super) fn chat(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::Chat {
            chat_id: chat_id.into(),
            message_id,
        }
    }

    pub(super) fn inline(inline_message_id: impl Into<String>) -> Self {
        Self::Inline {
            inline_message_id: inline_message_id.into(),
        }
    }
}

// The six builders that take an `EditTarget` are generic over what Telegram
// returns: the edited `Message` if it is in a chat, and `True` if it is an
// inline message. The constructor picks the type together with the target.

// ─── editMessageText ──────────────────────────────────────────────────────────

#[derive(Serialize)]
struct EditMessageTextParams {
    #[serde(flatten)]
    target: EditTarget,
    /// New text of the message; required if `rich_message` isn't specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    /// New rich content of the message; required if `text` isn't specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    rich_message: Option<InputRichMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editMessageText`](https://core.telegram.org/bots/api#editmessagetext) method.
///
/// The media of a rich message can be a `file_id`, an HTTP URL, or a new file
/// added with [`attach`](EditMessageText::attach). Telegram takes only a `file_id`
/// for an inline message.
///
/// Returns the edited [`Message`], or `true` for an inline message.
pub struct EditMessageText<R = Message> {
    client: BotClient,
    params: EditMessageTextParams,
    attachments: Attachments,
    returns: PhantomData<fn() -> R>,
}

impl EditMessageText {
    pub(crate) fn in_chat(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        text: impl Into<String>,
    ) -> Self {
        let target = EditTarget::chat(chat_id, message_id);
        Self::new(client, target, Some(text.into()), None)
    }
    /// Targets a chat message for editing with a rich message.
    pub(crate) fn in_chat_rich(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        rich_message: InputRichMessage,
    ) -> Self {
        let target = EditTarget::chat(chat_id, message_id);
        Self::new(client, target, None, Some(rich_message))
    }
    /// Uploads a new file, which the rich message refers to as `attach://<name>`.
    ///
    /// Works as [`SendRichMessage::attach`](super::sending::SendRichMessage::attach),
    /// which has an example. Plain text cannot refer to a file, so attaching one
    /// to a plain text edit is an error, and nothing is sent.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.insert(name.into(), file);
        self
    }
}

impl EditMessageText<bool> {
    pub(crate) fn inline(
        client: BotClient,
        inline_message_id: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        let target = EditTarget::inline(inline_message_id);
        Self::new(client, target, Some(text.into()), None)
    }
    /// Targets an inline message for editing with a rich message.
    pub(crate) fn inline_rich(
        client: BotClient,
        inline_message_id: impl Into<String>,
        rich_message: InputRichMessage,
    ) -> Self {
        let target = EditTarget::inline(inline_message_id);
        Self::new(client, target, None, Some(rich_message))
    }
}

impl<R> EditMessageText<R> {
    fn new(
        client: BotClient,
        target: EditTarget,
        text: Option<String>,
        rich_message: Option<InputRichMessage>,
    ) -> Self {
        Self {
            client,
            params: EditMessageTextParams {
                target,
                text,
                rich_message,
                business_connection_id: None,
                parse_mode: None,
                entities: None,
                link_preview_options: None,
                reply_markup: None,
            },
            attachments: Attachments::new(),
            returns: PhantomData,
        }
    }
    /// Sets the text parse mode (`MarkdownV2`, `HTML`, or `Markdown`).
    pub fn parse_mode(mut self, m: ParseMode) -> Self {
        self.params.parse_mode = Some(m);
        self
    }
    /// Sets custom message entities instead of using a parse mode.
    pub fn entities(mut self, e: Vec<MessageEntity>) -> Self {
        self.params.entities = Some(e);
        self
    }
    /// Configures link preview options for the edited message.
    pub fn link_preview_options(mut self, o: LinkPreviewOptions) -> Self {
        self.params.link_preview_options = Some(o);
        self
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Business connection ID for acting on behalf of a business account.
    pub fn business_connection_id(mut self, v: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(v.into());
        self
    }
}

impl<R> IntoFuture for EditMessageText<R>
where
    R: DeserializeOwned + Send + 'static,
{
    type Output = Result<R>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_with_attachments(
                    "editMessageText",
                    &self.params,
                    &self.params.rich_message,
                    self.attachments,
                )
                .await
        })
    }
}

// ─── editMessageCaption ───────────────────────────────────────────────────────

#[derive(Serialize)]
struct EditMessageCaptionParams {
    #[serde(flatten)]
    target: EditTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editMessageCaption`](https://core.telegram.org/bots/api#editmessagecaption) method.
///
/// Returns the edited [`Message`], or `true` for an inline message.
pub struct EditMessageCaption<R = Message> {
    client: BotClient,
    params: EditMessageCaptionParams,
    returns: PhantomData<fn() -> R>,
}

impl EditMessageCaption {
    pub(crate) fn in_chat(client: BotClient, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::new(client, EditTarget::chat(chat_id, message_id))
    }
}

impl EditMessageCaption<bool> {
    pub(crate) fn inline(client: BotClient, inline_message_id: impl Into<String>) -> Self {
        Self::new(client, EditTarget::inline(inline_message_id))
    }
}

impl<R> EditMessageCaption<R> {
    fn new(client: BotClient, target: EditTarget) -> Self {
        Self {
            client,
            params: EditMessageCaptionParams {
                target,
                business_connection_id: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                reply_markup: None,
            },
            returns: PhantomData,
        }
    }
    /// Sets the new caption text (0–1024 characters).
    pub fn caption(mut self, c: impl Into<String>) -> Self {
        self.params.caption = Some(c.into());
        self
    }
    /// Sets the caption parse mode (`MarkdownV2`, `HTML`, or `Markdown`).
    pub fn parse_mode(mut self, m: ParseMode) -> Self {
        self.params.parse_mode = Some(m);
        self
    }
    /// Shows the caption above the media instead of below it.
    pub fn show_caption_above_media(mut self, v: bool) -> Self {
        self.params.show_caption_above_media = Some(v);
        self
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Business connection ID for acting on behalf of a business account.
    pub fn business_connection_id(mut self, v: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(v.into());
        self
    }
    /// Special entities in the caption, in place of `parse_mode`.
    pub fn caption_entities(mut self, v: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(v);
        self
    }
}

impl_into_future!(EditMessageCaption, Message, "editMessageCaption");
impl_into_future!(EditMessageCaption<bool>, bool, "editMessageCaption");

// ─── editMessageMedia ─────────────────────────────────────────────────────────

#[derive(Serialize)]
struct EditMessageMediaParams {
    #[serde(flatten)]
    target: EditTarget,
    /// The new media content.
    media: InputMedia,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editMessageMedia`](https://core.telegram.org/bots/api#editmessagemedia) method.
///
/// Edits the media content of a message (animation, audio, document, photo, or video).
///
/// The media can be a `file_id`, an HTTP URL, or a new file added with
/// [`attach`](EditMessageMedia::attach). Telegram takes no new file for an inline
/// message.
///
/// Returns the edited [`Message`], or `true` for an inline message.
pub struct EditMessageMedia<R = Message> {
    client: BotClient,
    params: EditMessageMediaParams,
    attachments: Attachments,
    returns: PhantomData<fn() -> R>,
}

impl EditMessageMedia {
    pub(crate) fn in_chat(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        media: InputMedia,
    ) -> Self {
        Self::new(client, EditTarget::chat(chat_id, message_id), media)
    }
    /// Uploads a new file, which the media refers to as `attach://<name>`.
    ///
    /// Works as [`EditEphemeralMessageMedia::attach`], which has an example.
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.insert(name.into(), file);
        self
    }
}

impl EditMessageMedia<bool> {
    pub(crate) fn inline(
        client: BotClient,
        inline_message_id: impl Into<String>,
        media: InputMedia,
    ) -> Self {
        Self::new(client, EditTarget::inline(inline_message_id), media)
    }
}

impl<R> EditMessageMedia<R> {
    fn new(client: BotClient, target: EditTarget, media: InputMedia) -> Self {
        Self {
            client,
            params: EditMessageMediaParams {
                target,
                media,
                business_connection_id: None,
                reply_markup: None,
            },
            attachments: Attachments::new(),
            returns: PhantomData,
        }
    }
    /// Business connection ID for editing a message sent on behalf of a business account.
    pub fn business_connection_id(mut self, id: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(id.into());
        self
    }
    /// Attaches a new inline keyboard to the message.
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
}

impl<R> IntoFuture for EditMessageMedia<R>
where
    R: DeserializeOwned + Send + 'static,
{
    type Output = Result<R>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_with_attachments(
                    "editMessageMedia",
                    &self.params,
                    &self.params.media,
                    self.attachments,
                )
                .await
        })
    }
}

// ─── editMessageReplyMarkup ───────────────────────────────────────────────────

#[derive(Serialize)]
struct EditMessageReplyMarkupParams {
    #[serde(flatten)]
    target: EditTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editMessageReplyMarkup`](https://core.telegram.org/bots/api#editmessagereplymarkup) method.
///
/// Returns the edited [`Message`], or `true` for an inline message.
pub struct EditMessageReplyMarkup<R = Message> {
    client: BotClient,
    params: EditMessageReplyMarkupParams,
    returns: PhantomData<fn() -> R>,
}

impl EditMessageReplyMarkup {
    pub(crate) fn in_chat(client: BotClient, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::new(client, EditTarget::chat(chat_id, message_id))
    }
}

impl EditMessageReplyMarkup<bool> {
    pub(crate) fn inline(client: BotClient, inline_message_id: impl Into<String>) -> Self {
        Self::new(client, EditTarget::inline(inline_message_id))
    }
}

impl<R> EditMessageReplyMarkup<R> {
    fn new(client: BotClient, target: EditTarget) -> Self {
        Self {
            client,
            params: EditMessageReplyMarkupParams {
                target,
                business_connection_id: None,
                reply_markup: None,
            },
            returns: PhantomData,
        }
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Removes the inline keyboard from the message.
    pub fn remove_markup(mut self) -> Self {
        self.params.reply_markup = None;
        self
    }
    /// Business connection ID for acting on behalf of a business account.
    pub fn business_connection_id(mut self, v: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(v.into());
        self
    }
}

impl_into_future!(EditMessageReplyMarkup, Message, "editMessageReplyMarkup");
impl_into_future!(EditMessageReplyMarkup<bool>, bool, "editMessageReplyMarkup");

// ─── editEphemeralMessageText ─────────────────────────────────────────────────

#[derive(Serialize)]
struct EditEphemeralMessageTextParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    /// New text of the message; required if `rich_message` isn't specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    /// New rich content of the message; required if `text` isn't specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    rich_message: Option<InputRichMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
}

/// Builder for the [`editEphemeralMessageText`](https://core.telegram.org/bots/api#editephemeralmessagetext) method.
///
/// The media of a rich message can be a `file_id`, an HTTP URL, or a new file
/// added with [`attach`](Self::attach).
///
/// Note that it is not guaranteed that the user will receive the message edit
/// event, especially if they are offline.
pub struct EditEphemeralMessageText {
    client: BotClient,
    params: EditEphemeralMessageTextParams,
    attachments: Attachments,
}

impl EditEphemeralMessageText {
    pub(crate) fn new(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
        text: impl Into<String>,
    ) -> Self {
        Self {
            client,
            params: EditEphemeralMessageTextParams {
                chat_id: chat_id.into(),
                receiver_user_id,
                ephemeral_message_id,
                text: Some(text.into()),
                rich_message: None,
                parse_mode: None,
                entities: None,
                reply_markup: None,
                link_preview_options: None,
            },
            attachments: Attachments::new(),
        }
    }
    /// Edits the message with rich content instead of text.
    pub(crate) fn rich(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
        rich_message: InputRichMessage,
    ) -> Self {
        Self {
            client,
            params: EditEphemeralMessageTextParams {
                chat_id: chat_id.into(),
                receiver_user_id,
                ephemeral_message_id,
                text: None,
                rich_message: Some(rich_message),
                parse_mode: None,
                entities: None,
                reply_markup: None,
                link_preview_options: None,
            },
            attachments: Attachments::new(),
        }
    }
    /// Uploads a new file, which the rich message refers to as `attach://<name>`.
    ///
    /// Works as [`EditMessageText::attach`].
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.insert(name.into(), file);
        self
    }
    /// Sets the parse mode for the message text.
    pub fn parse_mode(mut self, m: ParseMode) -> Self {
        self.params.parse_mode = Some(m);
        self
    }
    /// Special entities in the message text, in place of `parse_mode`.
    pub fn entities(mut self, e: Vec<MessageEntity>) -> Self {
        self.params.entities = Some(e);
        self
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Configures link preview generation options.
    pub fn link_preview_options(mut self, v: LinkPreviewOptions) -> Self {
        self.params.link_preview_options = Some(v);
        self
    }
}

impl IntoFuture for EditEphemeralMessageText {
    type Output = Result<bool>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_with_attachments(
                    "editEphemeralMessageText",
                    &self.params,
                    &self.params.rich_message,
                    self.attachments,
                )
                .await
        })
    }
}

// ─── editEphemeralMessageCaption ──────────────────────────────────────────────

#[derive(Serialize)]
struct EditEphemeralMessageCaptionParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editEphemeralMessageCaption`](https://core.telegram.org/bots/api#editephemeralmessagecaption) method.
///
/// Note that it is not guaranteed that the user will receive the message edit
/// event, especially if they are offline.
pub struct EditEphemeralMessageCaption {
    client: BotClient,
    params: EditEphemeralMessageCaptionParams,
}

impl EditEphemeralMessageCaption {
    pub(crate) fn new(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            client,
            params: EditEphemeralMessageCaptionParams {
                chat_id: chat_id.into(),
                receiver_user_id,
                ephemeral_message_id,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                reply_markup: None,
            },
        }
    }
    /// Sets the new caption text (0–1024 characters).
    pub fn caption(mut self, c: impl Into<String>) -> Self {
        self.params.caption = Some(c.into());
        self
    }
    /// Sets the caption parse mode.
    pub fn parse_mode(mut self, m: ParseMode) -> Self {
        self.params.parse_mode = Some(m);
        self
    }
    /// Special entities in the caption, in place of `parse_mode`.
    pub fn caption_entities(mut self, e: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(e);
        self
    }
    /// Shows the caption above the media instead of below it.
    pub fn show_caption_above_media(mut self, v: bool) -> Self {
        self.params.show_caption_above_media = Some(v);
        self
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
}

impl_into_future!(
    EditEphemeralMessageCaption,
    bool,
    "editEphemeralMessageCaption"
);

#[derive(Serialize)]
struct EditEphemeralMessageMediaParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    media: InputMedia,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editEphemeralMessageMedia`](https://core.telegram.org/bots/api#editephemeralmessagemedia) method.
///
/// Note that it is not guaranteed that the user will receive the message edit
/// event, especially if they are offline.
///
/// The media can be a `file_id`, an HTTP URL, or a new file added with
/// [`attach`](Self::attach).
pub struct EditEphemeralMessageMedia {
    client: BotClient,
    params: EditEphemeralMessageMediaParams,
    attachments: Attachments,
}

impl EditEphemeralMessageMedia {
    pub(crate) fn new(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
        media: InputMedia,
    ) -> Self {
        Self {
            client,
            params: EditEphemeralMessageMediaParams {
                chat_id: chat_id.into(),
                receiver_user_id,
                ephemeral_message_id,
                media,
                reply_markup: None,
            },
            attachments: Attachments::new(),
        }
    }
    /// Attaches a reply markup (inline keyboard).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Uploads a new file, which the media refers to as `attach://<name>`.
    ///
    /// Call it once for each file: a video can also have a new thumbnail and
    /// cover, and a live photo has two files. The file must be
    /// [`InputFile::Bytes`]. A `file_id` or URL goes into the media itself.
    ///
    /// If a reference has no file, or a file has no reference, the call fails
    /// with [`Error::Serialization`](crate::Error::Serialization) and sends
    /// nothing.
    ///
    /// ```rust,no_run
    /// # async fn edit(client: rustigram_api::BotClient, chat_id: i64) -> rustigram_api::Result<()> {
    /// use rustigram_types::file::{InputFile, InputMedia, InputMediaPhoto};
    ///
    /// let photo = InputMediaPhoto {
    ///     media: "attach://chart".into(),
    ///     caption: Some("Updated".into()),
    ///     parse_mode: None,
    ///     caption_entities: None,
    ///     show_caption_above_media: None,
    ///     has_spoiler: None,
    /// };
    /// let chart = InputFile::Bytes {
    ///     filename: "chart.png".into(),
    ///     data: std::fs::read("chart.png").expect("the chart exists"),
    ///     mime_type: "image/png".into(),
    /// };
    ///
    /// client
    ///     .edit_ephemeral_message_media(chat_id, 42, 7, InputMedia::Photo(photo))
    ///     .attach("chart", chart)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn attach(mut self, name: impl Into<String>, file: InputFile) -> Self {
        self.attachments.insert(name.into(), file);
        self
    }
}

impl IntoFuture for EditEphemeralMessageMedia {
    type Output = Result<bool>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.client
                .post_with_attachments(
                    "editEphemeralMessageMedia",
                    &self.params,
                    &self.params.media,
                    self.attachments,
                )
                .await
        })
    }
}

// ─── editEphemeralMessageReplyMarkup ──────────────────────────────────────────

#[derive(Serialize)]
struct EditEphemeralMessageReplyMarkupParams {
    chat_id: ChatId,
    receiver_user_id: i64,
    ephemeral_message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editEphemeralMessageReplyMarkup`](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup) method.
///
/// Note that it is not guaranteed that the user will receive the message edit
/// event, especially if they are offline.
pub struct EditEphemeralMessageReplyMarkup {
    client: BotClient,
    params: EditEphemeralMessageReplyMarkupParams,
}

impl EditEphemeralMessageReplyMarkup {
    pub(crate) fn new(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            client,
            params: EditEphemeralMessageReplyMarkupParams {
                chat_id: chat_id.into(),
                receiver_user_id,
                ephemeral_message_id,
                reply_markup: None,
            },
        }
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Removes the inline keyboard from the message.
    pub fn remove_markup(mut self) -> Self {
        self.params.reply_markup = None;
        self
    }
}

impl_into_future!(
    EditEphemeralMessageReplyMarkup,
    bool,
    "editEphemeralMessageReplyMarkup"
);

// ─── editMessageChecklist ─────────────────────────────────────────────────────

#[derive(Serialize)]
struct EditMessageChecklistParams {
    business_connection_id: String,
    chat_id: ChatId,
    message_id: i64,
    checklist: InputChecklist,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
}

/// Builder for the [`editMessageChecklist`](https://core.telegram.org/bots/api#editmessagechecklist) method.
///
/// Business bots only — edits a checklist message sent on behalf of a connected
/// business account. Requires the `can_reply` business bot right.
pub struct EditMessageChecklist {
    client: BotClient,
    params: EditMessageChecklistParams,
}

impl EditMessageChecklist {
    pub(crate) fn new(
        client: BotClient,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        checklist: InputChecklist,
    ) -> Self {
        Self {
            client,
            params: EditMessageChecklistParams {
                business_connection_id: business_connection_id.into(),
                chat_id: chat_id.into(),
                message_id,
                checklist,
                reply_markup: None,
            },
        }
    }
    /// Attaches a new inline keyboard to the message.
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
}

impl_into_future!(EditMessageChecklist, Message, "editMessageChecklist");

// ─── approveSuggestedPost ─────────────────────────────────────────────────────

#[derive(Serialize)]
struct ApproveSuggestedPostParams {
    chat_id: i64,
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    send_date: Option<i64>,
}

/// Builder for the [`approveSuggestedPost`](https://core.telegram.org/bots/api#approvesuggestedpost) method.
///
/// Approves a suggested post in a direct messages chat.
/// Requires the `can_post_messages` administrator right in the corresponding channel.
pub struct ApproveSuggestedPost {
    client: BotClient,
    params: ApproveSuggestedPostParams,
}

impl ApproveSuggestedPost {
    pub(crate) fn new(client: BotClient, chat_id: i64, message_id: i64) -> Self {
        Self {
            client,
            params: ApproveSuggestedPostParams {
                chat_id,
                message_id,
                send_date: None,
            },
        }
    }
    /// Unix timestamp when the post will be published (not more than 30 days in the future).
    ///
    /// Omit if the send date was already specified when the post was suggested.
    pub fn send_date(mut self, ts: i64) -> Self {
        self.params.send_date = Some(ts);
        self
    }
}

impl_into_future!(ApproveSuggestedPost, bool, "approveSuggestedPost");

// ─── declineSuggestedPost ─────────────────────────────────────────────────────

#[derive(Serialize)]
struct DeclineSuggestedPostParams {
    chat_id: i64,
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    comment: Option<String>,
}

/// Builder for the [`declineSuggestedPost`](https://core.telegram.org/bots/api#declinesuggestedpost) method.
///
/// Declines a suggested post in a direct messages chat.
/// Requires the `can_manage_direct_messages` administrator right in the corresponding channel.
pub struct DeclineSuggestedPost {
    client: BotClient,
    params: DeclineSuggestedPostParams,
}

impl DeclineSuggestedPost {
    pub(crate) fn new(client: BotClient, chat_id: i64, message_id: i64) -> Self {
        Self {
            client,
            params: DeclineSuggestedPostParams {
                chat_id,
                message_id,
                comment: None,
            },
        }
    }
    /// Optional comment for the creator of the suggested post (0–128 characters).
    pub fn comment(mut self, c: impl Into<String>) -> Self {
        self.params.comment = Some(c.into());
        self
    }
}

impl_into_future!(DeclineSuggestedPost, bool, "declineSuggestedPost");

// ─── editMessageLiveLocation ──────────────────────────────────────────────────

#[derive(Serialize)]
struct EditMessageLiveLocationParams {
    #[serde(flatten)]
    target: EditTarget,
    latitude: f64,
    longitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    live_period: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    horizontal_accuracy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    heading: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    proximity_alert_radius: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
}

/// Builder for the [`editMessageLiveLocation`](https://core.telegram.org/bots/api#editmessagelivelocation) method.
///
/// Returns the edited [`Message`], or `true` for an inline message.
pub struct EditMessageLiveLocation<R = Message> {
    client: BotClient,
    params: EditMessageLiveLocationParams,
    returns: PhantomData<fn() -> R>,
}

impl EditMessageLiveLocation {
    pub(crate) fn in_chat(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        latitude: f64,
        longitude: f64,
    ) -> Self {
        let target = EditTarget::chat(chat_id, message_id);
        Self::new(client, target, latitude, longitude)
    }
}

impl EditMessageLiveLocation<bool> {
    pub(crate) fn inline(
        client: BotClient,
        inline_message_id: impl Into<String>,
        latitude: f64,
        longitude: f64,
    ) -> Self {
        let target = EditTarget::inline(inline_message_id);
        Self::new(client, target, latitude, longitude)
    }
}

impl<R> EditMessageLiveLocation<R> {
    fn new(client: BotClient, target: EditTarget, latitude: f64, longitude: f64) -> Self {
        Self {
            client,
            params: EditMessageLiveLocationParams {
                target,
                latitude,
                longitude,
                live_period: None,
                horizontal_accuracy: None,
                heading: None,
                proximity_alert_radius: None,
                reply_markup: None,
                business_connection_id: None,
            },
            returns: PhantomData,
        }
    }
    /// Sets how long the location stays live, in seconds (60–86400).
    pub fn live_period(mut self, v: u32) -> Self {
        self.params.live_period = Some(v);
        self
    }
    /// Sets the direction of movement in degrees (1–360).
    pub fn heading(mut self, v: u16) -> Self {
        self.params.heading = Some(v);
        self
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Business connection ID for acting on behalf of a business account.
    pub fn business_connection_id(mut self, v: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(v.into());
        self
    }
    /// Radius of uncertainty for the location, in metres (0–1500).
    pub fn horizontal_accuracy(mut self, v: f64) -> Self {
        self.params.horizontal_accuracy = Some(v);
        self
    }
    /// Distance for proximity alerts about the approaching member, in metres.
    pub fn proximity_alert_radius(mut self, v: u32) -> Self {
        self.params.proximity_alert_radius = Some(v);
        self
    }
}

impl_into_future!(EditMessageLiveLocation, Message, "editMessageLiveLocation");
impl_into_future!(
    EditMessageLiveLocation<bool>,
    bool,
    "editMessageLiveLocation"
);

// ─── stopMessageLiveLocation ──────────────────────────────────────────────────

#[derive(Serialize)]
struct StopMessageLiveLocationParams {
    #[serde(flatten)]
    target: EditTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboardMarkup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
}

/// Builder for the [`stopMessageLiveLocation`](https://core.telegram.org/bots/api#stopmessagelivelocation) method.
///
/// Returns the edited [`Message`], or `true` for an inline message.
pub struct StopMessageLiveLocation<R = Message> {
    client: BotClient,
    params: StopMessageLiveLocationParams,
    returns: PhantomData<fn() -> R>,
}

impl StopMessageLiveLocation {
    pub(crate) fn in_chat(client: BotClient, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::new(client, EditTarget::chat(chat_id, message_id))
    }
}

impl StopMessageLiveLocation<bool> {
    pub(crate) fn inline(client: BotClient, inline_message_id: impl Into<String>) -> Self {
        Self::new(client, EditTarget::inline(inline_message_id))
    }
}

impl<R> StopMessageLiveLocation<R> {
    fn new(client: BotClient, target: EditTarget) -> Self {
        Self {
            client,
            params: StopMessageLiveLocationParams {
                target,
                reply_markup: None,
                business_connection_id: None,
            },
            returns: PhantomData,
        }
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, m: InlineKeyboardMarkup) -> Self {
        self.params.reply_markup = Some(m);
        self
    }
    /// Business connection ID for acting on behalf of a business account.
    pub fn business_connection_id(mut self, v: impl Into<String>) -> Self {
        self.params.business_connection_id = Some(v.into());
        self
    }
}

impl_into_future!(StopMessageLiveLocation, Message, "stopMessageLiveLocation");
impl_into_future!(
    StopMessageLiveLocation<bool>,
    bool,
    "stopMessageLiveLocation"
);
