use serde::{Deserialize, Serialize, Serializer};

use crate::chat::Location;
use crate::file::{
    Animation, Audio, Document, InputMediaAnimation, InputMediaAudio, InputMediaDocument,
    InputMediaPhoto, InputMediaVideo, InputMediaVoiceNote, PhotoSize, Video, Voice,
};
use crate::keyboard::{CopyTextButton, DisabledButton, LoginUrl, SwitchInlineQueryChosenChat};
use crate::message::WebAppInfo;
use crate::unknown::{deserialize_by_type, UnknownKind};
use crate::user::User;

// ─── RichText ─────────────────────────────────────────────────────────────────

/// Rich formatted text — a recursive sum type that mirrors the Telegram
/// `RichText` union from Bot API 10.1.
///
/// A `RichText` value is either:
/// - a plain [`String`] (leaf node),
/// - an [`Array`](RichText::Array) of nested `RichText` values, or
/// - a single formatted [`Node`](RichText::Node).
///
/// These three untagged variants only ever have to tell a string from an array
/// from an object, which serde does reliably. The choice *between* formatted
/// node kinds is made by [`RichTextNode`]'s `type` tag.
///
/// This split matters: when all 25 node kinds were untagged variants of this
/// enum they were structurally identical, so serde matched the first one and
/// every kind of formatted text deserialized as bold.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RichText {
    /// Plain text without any formatting.
    Plain(String),
    /// A sequence of rich-text nodes rendered consecutively.
    Array(Vec<RichText>),
    /// A single formatted node.
    Node(Box<RichTextNode>),
}

impl From<String> for RichText {
    fn from(text: String) -> Self {
        Self::Plain(text)
    }
}

impl From<&str> for RichText {
    fn from(text: &str) -> Self {
        Self::Plain(text.to_owned())
    }
}

/// A single formatted rich-text node, dispatched on its `type` discriminant.
///
/// Telegram keeps adding to this list, so a `match` needs a `_` arm. An
/// unrecognised `type` is kept as [`Unknown`](RichTextNode::Unknown) rather than
/// mistyped as something else, which is the bug this enum exists to fix. A known
/// `type` that cannot be decoded is an error.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum RichTextNode {
    /// Bold formatting.
    Bold(RichTextBold),

    /// Italic formatting.
    Italic(RichTextItalic),

    /// Underline formatting.
    Underline(RichTextUnderline),

    /// Strikethrough formatting.
    Strikethrough(RichTextStrikethrough),

    /// Spoiler — text hidden until tapped.
    Spoiler(RichTextSpoiler),

    /// A date/time entity.
    DateTime(RichTextDateTime),

    /// A mention by user object.
    TextMention(RichTextTextMention),

    /// Subscript text.
    Subscript(RichTextSubscript),

    /// Superscript text.
    Superscript(RichTextSuperscript),

    /// Highlighted/marked text.
    Marked(RichTextMarked),

    /// Inline monospace code.
    Code(RichTextCode),

    /// A custom emoji.
    CustomEmoji(RichTextCustomEmoji),

    /// An inline LaTeX mathematical expression.
    MathematicalExpression(RichTextMathematicalExpression),

    /// A hyperlink.
    Url(RichTextUrl),

    /// An e-mail address link.
    EmailAddress(RichTextEmailAddress),

    /// A telephone number link.
    PhoneNumber(RichTextPhoneNumber),

    /// A bank card number.
    BankCardNumber(RichTextBankCardNumber),

    /// An address in the TON blockchain.
    TonAddress(RichTextTonAddress),

    /// A `@username` mention.
    Mention(RichTextMention),

    /// A `#hashtag`.
    Hashtag(RichTextHashtag),

    /// A `$cashtag`.
    Cashtag(RichTextCashtag),

    /// A `/bot_command`.
    BotCommand(RichTextBotCommand),

    /// A button inside the text.
    Button(RichTextButton),

    /// An in-document anchor definition.
    Anchor(RichTextAnchor),

    /// A link targeting an in-document anchor.
    AnchorLink(RichTextAnchorLink),

    /// A reference to a footnote.
    Reference(RichTextReference),
    /// A link to a reference.
    ReferenceLink(RichTextReferenceLink),
    /// A node of a kind this version of rustigram does not know.
    #[serde(untagged)]
    Unknown(UnknownKind),
}

deserialize_by_type!(RichTextNode {
    "bold" => Bold,
    "italic" => Italic,
    "underline" => Underline,
    "strikethrough" => Strikethrough,
    "spoiler" => Spoiler,
    "date_time" => DateTime,
    "text_mention" => TextMention,
    "subscript" => Subscript,
    "superscript" => Superscript,
    "marked" => Marked,
    "code" => Code,
    "custom_emoji" => CustomEmoji,
    "mathematical_expression" => MathematicalExpression,
    "url" => Url,
    "email_address" => EmailAddress,
    "phone_number" => PhoneNumber,
    "bank_card_number" => BankCardNumber,
    "ton_address" => TonAddress,
    "mention" => Mention,
    "hashtag" => Hashtag,
    "cashtag" => Cashtag,
    "bot_command" => BotCommand,
    "button" => Button,
    "anchor" => Anchor,
    "anchor_link" => AnchorLink,
    "reference" => Reference,
    "reference_link" => ReferenceLink,
});

/// Bold text (`**text**` / `<b>text</b>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextBold {
    /// The contained rich text.
    pub text: RichText,
}

/// Italic text (`*text*` / `<i>text</i>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextItalic {
    /// The contained rich text.
    pub text: RichText,
}

/// Underlined text (`<u>text</u>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextUnderline {
    /// The contained rich text.
    pub text: RichText,
}

/// Strikethrough text (`~~text~~` / `<s>text</s>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextStrikethrough {
    /// The contained rich text.
    pub text: RichText,
}

/// Spoiler text (`||text||` / `<tg-spoiler>text</tg-spoiler>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextSpoiler {
    /// The contained rich text.
    pub text: RichText,
}

/// A date/time entity rendered according to the client's locale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextDateTime {
    /// The display text.
    pub text: RichText,
    /// The Unix timestamp associated with the entity.
    pub unix_time: i64,
    /// Format string controlling how the date/time is rendered.
    pub date_time_format: String,
}

/// A mention of a Telegram user by their `User` object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextTextMention {
    /// The display text.
    pub text: RichText,
    /// The mentioned user.
    pub user: User,
}

/// Subscript text (`<sub>text</sub>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextSubscript {
    /// The contained rich text.
    pub text: RichText,
}

/// Superscript text (`<sup>text</sup>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextSuperscript {
    /// The contained rich text.
    pub text: RichText,
}

/// Highlighted/marked text (`==text==` / `<mark>text</mark>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextMarked {
    /// The contained rich text.
    pub text: RichText,
}

/// Inline monospace/code text (`` `text` `` / `<code>text</code>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextCode {
    /// The contained rich text.
    pub text: RichText,
}

/// A custom emoji (`![alt](tg://emoji?id=...)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextCustomEmoji {
    /// Unique identifier of the custom emoji.
    pub custom_emoji_id: String,
    /// Fallback emoji string for clients that do not support custom emoji.
    pub alternative_text: String,
}

/// An inline LaTeX mathematical expression (`$expr$` / `<tg-math>expr</tg-math>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextMathematicalExpression {
    /// The LaTeX source of the expression.
    pub expression: String,
}

/// A hyperlink (`[text](url)` / `<a href="url">text</a>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextUrl {
    /// The display text.
    pub text: RichText,
    /// The target URL.
    pub url: String,
}

/// An e-mail address link (`[text](mailto:addr)` / `<a href="mailto:addr">text</a>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextEmailAddress {
    /// The display text.
    pub text: RichText,
    /// The raw e-mail address.
    pub email_address: String,
}

/// A telephone number link (`[text](tel:+nnn)` / `<a href="tel:+nnn">text</a>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextPhoneNumber {
    /// The display text.
    pub text: RichText,
    /// The raw phone number.
    pub phone_number: String,
}

/// A bank card number.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextBankCardNumber {
    /// The display text.
    pub text: RichText,
    /// The raw bank card number.
    pub bank_card_number: String,
}

/// An address in the TON blockchain.
///
/// `#[non_exhaustive]`: build one with [`RichTextTonAddress::new`], so that Bot
/// API field additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RichTextTonAddress {
    /// The display text.
    pub text: RichText,
    /// The address itself.
    pub address: String,
}

impl RichTextTonAddress {
    /// Creates a TON address shown as `text`.
    #[must_use]
    pub fn new(text: impl Into<RichText>, address: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            address: address.into(),
        }
    }
}

/// A `@username` mention.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextMention {
    /// The display text.
    pub text: RichText,
    /// The target username (without the leading `@`).
    pub username: String,
}

/// A `#hashtag`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextHashtag {
    /// The display text.
    pub text: RichText,
    /// The hashtag value (without the leading `#`).
    pub hashtag: String,
}

/// A `$cashtag`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextCashtag {
    /// The display text.
    pub text: RichText,
    /// The cashtag value (without the leading `$`).
    pub cashtag: String,
}

/// A bot command (e.g. `/start`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextBotCommand {
    /// The display text.
    pub text: RichText,
    /// The command string including the leading `/`.
    pub bot_command: String,
}

/// A button inside the text (`<tg-button>`).
///
/// For a row of buttons between two blocks, use [`InputRichBlockButtons`].
///
/// `#[non_exhaustive]`: build one with [`RichTextButton::new`], so that Bot API
/// field additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RichTextButton {
    /// The button.
    pub button: RichMessageButton,
}

impl RichTextButton {
    /// Places a button inside the text.
    #[must_use]
    pub fn new(button: RichMessageButton) -> Self {
        Self { button }
    }
}

/// An in-document anchor definition (`<a name="id"></a>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextAnchor {
    /// The anchor name.
    pub name: String,
}

/// A link to an in-document anchor (`<a href="#id">text</a>`).
///
/// If `anchor_name` is empty the link scrolls back to the top of the message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextAnchorLink {
    /// The display text.
    pub text: RichText,
    /// The target anchor name; empty string scrolls to the top.
    pub anchor_name: String,
}

/// A link to a reference.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextReferenceLink {
    /// The link text.
    pub text: RichText,
    /// The name of the reference.
    pub reference_name: String,
}

/// A reference to a previously defined footnote.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichTextReference {
    /// The display text (typically the footnote superscript label).
    pub text: RichText,
    /// The footnote identifier being referenced.
    #[serde(rename = "name")]
    pub footnote_name: String,
}

// ─── RichMessageButton ────────────────────────────────────────────────────────

/// One button in a rich message, either inside the text or in a row of buttons.
///
/// Telegram requires exactly one action per button, so there is one constructor
/// for each action, and only the style is set separately:
///
/// ```rust
/// use rustigram_types::rich_message::{RichMessageButton, RichMessageButtonStyle};
///
/// let buy = RichMessageButton::callback("Buy", "buy:42").style(RichMessageButtonStyle::Success);
/// let sold_out = RichMessageButton::disabled("Sold out");
/// ```
///
/// The label can hold only plain text, [`RichTextCustomEmoji`] and
/// [`RichTextDateTime`].
///
/// `#[non_exhaustive]`, so that Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RichMessageButton {
    /// Label on the button.
    pub text: RichText,
    /// Visual style of the button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<RichMessageButtonStyle>,
    /// HTTP or `tg://` URL to open when the button is pressed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Data to be sent in a callback query (1–64 bytes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    /// Web App to launch when the button is pressed. Private chats only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web_app: Option<WebAppInfo>,
    /// Logs the user in to a website. Not supported for ephemeral messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_url: Option<LoginUrl>,
    /// Pressing the button prompts the user to select a chat and opens an inline query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
    /// Pressing the button opens an inline query in the current chat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_current_chat: Option<String>,
    /// Prompts the user to select a specific type of chat for an inline query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_inline_query_chosen_chat: Option<SwitchInlineQueryChosenChat>,
    /// Describes a button that copies specified text to the clipboard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_text: Option<CopyTextButton>,
    /// If set, the button is disabled and does nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<DisabledButton>,
}

impl RichMessageButton {
    /// The part every constructor shares. Private, because the Bot API requires
    /// an action on every button and this has none.
    fn without_action(text: impl Into<RichText>) -> Self {
        Self {
            text: text.into(),
            style: None,
            url: None,
            callback_data: None,
            web_app: None,
            login_url: None,
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            switch_inline_query_chosen_chat: None,
            copy_text: None,
            disabled: None,
        }
    }

    /// Creates a callback button. `data` is 1–64 bytes.
    ///
    /// A press arrives as a callback query, like one on an inline keyboard.
    #[must_use]
    pub fn callback(text: impl Into<RichText>, data: impl Into<String>) -> Self {
        Self {
            callback_data: Some(data.into()),
            ..Self::without_action(text)
        }
    }

    /// Creates a URL button. `tg://user?id=<user_id>` mentions a user.
    #[must_use]
    pub fn url(text: impl Into<RichText>, url: impl Into<String>) -> Self {
        Self {
            url: Some(url.into()),
            ..Self::without_action(text)
        }
    }

    /// Creates a Web App button.
    #[must_use]
    pub fn web_app(text: impl Into<RichText>, url: impl Into<String>) -> Self {
        Self {
            web_app: Some(WebAppInfo { url: url.into() }),
            ..Self::without_action(text)
        }
    }

    /// Creates a button that logs the user in to a website.
    #[must_use]
    pub fn login_url(text: impl Into<RichText>, login_url: LoginUrl) -> Self {
        Self {
            login_url: Some(login_url),
            ..Self::without_action(text)
        }
    }

    /// Creates a button that lets the user pick a chat and starts an inline
    /// query there. An empty `query` inserts only the bot's username.
    #[must_use]
    pub fn switch_inline_query(text: impl Into<RichText>, query: impl Into<String>) -> Self {
        Self {
            switch_inline_query: Some(query.into()),
            ..Self::without_action(text)
        }
    }

    /// Creates a button that starts an inline query in the current chat. An
    /// empty `query` inserts only the bot's username.
    #[must_use]
    pub fn switch_inline_query_current_chat(
        text: impl Into<RichText>,
        query: impl Into<String>,
    ) -> Self {
        Self {
            switch_inline_query_current_chat: Some(query.into()),
            ..Self::without_action(text)
        }
    }

    /// Creates a button that lets the user pick a chat of the given types and
    /// starts an inline query there.
    #[must_use]
    pub fn switch_inline_query_chosen_chat(
        text: impl Into<RichText>,
        chosen_chat: SwitchInlineQueryChosenChat,
    ) -> Self {
        Self {
            switch_inline_query_chosen_chat: Some(chosen_chat),
            ..Self::without_action(text)
        }
    }

    /// Creates a button that copies `copied` to the clipboard; 1–256 characters.
    #[must_use]
    pub fn copy_text(text: impl Into<RichText>, copied: impl Into<String>) -> Self {
        Self {
            copy_text: Some(CopyTextButton {
                text: copied.into(),
            }),
            ..Self::without_action(text)
        }
    }

    /// Creates a disabled button, which does nothing when pressed.
    #[must_use]
    pub fn disabled(text: impl Into<RichText>) -> Self {
        Self {
            disabled: Some(DisabledButton {}),
            ..Self::without_action(text)
        }
    }

    /// Sets the visual style of the button.
    #[must_use]
    pub fn style(mut self, style: RichMessageButtonStyle) -> Self {
        self.style = Some(style);
        self
    }
}

/// The visual style of a button in a rich message.
///
/// A type of its own next to [`ButtonStyle`](crate::keyboard::ButtonStyle),
/// because keyboard buttons cannot have the [`Link`](Self::Link) style.
///
/// Telegram may add kinds, so a `match` needs a `_` arm.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum RichMessageButtonStyle {
    /// Red destructive button style.
    Danger,
    /// Green positive button style.
    Success,
    /// Default blue button style.
    Primary,
    /// Shown as a regular link without borders. Telegram allows it only on
    /// [`callback`](RichMessageButton::callback) buttons.
    Link,
    /// A style this version of rustigram does not know, by the name Telegram
    /// sent. It is sent back under the same name.
    #[serde(untagged)]
    Unknown(String),
}

// ─── RichBlock helpers ────────────────────────────────────────────────────────

/// Caption (and optional credit) for a media block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockCaption {
    /// The caption text.
    pub text: RichText,
    /// Optional credit line (HTML `<cite>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// A single cell inside a [`RichBlockTable`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockTableCell {
    /// The cell content; omit to leave the cell empty/invisible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<RichText>,
    /// `true` if this is a header cell (`<th>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_header: Option<bool>,
    /// Number of columns the cell spans.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colspan: Option<u32>,
    /// Number of rows the cell spans.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rowspan: Option<u32>,
    /// Horizontal text alignment: `"left"`, `"center"`, or `"right"`.
    pub align: String,
    /// Vertical text alignment: `"top"`, `"middle"`, or `"bottom"`.
    pub valign: String,
}

/// A single item inside a [`RichBlockList`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockListItem {
    /// The bullet or number label rendered by the client.
    pub label: String,
    /// The nested content of this list item.
    pub blocks: Vec<RichBlock>,
    /// `true` if the item has a checkbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_checkbox: Option<bool>,
    /// `true` if the checkbox is checked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_checked: Option<bool>,
    /// For ordered lists — the explicit numeric value of this item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// For ordered lists — the label type: `"a"`, `"A"`, `"i"`, `"I"`, or `"1"`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

// ─── RichBlock ────────────────────────────────────────────────────────────────

/// A block-level element in a rich message.
///
/// This is the top-level building block for `RichMessage::blocks`.
///
/// Telegram keeps adding to this list, so a `match` needs a `_` arm.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum RichBlock {
    /// A text paragraph (`<p>`).
    Paragraph(RichBlockParagraph),
    /// A section heading (`<h1>`…`<h6>`).
    #[serde(rename = "heading")]
    SectionHeading(RichBlockSectionHeading),
    /// A preformatted / code block (`<pre><code>`).
    Pre(RichBlockPreformatted),
    /// A footer (`<footer>`).
    Footer(RichBlockFooter),
    /// A horizontal rule / divider (`<hr/>`).
    Divider(RichBlockDivider),
    /// A block-level LaTeX expression (`<tg-math-block>`).
    MathematicalExpression(RichBlockMathematicalExpression),
    /// An in-document anchor (`<a name="…"></a>`).
    Anchor(RichBlockAnchor),
    /// An ordered or unordered list (`<ul>` / `<ol>`).
    List(RichBlockList),
    /// A block quotation (`<blockquote>`).
    Blockquote(RichBlockBlockQuotation),
    /// A block quotation that can be expanded (`<blockquote expandable>`).
    ExpandableBlockquote(RichBlockExpandableBlockQuotation),
    /// A pull quotation (`<aside>`).
    Pullquote(RichBlockPullQuotation),
    /// A multi-media collage (`<tg-collage>`).
    Collage(RichBlockCollage),
    /// A media slideshow (`<tg-slideshow>`).
    Slideshow(RichBlockSlideshow),
    /// A table (`<table>`).
    Table(RichBlockTable),
    /// A collapsible details block (`<details>`).
    Details(RichBlockDetails),
    /// An embedded map (`<tg-map>`).
    Map(RichBlockMap),
    /// Buttons shown in one row (`<tg-button-row>`).
    Buttons(RichBlockButtons),
    /// A looping animation / GIF (`<video loop>`).
    Animation(RichBlockAnimation),
    /// An audio file (`<audio>`).
    Audio(RichBlockAudio),
    /// A general file (`<tg-document>`).
    Document(RichBlockDocument),
    /// A photo (`<photo>`).
    Photo(RichBlockPhoto),
    /// A video (`<video>`).
    Video(RichBlockVideo),
    /// A voice note (`<audio>` in voice-note context).
    VoiceNote(RichBlockVoiceNote),
    /// A `Thinking…` placeholder used during AI streaming drafts.
    ///
    /// Only valid in [`sendRichMessageDraft`](https://core.telegram.org/bots/api#sendrichmessagedraft) calls.
    Thinking(RichBlockThinking),
    /// A block of a kind this version of rustigram does not know.
    #[serde(untagged)]
    Unknown(UnknownKind),
}

deserialize_by_type!(RichBlock {
    "paragraph" => Paragraph,
    "heading" => SectionHeading,
    "pre" => Pre,
    "footer" => Footer,
    "divider" => Divider,
    "mathematical_expression" => MathematicalExpression,
    "anchor" => Anchor,
    "list" => List,
    "blockquote" => Blockquote,
    "expandable_blockquote" => ExpandableBlockquote,
    "pullquote" => Pullquote,
    "collage" => Collage,
    "slideshow" => Slideshow,
    "table" => Table,
    "details" => Details,
    "map" => Map,
    "buttons" => Buttons,
    "animation" => Animation,
    "audio" => Audio,
    "document" => Document,
    "photo" => Photo,
    "video" => Video,
    "voice_note" => VoiceNote,
    "thinking" => Thinking,
});

/// A text paragraph (`<p>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockParagraph {
    /// The paragraph text.
    pub text: RichText,
}

/// A section heading, corresponding to `<h1>`…`<h6>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockSectionHeading {
    /// The heading text.
    pub text: RichText,
    /// Font size level 1–6 (1 = largest, 6 = smallest).
    pub size: u8,
}

/// A preformatted text block (`<pre><code>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockPreformatted {
    /// The preformatted text.
    pub text: RichText,
    /// Optional syntax-highlight language identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// A footer block (`<footer>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockFooter {
    /// The footer text.
    pub text: RichText,
}

/// A horizontal rule / divider (`<hr/>`).
///
/// Has no content fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockDivider {}

/// A block-level mathematical expression in LaTeX format (`<tg-math-block>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockMathematicalExpression {
    /// The raw LaTeX source.
    pub expression: String,
}

/// An in-document anchor (`<a name="…"></a>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockAnchor {
    /// The anchor name.
    pub name: String,
}

/// An ordered or unordered list (`<ul>` / `<ol>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockList {
    /// The list items.
    pub items: Vec<RichBlockListItem>,
}

/// A block quotation (`<blockquote>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockBlockQuotation {
    /// Nested block content.
    pub blocks: Vec<RichBlock>,
    /// Optional attribution credit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// A block quotation that can be expanded and collapsed (`<blockquote expandable>`).
///
/// `#[non_exhaustive]`: build one with [`Default::default`] and assign the
/// fields you need, so that Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RichBlockExpandableBlockQuotation {
    /// Nested block content.
    pub blocks: Vec<RichBlock>,
    /// Optional attribution credit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// A pull quotation with centred text (`<aside>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockPullQuotation {
    /// The quotation text.
    pub text: RichText,
    /// Optional attribution credit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// A multi-media collage (`<tg-collage>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockCollage {
    /// The media elements of the collage.
    pub blocks: Vec<RichBlock>,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A media slideshow (`<tg-slideshow>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockSlideshow {
    /// The media elements of the slideshow.
    pub blocks: Vec<RichBlock>,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A table (`<table>`).
///
/// `#[non_exhaustive]`: build one with [`Default::default`] and assign the
/// fields you need, so that Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RichBlockTable {
    /// A 2-D array of cells (rows × columns).
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// `true` if the table has visible borders.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_bordered: Option<bool>,
    /// `true` if alternate rows are shaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_striped: Option<bool>,
    /// `true` if the cells have smaller indents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_compact: Option<bool>,
    /// Optional table caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichText>,
}

/// A collapsible details / disclosure block (`<details>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockDetails {
    /// The always-visible summary.
    pub summary: RichText,
    /// Nested block content shown when expanded.
    pub blocks: Vec<RichBlock>,
    /// `true` if the block is expanded by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_open: Option<bool>,
}

/// An embedded map (`<tg-map>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockMap {
    /// Location of the map centre.
    ///
    /// Telegram sends this as a nested `location` object. It was previously
    /// modelled as flat `latitude`/`longitude` fields here, which meant every
    /// real map block failed to deserialize with "missing field `latitude`".
    pub location: crate::chat::Location,
    /// Zoom level (13–20).
    pub zoom: u8,
    /// Expected rendered width in pixels.
    pub width: u32,
    /// Expected rendered height in pixels.
    pub height: u32,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// Buttons shown in one row (`<tg-button-row>`).
///
/// `#[non_exhaustive]`: build one with [`Default::default`] and assign the
/// fields you need, so that Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RichBlockButtons {
    /// The buttons.
    pub buttons: Vec<RichMessageButton>,
    /// Horizontal alignment: `"left"`, `"center"`, or `"right"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
}

/// A looping animation / GIF block (`<video loop>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockAnimation {
    /// The animation file.
    pub animation: Animation,
    /// `true` if a spoiler overlay is shown before the first tap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// An audio file block (`<audio>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockAudio {
    /// The audio file.
    pub audio: Audio,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A general file block (`<tg-document>`).
///
/// `#[non_exhaustive]`, so that Bot API field additions stay non-breaking. There
/// is no [`Default`], because a block without a file never occurs. A bot only
/// receives this type. To send a file, use [`InputRichBlockDocument`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RichBlockDocument {
    /// The file.
    pub document: Document,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A photo block (`<photo>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockPhoto {
    /// All available sizes of the photo.
    pub photo: Vec<PhotoSize>,
    /// `true` if a spoiler overlay is shown before the first tap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A video block (`<video>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockVideo {
    /// The video file.
    pub video: Video,
    /// `true` if a spoiler overlay is shown before the first tap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_spoiler: Option<bool>,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A voice note block (`<audio>` in voice-note context).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockVoiceNote {
    /// The voice note file.
    pub voice_note: Voice,
    /// Optional caption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A `Thinking…` placeholder for use while a bot streams an AI response.
///
/// Only valid inside [`sendRichMessageDraft`](https://core.telegram.org/bots/api#sendrichmessagedraft) calls.
/// See <https://t.me/addemoji/AIActions> for recommended custom emoji.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBlockThinking {
    /// The placeholder display text (may include custom emoji).
    pub text: RichText,
}

// ─── RichMessage ──────────────────────────────────────────────────────────────

/// A complete rich formatted message as received from the Bot API.
///
/// Carried in `Message::rich_message`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichMessage {
    /// The ordered list of top-level blocks forming the message body.
    pub blocks: Vec<RichBlock>,
    /// `true` if the message must be rendered right-to-left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
}

// ─── InputRichBlock helpers ───────────────────────────────────────────────────

/// An item of a list to be sent, contained in an [`InputRichBlockList`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockListItem {
    /// The content of the item.
    pub blocks: Vec<InputRichBlock>,
    /// Pass `true` if the item has a checkbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_checkbox: Option<bool>,
    /// Pass `true` if the item has a checked checkbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_checked: Option<bool>,
    /// For ordered lists, the numeric value of the item label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<i64>,
    /// For ordered lists, the type of the item label: `"a"`, `"A"`, `"i"`, `"I"`, or `"1"`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

// ─── InputRichBlock ───────────────────────────────────────────────────────────

/// A block in a rich formatted message to be sent.
///
/// This is the input-side counterpart to [`RichBlock`] — used to build
/// `InputRichMessage::blocks` rather than to read a received `RichMessage`.
///
/// Telegram may add kinds, so a `match` needs a `_` arm.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum InputRichBlock {
    /// A text paragraph, corresponding to the HTML tag `<p>`.
    Paragraph(InputRichBlockParagraph),
    /// A section heading, corresponding to the HTML tags `<h1>`…`<h6>`.
    #[serde(rename = "heading")]
    SectionHeading(InputRichBlockSectionHeading),
    /// A preformatted text block, corresponding to the nested HTML tags `<pre>` and `<code>`.
    #[serde(rename = "pre")]
    Preformatted(InputRichBlockPreformatted),
    /// A footer, corresponding to the HTML tag `<footer>`.
    Footer(InputRichBlockFooter),
    /// A divider, corresponding to the HTML tag `<hr/>`.
    Divider(InputRichBlockDivider),
    /// A block with a mathematical expression in LaTeX format, corresponding
    /// to the custom HTML tag `<tg-math-block>`.
    MathematicalExpression(InputRichBlockMathematicalExpression),
    /// A block with an anchor, corresponding to the HTML tag `<a>` with the attribute `name`.
    Anchor(InputRichBlockAnchor),
    /// A list of blocks, corresponding to the HTML tag `<ul>` or `<ol>` with nested `<li>` tags.
    List(InputRichBlockList),
    /// A block quotation, corresponding to the HTML tag `<blockquote>`.
    #[serde(rename = "blockquote")]
    BlockQuotation(InputRichBlockBlockQuotation),
    /// A block quotation that can be expanded, corresponding to the HTML tag
    /// `<blockquote>` with the custom attribute `expandable`.
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockQuotation(InputRichBlockExpandableBlockQuotation),
    /// A quotation with centered text, loosely corresponding to the HTML tag `<aside>`.
    #[serde(rename = "pullquote")]
    PullQuotation(InputRichBlockPullQuotation),
    /// A collage, corresponding to the custom HTML tag `<tg-collage>`.
    Collage(InputRichBlockCollage),
    /// A slideshow, corresponding to the custom HTML tag `<tg-slideshow>`.
    Slideshow(InputRichBlockSlideshow),
    /// A table, corresponding to the HTML tag `<table>`.
    Table(InputRichBlockTable),
    /// An expandable block for details disclosure, corresponding to the HTML tag `<details>`.
    Details(InputRichBlockDetails),
    /// A block with a map, corresponding to the custom HTML tag `<tg-map>`.
    Map(InputRichBlockMap),
    /// Buttons shown in one row, corresponding to the custom HTML tag `<tg-button-row>`.
    Buttons(InputRichBlockButtons),
    /// A block with an animation, corresponding to the HTML tag `<video>`.
    Animation(InputRichBlockAnimation),
    /// A block with a music file, corresponding to the HTML tag `<audio>`.
    Audio(InputRichBlockAudio),
    /// A block with a general file, corresponding to the custom HTML tag `<tg-document>`.
    Document(InputRichBlockDocument),
    /// A block with a photo, corresponding to the HTML tag `<img>`.
    Photo(InputRichBlockPhoto),
    /// A block with a video, corresponding to the HTML tag `<video>`.
    Video(InputRichBlockVideo),
    /// A block with a voice note, corresponding to the HTML tag `<audio>`.
    VoiceNote(InputRichBlockVoiceNote),
    /// A `Thinking…` placeholder, corresponding to the custom HTML tag `<tg-thinking>`.
    ///
    /// May be used only in [`sendRichMessageDraft`](https://core.telegram.org/bots/api#sendrichmessagedraft)
    /// calls — it cannot be received in messages. See <https://t.me/addemoji/AIActions>
    /// for recommended custom emoji.
    Thinking(InputRichBlockThinking),
}

/// A text paragraph (`<p>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockParagraph {
    /// Text of the block.
    pub text: RichText,
}

/// A section heading (`<h1>`…`<h6>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockSectionHeading {
    /// Text of the block.
    pub text: RichText,
    /// Relative size of the text font; 1–6, `1` is the largest, `6` is the smallest.
    pub size: u8,
}

/// A preformatted text block (`<pre><code>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockPreformatted {
    /// Text of the block.
    pub text: RichText,
    /// The programming language of the text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// A footer (`<footer>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockFooter {
    /// Text of the block.
    pub text: RichText,
}

/// A divider (`<hr/>`).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InputRichBlockDivider {}

/// A mathematical expression in LaTeX format (`<tg-math-block>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockMathematicalExpression {
    /// The mathematical expression in LaTeX format.
    pub expression: String,
}

/// An anchor (`<a name="…">`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockAnchor {
    /// The name of the anchor.
    pub name: String,
}

/// A list of blocks (`<ul>` / `<ol>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockList {
    /// Items of the list.
    pub items: Vec<InputRichBlockListItem>,
}

/// A block quotation (`<blockquote>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockBlockQuotation {
    /// Content of the block.
    pub blocks: Vec<InputRichBlock>,
    /// Credit of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// A block quotation that the user can expand and collapse (`<blockquote expandable>`).
///
/// `#[non_exhaustive]`: build one with
/// [`InputRichBlockExpandableBlockQuotation::new`], so that Bot API field
/// additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Content of the block.
    pub blocks: Vec<InputRichBlock>,
    /// Credit of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

impl InputRichBlockExpandableBlockQuotation {
    /// Creates an expandable quotation from the blocks it holds.
    #[must_use]
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self {
            blocks,
            credit: None,
        }
    }

    /// Sets the credit of the block.
    #[must_use]
    pub fn credit(mut self, credit: impl Into<RichText>) -> Self {
        self.credit = Some(credit.into());
        self
    }
}

/// A quotation with centered text (`<aside>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockPullQuotation {
    /// Text of the block.
    pub text: RichText,
    /// Credit of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<RichText>,
}

/// A collage (`<tg-collage>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockCollage {
    /// Elements of the collage.
    pub blocks: Vec<InputRichBlock>,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A slideshow (`<tg-slideshow>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockSlideshow {
    /// Elements of the slideshow.
    pub blocks: Vec<InputRichBlock>,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A table (`<table>`).
///
/// `#[non_exhaustive]`: build one with [`InputRichBlockTable::new`], so that Bot
/// API field additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockTable {
    /// Cells of the table.
    pub cells: Vec<Vec<RichBlockTableCell>>,
    /// Pass `true` if the table has borders.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_bordered: Option<bool>,
    /// Pass `true` if the table is striped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_striped: Option<bool>,
    /// Pass `true` if the cells must have smaller indents.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_compact: Option<bool>,
    /// Caption of the table.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichText>,
}

impl InputRichBlockTable {
    /// Creates a table from its rows of cells.
    #[must_use]
    pub fn new(cells: Vec<Vec<RichBlockTableCell>>) -> Self {
        Self {
            cells,
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
        }
    }

    /// Draws borders around the cells.
    #[must_use]
    pub fn is_bordered(mut self, v: bool) -> Self {
        self.is_bordered = Some(v);
        self
    }

    /// Shades alternate rows.
    #[must_use]
    pub fn is_striped(mut self, v: bool) -> Self {
        self.is_striped = Some(v);
        self
    }

    /// Gives the cells smaller indents.
    #[must_use]
    pub fn is_compact(mut self, v: bool) -> Self {
        self.is_compact = Some(v);
        self
    }

    /// Sets the caption of the table.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<RichText>) -> Self {
        self.caption = Some(caption.into());
        self
    }
}

/// An expandable details disclosure block (`<details>`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockDetails {
    /// Always shown summary of the block.
    pub summary: RichText,
    /// Content of the block.
    pub blocks: Vec<InputRichBlock>,
    /// Pass `true` if the content of the block is visible by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_open: Option<bool>,
}

/// A map (`<tg-map>`).
///
/// The map's width and height must not exceed 10000 in total. The width and
/// height ratio must be at most 20.
///
/// `#[non_exhaustive]`: build one with [`InputRichBlockMap::new`], so that Bot
/// API field additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockMap {
    /// Location of the center of the map.
    pub location: Location,
    /// Map zoom level; 0–24.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoom: Option<u8>,
    /// Map width; 0–10000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Map height; 0–10000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockMap {
    /// Creates a map centered on `location`, leaving zoom and size to Telegram.
    #[must_use]
    pub fn new(location: Location) -> Self {
        Self {
            location,
            zoom: None,
            width: None,
            height: None,
            caption: None,
        }
    }

    /// Sets the zoom level; 0–24.
    #[must_use]
    pub fn zoom(mut self, zoom: u8) -> Self {
        self.zoom = Some(zoom);
        self
    }

    /// Sets the width and height of the map.
    #[must_use]
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    /// Sets the caption of the block.
    #[must_use]
    pub fn caption(mut self, caption: RichBlockCaption) -> Self {
        self.caption = Some(caption);
        self
    }
}

/// Buttons shown in one row (`<tg-button-row>`).
///
/// ```rust
/// use rustigram_types::rich_message::{
///     InputRichBlock, InputRichBlockButtons, InputRichMessage, RichMessageButton,
/// };
///
/// let row = InputRichBlockButtons::new(vec![
///     RichMessageButton::callback("Yes", "yes"),
///     RichMessageButton::callback("No", "no"),
/// ]);
/// let message = InputRichMessage::from_blocks(vec![InputRichBlock::Buttons(row)]);
/// ```
///
/// `#[non_exhaustive]`: build one with [`InputRichBlockButtons::new`], so that
/// Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockButtons {
    /// The buttons; 1–8 of them.
    pub buttons: Vec<RichMessageButton>,
    /// Horizontal alignment: `"left"`, `"center"`, or `"right"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
}

impl InputRichBlockButtons {
    /// Creates a row of 1–8 buttons.
    #[must_use]
    pub fn new(buttons: Vec<RichMessageButton>) -> Self {
        Self {
            buttons,
            align: None,
        }
    }

    /// Sets the horizontal alignment: `"left"`, `"center"`, or `"right"`.
    #[must_use]
    pub fn align(mut self, align: impl Into<String>) -> Self {
        self.align = Some(align.into());
        self
    }
}

/// The `type` of the media that a block holds.
///
/// The `InputMedia` structs leave their `type` to the enum around them. A block
/// holds the struct itself, so it has to add the `type` with [`with_type`].
trait BlockMedia: Serialize {
    const TYPE: &'static str;
}

impl BlockMedia for InputMediaAnimation {
    const TYPE: &'static str = "animation";
}

impl BlockMedia for InputMediaAudio {
    const TYPE: &'static str = "audio";
}

impl BlockMedia for InputMediaDocument {
    const TYPE: &'static str = "document";
}

impl BlockMedia for InputMediaPhoto {
    const TYPE: &'static str = "photo";
}

impl BlockMedia for InputMediaVideo {
    const TYPE: &'static str = "video";
}

impl BlockMedia for InputMediaVoiceNote {
    const TYPE: &'static str = "voice_note";
}

/// Serialises the media of a block together with its `type`.
fn with_type<M, S>(media: &M, serializer: S) -> Result<S::Ok, S::Error>
where
    M: BlockMedia,
    S: Serializer,
{
    #[derive(Serialize)]
    struct Typed<'a, M> {
        r#type: &'static str,
        #[serde(flatten)]
        media: &'a M,
    }

    Typed {
        r#type: M::TYPE,
        media,
    }
    .serialize(serializer)
}

/// An animation block (`<video>`). Caption on the inner media is ignored —
/// use this block's own `caption` instead.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockAnimation {
    /// The animation.
    #[serde(serialize_with = "with_type")]
    pub animation: InputMediaAnimation,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A music file block (`<audio>`). Caption on the inner media is ignored —
/// use this block's own `caption` instead.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockAudio {
    /// The audio.
    #[serde(serialize_with = "with_type")]
    pub audio: InputMediaAudio,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A general file block (`<tg-document>`). Caption on the inner media is
/// ignored — use this block's own `caption` instead.
///
/// `#[non_exhaustive]`: build one with [`InputRichBlockDocument::new`], so that
/// Bot API field additions stay non-breaking.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InputRichBlockDocument {
    /// The file.
    #[serde(serialize_with = "with_type")]
    pub document: InputMediaDocument,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockDocument {
    /// Creates a block that holds one file.
    #[must_use]
    pub fn new(document: InputMediaDocument) -> Self {
        Self {
            document,
            caption: None,
        }
    }

    /// Sets the caption of the block.
    #[must_use]
    pub fn caption(mut self, caption: RichBlockCaption) -> Self {
        self.caption = Some(caption);
        self
    }
}

/// A photo block (`<img>`). Caption on the inner media is ignored — use this
/// block's own `caption` instead.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockPhoto {
    /// The photo.
    #[serde(serialize_with = "with_type")]
    pub photo: InputMediaPhoto,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A video block (`<video>`). Caption on the inner media is ignored — use
/// this block's own `caption` instead.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockVideo {
    /// The video.
    #[serde(serialize_with = "with_type")]
    pub video: InputMediaVideo,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A voice note block (`<audio>` in voice-note context). Caption on the inner
/// media is ignored — use this block's own `caption` instead.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockVoiceNote {
    /// The voice note.
    #[serde(serialize_with = "with_type")]
    pub voice_note: InputMediaVoiceNote,
    /// Caption of the block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<RichBlockCaption>,
}

/// A `Thinking…` placeholder for use while a bot streams an AI response.
///
/// Only valid inside [`sendRichMessageDraft`](https://core.telegram.org/bots/api#sendrichmessagedraft)
/// calls, therefore it can't be received in messages. See
/// <https://t.me/addemoji/AIActions> for examples of custom emoji recommended
/// for use in this block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichBlockThinking {
    /// Text of the block. May include custom emoji — see
    /// <https://t.me/addemoji/AIActions> for recommended examples.
    pub text: RichText,
}

// ─── InputRichMessageMedia ──────────────────────────────────────────────────

/// The media to be sent, embedded in an outgoing rich message.
///
/// Referenced from `InputRichMessage.html`/`.markdown` via `tg://photo?id=`,
/// `tg://video?id=`, `tg://document?id=`, and `tg://audio?id=` links.
///
/// Telegram may add kinds, so a `match` needs a `_` arm.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum InputRichMessageMediaKind {
    /// An animation (GIF or silent H.264).
    Animation(InputMediaAnimation),
    /// An audio file treated as music.
    Audio(InputMediaAudio),
    /// A general file.
    Document(InputMediaDocument),
    /// A photo.
    Photo(InputMediaPhoto),
    /// A video.
    Video(InputMediaVideo),
    /// A voice message.
    VoiceNote(InputMediaVoiceNote),
}

/// Describes a media element embedded in an outgoing rich message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichMessageMedia {
    /// Unique identifier of the media, referenced from a `tg://photo?id=`,
    /// `tg://video?id=`, `tg://document?id=`, or `tg://audio?id=` link. 1–64
    /// characters; only `A-Z`, `a-z`, `0-9`, `_` and `-` are allowed.
    pub id: String,
    /// The media to be sent. Everything except the media itself and its
    /// properties is ignored.
    pub media: InputRichMessageMediaKind,
}

// ─── InputRichMessage ─────────────────────────────────────────────────────────

/// Describes a rich message to be sent.
///
/// Exactly one of `html`, `markdown`, or `blocks` must be set.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichMessage {
    /// Rich message content encoded as HTML.
    ///
    /// Mutually exclusive with [`markdown`](Self::markdown) and [`blocks`](Self::blocks).
    /// Use [`media`](Self::media) to specify the media used in the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Rich message content encoded as Markdown.
    ///
    /// Mutually exclusive with [`html`](Self::html) and [`blocks`](Self::blocks).
    /// Use [`media`](Self::media) to specify the media used in the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
    /// Content of the rich message described as a list of blocks.
    ///
    /// Mutually exclusive with [`html`](Self::html) and [`markdown`](Self::markdown).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<InputRichBlock>>,
    /// Media referenced from [`html`](Self::html) or [`markdown`](Self::markdown)
    /// via `tg://photo?id=`, `tg://video?id=`, `tg://document?id=`, and
    /// `tg://audio?id=` links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<InputRichMessageMedia>>,
    /// Pass `true` to render the message right-to-left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_rtl: Option<bool>,
    /// Pass `true` to disable automatic entity detection (URLs, mentions, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_entity_detection: Option<bool>,
}

impl InputRichMessage {
    /// Creates an `InputRichMessage` from an HTML string.
    pub fn from_html(html: impl Into<String>) -> Self {
        Self {
            html: Some(html.into()),
            markdown: None,
            blocks: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }

    /// Creates an `InputRichMessage` from a Markdown string.
    pub fn from_markdown(markdown: impl Into<String>) -> Self {
        Self {
            html: None,
            markdown: Some(markdown.into()),
            blocks: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }

    /// Creates an `InputRichMessage` from a list of explicit blocks.
    pub fn from_blocks(blocks: Vec<InputRichBlock>) -> Self {
        Self {
            html: None,
            markdown: None,
            blocks: Some(blocks),
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
        }
    }

    /// Sets the media referenced by `tg://photo?id=`, `tg://video?id=`,
    /// `tg://document?id=`, and `tg://audio?id=` links in [`html`](Self::html) or
    /// [`markdown`](Self::markdown).
    #[must_use]
    pub fn media(mut self, media: Vec<InputRichMessageMedia>) -> Self {
        self.media = Some(media);
        self
    }

    /// Sets the right-to-left rendering flag.
    #[must_use]
    pub fn rtl(mut self, v: bool) -> Self {
        self.is_rtl = Some(v);
        self
    }

    /// Disables automatic entity detection.
    #[must_use]
    pub fn skip_entity_detection(mut self, v: bool) -> Self {
        self.skip_entity_detection = Some(v);
        self
    }
}

/// Rich message content to be sent as the result of an inline / guest / Web App query.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputRichMessageContent {
    /// The rich message to be sent. Its media can only be files that are already
    /// on Telegram, by `file_id`.
    pub rich_message: InputRichMessage,
}
