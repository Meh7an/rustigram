# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.15.0...rustigram-v0.16.0) - 2027-01-02

Changes how `TmaInitData` in `rustigram-miniapp` checks a Mini App login. If you do not
use that extractor, you can upgrade from 0.15.0 without changing anything.

If you do use it, please upgrade: in 0.15.0 and older, a copied login works forever,
unless your handler checks its age.

### Breaking

**`TmaInitData` in `rustigram-miniapp` refuses `initData` older than 24 hours with a
`401`.** Before, it never checked the age, so anyone who got hold of one valid string
could use it forever. **Your code still compiles, so check this one yourself.** The age
is counted from when the user opened the Mini App: someone who keeps it open for more
than a day has to open it again.

To change the limit, add the new `InitDataMaxAge` to your router:

```rust
let app = Router::new()
    .route("/tma", post(tma_handler))
    .layer(InitDataMaxAge::from_secs(7 * 24 * 60 * 60)) // a week
    .layer(BotTokenLayer(BotToken(token)));
```

To turn the check off, as before this release, use `InitDataMaxAge::unlimited()` there
instead. Only do that if your handler checks `auth_date` itself.

`validate_hmac` and `validate_ed25519` still only check the age if you set
`max_age_secs`.

**`TmaInitData` needs the real bot token.** It now always checks the `hash` field,
which is made with the token. Before, it checked the `signature` field when there was
one, and that only takes the bot ID. **Your code still compiles, so check what you give
to `BotTokenLayer`:** with a made-up or revoked token, every request now gets a `401`.
A service that does not have the token can call `validate_ed25519` itself.

When the check fails, the error is now `InvalidHmac`, never `InvalidSignature`.

### Fixed

**`TmaInitData` accepts `initData` from Telegram's test environment.** Before, a Mini
App opened there got a `401`, because the extractor only knew the production key for the
`signature` field. Give `BotTokenLayer` the token of your test bot. There is nothing
else to set. This has been tested with a real login from the test environment.

## [0.15.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.14.0...rustigram-v0.15.0) - 2027-01-02

Supports Bot API 10.5, up from 10.2: widgets, bot settings, buttons and files in
rich messages, private replies to button presses, TON wallets and more.

Most of the breaking changes are structs that can no longer be written as a
literal. Each has a constructor now, and later Bot API versions can add fields to
them without breaking your code again.

**Read the "Changed" section too, above all if your bot is connected to a business
account.** Those changes compile without an error but make your bot act differently.

### Breaking

**Keyboards are built with constructors.** `InlineKeyboardMarkup`,
`InlineKeyboardButton` and `ReplyKeyboardMarkup` are now `#[non_exhaustive]`. If you
already use `InlineKeyboardMarkup::new()` and `InlineKeyboardButton::callback(..)`,
nothing changes for you.

```rust
// before
InlineKeyboardMarkup { inline_keyboard: vec![vec![button]] }
InlineKeyboardButton { text: "Pay".into(), pay: Some(true), url: None, /* ten more */ }
ReplyKeyboardMarkup {
    keyboard: vec![vec![KeyboardButton::text("Yes")]],
    resize_keyboard: Some(true),
    is_persistent: None, /* three more */
}
// after
InlineKeyboardMarkup::new().row(vec![button])
InlineKeyboardButton::pay("Pay")
ReplyKeyboardMarkup::new()
    .row(vec![KeyboardButton::text("Yes")])
    .resize_keyboard(true)
```

There is one constructor for each action a button can have. `.style(..)` and
`.icon_custom_emoji_id(..)` are set separately.

**`getMe` returns a `BotFullInfo` instead of a `User`.** What the bot can do is a
plain `bool`, and there is no `full_name()`, because a bot has no last name.

```rust
// before
let me: User = client.get_me().await?;
if me.supports_inline_queries == Some(true) { enable_inline(); }
// after
let me = client.get_me().await?;
if me.supports_inline_queries { enable_inline(); }
let me: User = me.into(); // where you still need a `User`
```

**`User` loses the ten fields that only `getMe` filled:** `can_join_groups`,
`can_read_all_group_messages`, `supports_inline_queries`, `can_connect_to_business`,
`has_main_web_app`, `has_topics_enabled`, `allows_users_to_create_topics`,
`can_manage_bots`, `supports_guest_queries` and `supports_join_request_queries`.

```rust
// before: always `None` for the sender of a message
let groups = message.from.and_then(|user| user.can_join_groups);
// after: ask the bot itself
let groups = client.get_me().await?.can_join_groups;
```

**Edits of inline messages return `true` instead of a message.** Telegram does not
send the message back, so these calls edited it and then returned a decode error.
This affects the `edit_inline_message_*` methods and
`stop_inline_message_live_location`.

```rust
// before: edits the message, and always returns an error
let edited: Message = client.edit_inline_message_text(id, "New text").await?;
// after
client.edit_inline_message_text(id, "New text").await?;
```

**Replies, entities and inline results are built with constructors.**
`ReplyParameters`, `MessageEntity` and `InlineQueryResultArticle` are now
`#[non_exhaustive]`.

```rust
// before
ReplyParameters { message_id: Some(42), quote: Some("part".into()), chat_id: None, /* seven more */ }
MessageEntity { kind: MessageEntityKind::Bold, offset: 0, length: 5, url: None, /* five more */ }
InlineQueryResultArticle {
    id: "1".into(),
    title: "Greeting".into(),
    input_message_content: InputMessageContent::Text(InputTextMessageContent {
        message_text: "Hello!".into(),
        parse_mode: None, /* two more */
    }),
    reply_markup: None, /* five more */
}
// after
ReplyParameters::new(42).quote("part")
MessageEntity::new(MessageEntityKind::Bold, 0, 5)
InlineQueryResultArticle::new("1", "Greeting", InputTextMessageContent::new("Hello!"))
```

**So are locations, administrator rights and tables in rich messages.** `Location`,
`ChatAdministratorRights` and `InputRichBlockTable` are now `#[non_exhaustive]`.

```rust
// before
Location { latitude: 41.0, longitude: 29.0, horizontal_accuracy: None, /* three more */ }
ChatAdministratorRights { can_delete_messages: true, ..Default::default() }
InputRichBlockTable { cells, is_bordered: Some(true), is_striped: None, caption: None }
// after
Location::new(41.0, 29.0)
ChatAdministratorRights::new().can_delete_messages(true)
InputRichBlockTable::new(cells).is_bordered(true)
```

**The zoom and size of a map in a rich message are optional.** `InputRichBlockMap` is
`#[non_exhaustive]` too.

```rust
// before
InputRichBlockMap { location, zoom: 15, width: 600, height: 400, caption: None }
// after
InputRichBlockMap::new(location).zoom(15).size(600, 400)
```

**Three types that a bot only receives are now `#[non_exhaustive]`:** `TextQuote`,
`ChatMemberAdministrator` and `RichBlockTable`. You only notice this if you build
them, for example in tests. All three have `Default` now.

```rust
// before
let quote = TextQuote { text: "part".into(), position: 0, entities: None, is_manual: None };
// after
let mut quote = TextQuote::default();
quote.text = "part".into();
```

**A `match` on `InputRichBlock`, `InputRichMessageMediaKind` or
`InputMessageContent` needs a `_` arm.** Building one is unchanged.

```rust
// before
match &media.media {
    InputRichMessageMediaKind::Photo(photo) => check(&photo.media),
    InputRichMessageMediaKind::Video(video) => check(&video.media),
    /* one arm for each other kind */
}
// after
match &media.media {
    InputRichMessageMediaKind::Photo(photo) => check(&photo.media),
    InputRichMessageMediaKind::Video(video) => check(&video.media),
    /* one arm for each other kind */
    _ => {} // a kind added after this release
}
```

**Five setters are gone, because Telegram does not have these parameters:**
`direct_messages_topic_id` on `send_poll`, `send_game` and `send_checklist`, and
`suggested_post_parameters` on `send_poll` and `send_checklist`.

```rust
// before
client.send_poll(chat_id, "Lunch?", options).direct_messages_topic_id(7).await?;
// after
client.send_poll(chat_id, "Lunch?", options).await?;
```

**`MediaSendOptions` is private.** No public function took or returned it, so there
is nothing to use in its place.

### Changed

None of these breaks your build.

**`ctx.reply` in a chat of a connected business account now writes to the customer.**
It sends the reply on behalf of that account, both for a message and for a press on a
button under one. Before, such a reply failed, or went to the bot's own chat with that
person. **If your bot replies to everything, it now answers the customers of that
account.** To keep a handler out of those chats:

```rust
if ctx.message().is_some_and(|m| m.business_connection_id.is_some()) {
    return Ok(());
}
```

If you added the connection by hand, you can drop that:

```rust
// before
let connection = ctx.message().and_then(|m| m.business_connection_id.clone());
if let (Some(reply), Some(id)) = (ctx.reply("Hello"), connection) {
    reply.business_connection_id(id).await?;
}
// after
if let Some(reply) = ctx.reply("Hello") {
    reply.await?;
}
```

`ctx.reply` returns `None` for a business message that the account itself sent, whether
its owner typed it or a bot did. Telegram sends those to the bot too. To answer the
owner anyway:

```rust
let connection = ctx.message().and_then(|m| m.business_connection_id.clone());
if let (Some(chat_id), Some(id)) = (ctx.chat_id(), connection) {
    ctx.bot.send_message(chat_id, "Noted").business_connection_id(id).await?;
}
```

**`ctx.message()`, `ctx.text()` and `ctx.command()` work for guest messages, and
`ctx.reply` returns `None` for them.** This only affects bots that support guest
queries. Filters such as `filters::command(..)`, `filters::text(..)` and
`filters::private()` now match these messages as well, but `filters::message()` still
does not. The chat ID of a guest message can be the same as that of another chat your
bot is in, so **do not send anything to it**. Answer with `answer_guest_query`, and
give guest messages a route of their own before the others:

```rust
let guest = filter_fn(|ctx| matches!(ctx.update.kind, UpdateKind::GuestMessage(_)));
bot.dispatcher()
    .on(guest, handler_fn(on_guest))
    .on(filters::command("start"), handler_fn(start))

async fn on_guest(ctx: Context) -> BotResult<()> {
    if let Some(id) = ctx.message().and_then(|m| m.guest_query_id.as_deref()) {
        let text = InputTextMessageContent::new("Hello!");
        let article = InlineQueryResultArticle::new("1", "Greeting", text);
        ctx.bot.answer_guest_query(id, InlineQueryResult::Article(article)).await?;
    }
    Ok(())
}
```

**`ctx.chat_id()` and `ctx.from_id()` return what every update names.** Code that runs
when they are `Some` now also runs for these updates:

- `chat_id()`: `my_chat_member`, `chat_member`, `chat_join_request`,
  `message_reaction`, `message_reaction_count`, `chat_boost`, `removed_chat_boost` and
  `deleted_business_messages`
- `from_id()`: the first four of those, `chosen_inline_result`, `managed_bot`,
  `business_connection` and `purchased_paid_media`

`ctx.reply` still returns `None` for the eight updates with a chat, so a handler that
replies to everything does not post in a group because someone joined it.

```rust
// when the bot is added to a group
if let Some(chat_id) = ctx.chat_id() {
    ctx.bot.send_message(chat_id, "Thanks for adding me").await?;
}
```

**Ephemeral messages are sent the way Bot API 10.3 asks for.** The setters
`.receiver_user_id(..)` and `.callback_query_id(..)` stay, and now fill the new
`ephemeral_message_parameters`.

- **If you run a local Bot API server, update it to 10.3 or newer first.** An older one
  does not know the new parameter and may show the message to the whole chat
- `.callback_query_id(..)` without `.receiver_user_id(..)` now sends a private reply to
  whoever pressed the button. Needs Bot API 10.4

**An `attach://` name without a file is an error before anything is sent.** This
applies to albums, paid media, media edits and rich messages, where such a request used
to go out without the file.

**`StoryAreaPosition` is now called `AreaPosition`,** as in Bot API 10.4. The old name
still works, with a deprecation warning.

### Added

**Widgets** (Bot API 10.4). A message can contain a small HTML page that asks your bot
for data. In production, Telegram allows them only in private chats for now, and it refused
them for both bots we tried, with `INPUT_MEDIA_WIDGET_NOT_ALLOWED`. On the test server they
work. The `widget_counter` example is a complete bot.

```rust
client.send_widget(chat_id, html).caption("A counter").allow_queries(true).await?;

// .on(filters::widget_data("add"), handler_fn(on_add))
async fn on_add(ctx: Context) -> BotResult<()> {
    // within 15 seconds, or the widget gets an error
    ctx.answer_widget_query()?.data("1").await?;
    Ok(())
}
```

- Send and edit: `send_widget`, `send_shared_widget`, `edit_message_widget_data`,
  `edit_inline_message_widget_data` and `edit_shared_widget_data`
- Receive: `filters::widget_query()`, `filters::shared_widget_query()`,
  `filters::widget_data(..)` and `filters::widget_data_prefix(..)`, with
  `ctx.widget_query()`, `ctx.shared_widget_query()` and `ctx.widget_data()`
- `widget` on `Message` and `ExternalReplyInfo`, and `InputWidgetMessageContent` and
  `InputSharedWidgetMessageContent` for inline results, which Telegram does not accept
  in production yet

**rustigram does not verify a signature or a transaction from a widget.** Check it
yourself before you give anything in return:

```rust
// .on(filters::widget_query(), handler_fn(on_wallet))
async fn on_wallet(ctx: Context) -> BotResult<()> {
    let Some(query) = ctx.widget_query() else { return Ok(()) };
    if let WidgetQueryType::SentTransaction(sent) = &query.kind {
        // look it up in the TON blockchain before you treat it as a payment
        check_transaction(&sent.msg_hash).await;
    }
    Ok(())
}
```

**Private replies to button presses** (Bot API 10.4). Only the user who pressed the
button sees the message. This also works for a button on an inline message, which has no
chat.

```rust
ctx.reply_ephemeral("Only you can see this")?.await?;
```

- `client.send_ephemeral_reply(query_id, text)` does the same outside a handler, and
  `.ephemeral_reply(query_id)` turns any of the 14 methods that can send an ephemeral
  message into such a reply. `send_rich_message` is one of them for the first time
- `EphemeralMessageParameters` can show the message in place of the one with the button,
  with `.replace_callback_query_message(true)` (10.3)
- Edits of ephemeral messages can upload a file with `.attach(name, file)`, change to a
  rich message with `edit_ephemeral_message_rich_text`, and move the caption with
  `.show_caption_above_media(true)` (10.3)

**Buttons, files and expandable quotes in rich messages** (Bot API 10.3 to 10.5). A
press on a button arrives as a normal callback query.

```rust
let row = InputRichBlockButtons::new(vec![
    RichMessageButton::callback("Buy", "buy:42").style(RichMessageButtonStyle::Success),
    RichMessageButton::callback("Details", "details:42"),
]);
let message = InputRichMessage::from_blocks(vec![InputRichBlock::Buttons(row)]);
client.send_rich_message(chat_id, message).await?;
```

- `.attach(name, file)` on `send_rich_message`, `edit_message_rich_text` and
  `edit_ephemeral_message_rich_text` uploads new files. The media refers to one as
  `attach://name`. Telegram does not document whether the last of the three takes a new
  file
- `RichTextButton`, `RichTextTonAddress`, `InputRichBlockDocument`,
  `InputRichBlockExpandableBlockQuotation`, compact tables, and documents in the `media`
  list. Received blocks of these kinds used to arrive as `Unknown`
- Quotes from rich messages: `TextQuote.rich_texts` and
  `ReplyParameters::quote_rich_texts(..)`
- A `&str` or `String` converts into `RichText`

**Bot settings** (Bot API 10.5). What you do not set stays as it is.

```rust
client.set_my_settings().can_join_groups(false).await?;
```

With `.callback_query_mode(CallbackQueryMode::Auto)` or `Inline`, button presses on the
bot's own messages can arrive without a `message`. Then `ctx.chat_id()` and `ctx.reply`
return `None`, and `ctx.reply_ephemeral` still works.

**Users can stop a message that is being generated** (Bot API 10.3).
`.can_stop(true)` on `send_message_draft` and `send_rich_message_draft` shows a stop
button, and `.keep_on_stop(true)` keeps the draft for a moment after it is pressed.

```rust
// .on(filters::stopped_message_generation(), handler_fn(on_stop))
async fn on_stop(ctx: Context) -> BotResult<()> {
    if let Some(stopped) = ctx.stopped_message_generation() {
        cancel(stopped.draft_id);
    }
    if let Some(reply) = ctx.reply("The text so far") {
        reply.await?;
    }
    Ok(())
}
```

**TON wallets and share themes** (Bot API 10.4). `ChatFullInfo` has `ton_wallet_card` and
`share_theme`, and `client.get_chat_share_theme_backdrops()` lists the backgrounds of a
theme. Amounts are strings in the smallest units.

```rust
let chat = client.get_chat(user_id).await?;
if let Some(card) = &chat.ton_wallet_card {
    println!("{} holds {}", card.address, card.amount);
}
```

**A keyboard can be passed to `.reply_markup(..)` as it is.** Wrapping it in
`ReplyMarkup` still works.

```rust
// before
client.send_message(chat_id, "Choose").reply_markup(ReplyMarkup::InlineKeyboard(markup)).await?;
// after
client.send_message(chat_id, "Choose").reply_markup(markup).await?;
```

**Also new:**

- Disabled buttons, with `InlineKeyboardButton::disabled("Sold out")`, and
  `.force_reply(true)` on both keyboards (10.3)
- Service messages on `Message`: `community_chat_joined` (10.3), `paid_messages_waived`
  and `ton_wallet_transfer` (10.4)
- `get_unique_gift` and `delete_business_account_gift` (10.4)
- `.custom_description_parse_mode(..)` and `.custom_description_entities(..)` on
  `verify_user` and `verify_chat` (10.4)
- `can_send_welcome_messages` on `promote_chat_member`, `ChatAdministratorRights` and
  `ChatMemberAdministrator` (10.3)
- `WriteAccessAllowed.inviter` (10.5), and `text`, `entities` and `is_private` on
  `UniqueGiftInfo` (10.3)
- `Community`, `AreaPosition` and `UniqueGiftBackdropColors` have `Default`

### Fixed

**A quiet polling bot no longer logs a network error every 33 seconds.** With default
settings, every long poll without updates timed out just before Telegram answered, and the
bot then paused for 3 seconds. No updates were lost. The timeout of `ClientConfig` now starts
after the time that `getUpdates` asks Telegram to wait, so a lost connection is noticed after
60 seconds instead of 30. `client.get_updates().timeout(..)` had the same problem.

**`send_media_group`, `send_paid_media` and `edit_message_media` can upload files.** They
accepted `attach://` names but had no way to send the file.

```rust
client.send_media_group(chat_id, media).attach("first", first).attach("second", second).await?;
```

**`set_my_profile_photo` works.** Telegram takes only a new file there, and the method had
no way to send one.

```rust
// before: sent the description without the photo
client.set_my_profile_photo(photo).await?;
// after
client.set_my_profile_photo(photo).upload(file).await?;
```

**An error about a reply that cannot be read says what is wrong.** `Error::Decode` now has
the reason, without the value, which could be a private message:

```text
before: Response decode error: error decoding response body
after:  Response decode error: missing field `chat` at line 1 column 52
```

**Media in a block of a rich message is sent with its `type`.** The Bot API requires it, and
animation, audio, photo, video and voice note blocks left it out.

**`send_game`, `send_checklist` and `edit_message_checklist` accept a `@username`** as the
chat. They took only a number.

**The README example for a pre-checkout query compiles.** It called a method that does not
exist.

### Notes

- **This release supports Bot API 10.5.** The number in brackets after a feature is the
  version that added it, which matters if you run a local Bot API server.
- **These have been tested on Telegram itself:** sending ephemeral messages, new files in
  rich messages, `ctx.reply` to a customer of a business account, reading a wallet card,
  and, on the test server, widgets.
- **The rest of what is new has only been tested against a mock server**, built from
  Telegram's documentation. That includes guest messages and share themes. If something
  does not work, please [open an issue](https://github.com/meh7an/rustigram/issues).
- There are no new dependencies, and the minimum Rust version is still 1.75.

## [0.14.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.13.0...rustigram-v0.14.0) - 2026-12-31

A message no longer gets lost because Telegram put something new in it. Your bot
receives the message, and only the new part is marked as unknown. There is one
breaking change: a `match` on some enums now needs a `_` arm.

### Breaking

**A `match` on these 13 enums needs a `_` arm.** Telegram keeps adding to them,
so they are now `#[non_exhaustive]`, and most have a new `Unknown` variant:

- `MessageEntityKind`, `ChatType`, `ButtonStyle`, `StickerType`, `MaskPoint` and
  `PollType`
- `RichBlock`, `RichTextNode`, `MessageOrigin`, `PaidMedia`, `BackgroundType` and
  `BackgroundFill`
- `UpdateKind`, which has no `Unknown` variant

```rust
// before
match chat.kind {
    ChatType::Private => greet(),
    ChatType::Group | ChatType::Supergroup => announce(),
    ChatType::Channel => {}
}
// after
match chat.kind {
    ChatType::Private => greet(),
    ChatType::Group | ChatType::Supergroup => announce(),
    ChatType::Channel => {}
    _ => {} // a type added after this release, as `ChatType::Unknown(name)`
}
```

You only have to do this once. Later additions to these enums will not break your
code.

### Added

**Bank card numbers and TON addresses are recognised in messages.** Telegram
marks both since Bot API 10.4. They are the new `MessageEntityKind::BankCardNumber`
and `MessageEntityKind::TonAddress`.

**The first 12 enums above have an `Unknown` variant** for a kind this version
does not know. In the first group it holds the name Telegram sent, and in the
second an `UnknownKind`:

```rust
match &block {
    RichBlock::Unknown(unknown) => println!("skipped a {} block", unknown.kind()),
    _ => render(&block),
}
```

If you send the value back to Telegram, it goes back unchanged.

### Fixed

**A message with something new in it is delivered.** One entity, rich block or
button style that rustigram did not know made the whole message unreadable. Bots
that use polling skipped it, and bots that use a webhook rejected it. Any user
could cause this by sending a bank card number. The message now arrives, with the
new part as `Unknown`.

**A webhook bot no longer receives the same unreadable update again and again.**
The server answered such an update with 422, so Telegram kept sending it. It is
now logged as an error with its `update_id` and answered with 200, the same way
polling skips one. It does not reach a handler. If an update is stuck this way
when you upgrade, your bot receives it if this version can read it, and skips it
if not.

**The webhook server checks the secret before it reads the request.** A wrong or
missing secret is now always answered with 401. It used to get 400, 413, 415 or
422 if the body was invalid too.

**The log line for a skipped update no longer quotes the update.** It could
contain what a user wrote:

```text
before: invalid type: string "my secret", expected i64
after:  invalid type: string, expected i64
```

### Notes

- **This release supports Bot API 10.2**, plus the two message entities from 10.4.
  Support for 10.5 is planned for 0.15.0.
- An update about a chat member, a reaction or a chat boost is still skipped as a
  whole if it contains a kind this version does not know.
- A webhook request with JSON but no `update_id` is still answered with 422. It
  now also logs a warning.
- The minimum `serde` version is now 1.0.164. If your lock file has an older one,
  run `cargo update -p serde`.

## [0.13.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.12.0...rustigram-v0.13.0) - 2026-12-31

Keeps the bot token and other secrets out of errors and debug output, and keeps
a polling bot running when Telegram sends something this version cannot read.
There is one breaking change, and it only affects code that builds
`ClientConfig` by hand.

### Security

**Network and decode errors no longer print the bot token.** These errors
included the request URL, and every Bot API URL contains the token. The
dispatcher logs its errors, so a timeout, a refused connection or an unreadable
response while polling wrote the token to the log:

```text
before: HTTP error: error sending request for url (https://api.telegram.org/bot<token>/getUpdates)
after:  HTTP error: error sending request
```

Version 0.12.0 and earlier are affected. If your bot's logs are stored or shared
anywhere others can read them, revoke the token with `/revoke` in
[@BotFather](https://t.me/BotFather) and use the new one.

No code changes are needed. `is_timeout()` and `is_connect()` work as before;
only `reqwest::Error::url()` on the inner error now returns `None`.

**API errors no longer print the bot token when a server repeats it.** A proxy
or a local Bot API server may put the request path in its error text, which
becomes the `description` of `Error::Api`. The token's secret part is now
replaced, and the rest of the text is kept:

```text
before: Telegram API error 502: cannot reach /file/bot123456:<secret>/photos/x.jpg
after:  Telegram API error 502: cannot reach /file/bot123456:[REDACTED]/photos/x.jpg
```

**Printing a `ClientConfig` with `{:?}` no longer shows the bot token.** The
same goes for any struct of yours that holds one and derives `Debug`. The token
field shows `[REDACTED]`; read `config.token` if you need the value.

**Printing a `WebhookConfig` or a mini app `BotToken` with `{:?}` no longer shows
the secret.** Anyone who read the webhook secret in a log could forge webhook
requests. The secret is now printed as `[REDACTED]`, and a `WebhookConfig`
without one still prints `None`.

**Printing a mini app `GatewaySecret` or an `InputInvoiceMessageContent` with
`{:?}` no longer shows the secret.** Anyone who read the gateway secret in a log
could sign requests that your SolidStart server trusts. An invoice sent as an
inline query result printed your payment provider token, and so did the result
that contains it. Both are now printed as `[REDACTED]`, and an invoice without a
provider token still prints `None`.

Version 0.12.0 and earlier are affected by all of these.

### Breaking

**`ClientConfig` is now `#[non_exhaustive]`.** It can no longer be built with a
struct literal from outside the crate. Use the constructor and builder methods,
which are unchanged:

```rust
// before — a struct literal was possible, though undocumented
let config = ClientConfig { token, api_base_url, timeout, max_retries };
// after
let config = ClientConfig::new(token)?
    .api_base_url(api_base_url)
    .timeout(timeout)
    .max_retries(max_retries);
```

Sealing it now means adding future options is no longer a breaking change — the
same trade already made for the response types in 0.12.0.

### Added

**Three business and story methods can now send a file.**
`setBusinessAccountProfilePhoto`, `postStory` and `editStory` were uncallable:
Telegram accepts only an uploaded file for profile photos and story content —
neither a `file_id` nor a URL — and neither builder had a way to carry bytes.

```rust
// new: `upload` attaches the bytes and points the content at them
bot.post_story(&connection_id, content, 21_600)
    .upload(InputFile::Bytes {
        filename: "story.jpg".into(),
        data: bytes,
        mime_type: "image/jpeg".into(),
    })
    .await?;
```

The reference inside the `InputProfilePhoto` or `InputStoryContent` is rewritten
to match the attachment, so the two cannot disagree. Omitting `upload` leaves
the previous behaviour untouched.

**`ClientConfig::test_environment(true)` addresses Telegram's
[dedicated test environment](https://core.telegram.org/bots/features#dedicated-test-environment).**
It is a wholly separate instance of Telegram — its own datacenter, accounts, and
bots — and was previously unreachable: the `test/` path segment falls *after* the
bot token, so `api_base_url` could not express it.

```rust
let config = ClientConfig::new(token)?.test_environment(true);
```

Both the method URL and the file-download URL gain the segment. Off by default,
and orthogonal to `api_base_url` — a local Bot API server serves the test
environment on the same path, so the two combine.

### Fixed

**One undecodable update no longer stops a polling bot.** An update using
something newer than this version supports failed the whole `getUpdates` batch,
which ended `Dispatcher::polling`. The offset never advanced, so a restarted bot
was handed the same update and stopped again. Bot API 10.4 made this reachable by
any user: a message containing a bank card number was enough.

Such an update is now logged as an error with its `update_id` and skipped, and
the rest of the batch is delivered. The skipped update does not reach a handler.
A response that is not valid JSON still ends the loop.

### Notes

- **Run `cargo update` when you upgrade.** Security advisories were published for
  several dependencies, including `rustls`, `serde_json` and `tokio`. This
  repository's lock file has the fixed versions, but your bot uses its own.
- **This release supports Bot API 10.2.** Messages containing a bank card number
  or a TON address, both new in 10.4, are skipped when polling. In webhook mode
  they are still rejected, and Telegram sends them again.

## [0.12.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.11.0...rustigram-v0.12.0) - 2026-08-16

Completes Bot API 10.2 coverage and adds a conformance test suite that checks
the crate against a committed snapshot of the spec. Twelve defects were found
and fixed; six of them silently sent or dropped data with no error anywhere.

### Breaking

Nine changes require edits at the call site. The first affects every user; the
rest apply only if you touch the named API.

**Response types are now `#[non_exhaustive]`.** Fifty-two types — `Message`,
`Chat`, `ChatFullInfo`, `User`, and most other things Telegram sends you — can no
longer be built with a struct literal from outside the crate. This is deliberate:
Telegram adds fields constantly, and it means a future Bot API addition is no
longer a breaking change for you. Note that `..Default::default()` does **not**
rescue a struct literal here; build the value and assign instead.

```rust
// before
let msg = Message { message_id: 1, date: 0, chat, ..Default::default() };
// after
let mut msg = Message::default();
msg.message_id = 1;
msg.chat = chat;
```

If you only ever *receive* these types — which is the common case — nothing
changes.

**`RichText` is three shapes, not twenty-seven.** It was an enum of 27 variants
mixing the three wire forms with the 25 node kinds. Those kinds moved into a new
`RichTextNode`, leaving `RichText` as `Plain`, `Array`, and `Node`. The old shape
could not decode correctly at all — every value resolved to the first variant —
so any code matching on it was matching on something that never happened.

```rust
// before
match rich { RichText::Bold(b) => …, RichText::Italic(i) => …, … }
// after
match rich {
    RichText::Node(node) => match *node {
        RichTextNode::Bold(b) => …, RichTextNode::Italic(i) => …, …
    },
    RichText::Plain(s) => …,
    RichText::Array(items) => …,
}
```

**`Chat::guard_bot` moved to `ChatFullInfo`.** The Bot API only ever returns it
from `getChat`, and `Chat` is the summary form embedded in updates — it was never
populated there.

**Three public items were removed**: `RichTextFootnote` (Bot API 10.2 has no
`footnote` discriminant), `update::Updates` (an unused response wrapper), and the
`UpdateListener` / `UpdateStream` pair, which nothing implemented or consumed.

**`set_my_profile_photo` takes a typed value.** It previously required a
pre-serialised JSON string, so callers had to know the wire format.

```rust
// before
client.set_my_profile_photo(serde_json::to_string(&photo)?).await?;
// after
client.set_my_profile_photo(photo).await?;
```

**`StoryAreaType::Location` carries flat coordinates.** It was modelled with a
nested `location` object where Telegram sends `latitude` and `longitude` at the
top level, so this variant could never decode a real payload.

```rust
// before
StoryAreaType::Location { location: Location { latitude, longitude, .. }, address }
// after
StoryAreaType::Location { latitude, longitude, address }
```

**`InputMediaLink` no longer has a `kind` field.** The `type` discriminant
belongs to the enclosing `InputPollOptionMedia`, which is internally tagged.
Declaring it twice meant a link poll option serialised correctly and never
decoded — a bot could send one and never read one back. Construct with
`InputMediaLink::new(url)`, which is unchanged.

**Media builders expose only the options their method accepts.** `send_sticker`
and `send_video_note` no longer have `.caption()` or `.parse_mode()`; the Bot API
defines neither for those methods, so anything set was discarded by Telegram.

### Added

- **`thumbnail` on `sendAudio`, `sendDocument`, `sendVideo`, `sendAnimation`,
  and `sendVideoNote`.** The parameter was absent from the crate entirely — no
  field, no setter — while the coverage suite reported 100%, because builders
  generated inside a macro were silently skipped by its scan.
- **`copyMessage` gains `caption_entities`, `show_caption_above_media`,
  `protect_content`, and `reply_parameters`.** Declared and serialised, with no
  setter to reach them.
- **43 parameters across 13 methods became settable.** They were declared and
  serialised but had no setter, so a caller could not reach them —
  `sendInvoice` alone accounted for 16, including `protect_content` and
  `reply_parameters`; also `createInvoiceLink`, `promoteChatMember`, `sendPoll`,
  `sendContact`, `sendDice`, `sendLocation`, `answerInlineQuery`, the `edit*`
  family's `business_connection_id`, and `sendMessageDraft`.
- **Every media builder now matches the Bot API's parameter list exactly.**
  `send_video` and `send_animation` gain `.show_caption_above_media()` and
  `.has_spoiler()`; the five captioned builders gain `.caption_entities()`;
  `send_photo` gains `.caption_entities()`; `send_live_photo` gains
  `.caption_entities()`, `.receiver_user_id()`, and `.callback_query_id()`. All
  are parameters the spec defines and no setter reached.
- `.message_effect_id()` on every media builder. It was written to the wire and
  settable from nowhere.
- `sendMediaGroup` gains `allow_paid_broadcast` and `message_effect_id`;
  `sendPaidMedia` gains `allow_paid_broadcast`, `caption_entities`,
  `direct_messages_topic_id`, `message_thread_id`, and
  `suggested_post_parameters`.
- `editEphemeralMessageMedia`, and certificate upload for `setWebhook`.
- Service message, giveaway, gift, paid media, game, background, and business
  types, completing `Message` and `ChatFullInfo`.

### Fixed

- **Options dropped on byte uploads.** `send_audio`, `send_document`,
  `send_video`, `send_animation`, `send_voice`, `send_video_note`, and
  `send_sticker` silently discarded `protect_content`, `reply_parameters`, and
  five other options when the file was uploaded as bytes rather than sent by
  `file_id`. The call succeeded and Telegram never saw them.
- **`message_effect_id` dropped on JSON sends.** The inverse of the above, for
  media sent by `file_id` or URL.
- **`send_live_photo(...).has_spoiler(true)` dropped on byte uploads.** The
  builder kept its own copy of the flag rather than using the shared options, so
  the multipart encoder never saw it. The photo arrived unblurred and the call
  reported success.
- **Failed downloads returned as file contents.** `download_file` did not check
  the HTTP status, so an expired `file_path` produced `Ok` carrying the error
  page instead of an error.
- **`RichText` always decoded as `Bold`.** Every variant resolved to the first
  one; the enum now dispatches on its `type` discriminant.
- **`RichBlockMap` never decoded**, having flat coordinates where the spec nests
  a `location` object. `RichTextReference` sent its name under the wrong key.
- **`OwnedGift::Regular` held the wrong payload type**, so no regular owned gift
  could be decoded.
- **The webhook secret token never reached the server**, so a configured secret
  was not enforced.
- **The Mini App gateway signed a header nothing sets**, leaving the extractor
  unable to validate.
- Cached inline query results sent non-spec `type` values.
- 22 fields and parameters typed `serde_json::Value` are now modelled.

### Notes

Bot API coverage is now complete: 185 of 185 methods, 388 types, 1838 fields.
The suite grew from 119 to 264 tests and runs offline.

`ClientConfig::max_retries` governs JSON requests only — a byte upload is never
retried, because the multipart form is consumed by the send. This was always the
behaviour and is now documented.

## [0.11.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.10.3...rustigram-v0.11.0) - 2026-07-12

### Added

- add Bot API 10.2 ephemeral messages, communities, and rich message blocks

### Fixed

- bump version to 0.11.0

## [0.10.3](https://github.com/meh7an/rustigram/compare/rustigram-v0.10.2...rustigram-v0.10.3) - 2026-06-25

### Other

- Fix captions parse_mode

## [0.10.2](https://github.com/meh7an/rustigram/compare/rustigram-v0.10.1...rustigram-v0.10.2) - 2026-06-13

### Other

- add gateway for tma

## [0.10.1](https://github.com/meh7an/rustigram/compare/rustigram-v0.10.0...rustigram-v0.10.1) - 2026-06-13

### Fixed

- add version to website home

### Other

- release v0.10.0

## [0.10.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.9.12...rustigram-v0.10.0) - 2026-06-13

### Other

- add rustigram-tma support for mini-apps

## [0.9.8](https://github.com/meh7an/rustigram/compare/rustigram-v0.9.7...rustigram-v0.9.8) - 2026-05-21

### Fixed

- update optional fields

### Other

- Revise README with new logo and documentation link
- add website for docs

## [0.9.7](https://github.com/meh7an/rustigram/compare/rustigram-v0.9.6...rustigram-v0.9.7) - 2026-05-07

### Added

- [**breaking**] live photos and media support in polls
