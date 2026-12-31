//! Demonstrates ephemeral messages: replies to a button press that only the
//! user who pressed the button can see, even inside a group chat.
//!
//! Add the bot to a group and send `/secret` there. The bot does not have to be
//! an administrator.
//!
//! Run with:
//!     BOT_TOKEN=<your-token> cargo run --example ephemeral_message

use std::time::Duration;

use rustigram::prelude::*;
use rustigram::types::message::{EphemeralMessageParameters, Message};
use rustigram::types::rich_message::InputRichMessage;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    let token = std::env::var("BOT_TOKEN").expect("BOT_TOKEN not set");
    let bot = Bot::new(token)?;

    bot.dispatcher()
        .on(filters::command("secret"), handler_fn(secret_handler))
        .on(filters::callback_data("reveal"), handler_fn(reveal_handler))
        .on(
            filters::callback_data("replace"),
            handler_fn(replace_handler),
        )
        .build()
        .polling()
        .await?;

    Ok(())
}

/// Posts a normal, visible-to-everyone message with two buttons.
async fn secret_handler(ctx: Context) -> BotResult<()> {
    let markup = InlineKeyboardMarkup::new()
        .row(vec![InlineKeyboardButton::callback(
            "Send me a secret",
            "reveal",
        )])
        .row(vec![InlineKeyboardButton::callback(
            "Show a secret here",
            "replace",
        )]);

    if let Some(chat_id) = ctx.chat_id() {
        ctx.bot
            .send_message(chat_id, "Tap a button below.")
            .reply_markup(markup)
            .await?;
    }
    Ok(())
}

/// Sends a new message to whoever tapped the button.
///
/// Telegram accepts the reply for 15 seconds after the tap. The query has to be
/// answered as well, or the button keeps showing a progress bar.
async fn reveal_handler(ctx: Context) -> BotResult<()> {
    let Some(query) = ctx.callback_query() else {
        return Ok(());
    };
    ctx.bot.answer_callback_query(&query.id).await?;

    let secret = ctx.reply_ephemeral("This is just between us.")?.await?;
    edit_then_delete(&ctx, &secret).await
}

/// Shows the reply in place of the message with the buttons, for whoever tapped
/// one. Everyone else still sees the original.
async fn replace_handler(ctx: Context) -> BotResult<()> {
    let Some(query) = ctx.callback_query() else {
        return Ok(());
    };
    ctx.bot.answer_callback_query(&query.id).await?;

    let in_place =
        EphemeralMessageParameters::reply(&query.id).replace_callback_query_message(true);
    let secret = ctx
        .reply_ephemeral("Only you see this instead of the buttons.")?
        .ephemeral_message_parameters(in_place)
        .await?;
    edit_then_delete(&ctx, &secret).await
}

/// Edits an ephemeral message after three seconds, and deletes it after three
/// more.
///
/// An ephemeral message has no ordinary message ID. It is edited and deleted by
/// its chat, its receiver and its own kind of ID.
async fn edit_then_delete(ctx: &Context, message: &Message) -> BotResult<()> {
    let (Some(user_id), Some(ephemeral_id)) = (ctx.from_id(), message.ephemeral_message_id) else {
        return Ok(());
    };
    let chat_id = message.chat.id;

    tokio::time::sleep(Duration::from_secs(3)).await;
    ctx.bot
        .edit_ephemeral_message_rich_text(
            chat_id,
            user_id,
            ephemeral_id,
            InputRichMessage::from_markdown("Still **just between us**, and gone in 3 seconds."),
        )
        .await?;

    tokio::time::sleep(Duration::from_secs(3)).await;
    ctx.bot
        .delete_ephemeral_message(chat_id, user_id, ephemeral_id)
        .await?;

    Ok(())
}
