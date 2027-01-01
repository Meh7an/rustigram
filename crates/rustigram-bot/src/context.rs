use std::sync::Arc;

use rustigram_api::methods::sending::SendMessage;
use rustigram_api::methods::widgets::AnswerWidgetQuery;
use rustigram_api::BotClient;
use rustigram_types::inline::InlineQuery;
use rustigram_types::message::Message;
use rustigram_types::update::CallbackQuery;
use rustigram_types::update::{MessageGenerationStopped, Update, UpdateKind};
use rustigram_types::user::ChatId;
use rustigram_types::widget::{SharedWidgetQuery, WidgetQuery, WidgetQueryType};

use crate::error::BotResult;

/// The context object passed to every handler.
///
/// Contains the incoming [`Update`], the [`BotClient`] (ready to make API
/// calls), and a reference to any shared bot-level state.
#[derive(Clone)]
/// The context object passed to every handler.
///
/// `Context` bundles the incoming [`Update`] with the [`BotClient`] so
/// handlers have everything they need in a single value.
///
/// # Accessing the update
///
/// ```rust,ignore
/// async fn handler(ctx: Context) -> BotResult<()> {
///     // Convenience accessors
///     let text    = ctx.text();       // message text or caption
///     let cmd     = ctx.command();    // "/start" → Some("start")
///     let chat_id = ctx.chat_id();
///     let user_id = ctx.from_id();
///
///     // Raw update for anything not covered by the helpers
///     let update = &ctx.update;
///     Ok(())
/// }
/// ```
///
/// # Sending replies
///
/// `ctx.reply(text)` is a shortcut that sends a message to the current chat
/// and automatically sets `reply_to_message_id`. It returns `None` when there is
/// nothing to reply to (e.g. inline queries and membership changes).
///
/// ```rust,ignore
/// if let Some(reply) = ctx.reply("Got it!") {
///     reply.parse_mode(ParseMode::HTML).await?;
/// }
/// ```
///
/// After a button press, [`ctx.reply_ephemeral(text)`](Context::reply_ephemeral)
/// sends a message that only the user who pressed the button can see. After a query
/// from a widget, [`ctx.answer_widget_query()`](Context::answer_widget_query) returns
/// an answer to that widget.
pub struct Context {
    /// The incoming update that triggered this handler.
    pub update: Arc<Update>,

    /// The API client — call any Bot API method directly.
    pub bot: BotClient,
}

impl Context {
    /// Creates a new `Context`.
    #[must_use]
    pub fn new(update: Update, bot: BotClient) -> Self {
        Self {
            update: Arc::new(update),
            bot,
        }
    }

    /// Returns the update ID.
    #[must_use]
    pub fn update_id(&self) -> i64 {
        self.update.update_id
    }

    /// Returns the [`Message`] from a message, edited message, channel post,
    /// business message, guest message or callback query update. Returns `None` for
    /// all other update types.
    #[must_use]
    pub fn message(&self) -> Option<&Message> {
        match &self.update.kind {
            UpdateKind::Message(m)
            | UpdateKind::EditedMessage(m)
            | UpdateKind::ChannelPost(m)
            | UpdateKind::EditedChannelPost(m)
            | UpdateKind::BusinessMessage(m)
            | UpdateKind::EditedBusinessMessage(m)
            | UpdateKind::GuestMessage(m) => Some(m),
            UpdateKind::CallbackQuery(q) => q.message.as_ref(),
            _ => None,
        }
    }

    /// Returns the chat ID from the current update as a [`ChatId`], if available.
    ///
    /// For a join request this is the chat the user wants to join, not the private
    /// chat with the user.
    ///
    /// `None` for a callback query without a message, such as one from an inline
    /// message. With
    /// [`callback_query_mode`](rustigram_api::methods::SetMySettings::callback_query_mode)
    /// set to `Auto` or `Inline`, buttons on the bot's own messages can send such
    /// queries too. [`Context::reply_ephemeral`] works without a chat.
    ///
    /// Also `None` for a query from a widget in an inline message, and for every
    /// [`SharedWidgetQuery`].
    ///
    /// For a guest message this is the chat the bot was called from. Another chat that
    /// the bot is in can have the same ID, so do not send anything to it.
    #[must_use]
    pub fn chat_id(&self) -> Option<ChatId> {
        self.update.chat_id().map(ChatId::Id)
    }

    /// Returns the ID of the user the update comes from, if available.
    ///
    /// For a change of membership this is who made the change, which can be someone
    /// else than the member.
    ///
    /// `None` when a user stopped a draft, because the update names only the
    /// chat. It is a private chat, so [`Context::chat_id`] is the user's ID.
    #[must_use]
    pub fn from_id(&self) -> Option<i64> {
        self.update.from().map(|u| u.id)
    }

    /// Returns the [`CallbackQuery`] if this is a callback query update.
    #[must_use]
    pub fn callback_query(&self) -> Option<&CallbackQuery> {
        match &self.update.kind {
            UpdateKind::CallbackQuery(q) => Some(q),
            _ => None,
        }
    }

    /// Returns the [`InlineQuery`] if this is an inline query update.
    #[must_use]
    pub fn inline_query(&self) -> Option<&InlineQuery> {
        match &self.update.kind {
            UpdateKind::InlineQuery(q) => Some(q),
            _ => None,
        }
    }

    /// Returns the [`MessageGenerationStopped`] if a user stopped a draft.
    ///
    /// Only drafts sent with `.can_stop(true)` have a stop button.
    ///
    /// ```rust,no_run
    /// use rustigram_bot::{BotResult, Context};
    ///
    /// // .on(filters::stopped_message_generation(), handler_fn(on_stop))
    /// async fn on_stop(ctx: Context) -> BotResult<()> {
    ///     if let Some(stopped) = ctx.stopped_message_generation() {
    ///         println!("stop generating draft {}", stopped.draft_id);
    ///     }
    ///     if let Some(reply) = ctx.reply("The text so far") {
    ///         reply.await?;
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn stopped_message_generation(&self) -> Option<&MessageGenerationStopped> {
        match &self.update.kind {
            UpdateKind::StoppedMessageGeneration(s) => Some(s),
            _ => None,
        }
    }

    /// Returns the [`WidgetQuery`] if a widget in one of the bot's messages sent one.
    ///
    /// Answer it within 15 seconds with [`Context::answer_widget_query`].
    ///
    /// The query can hold a signature or a transaction of the user's TON wallet.
    /// **rustigram does not verify either of them**, and a bot that trusts them
    /// unchecked can lose money. [`WidgetQueryType`] lists what to check.
    ///
    /// ```rust,no_run
    /// use rustigram_bot::{BotResult, Context};
    /// use rustigram_types::widget::WidgetQueryType;
    ///
    /// // .on(filters::widget_query(), handler_fn(on_query))
    /// async fn on_query(ctx: Context) -> BotResult<()> {
    ///     let Some(query) = ctx.widget_query() else {
    ///         return Ok(());
    ///     };
    ///     match &query.kind {
    ///         WidgetQueryType::Data(_) => println!("pressed {}", query.data),
    ///         WidgetQueryType::SentTransaction(sent) => {
    ///             // Not a payment yet: look it up in the TON blockchain first.
    ///             println!("check transaction {}", sent.msg_hash);
    ///         }
    ///         _ => {}
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn widget_query(&self) -> Option<&WidgetQuery> {
        match &self.update.kind {
            UpdateKind::WidgetQuery(q) => Some(q),
            _ => None,
        }
    }

    /// Returns the [`SharedWidgetQuery`] if a shared widget in a forwarded message
    /// sent one.
    ///
    /// Answer it within 15 seconds with [`Context::answer_widget_query`].
    ///
    /// Signatures and transactions in it are not verified either, as described for
    /// [`Context::widget_query`].
    #[must_use]
    pub fn shared_widget_query(&self) -> Option<&SharedWidgetQuery> {
        match &self.update.kind {
            UpdateKind::SharedWidgetQuery(q) => Some(q),
            _ => None,
        }
    }

    /// Returns the data a widget sent to the bot, whether the widget is shared or not.
    ///
    /// `None` for a signature, a transaction and any type of query added later. They
    /// have a `data` field too, but it must not pass for a plain button press. Read it
    /// from [`Context::widget_query`] or [`Context::shared_widget_query`].
    #[must_use]
    pub fn widget_data(&self) -> Option<&str> {
        let (kind, data) = match &self.update.kind {
            UpdateKind::WidgetQuery(q) => (&q.kind, &q.data),
            UpdateKind::SharedWidgetQuery(q) => (&q.kind, &q.data),
            _ => return None,
        };
        matches!(kind, WidgetQueryType::Data(_)).then_some(data.as_str())
    }

    /// Returns the effective text of the message — [`Message::text`] if present,
    /// falling back to [`Message::caption`].
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        self.message().and_then(|m| m.effective_text())
    }

    /// Returns the command name if the message starts with a bot command entity.
    ///
    /// The leading `/` and optional `@BotName` suffix are stripped automatically.
    /// `/start@mybot` returns `Some("start")`.
    #[must_use]
    pub fn command(&self) -> Option<&str> {
        self.message().and_then(|m| m.command())
    }

    /// Returns `true` if the current update's message is an ephemeral message.
    #[must_use]
    pub fn is_ephemeral(&self) -> bool {
        self.message()
            .is_some_and(|m| m.ephemeral_message_id.is_some())
    }

    /// Returns the ephemeral message identifier, if the current update's
    /// message is an ephemeral message.
    ///
    /// [`Context::reply`] does not use it, so what it sends is not ephemeral. To
    /// answer an ephemeral message privately, call [`BotClient::send_message`]
    /// within 15 seconds with `.receiver_user_id(..)` and
    /// `.reply_to_ephemeral(..)`. To answer a button press privately, use
    /// [`Context::reply_ephemeral`].
    #[must_use]
    pub fn ephemeral_message_id(&self) -> Option<i64> {
        self.message()?.ephemeral_message_id
    }

    /// Sends a text reply to the current chat, automatically setting
    /// `reply_to_message_id` to the incoming message.
    ///
    /// When a user stopped a draft there is no message to reply to, so the text
    /// goes to the topic the draft was in. After a query from a widget, it replies
    /// to the message with the widget. That does not answer the query itself, which
    /// [`Context::answer_widget_query`] does.
    ///
    /// **In a chat of a connected business account, the reply goes out on behalf of
    /// that account, so the customer receives it.** This holds for business messages
    /// and for presses on buttons under them. To keep a catch-all handler out of those
    /// chats, check [`Message::business_connection_id`] first.
    ///
    /// Returns `None` when the update has no associated chat, and when it only
    /// reports a change in one: a membership, a join request, a reaction, a boost or
    /// deleted business messages. A catch-all handler that replies to everything
    /// then does not post in a group because someone joined it. To write there
    /// anyway, pass [`Context::chat_id`] to [`BotClient::send_message`].
    ///
    /// Also `None` for a business message that the account itself sent, whether its
    /// owner typed it or a bot did. Telegram sends the bot what the owner types too, and
    /// such a handler would answer that in front of the customer.
    ///
    /// And `None` for a guest message, because the reply could end up in another chat
    /// with the same ID. Pass its [`guest_query_id`](Message::guest_query_id) to
    /// [`BotClient::answer_guest_query`] instead.
    pub fn reply(&self, text: impl Into<String>) -> Option<SendMessage> {
        if self.only_reports_a_change()
            || self.is_sent_by_the_business_account()
            || matches!(self.update.kind, UpdateKind::GuestMessage(_))
        {
            return None;
        }
        let chat_id = self.chat_id()?;
        let mut builder = self.bot.send_message(chat_id, text);
        let message = self.message();
        let widget_message = self.widget_query().and_then(|q| q.message_id);
        if let Some(id) = message.map(|m| m.message_id).or(widget_message) {
            builder = builder.reply_to(id);
        }
        if let Some(id) = message.and_then(|m| m.business_connection_id.as_deref()) {
            builder = builder.business_connection_id(id);
        }
        let stopped = self.stopped_message_generation();
        if let Some(thread_id) = stopped.and_then(|s| s.message_thread_id) {
            builder = builder.message_thread_id(thread_id);
        }
        Some(builder)
    }

    /// Whether the update only reports a change in its chat, which leaves nothing to
    /// reply to.
    fn only_reports_a_change(&self) -> bool {
        matches!(
            self.update.kind,
            UpdateKind::MyChatMember(_)
                | UpdateKind::ChatMember(_)
                | UpdateKind::ChatJoinRequest(_)
                | UpdateKind::MessageReaction(_)
                | UpdateKind::MessageReactionCount(_)
                | UpdateKind::ChatBoost(_)
                | UpdateKind::RemovedChatBoost(_)
                | UpdateKind::DeletedBusinessMessages(_)
        )
    }

    /// Whether the update is a message that a business account sent, whether its owner
    /// typed it or a bot did.
    ///
    /// Business chats are private chats, and the ID of a private chat is the ID of the
    /// other person in it. So a message from anyone else is from the account.
    ///
    /// A button press does not count, although the message under the button is one the
    /// account sent. There it is the customer who waits for a reply.
    fn is_sent_by_the_business_account(&self) -> bool {
        match &self.update.kind {
            UpdateKind::BusinessMessage(m) | UpdateKind::EditedBusinessMessage(m) => {
                m.sender_business_bot.is_some()
                    || m.from.as_ref().is_some_and(|from| from.id != m.chat.id)
            }
            _ => false,
        }
    }

    /// Replies to a button press with a message that only the user who pressed
    /// the button can see.
    ///
    /// Works for every callback query, with or without a message, except in
    /// channel direct messages chats. Send the reply within 15 seconds of the
    /// press. It does not answer the query, so call
    /// [`BotClient::answer_callback_query`] too, or the button keeps showing a
    /// progress bar.
    ///
    /// The request never names a chat, so do not set a receiver on the returned
    /// builder. Needs Bot API 10.4.
    ///
    /// # Errors
    ///
    /// [`Error::MissingParam`](rustigram_api::Error::MissingParam) if the update
    /// is not a callback query.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use rustigram_bot::{BotResult, Context};
    ///
    /// async fn on_press(ctx: Context) -> BotResult<()> {
    ///     if let Some(query) = ctx.callback_query() {
    ///         ctx.bot.answer_callback_query(&query.id).await?;
    ///         ctx.reply_ephemeral("Only you can see this")?.await?;
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn reply_ephemeral(&self, text: impl Into<String>) -> BotResult<SendMessage> {
        let query = self
            .callback_query()
            .ok_or(rustigram_api::Error::MissingParam(
                "callback_query_id, because the update is not a callback query",
            ))?;
        Ok(self.bot.send_ephemeral_reply(&query.id, text))
    }

    /// Answers the query a widget sent, whether the widget is shared or not.
    ///
    /// **Answer every query within 15 seconds**, also one that failed or needs no
    /// data. After that the widget gets an error. Only the widget that sent the
    /// query receives the answer, and its data stays as it is. To change that, call
    /// [`BotClient::edit_message_widget_data`] or
    /// [`BotClient::edit_shared_widget_data`].
    ///
    /// # Errors
    ///
    /// [`Error::MissingParam`](rustigram_api::Error::MissingParam) if the update
    /// is not a query from a widget.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use rustigram_bot::{BotResult, Context};
    ///
    /// // .on(filters::widget_data("time"), handler_fn(on_time))
    /// async fn on_time(ctx: Context) -> BotResult<()> {
    ///     ctx.answer_widget_query()?.data("12:30").await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn answer_widget_query(&self) -> BotResult<AnswerWidgetQuery> {
        let id = match &self.update.kind {
            UpdateKind::WidgetQuery(q) => &q.id,
            UpdateKind::SharedWidgetQuery(q) => &q.id,
            _ => {
                return Err(rustigram_api::Error::MissingParam(
                    "widget_query_id, because the update is not a query from a widget",
                )
                .into())
            }
        };
        Ok(self.bot.answer_widget_query(id))
    }

    /// Returns the Web App data from this update's message, if present.
    ///
    /// Populated when a user taps a `web_app` keyboard button that sends data
    /// directly to the bot — as opposed to launching a full TMA session.
    /// Contains the raw `data` string and the `button_text` that triggered it.
    ///
    /// For TMA session-based `initData` validation use
    /// [`rustigram_miniapp::validate_hmac`] or
    /// [`rustigram_miniapp::validate_ed25519`] on the server side.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// async fn handle_tma(ctx: Context) -> BotResult<()> {
    ///     if let Some(data) = ctx.tma_data() {
    ///         println!("button: {}, payload: {}", data.button_text, data.data);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[cfg(feature = "tma")]
    #[must_use]
    pub fn tma_data(&self) -> Option<&rustigram_types::message::WebAppData> {
        self.message()?.web_app_data.as_ref()
    }
}
