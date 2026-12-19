#[derive(Clone, Debug, PartialEq)]
pub struct UserAddresses {
    pub addresses: Vec<crate::enums::WalletUserAddress>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for UserAddresses {
    const CONSTRUCTOR_ID: u32 = 0x928e7b55;
}
impl crate::Serializable for UserAddresses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.addresses.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for UserAddresses {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let addresses = <Vec<crate::enums::WalletUserAddress>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            addresses,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Transactions {
    pub balance: i64,
    pub transactions: Vec<crate::enums::WalletTransaction>,
    pub next_offset: Option<String>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Transactions {
    const CONSTRUCTOR_ID: u32 = 0x4322d5a5;
}
impl crate::Serializable for Transactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.balance.serialize(buf);
        self.transactions.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Transactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let balance = <i64>::deserialize(buf)?;
        let transactions = <Vec<crate::enums::WalletTransaction>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            balance,
            transactions,
            next_offset,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SecretPhraseParts {
    pub token: String,
    pub dcs: Vec<i32>,
}
impl crate::Identifiable for SecretPhraseParts {
    const CONSTRUCTOR_ID: u32 = 0xe6d0ef01;
}
impl crate::Serializable for SecretPhraseParts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
        self.dcs.serialize(buf);
    }
}
impl crate::Deserializable for SecretPhraseParts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let token = <String>::deserialize(buf)?;
        let dcs = <Vec<i32>>::deserialize(buf)?;
        Ok(Self {
            token,
            dcs,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EncryptedSecretPhrasePart {
    pub data: Vec<u8>,
}
impl crate::Identifiable for EncryptedSecretPhrasePart {
    const CONSTRUCTOR_ID: u32 = 0x18e82537;
}
impl crate::Serializable for EncryptedSecretPhrasePart {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::Deserializable for EncryptedSecretPhrasePart {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let data = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            data,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HolderDc {
    pub dc: i32,
    pub public_key: Vec<u8>,
}
impl crate::Identifiable for HolderDc {
    const CONSTRUCTOR_ID: u32 = 0xf9d612ef;
}
impl crate::Serializable for HolderDc {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.dc.serialize(buf);
        self.public_key.serialize(buf);
    }
}
impl crate::Deserializable for HolderDc {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let dc = <i32>::deserialize(buf)?;
        let public_key = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            dc,
            public_key,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProofChallenge {
    pub payload: String,
    pub expires: i32,
    pub domain: String,
}
impl crate::Identifiable for ProofChallenge {
    const CONSTRUCTOR_ID: u32 = 0x99e41707;
}
impl crate::Serializable for ProofChallenge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.payload.serialize(buf);
        self.expires.serialize(buf);
        self.domain.serialize(buf);
    }
}
impl crate::Deserializable for ProofChallenge {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let payload = <String>::deserialize(buf)?;
        let expires = <i32>::deserialize(buf)?;
        let domain = <String>::deserialize(buf)?;
        Ok(Self {
            payload,
            expires,
            domain,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectChallenge {
    pub challenge: Vec<u8>,
    pub event_id: i64,
}
impl crate::Identifiable for TonConnectChallenge {
    const CONSTRUCTOR_ID: u32 = 0x4bc89693;
}
impl crate::Serializable for TonConnectChallenge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.challenge.serialize(buf);
        self.event_id.serialize(buf);
    }
}
impl crate::Deserializable for TonConnectChallenge {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let challenge = <Vec<u8>>::deserialize(buf)?;
        let event_id = <i64>::deserialize(buf)?;
        Ok(Self {
            challenge,
            event_id,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectPending {
    pub session: crate::enums::TonConnectSession,
    pub requests: Vec<crate::enums::TonConnectRequest>,
}
impl crate::Identifiable for TonConnectPending {
    const CONSTRUCTOR_ID: u32 = 0x85c0f124;
}
impl crate::Serializable for TonConnectPending {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.session.serialize(buf);
        self.requests.serialize(buf);
    }
}
impl crate::Deserializable for TonConnectPending {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let session = <crate::enums::TonConnectSession>::deserialize(buf)?;
        let requests = <Vec<crate::enums::TonConnectRequest>>::deserialize(buf)?;
        Ok(Self {
            session,
            requests,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TonConnectSessions {
    pub sessions: Vec<crate::enums::TonConnectSession>,
}
impl crate::Identifiable for TonConnectSessions {
    const CONSTRUCTOR_ID: u32 = 0x0e1f6896;
}
impl crate::Serializable for TonConnectSessions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.sessions.serialize(buf);
    }
}
impl crate::Deserializable for TonConnectSessions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let sessions = <Vec<crate::enums::TonConnectSession>>::deserialize(buf)?;
        Ok(Self {
            sessions,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExistingBalance {
    pub has_balance: bool,
    pub url: String,
}
impl crate::Identifiable for ExistingBalance {
    const CONSTRUCTOR_ID: u32 = 0xbde90a8d;
}
impl crate::Serializable for ExistingBalance {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.has_balance { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::Deserializable for ExistingBalance {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let has_balance = (_flag_flags & (1 << 0)) != 0;
        let url = <String>::deserialize(buf)?;
        Ok(Self {
            has_balance,
            url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NftAttribute {
    pub trait_type: String,
    pub value: String,
}
impl crate::Identifiable for NftAttribute {
    const CONSTRUCTOR_ID: u32 = 0x4c1ef10e;
}
impl crate::Serializable for NftAttribute {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.trait_type.serialize(buf);
        self.value.serialize(buf);
    }
}
impl crate::Deserializable for NftAttribute {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let trait_type = <String>::deserialize(buf)?;
        let value = <String>::deserialize(buf)?;
        Ok(Self {
            trait_type,
            value,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NftItem {
    pub collection_address: Option<String>,
    pub address: String,
    pub owner_address: String,
    pub index: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub image: Option<crate::enums::WebDocument>,
    pub image_small: Option<crate::enums::WebDocument>,
    pub content_url: Option<crate::enums::WebDocument>,
    pub lottie: Option<crate::enums::WebDocument>,
    pub attributes: Option<Vec<crate::enums::wallet::NftAttribute>>,
    pub extra: Option<crate::enums::DataJSON>,
    pub gift: Option<crate::enums::StarGift>,
}
impl crate::Identifiable for NftItem {
    const CONSTRUCTOR_ID: u32 = 0x173dfaf3;
}
impl crate::Serializable for NftItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.collection_address.is_some() { _flag_flags |= 1 << 0; }
        if self.name.is_some() { _flag_flags |= 1 << 1; }
        if self.description.is_some() { _flag_flags |= 1 << 2; }
        if self.image.is_some() { _flag_flags |= 1 << 3; }
        if self.image_small.is_some() { _flag_flags |= 1 << 4; }
        if self.content_url.is_some() { _flag_flags |= 1 << 5; }
        if self.lottie.is_some() { _flag_flags |= 1 << 6; }
        if self.attributes.is_some() { _flag_flags |= 1 << 7; }
        if self.extra.is_some() { _flag_flags |= 1 << 8; }
        if self.gift.is_some() { _flag_flags |= 1 << 9; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.collection_address { v.serialize(buf); }
        self.address.serialize(buf);
        self.owner_address.serialize(buf);
        self.index.serialize(buf);
        if let Some(ref v) = self.name { v.serialize(buf); }
        if let Some(ref v) = self.description { v.serialize(buf); }
        if let Some(ref v) = self.image { v.serialize(buf); }
        if let Some(ref v) = self.image_small { v.serialize(buf); }
        if let Some(ref v) = self.content_url { v.serialize(buf); }
        if let Some(ref v) = self.lottie { v.serialize(buf); }
        if let Some(ref v) = self.attributes { v.serialize(buf); }
        if let Some(ref v) = self.extra { v.serialize(buf); }
        if let Some(ref v) = self.gift { v.serialize(buf); }
    }
}
impl crate::Deserializable for NftItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let collection_address = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let address = <String>::deserialize(buf)?;
        let owner_address = <String>::deserialize(buf)?;
        let index = <String>::deserialize(buf)?;
        let name = if (_flag_flags & (1 << 1)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let description = if (_flag_flags & (1 << 2)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let image = if (_flag_flags & (1 << 3)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let image_small = if (_flag_flags & (1 << 4)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let content_url = if (_flag_flags & (1 << 5)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let lottie = if (_flag_flags & (1 << 6)) != 0 { Some(<crate::enums::WebDocument>::deserialize(buf)?) } else { None };
        let attributes = if (_flag_flags & (1 << 7)) != 0 { Some(<Vec<crate::enums::wallet::NftAttribute>>::deserialize(buf)?) } else { None };
        let extra = if (_flag_flags & (1 << 8)) != 0 { Some(<crate::enums::DataJSON>::deserialize(buf)?) } else { None };
        let gift = if (_flag_flags & (1 << 9)) != 0 { Some(<crate::enums::StarGift>::deserialize(buf)?) } else { None };
        Ok(Self {
            collection_address,
            address,
            owner_address,
            index,
            name,
            description,
            image,
            image_small,
            content_url,
            lottie,
            attributes,
            extra,
            gift,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NftItems {
    pub items: Vec<crate::enums::wallet::NftItem>,
    pub next_offset: Option<String>,
}
impl crate::Identifiable for NftItems {
    const CONSTRUCTOR_ID: u32 = 0x794d486f;
}
impl crate::Serializable for NftItems {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.items.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
    }
}
impl crate::Deserializable for NftItems {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let items = <Vec<crate::enums::wallet::NftItem>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            items,
            next_offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardSticker {
    pub coordinates: crate::enums::MediaAreaCoordinates,
    pub nft: crate::enums::wallet::NftItem,
}
impl crate::Identifiable for CardSticker {
    const CONSTRUCTOR_ID: u32 = 0xf3010cba;
}
impl crate::Serializable for CardSticker {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.coordinates.serialize(buf);
        self.nft.serialize(buf);
    }
}
impl crate::Deserializable for CardSticker {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let coordinates = <crate::enums::MediaAreaCoordinates>::deserialize(buf)?;
        let nft = <crate::enums::wallet::NftItem>::deserialize(buf)?;
        Ok(Self {
            coordinates,
            nft,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub stickers: Option<Vec<crate::enums::wallet::CardSticker>>,
    pub bg_nft_item: Option<crate::enums::wallet::NftItem>,
    pub address: String,
    pub balance: i64,
}
impl crate::Identifiable for Card {
    const CONSTRUCTOR_ID: u32 = 0x8ed043b1;
}
impl crate::Serializable for Card {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.stickers.is_some() { _flag_flags |= 1 << 0; }
        if self.bg_nft_item.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.stickers { v.serialize(buf); }
        if let Some(ref v) = self.bg_nft_item { v.serialize(buf); }
        self.address.serialize(buf);
        self.balance.serialize(buf);
    }
}
impl crate::Deserializable for Card {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let stickers = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::wallet::CardSticker>>::deserialize(buf)?) } else { None };
        let bg_nft_item = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::wallet::NftItem>::deserialize(buf)?) } else { None };
        let address = <String>::deserialize(buf)?;
        let balance = <i64>::deserialize(buf)?;
        Ok(Self {
            stickers,
            bg_nft_item,
            address,
            balance,
        })
    }
}

