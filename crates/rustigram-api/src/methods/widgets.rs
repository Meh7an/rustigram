use std::future::{Future, IntoFuture};
use std::pin::Pin;

use serde::Serialize;

use rustigram_types::keyboard::ReplyMarkup;
use rustigram_types::message::{Message, MessageEntity, ParseMode, ReplyParameters};
use rustigram_types::user::ChatId;

use super::editing::EditTarget;
use crate::client::BotClient;
use crate::error::Result;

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

// ─── sendWidget ───────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct SendWidgetParams {
    chat_id: ChatId,
    html: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    public_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_shared: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Builder for the [`sendWidget`](https://core.telegram.org/bots/api#sendwidget) method.
///
/// A widget is a small interactive HTML document inside a message. Telegram's
/// [guide to widgets](https://core.telegram.org/bots/widgets) describes what its
/// code can do.
///
/// # Limits
///
/// - **In production, a widget can be sent only to a private chat**, and its message
///   always has protected content, so users cannot forward it. Groups and forwards
///   work on the test server only.
/// - A message with a widget cannot be copied with
///   [`copy_message`](BotClient::copy_message) or
///   [`copy_messages`](BotClient::copy_messages).
/// - The HTML is 1-32768 bytes, and at most 4096 bytes when compressed by zlib with
///   the maximum compression level. rustigram does not check this, Telegram does.
/// - Public data and chat data are 0-1024 bytes each. These are bytes, not
///   characters.
///
/// # Example
///
/// ```rust,no_run
/// # async fn example(client: rustigram_api::BotClient) -> rustigram_api::Result<()> {
/// let html = "<button onclick=\"TelegramWidget.request('add')\">Add one</button>";
/// let message = client
///     .send_widget(12345, html)
///     .caption("A counter")
///     .allow_queries(true)
///     .await?;
///
/// // Later, change what the widget in this message shows
/// client
///     .edit_message_widget_data(message.chat.id, message.message_id)
///     .chat_data("1")
///     .await?;
/// # Ok(())
/// # }
/// ```
pub struct SendWidget {
    client: BotClient,
    params: SendWidgetParams,
}

impl SendWidget {
    pub(crate) fn new(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        html: impl Into<String>,
    ) -> Self {
        Self {
            client,
            params: SendWidgetParams {
                chat_id: chat_id.into(),
                html: html.into(),
                message_thread_id: None,
                width: None,
                height: None,
                public_data: None,
                chat_data: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                allow_queries: None,
                is_shared: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                reply_parameters: None,
                reply_markup: None,
            },
        }
    }
    /// Forum topic thread ID.
    pub fn message_thread_id(mut self, id: i64) -> Self {
        self.params.message_thread_id = Some(id);
        self
    }
    /// Sets the width in logical pixels, instead of the whole width of the bubble.
    ///
    /// The app keeps it between 200 and the maximum width of the bubble.
    pub fn width(mut self, width: u32) -> Self {
        self.params.width = Some(width);
        self
    }
    /// Fixes the height, in logical pixels. The app keeps it between 50 and 600.
    pub fn height(mut self, height: u32) -> Self {
        self.params.height = Some(height);
        self
    }
    /// Sets the data that is available wherever the widget is shown, 0-1024 bytes.
    ///
    /// All messages with a shared widget have the same public data.
    pub fn public_data(mut self, data: impl Into<String>) -> Self {
        self.params.public_data = Some(data.into());
        self
    }
    /// Sets the data that belongs to this message alone, 0-1024 bytes.
    pub fn chat_data(mut self, data: impl Into<String>) -> Self {
        self.params.chat_data = Some(data.into());
        self
    }
    /// Sets the caption (0–1024 characters).
    ///
    /// Apps that cannot show widgets show the caption instead.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }
    /// Parse mode for the caption.
    pub fn parse_mode(mut self, mode: ParseMode) -> Self {
        self.params.parse_mode = Some(mode);
        self
    }
    /// Special entities in the caption, in place of `parse_mode`.
    pub fn caption_entities(mut self, entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(entities);
        self
    }
    /// Shows the caption above the widget instead of below it.
    pub fn show_caption_above_media(mut self, v: bool) -> Self {
        self.params.show_caption_above_media = Some(v);
        self
    }
    /// Lets the widget send queries to the bot.
    ///
    /// They arrive as [`WidgetQuery`](rustigram_types::widget::WidgetQuery), and have
    /// to be answered with [`BotClient::answer_widget_query`].
    pub fn allow_queries(mut self, v: bool) -> Self {
        self.params.allow_queries = Some(v);
        self
    }
    /// Creates a shared widget, which [`BotClient::send_shared_widget`] can send again.
    ///
    /// Its identifier is in [`Widget::id`](rustigram_types::widget::Widget::id) of the
    /// returned message. No method deletes a shared widget.
    pub fn is_shared(mut self, v: bool) -> Self {
        self.params.is_shared = Some(v);
        self
    }
    /// Sends the message silently — the recipient receives no notification sound.
    pub fn disable_notification(mut self, v: bool) -> Self {
        self.params.disable_notification = Some(v);
        self
    }
    /// Protects the message from being forwarded or saved.
    ///
    /// In production every widget is protected, with or without this.
    pub fn protect_content(mut self, v: bool) -> Self {
        self.params.protect_content = Some(v);
        self
    }
    /// Allows sending to large audiences at the cost of Telegram Stars.
    pub fn allow_paid_broadcast(mut self, v: bool) -> Self {
        self.params.allow_paid_broadcast = Some(v);
        self
    }
    /// Attaches a message effect (animated emoji reaction) to the message.
    pub fn message_effect_id(mut self, id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(id.into());
        self
    }
    /// Reply parameters for this message.
    pub fn reply_parameters(mut self, rp: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(rp);
        self
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> Self {
        self.params.reply_markup = Some(markup.into());
        self
    }
}

impl_into_future!(SendWidget, Message, "sendWidget");

// ─── sendSharedWidget ─────────────────────────────────────────────────────────

#[derive(Serialize)]
struct SendSharedWidgetParams {
    chat_id: ChatId,
    widget_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    show_caption_above_media: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
}

/// Builder for the [`sendSharedWidget`](https://core.telegram.org/bots/api#sendsharedwidget) method.
///
/// Sends a widget created with [`SendWidget::is_shared`] again. The HTML, the size and
/// the public data belong to the shared widget. Only the chat data and the caption
/// belong to the new message.
///
/// **In production, a widget can be sent only to a private chat**, and its message
/// always has protected content, so users cannot forward it.
pub struct SendSharedWidget {
    client: BotClient,
    params: SendSharedWidgetParams,
}

impl SendSharedWidget {
    pub(crate) fn new(
        client: BotClient,
        chat_id: impl Into<ChatId>,
        widget_id: impl Into<String>,
    ) -> Self {
        Self {
            client,
            params: SendSharedWidgetParams {
                chat_id: chat_id.into(),
                widget_id: widget_id.into(),
                message_thread_id: None,
                chat_data: None,
                caption: None,
                parse_mode: None,
                caption_entities: None,
                show_caption_above_media: None,
                disable_notification: None,
                protect_content: None,
                allow_paid_broadcast: None,
                message_effect_id: None,
                reply_parameters: None,
                reply_markup: None,
            },
        }
    }
    /// Forum topic thread ID.
    pub fn message_thread_id(mut self, id: i64) -> Self {
        self.params.message_thread_id = Some(id);
        self
    }
    /// Sets the data that belongs to this message alone, 0-1024 bytes.
    pub fn chat_data(mut self, data: impl Into<String>) -> Self {
        self.params.chat_data = Some(data.into());
        self
    }
    /// Sets the caption (0–1024 characters).
    ///
    /// Apps that cannot show widgets show the caption instead.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.params.caption = Some(caption.into());
        self
    }
    /// Parse mode for the caption.
    pub fn parse_mode(mut self, mode: ParseMode) -> Self {
        self.params.parse_mode = Some(mode);
        self
    }
    /// Special entities in the caption, in place of `parse_mode`.
    pub fn caption_entities(mut self, entities: Vec<MessageEntity>) -> Self {
        self.params.caption_entities = Some(entities);
        self
    }
    /// Shows the caption above the widget instead of below it.
    pub fn show_caption_above_media(mut self, v: bool) -> Self {
        self.params.show_caption_above_media = Some(v);
        self
    }
    /// Sends the message silently — the recipient receives no notification sound.
    pub fn disable_notification(mut self, v: bool) -> Self {
        self.params.disable_notification = Some(v);
        self
    }
    /// Protects the message from being forwarded or saved.
    ///
    /// In production every widget is protected, with or without this.
    pub fn protect_content(mut self, v: bool) -> Self {
        self.params.protect_content = Some(v);
        self
    }
    /// Allows sending to large audiences at the cost of Telegram Stars.
    pub fn allow_paid_broadcast(mut self, v: bool) -> Self {
        self.params.allow_paid_broadcast = Some(v);
        self
    }
    /// Attaches a message effect (animated emoji reaction) to the message.
    pub fn message_effect_id(mut self, id: impl Into<String>) -> Self {
        self.params.message_effect_id = Some(id.into());
        self
    }
    /// Reply parameters for this message.
    pub fn reply_parameters(mut self, rp: ReplyParameters) -> Self {
        self.params.reply_parameters = Some(rp);
        self
    }
    /// Attaches a reply markup (inline keyboard, reply keyboard, etc.).
    pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> Self {
        self.params.reply_markup = Some(markup.into());
        self
    }
}

impl_into_future!(SendSharedWidget, Message, "sendSharedWidget");

// ─── answerWidgetQuery ────────────────────────────────────────────────────────

#[derive(Serialize)]
struct AnswerWidgetQueryParams {
    widget_query_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<String>,
}

/// Builder for the [`answerWidgetQuery`](https://core.telegram.org/bots/api#answerwidgetquery) method.
///
/// **Answer every query within 15 seconds**, with or without data. After that the
/// widget gets an error, and Telegram refuses the answer.
///
/// Only the widget that sent the query receives the answer. It does not change the
/// data of the widget, which [`EditMessageWidgetData`] and [`EditSharedWidgetData`] do.
pub struct AnswerWidgetQuery {
    client: BotClient,
    params: AnswerWidgetQueryParams,
}

impl AnswerWidgetQuery {
    pub(crate) fn new(client: BotClient, widget_query_id: impl Into<String>) -> Self {
        Self {
            client,
            params: AnswerWidgetQueryParams {
                widget_query_id: widget_query_id.into(),
                data: None,
            },
        }
    }
    /// Sets the data to return to the widget, 0-1024 bytes.
    pub fn data(mut self, data: impl Into<String>) -> Self {
        self.params.data = Some(data.into());
        self
    }
}

impl_into_future!(AnswerWidgetQuery, bool, "answerWidgetQuery");

// ─── editMessageWidgetData ────────────────────────────────────────────────────

#[derive(Serialize)]
struct EditMessageWidgetDataParams {
    #[serde(flatten)]
    target: EditTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    public_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_data: Option<String>,
}

/// Builder for the [`editMessageWidgetData`](https://core.telegram.org/bots/api#editmessagewidgetdata) method.
///
/// Changes what a widget in one message knows, not its HTML, which never changes.
///
/// | To | Call |
/// |---|---|
/// | replace the data | `.chat_data("new")` |
/// | **remove** the data | `.chat_data("")`, with an empty string |
/// | **keep** the data as it is | nothing |
///
/// The same goes for `.public_data(..)`. The public data of a shared widget can be
/// changed at most once per second, and it changes in every message that shows the
/// widget.
///
/// Returns `true`, also for a message in a chat. The other edit methods return the
/// edited message there.
pub struct EditMessageWidgetData {
    client: BotClient,
    params: EditMessageWidgetDataParams,
}

impl EditMessageWidgetData {
    pub(crate) fn in_chat(client: BotClient, chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::new(client, EditTarget::chat(chat_id, message_id))
    }
    pub(crate) fn inline(client: BotClient, inline_message_id: impl Into<String>) -> Self {
        Self::new(client, EditTarget::inline(inline_message_id))
    }
    fn new(client: BotClient, target: EditTarget) -> Self {
        Self {
            client,
            params: EditMessageWidgetDataParams {
                target,
                public_data: None,
                chat_data: None,
            },
        }
    }
    /// Sets the data that is available wherever the widget is shown, 0-1024 bytes.
    ///
    /// An empty string removes it. Without this call it stays as it is.
    pub fn public_data(mut self, data: impl Into<String>) -> Self {
        self.params.public_data = Some(data.into());
        self
    }
    /// Sets the data that belongs to this message alone, 0-1024 bytes.
    ///
    /// An empty string removes it. Without this call it stays as it is.
    pub fn chat_data(mut self, data: impl Into<String>) -> Self {
        self.params.chat_data = Some(data.into());
        self
    }
}

impl_into_future!(EditMessageWidgetData, bool, "editMessageWidgetData");

// ─── editSharedWidgetData ─────────────────────────────────────────────────────

#[derive(Serialize)]
struct EditSharedWidgetDataParams {
    widget_id: String,
    public_data: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_time: Option<u32>,
}

/// Builder for the [`editSharedWidgetData`](https://core.telegram.org/bots/api#editsharedwidgetdata) method.
///
/// Changes the public data of a shared widget in every message that shows it. An
/// empty string removes the data.
///
/// **A shared widget can be edited at most once per second.** When many users act at
/// once, collect the changes and write them together.
pub struct EditSharedWidgetData {
    client: BotClient,
    params: EditSharedWidgetDataParams,
}

impl EditSharedWidgetData {
    pub(crate) fn new(
        client: BotClient,
        widget_id: impl Into<String>,
        public_data: impl Into<String>,
    ) -> Self {
        Self {
            client,
            params: EditSharedWidgetDataParams {
                widget_id: widget_id.into(),
                public_data: public_data.into(),
                cache_time: None,
            },
        }
    }
    /// Sets how long apps may cache the public data, 5-3600 seconds.
    ///
    /// The widget keeps this value for later edits. It is 30 seconds at first.
    pub fn cache_time(mut self, secs: u32) -> Self {
        self.params.cache_time = Some(secs);
        self
    }
}

impl_into_future!(EditSharedWidgetData, bool, "editSharedWidgetData");
