use serde::{Deserialize, Serialize};

use crate::chat::Chat;
use crate::ton::TonWalletCard;
use crate::unknown::{deserialize_by_type, UnknownKind};
use crate::user::User;

/// An [HTML widget](https://core.telegram.org/bots/widgets) in a message.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Widget {
    /// Identifier of the shared widget, with which
    /// [`sendSharedWidget`](https://core.telegram.org/bots/api#sendsharedwidget)
    /// sends it again; absent if the widget is not shared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Width in logical pixels; absent if the widget takes the whole width of
    /// the message bubble.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Height in logical pixels; absent if the height is not fixed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// HTML code of the widget.
    pub html: String,
    /// Data that is available wherever the widget is shown. It is the same in
    /// all messages with a shared widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_data: Option<String>,
    /// Data that belongs to this message alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_data: Option<String>,
}

/// An incoming query from a widget in a message sent by the bot or via the bot.
///
/// Answer it within 15 seconds with
/// [`answerWidgetQuery`](https://core.telegram.org/bots/api#answerwidgetquery).
///
/// A query can carry a signature or a transaction of the user's TON wallet.
/// Neither is verified by rustigram. Read [`WidgetQueryType`] before you trust
/// one.
///
/// Sealed without [`Default`], because no [`kind`](Self::kind) is an honest
/// default.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WidgetQuery {
    /// Unique identifier for this query.
    pub id: String,
    /// User who sent the query.
    pub from: User,
    /// Chat with the message containing the widget; absent if the widget is in an
    /// inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat: Option<Chat>,
    /// Identifier of the message containing the widget; absent if the widget is in
    /// an inline message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// Identifier of the inline message containing the widget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// Global identifier, uniquely corresponding to the chat to which the message
    /// with the widget was sent.
    pub chat_instance: String,
    /// For a widget in an inline message, the type of the chat the message was sent
    /// to: `sender` for a private chat with the sender of the inline query,
    /// `private`, `group`, `supergroup` or `channel`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_type: Option<String>,
    /// What the query carries.
    #[serde(rename = "type")]
    pub kind: WidgetQueryType,
    /// Data of the query, 1-64 bytes. Every type of query has it, not only
    /// [`WidgetQueryType::Data`].
    pub data: String,
    /// Identifier of the shared widget that sent the query; absent if the widget is
    /// not shared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widget_id: Option<String>,
}

/// An incoming query from a forwarded message with a shared widget of the bot.
///
/// Telegram does not say which chat it comes from. Answer it within 15 seconds
/// with [`answerWidgetQuery`](https://core.telegram.org/bots/api#answerwidgetquery).
///
/// A query can carry a signature or a transaction of the user's TON wallet.
/// Neither is verified by rustigram. Read [`WidgetQueryType`] before you trust
/// one.
///
/// Sealed without [`Default`], because no [`kind`](Self::kind) is an honest
/// default.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SharedWidgetQuery {
    /// Unique identifier for this query.
    pub id: String,
    /// User who sent the query.
    pub from: User,
    /// What the query carries.
    #[serde(rename = "type")]
    pub kind: WidgetQueryType,
    /// Data of the query, 1-64 bytes. Every type of query has it, not only
    /// [`WidgetQueryType::Data`].
    pub data: String,
    /// Identifier of the shared widget that sent the query.
    pub widget_id: String,
}

/// What a query from a widget carries.
///
/// Telegram may add types, so a `match` needs a `_` arm.
///
/// # Nothing here is verified
///
/// rustigram passes signatures and transactions on as they arrive. It does not
/// check a signature, and it does not look a transaction up. Before a bot gives
/// anything in return, it has to do that itself:
///
/// - For [`SignData`](Self::SignData), check the signature, that the public key
///   belongs to the address of the wallet, and that the data was signed for the
///   domain `bot<bot_id>` of this bot.
/// - For [`SentTransaction`](Self::SentTransaction), find the transaction in the
///   TON blockchain, and check that it succeeded, whom it paid and how much. Accept
///   each transaction only once.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum WidgetQueryType {
    /// Data for the bot.
    Data(WidgetQueryTypeData),
    /// Data signed by a TON wallet of the user. Not verified.
    SignData(WidgetQueryTypeSignData),
    /// A transaction sent from a TON wallet of the user. Not verified.
    SentTransaction(WidgetQueryTypeSentTransaction),
    /// A type this version of rustigram does not know.
    #[serde(untagged)]
    Unknown(UnknownKind),
}

deserialize_by_type!(WidgetQueryType {
    "data" => Data,
    "sign_data" => SignData,
    "sent_transaction" => SentTransaction,
});

/// A widget query with data for the bot.
///
/// The data itself is in the field `data` of the query.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryTypeData {
    /// TON wallet card of the user, if it was sent along with the query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_card: Option<TonWalletCard>,
}

/// A widget query with data signed by a TON wallet of the user.
///
/// **rustigram does not check the signature.** [`WidgetQueryType`] lists what to
/// check before you trust it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryTypeSignData {
    /// The wallet that signed the data.
    pub wallet: WidgetQueryWallet,
    /// The signed data, serialised as JSON. It is signed for the domain
    /// `bot<bot_id>`, where `<bot_id>` is the identifier of the bot.
    pub sign_data: String,
}

/// A widget query about a transaction sent from a TON wallet of the user.
///
/// **rustigram does not look the transaction up.** [`WidgetQueryType`] lists what
/// to check before you treat it as a payment.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryTypeSentTransaction {
    /// The wallet from which the transaction was sent.
    pub wallet: WidgetQueryWallet,
    /// Value of `msg_hash` of the transaction.
    pub msg_hash: String,
}

/// A TON wallet of the user, as used in a query from a widget.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WidgetQueryWallet {
    /// Address of the wallet.
    pub address: String,
    /// Balance of the wallet, in the smallest units of the cryptocurrency, as a
    /// decimal number.
    pub amount: String,
    /// Public key of the wallet, hex-encoded; absent if unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Serialised `StateInit` of the wallet contract, Base64-encoded; absent exactly
    /// when `public_key` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_init: Option<String>,
}
