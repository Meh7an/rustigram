# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Security

- `Error::Http` and `Error::Decode` no longer contain the bot token.

  Both were built from `reqwest` errors, which include the request URL, and
  every Bot API URL contains the token. It appeared in the `Display` output, and
  for `Error::Http` in the `Debug` output too. The URL is now removed in
  `From<reqwest::Error>`, so `?` is safe, and the crate no longer converts a
  `reqwest` error any other way.

  `is_timeout()`, `is_connect()` and the source chain are unchanged.
  `reqwest::Error::url()` on the inner error now returns `None`.

- `Error::Api` no longer contains the bot token when the server repeats it.

  `description` is text from the server, and for a failed `download_file` it can
  be a whole error page. A proxy or a local Bot API server may repeat the
  request path there, and the path contains the token. `post_json`,
  `post_multipart` and `download_file` now replace the token's secret part with
  `[REDACTED]`. The rest of the text is unchanged.

- The `Debug` output of `ClientConfig` shows `[REDACTED]` instead of the bot
  token. The other fields are printed as before.

### Added

- `SetBusinessAccountProfilePhoto::upload`, `PostStory::upload` and
  `EditStory::upload`, which attach the file's bytes to the request.

  These three methods could not previously be called at all. Telegram refuses a
  `file_id` or an HTTP URL for profile photos and story content — the spec says
  both "can't be reused and can only be uploaded as a new file" — so the only
  accepted form is a multipart upload referenced from inside the nested object
  as `attach://<name>`. `business.rs` and `stories.rs` sent JSON only, and
  nothing in either builder could carry bytes.

  `upload` rewrites the reference in the `InputProfilePhoto` or
  `InputStoryContent` to point at the attachment it registers, so the reference
  and the part cannot drift apart. Without it the methods behave exactly as
  before.

## [0.12.0](https://github.com/meh7an/rustigram/compare/rustigram-v0.11.0...rustigram-v0.12.0) - 2026-08-16

See the [`rustigram` changelog](https://github.com/meh7an/rustigram/blob/main/crates/rustigram/CHANGELOG.md)
for the full notes, including the nine breaking changes and how to migrate.

## [0.11.0](https://github.com/meh7an/rustigram/compare/rustigram-api-v0.10.3...rustigram-api-v0.11.0) - 2026-07-12

### Added

- add Bot API 10.2 ephemeral messages, communities, and rich message blocks

### Fixed

- bump version to 0.11.0

## [0.10.3](https://github.com/meh7an/rustigram/compare/rustigram-api-v0.10.2...rustigram-api-v0.10.3) - 2026-06-25

### Other

- Fix captions parse_mode

## [0.10.2](https://github.com/meh7an/rustigram/compare/rustigram-api-v0.10.1...rustigram-api-v0.10.2) - 2026-06-13

### Other

- add gateway for tma

## [0.10.1](https://github.com/meh7an/rustigram/compare/rustigram-api-v0.10.0...rustigram-api-v0.10.1) - 2026-06-13

### Fixed

- add version to website home

### Other

- release v0.10.0

## [0.10.0](https://github.com/meh7an/rustigram/compare/rustigram-api-v0.9.12...rustigram-api-v0.10.0) - 2026-06-13

### Other

- add rustigram-tma support for mini-apps

## [0.9.8](https://github.com/meh7an/rustigram/compare/rustigram-api-v0.9.7...rustigram-api-v0.9.8) - 2026-05-21

### Fixed

- update optional fields

### Other

- Revise README with new logo and documentation link

## [0.9.7](https://github.com/meh7an/rustigram/compare/rustigram-api-v0.9.6...rustigram-api-v0.9.7) - 2026-05-07

### Added

- [**breaking**] live photos and media support in polls
