# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
