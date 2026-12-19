#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    Card(Box<crate::types::wallet::Card>),
}
impl crate::Serializable for Card {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Card(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Card {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8ed043b1 => Ok(Self::Card(Box::new(<crate::types::wallet::Card>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::Card> for Card {
    fn from(v: crate::types::wallet::Card) -> Self { Self::Card(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CardSticker {
    CardSticker(Box<crate::types::wallet::CardSticker>),
}
impl crate::Serializable for CardSticker {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CardSticker(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CardSticker {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf3010cba => Ok(Self::CardSticker(Box::new(<crate::types::wallet::CardSticker>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::CardSticker> for CardSticker {
    fn from(v: crate::types::wallet::CardSticker) -> Self { Self::CardSticker(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EncryptedSecretPhrasePart {
    EncryptedSecretPhrasePart(Box<crate::types::wallet::EncryptedSecretPhrasePart>),
}
impl crate::Serializable for EncryptedSecretPhrasePart {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EncryptedSecretPhrasePart(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EncryptedSecretPhrasePart {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x18e82537 => Ok(Self::EncryptedSecretPhrasePart(Box::new(<crate::types::wallet::EncryptedSecretPhrasePart>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::EncryptedSecretPhrasePart> for EncryptedSecretPhrasePart {
    fn from(v: crate::types::wallet::EncryptedSecretPhrasePart) -> Self { Self::EncryptedSecretPhrasePart(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExistingBalance {
    ExistingBalance(Box<crate::types::wallet::ExistingBalance>),
}
impl crate::Serializable for ExistingBalance {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExistingBalance(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExistingBalance {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbde90a8d => Ok(Self::ExistingBalance(Box::new(<crate::types::wallet::ExistingBalance>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::ExistingBalance> for ExistingBalance {
    fn from(v: crate::types::wallet::ExistingBalance) -> Self { Self::ExistingBalance(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HolderDc {
    HolderDc(Box<crate::types::wallet::HolderDc>),
}
impl crate::Serializable for HolderDc {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::HolderDc(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for HolderDc {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf9d612ef => Ok(Self::HolderDc(Box::new(<crate::types::wallet::HolderDc>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::HolderDc> for HolderDc {
    fn from(v: crate::types::wallet::HolderDc) -> Self { Self::HolderDc(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NftAttribute {
    NftAttribute(Box<crate::types::wallet::NftAttribute>),
}
impl crate::Serializable for NftAttribute {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::NftAttribute(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for NftAttribute {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4c1ef10e => Ok(Self::NftAttribute(Box::new(<crate::types::wallet::NftAttribute>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::NftAttribute> for NftAttribute {
    fn from(v: crate::types::wallet::NftAttribute) -> Self { Self::NftAttribute(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NftItem {
    NftItem(Box<crate::types::wallet::NftItem>),
}
impl crate::Serializable for NftItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::NftItem(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for NftItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x173dfaf3 => Ok(Self::NftItem(Box::new(<crate::types::wallet::NftItem>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::NftItem> for NftItem {
    fn from(v: crate::types::wallet::NftItem) -> Self { Self::NftItem(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NftItems {
    NftItems(Box<crate::types::wallet::NftItems>),
}
impl crate::Serializable for NftItems {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::NftItems(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for NftItems {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x794d486f => Ok(Self::NftItems(Box::new(<crate::types::wallet::NftItems>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::NftItems> for NftItems {
    fn from(v: crate::types::wallet::NftItems) -> Self { Self::NftItems(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProofChallenge {
    ProofChallenge(Box<crate::types::wallet::ProofChallenge>),
}
impl crate::Serializable for ProofChallenge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ProofChallenge(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ProofChallenge {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x99e41707 => Ok(Self::ProofChallenge(Box::new(<crate::types::wallet::ProofChallenge>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::ProofChallenge> for ProofChallenge {
    fn from(v: crate::types::wallet::ProofChallenge) -> Self { Self::ProofChallenge(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecretPhraseParts {
    SecretPhraseParts(Box<crate::types::wallet::SecretPhraseParts>),
}
impl crate::Serializable for SecretPhraseParts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecretPhraseParts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecretPhraseParts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe6d0ef01 => Ok(Self::SecretPhraseParts(Box::new(<crate::types::wallet::SecretPhraseParts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::SecretPhraseParts> for SecretPhraseParts {
    fn from(v: crate::types::wallet::SecretPhraseParts) -> Self { Self::SecretPhraseParts(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StakingInfo {
    WalletStakingInfo(Box<crate::types::WalletStakingInfo>),
}
impl crate::Serializable for StakingInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletStakingInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StakingInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x77f36bf3 => Ok(Self::WalletStakingInfo(Box::new(<crate::types::WalletStakingInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletStakingInfo> for StakingInfo {
    fn from(v: crate::types::WalletStakingInfo) -> Self { Self::WalletStakingInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StakingPrepared {
    WalletStakingPrepared(Box<crate::types::WalletStakingPrepared>),
}
impl crate::Serializable for StakingPrepared {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletStakingPrepared(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StakingPrepared {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3ea23faf => Ok(Self::WalletStakingPrepared(Box::new(<crate::types::WalletStakingPrepared>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletStakingPrepared> for StakingPrepared {
    fn from(v: crate::types::WalletStakingPrepared) -> Self { Self::WalletStakingPrepared(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TonConnectChallenge {
    TonConnectChallenge(Box<crate::types::wallet::TonConnectChallenge>),
}
impl crate::Serializable for TonConnectChallenge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonConnectChallenge(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TonConnectChallenge {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4bc89693 => Ok(Self::TonConnectChallenge(Box::new(<crate::types::wallet::TonConnectChallenge>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::TonConnectChallenge> for TonConnectChallenge {
    fn from(v: crate::types::wallet::TonConnectChallenge) -> Self { Self::TonConnectChallenge(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TonConnectPending {
    TonConnectPending(Box<crate::types::wallet::TonConnectPending>),
}
impl crate::Serializable for TonConnectPending {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonConnectPending(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TonConnectPending {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x85c0f124 => Ok(Self::TonConnectPending(Box::new(<crate::types::wallet::TonConnectPending>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::TonConnectPending> for TonConnectPending {
    fn from(v: crate::types::wallet::TonConnectPending) -> Self { Self::TonConnectPending(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TonConnectSessions {
    TonConnectSessions(Box<crate::types::wallet::TonConnectSessions>),
}
impl crate::Serializable for TonConnectSessions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonConnectSessions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TonConnectSessions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0e1f6896 => Ok(Self::TonConnectSessions(Box::new(<crate::types::wallet::TonConnectSessions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::TonConnectSessions> for TonConnectSessions {
    fn from(v: crate::types::wallet::TonConnectSessions) -> Self { Self::TonConnectSessions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Transactions {
    Transactions(Box<crate::types::wallet::Transactions>),
}
impl crate::Serializable for Transactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Transactions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Transactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4322d5a5 => Ok(Self::Transactions(Box::new(<crate::types::wallet::Transactions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::Transactions> for Transactions {
    fn from(v: crate::types::wallet::Transactions) -> Self { Self::Transactions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserAddresses {
    UserAddresses(Box<crate::types::wallet::UserAddresses>),
}
impl crate::Serializable for UserAddresses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserAddresses(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UserAddresses {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x928e7b55 => Ok(Self::UserAddresses(Box::new(<crate::types::wallet::UserAddresses>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::wallet::UserAddresses> for UserAddresses {
    fn from(v: crate::types::wallet::UserAddresses) -> Self { Self::UserAddresses(Box::new(v)) }
}

