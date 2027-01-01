//! Demonstrates HTML widgets: a counter inside a message, with a button that asks
//! the bot for the next number.
//!
//! Send `/widget` to the bot in a private chat. In production, widgets work only
//! there.
//!
//! The widget cannot change its own data. Each press sends a query, the bot answers
//! with the new count, and then stores it in the message, so that the widget still
//! shows it after the app was closed.
//!
//! Run with:
//!     BOT_TOKEN=<your-token> cargo run --example widget_counter

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use rustigram::prelude::*;

/// The code of the widget. It is fixed once the message is sent.
///
/// Telegram runs it without network access. `TelegramWidget` is its only way to the
/// bot: `chatData` is what the bot stored, and `request` sends a query.
const COUNTER: &str = r#"
<p>Pressed <b id="count"></b> times</p>
<button id="add">Add one</button>
<p id="status"></p>
<script>
  const count = document.getElementById('count');
  const status = document.getElementById('status');
  const show = (value) => { count.textContent = value || '0'; };

  TelegramWidget.onEvent('chatDataChanged', () => show(TelegramWidget.chatData));
  show(TelegramWidget.chatData);

  document.getElementById('add').addEventListener('click', () => {
    status.textContent = 'Asking the bot...';
    TelegramWidget.request('add').then(
      (answer) => { show(answer.result); status.textContent = ''; },
      (error) => { status.textContent = 'No answer: ' + error.code; },
    );
  });
</script>
"#;

/// The count of each widget, by chat and message. It starts over with the bot.
///
/// A query does not say what the widget shows, and its data comes from the user's
/// device. So the bot keeps the count itself.
type Counts = Arc<Mutex<HashMap<(i64, i64), u32>>>;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    let token = std::env::var("BOT_TOKEN").expect("BOT_TOKEN not set");
    let bot = Bot::new(token)?;
    let counts = Counts::default();

    bot.dispatcher()
        .on(filters::command("widget"), handler_fn(widget_handler))
        .on(
            filters::widget_data("add"),
            handler_fn(move |ctx: Context| add_handler(ctx, counts.clone())),
        )
        .build()
        .polling()
        .await?;

    Ok(())
}

/// Sends the widget. Without `allow_queries`, its button could not reach the bot.
async fn widget_handler(ctx: Context) -> BotResult<()> {
    if let Some(chat_id) = ctx.chat_id() {
        ctx.bot
            .send_widget(chat_id, COUNTER)
            .caption("A counter")
            .allow_queries(true)
            .await?;
    }
    Ok(())
}

/// Answers a press with the new count, and then stores it in the message.
///
/// The widget waits 15 seconds for the answer, so the answer goes first.
async fn add_handler(ctx: Context, counts: Counts) -> BotResult<()> {
    let Some((chat_id, message_id)) = ctx
        .widget_query()
        .and_then(|query| Some((query.chat.as_ref()?.id, query.message_id?)))
    else {
        return Ok(());
    };

    let count = {
        let mut counts = counts.lock().unwrap_or_else(PoisonError::into_inner);
        let count = counts.entry((chat_id, message_id)).or_default();
        *count += 1;
        count.to_string()
    };

    ctx.answer_widget_query()?.data(&count).await?;
    ctx.bot
        .edit_message_widget_data(chat_id, message_id)
        .chat_data(count)
        .await?;
    Ok(())
}
