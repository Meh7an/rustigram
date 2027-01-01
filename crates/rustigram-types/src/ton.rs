use serde::{Deserialize, Serialize};

use crate::gifts::UniqueGift;
use crate::story::AreaPosition;

/// Service message: a transfer with a TON wallet.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TonWalletTransfer {
    /// Unique identifier of the transaction. May be empty if the transfer has not
    /// been sent yet.
    pub transaction_id: String,
    /// Address of the transfer peer in the TON blockchain.
    pub peer_address: String,
    /// Amount transferred, in the smallest units of the cryptocurrency, as a
    /// decimal number. Negative for an outgoing transfer.
    pub amount: String,
    /// Comment added to the transfer; absent if it has none or if it is encrypted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// A TON wallet card, shown to everyone on the profile page of a user.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TonWalletCard {
    /// Address of the wallet.
    pub address: String,
    /// Balance of the wallet, in the smallest units of the cryptocurrency, as a
    /// decimal number.
    pub amount: String,
    /// Stickers placed on the card.
    pub stickers: Vec<TonWalletCardSticker>,
    /// Address of the NFT of one of the stickers, whose colours are used for the
    /// card background; absent if the default background is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_nft_address: Option<String>,
}

/// A sticker on a TON wallet card.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TonWalletCardSticker {
    /// Position of the sticker on the card.
    pub position: AreaPosition,
    /// The NFT shown as the sticker.
    pub nft: TonNft,
}

/// An NFT in the TON blockchain.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TonNft {
    /// Address of the NFT.
    pub address: String,
    /// Address of the collection the NFT belongs to; absent if unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection_address: Option<String>,
    /// Index of the NFT in its collection, as a decimal number.
    pub index: String,
    /// Name of the NFT.
    pub name: String,
    /// Description of the NFT.
    pub description: String,
    /// Attributes of the NFT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Vec<TonNftAttribute>>,
    /// The unique gift that corresponds to the NFT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift: Option<UniqueGift>,
}

/// An attribute of an NFT in the TON blockchain.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TonNftAttribute {
    /// Trait type of the attribute.
    pub trait_type: String,
    /// Value of the attribute.
    pub value: String,
}
