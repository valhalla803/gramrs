#[derive(Clone, Debug, PartialEq)]
pub enum BankCardData {
    BankCardData(Box<crate::types::payments::BankCardData>),
}
impl crate::Serializable for BankCardData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BankCardData(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BankCardData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3e24e573 => Ok(Self::BankCardData(Box::new(<crate::types::payments::BankCardData>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::BankCardData> for BankCardData {
    fn from(v: crate::types::payments::BankCardData) -> Self { Self::BankCardData(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CheckCanSendGiftResult {
    CheckCanSendGiftResultOk,
    CheckCanSendGiftResultFail(Box<crate::types::payments::CheckCanSendGiftResultFail>),
}
impl crate::Serializable for CheckCanSendGiftResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CheckCanSendGiftResultOk => 0x374fa7adu32.serialize(buf),
            Self::CheckCanSendGiftResultFail(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CheckCanSendGiftResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x374fa7ad => Ok(Self::CheckCanSendGiftResultOk),
            0xd5e58274 => Ok(Self::CheckCanSendGiftResultFail(Box::new(<crate::types::payments::CheckCanSendGiftResultFail>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::CheckCanSendGiftResultOk> for CheckCanSendGiftResult {
    fn from(_: crate::types::payments::CheckCanSendGiftResultOk) -> Self { Self::CheckCanSendGiftResultOk }
}
impl From<crate::types::payments::CheckCanSendGiftResultFail> for CheckCanSendGiftResult {
    fn from(v: crate::types::payments::CheckCanSendGiftResultFail) -> Self { Self::CheckCanSendGiftResultFail(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CheckedGiftCode {
    CheckedGiftCode(Box<crate::types::payments::CheckedGiftCode>),
}
impl crate::Serializable for CheckedGiftCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CheckedGiftCode(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CheckedGiftCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xeb983f8f => Ok(Self::CheckedGiftCode(Box::new(<crate::types::payments::CheckedGiftCode>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::CheckedGiftCode> for CheckedGiftCode {
    fn from(v: crate::types::payments::CheckedGiftCode) -> Self { Self::CheckedGiftCode(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConnectedStarRefBots {
    ConnectedStarRefBots(Box<crate::types::payments::ConnectedStarRefBots>),
}
impl crate::Serializable for ConnectedStarRefBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ConnectedStarRefBots(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ConnectedStarRefBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x98d5ea1d => Ok(Self::ConnectedStarRefBots(Box::new(<crate::types::payments::ConnectedStarRefBots>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::ConnectedStarRefBots> for ConnectedStarRefBots {
    fn from(v: crate::types::payments::ConnectedStarRefBots) -> Self { Self::ConnectedStarRefBots(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CurrencyRates {
    CurrencyRates(Box<crate::types::payments::CurrencyRates>),
}
impl crate::Serializable for CurrencyRates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CurrencyRates(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CurrencyRates {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbbcce4c2 => Ok(Self::CurrencyRates(Box::new(<crate::types::payments::CurrencyRates>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::CurrencyRates> for CurrencyRates {
    fn from(v: crate::types::payments::CurrencyRates) -> Self { Self::CurrencyRates(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedInvoice {
    ExportedInvoice(Box<crate::types::payments::ExportedInvoice>),
}
impl crate::Serializable for ExportedInvoice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedInvoice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedInvoice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xaed0cbd9 => Ok(Self::ExportedInvoice(Box::new(<crate::types::payments::ExportedInvoice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::ExportedInvoice> for ExportedInvoice {
    fn from(v: crate::types::payments::ExportedInvoice) -> Self { Self::ExportedInvoice(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GiveawayInfo {
    GiveawayInfo(Box<crate::types::payments::GiveawayInfo>),
    GiveawayInfoResults(Box<crate::types::payments::GiveawayInfoResults>),
}
impl crate::Serializable for GiveawayInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GiveawayInfo(v) => v.serialize(buf),
            Self::GiveawayInfoResults(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GiveawayInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4367daa0 => Ok(Self::GiveawayInfo(Box::new(<crate::types::payments::GiveawayInfo>::deserialize(buf)?))),
            0xe175e66f => Ok(Self::GiveawayInfoResults(Box::new(<crate::types::payments::GiveawayInfoResults>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::GiveawayInfo> for GiveawayInfo {
    fn from(v: crate::types::payments::GiveawayInfo) -> Self { Self::GiveawayInfo(Box::new(v)) }
}
impl From<crate::types::payments::GiveawayInfoResults> for GiveawayInfo {
    fn from(v: crate::types::payments::GiveawayInfoResults) -> Self { Self::GiveawayInfoResults(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentForm {
    PaymentForm(Box<crate::types::payments::PaymentForm>),
    PaymentFormStars(Box<crate::types::payments::PaymentFormStars>),
    PaymentFormStarGift(Box<crate::types::payments::PaymentFormStarGift>),
}
impl crate::Serializable for PaymentForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaymentForm(v) => v.serialize(buf),
            Self::PaymentFormStars(v) => v.serialize(buf),
            Self::PaymentFormStarGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaymentForm {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa0058751 => Ok(Self::PaymentForm(Box::new(<crate::types::payments::PaymentForm>::deserialize(buf)?))),
            0x7bf6b15c => Ok(Self::PaymentFormStars(Box::new(<crate::types::payments::PaymentFormStars>::deserialize(buf)?))),
            0xb425cfe1 => Ok(Self::PaymentFormStarGift(Box::new(<crate::types::payments::PaymentFormStarGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::PaymentForm> for PaymentForm {
    fn from(v: crate::types::payments::PaymentForm) -> Self { Self::PaymentForm(Box::new(v)) }
}
impl From<crate::types::payments::PaymentFormStars> for PaymentForm {
    fn from(v: crate::types::payments::PaymentFormStars) -> Self { Self::PaymentFormStars(Box::new(v)) }
}
impl From<crate::types::payments::PaymentFormStarGift> for PaymentForm {
    fn from(v: crate::types::payments::PaymentFormStarGift) -> Self { Self::PaymentFormStarGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentReceipt {
    PaymentReceipt(Box<crate::types::payments::PaymentReceipt>),
    PaymentReceiptStars(Box<crate::types::payments::PaymentReceiptStars>),
}
impl crate::Serializable for PaymentReceipt {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaymentReceipt(v) => v.serialize(buf),
            Self::PaymentReceiptStars(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaymentReceipt {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x70c4fe03 => Ok(Self::PaymentReceipt(Box::new(<crate::types::payments::PaymentReceipt>::deserialize(buf)?))),
            0xdabbf83a => Ok(Self::PaymentReceiptStars(Box::new(<crate::types::payments::PaymentReceiptStars>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::PaymentReceipt> for PaymentReceipt {
    fn from(v: crate::types::payments::PaymentReceipt) -> Self { Self::PaymentReceipt(Box::new(v)) }
}
impl From<crate::types::payments::PaymentReceiptStars> for PaymentReceipt {
    fn from(v: crate::types::payments::PaymentReceiptStars) -> Self { Self::PaymentReceiptStars(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentResult {
    PaymentResult(Box<crate::types::payments::PaymentResult>),
    PaymentVerificationNeeded(Box<crate::types::payments::PaymentVerificationNeeded>),
}
impl crate::Serializable for PaymentResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaymentResult(v) => v.serialize(buf),
            Self::PaymentVerificationNeeded(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaymentResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4e5f810d => Ok(Self::PaymentResult(Box::new(<crate::types::payments::PaymentResult>::deserialize(buf)?))),
            0xd8411139 => Ok(Self::PaymentVerificationNeeded(Box::new(<crate::types::payments::PaymentVerificationNeeded>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::PaymentResult> for PaymentResult {
    fn from(v: crate::types::payments::PaymentResult) -> Self { Self::PaymentResult(Box::new(v)) }
}
impl From<crate::types::payments::PaymentVerificationNeeded> for PaymentResult {
    fn from(v: crate::types::payments::PaymentVerificationNeeded) -> Self { Self::PaymentVerificationNeeded(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResaleStarGifts {
    ResaleStarGifts(Box<crate::types::payments::ResaleStarGifts>),
}
impl crate::Serializable for ResaleStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ResaleStarGifts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ResaleStarGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x947a12df => Ok(Self::ResaleStarGifts(Box::new(<crate::types::payments::ResaleStarGifts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::ResaleStarGifts> for ResaleStarGifts {
    fn from(v: crate::types::payments::ResaleStarGifts) -> Self { Self::ResaleStarGifts(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedInfo {
    SavedInfo(Box<crate::types::payments::SavedInfo>),
}
impl crate::Serializable for SavedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfb8fe43c => Ok(Self::SavedInfo(Box::new(<crate::types::payments::SavedInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::SavedInfo> for SavedInfo {
    fn from(v: crate::types::payments::SavedInfo) -> Self { Self::SavedInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedStarGifts {
    SavedStarGifts(Box<crate::types::payments::SavedStarGifts>),
}
impl crate::Serializable for SavedStarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedStarGifts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedStarGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x95f389b1 => Ok(Self::SavedStarGifts(Box::new(<crate::types::payments::SavedStarGifts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::SavedStarGifts> for SavedStarGifts {
    fn from(v: crate::types::payments::SavedStarGifts) -> Self { Self::SavedStarGifts(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftActiveAuctions {
    StarGiftActiveAuctionsNotModified,
    StarGiftActiveAuctions(Box<crate::types::payments::StarGiftActiveAuctions>),
}
impl crate::Serializable for StarGiftActiveAuctions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftActiveAuctionsNotModified => 0xdb33dad0u32.serialize(buf),
            Self::StarGiftActiveAuctions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftActiveAuctions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdb33dad0 => Ok(Self::StarGiftActiveAuctionsNotModified),
            0xaef6abbc => Ok(Self::StarGiftActiveAuctions(Box::new(<crate::types::payments::StarGiftActiveAuctions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftActiveAuctionsNotModified> for StarGiftActiveAuctions {
    fn from(_: crate::types::payments::StarGiftActiveAuctionsNotModified) -> Self { Self::StarGiftActiveAuctionsNotModified }
}
impl From<crate::types::payments::StarGiftActiveAuctions> for StarGiftActiveAuctions {
    fn from(v: crate::types::payments::StarGiftActiveAuctions) -> Self { Self::StarGiftActiveAuctions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAuctionAcquiredGifts {
    StarGiftAuctionAcquiredGifts(Box<crate::types::payments::StarGiftAuctionAcquiredGifts>),
}
impl crate::Serializable for StarGiftAuctionAcquiredGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAuctionAcquiredGifts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAuctionAcquiredGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7d5bd1f0 => Ok(Self::StarGiftAuctionAcquiredGifts(Box::new(<crate::types::payments::StarGiftAuctionAcquiredGifts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftAuctionAcquiredGifts> for StarGiftAuctionAcquiredGifts {
    fn from(v: crate::types::payments::StarGiftAuctionAcquiredGifts) -> Self { Self::StarGiftAuctionAcquiredGifts(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAuctionState {
    StarGiftAuctionState(Box<crate::types::payments::StarGiftAuctionState>),
}
impl crate::Serializable for StarGiftAuctionState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAuctionState(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAuctionState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6b39f4ec => Ok(Self::StarGiftAuctionState(Box::new(<crate::types::payments::StarGiftAuctionState>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftAuctionState> for StarGiftAuctionState {
    fn from(v: crate::types::payments::StarGiftAuctionState) -> Self { Self::StarGiftAuctionState(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftCollections {
    StarGiftCollectionsNotModified,
    StarGiftCollections(Box<crate::types::payments::StarGiftCollections>),
}
impl crate::Serializable for StarGiftCollections {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftCollectionsNotModified => 0xa0ba4f17u32.serialize(buf),
            Self::StarGiftCollections(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftCollections {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa0ba4f17 => Ok(Self::StarGiftCollectionsNotModified),
            0x8a2932f3 => Ok(Self::StarGiftCollections(Box::new(<crate::types::payments::StarGiftCollections>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftCollectionsNotModified> for StarGiftCollections {
    fn from(_: crate::types::payments::StarGiftCollectionsNotModified) -> Self { Self::StarGiftCollectionsNotModified }
}
impl From<crate::types::payments::StarGiftCollections> for StarGiftCollections {
    fn from(v: crate::types::payments::StarGiftCollections) -> Self { Self::StarGiftCollections(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftDepositPayload {
    StarGiftDepositPayload(Box<crate::types::payments::StarGiftDepositPayload>),
}
impl crate::Serializable for StarGiftDepositPayload {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftDepositPayload(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftDepositPayload {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x725bb4eb => Ok(Self::StarGiftDepositPayload(Box::new(<crate::types::payments::StarGiftDepositPayload>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftDepositPayload> for StarGiftDepositPayload {
    fn from(v: crate::types::payments::StarGiftDepositPayload) -> Self { Self::StarGiftDepositPayload(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftOnchainOfferTx {
    StarGiftOnchainOfferTx(Box<crate::types::payments::StarGiftOnchainOfferTx>),
}
impl crate::Serializable for StarGiftOnchainOfferTx {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftOnchainOfferTx(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftOnchainOfferTx {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfe5681cf => Ok(Self::StarGiftOnchainOfferTx(Box::new(<crate::types::payments::StarGiftOnchainOfferTx>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftOnchainOfferTx> for StarGiftOnchainOfferTx {
    fn from(v: crate::types::payments::StarGiftOnchainOfferTx) -> Self { Self::StarGiftOnchainOfferTx(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftOnchainOfferTxInitState {
    StarGiftOnchainOfferTxInitState(Box<crate::types::payments::StarGiftOnchainOfferTxInitState>),
}
impl crate::Serializable for StarGiftOnchainOfferTxInitState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftOnchainOfferTxInitState(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftOnchainOfferTxInitState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x08d6e475 => Ok(Self::StarGiftOnchainOfferTxInitState(Box::new(<crate::types::payments::StarGiftOnchainOfferTxInitState>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftOnchainOfferTxInitState> for StarGiftOnchainOfferTxInitState {
    fn from(v: crate::types::payments::StarGiftOnchainOfferTxInitState) -> Self { Self::StarGiftOnchainOfferTxInitState(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftOnchainOfferTxMessage {
    StarGiftOnchainOfferTxMessage(Box<crate::types::payments::StarGiftOnchainOfferTxMessage>),
}
impl crate::Serializable for StarGiftOnchainOfferTxMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftOnchainOfferTxMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftOnchainOfferTxMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x889c8615 => Ok(Self::StarGiftOnchainOfferTxMessage(Box::new(<crate::types::payments::StarGiftOnchainOfferTxMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftOnchainOfferTxMessage> for StarGiftOnchainOfferTxMessage {
    fn from(v: crate::types::payments::StarGiftOnchainOfferTxMessage) -> Self { Self::StarGiftOnchainOfferTxMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftOnchainSalePayload {
    StarGiftOnchainSalePayload(Box<crate::types::payments::StarGiftOnchainSalePayload>),
    StarGiftOnchainFixedSalePayload(Box<crate::types::payments::StarGiftOnchainFixedSalePayload>),
}
impl crate::Serializable for StarGiftOnchainSalePayload {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftOnchainSalePayload(v) => v.serialize(buf),
            Self::StarGiftOnchainFixedSalePayload(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftOnchainSalePayload {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3d1356f0 => Ok(Self::StarGiftOnchainSalePayload(Box::new(<crate::types::payments::StarGiftOnchainSalePayload>::deserialize(buf)?))),
            0x82f9c2b7 => Ok(Self::StarGiftOnchainFixedSalePayload(Box::new(<crate::types::payments::StarGiftOnchainFixedSalePayload>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftOnchainSalePayload> for StarGiftOnchainSalePayload {
    fn from(v: crate::types::payments::StarGiftOnchainSalePayload) -> Self { Self::StarGiftOnchainSalePayload(Box::new(v)) }
}
impl From<crate::types::payments::StarGiftOnchainFixedSalePayload> for StarGiftOnchainSalePayload {
    fn from(v: crate::types::payments::StarGiftOnchainFixedSalePayload) -> Self { Self::StarGiftOnchainFixedSalePayload(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftUpgradeAttributes {
    StarGiftUpgradeAttributes(Box<crate::types::payments::StarGiftUpgradeAttributes>),
}
impl crate::Serializable for StarGiftUpgradeAttributes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftUpgradeAttributes(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftUpgradeAttributes {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x46c6e36f => Ok(Self::StarGiftUpgradeAttributes(Box::new(<crate::types::payments::StarGiftUpgradeAttributes>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftUpgradeAttributes> for StarGiftUpgradeAttributes {
    fn from(v: crate::types::payments::StarGiftUpgradeAttributes) -> Self { Self::StarGiftUpgradeAttributes(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftUpgradePreview {
    StarGiftUpgradePreview(Box<crate::types::payments::StarGiftUpgradePreview>),
}
impl crate::Serializable for StarGiftUpgradePreview {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftUpgradePreview(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftUpgradePreview {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3de1dfed => Ok(Self::StarGiftUpgradePreview(Box::new(<crate::types::payments::StarGiftUpgradePreview>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftUpgradePreview> for StarGiftUpgradePreview {
    fn from(v: crate::types::payments::StarGiftUpgradePreview) -> Self { Self::StarGiftUpgradePreview(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftWithdrawalUrl {
    StarGiftWithdrawalUrl(Box<crate::types::payments::StarGiftWithdrawalUrl>),
}
impl crate::Serializable for StarGiftWithdrawalUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftWithdrawalUrl(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftWithdrawalUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x84aa3a9c => Ok(Self::StarGiftWithdrawalUrl(Box::new(<crate::types::payments::StarGiftWithdrawalUrl>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftWithdrawalUrl> for StarGiftWithdrawalUrl {
    fn from(v: crate::types::payments::StarGiftWithdrawalUrl) -> Self { Self::StarGiftWithdrawalUrl(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGifts {
    StarGiftsNotModified,
    StarGifts(Box<crate::types::payments::StarGifts>),
}
impl crate::Serializable for StarGifts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftsNotModified => 0xa388a368u32.serialize(buf),
            Self::StarGifts(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGifts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa388a368 => Ok(Self::StarGiftsNotModified),
            0x2ed82995 => Ok(Self::StarGifts(Box::new(<crate::types::payments::StarGifts>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarGiftsNotModified> for StarGifts {
    fn from(_: crate::types::payments::StarGiftsNotModified) -> Self { Self::StarGiftsNotModified }
}
impl From<crate::types::payments::StarGifts> for StarGifts {
    fn from(v: crate::types::payments::StarGifts) -> Self { Self::StarGifts(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsRevenueAdsAccountUrl {
    StarsRevenueAdsAccountUrl(Box<crate::types::payments::StarsRevenueAdsAccountUrl>),
}
impl crate::Serializable for StarsRevenueAdsAccountUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsRevenueAdsAccountUrl(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsRevenueAdsAccountUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x394e7f21 => Ok(Self::StarsRevenueAdsAccountUrl(Box::new(<crate::types::payments::StarsRevenueAdsAccountUrl>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarsRevenueAdsAccountUrl> for StarsRevenueAdsAccountUrl {
    fn from(v: crate::types::payments::StarsRevenueAdsAccountUrl) -> Self { Self::StarsRevenueAdsAccountUrl(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsRevenueStats {
    StarsRevenueStats(Box<crate::types::payments::StarsRevenueStats>),
}
impl crate::Serializable for StarsRevenueStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsRevenueStats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsRevenueStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6c207376 => Ok(Self::StarsRevenueStats(Box::new(<crate::types::payments::StarsRevenueStats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarsRevenueStats> for StarsRevenueStats {
    fn from(v: crate::types::payments::StarsRevenueStats) -> Self { Self::StarsRevenueStats(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsRevenueWithdrawalUrl {
    StarsRevenueWithdrawalUrl(Box<crate::types::payments::StarsRevenueWithdrawalUrl>),
}
impl crate::Serializable for StarsRevenueWithdrawalUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsRevenueWithdrawalUrl(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsRevenueWithdrawalUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1dab80b7 => Ok(Self::StarsRevenueWithdrawalUrl(Box::new(<crate::types::payments::StarsRevenueWithdrawalUrl>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarsRevenueWithdrawalUrl> for StarsRevenueWithdrawalUrl {
    fn from(v: crate::types::payments::StarsRevenueWithdrawalUrl) -> Self { Self::StarsRevenueWithdrawalUrl(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsStatus {
    StarsStatus(Box<crate::types::payments::StarsStatus>),
}
impl crate::Serializable for StarsStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsStatus(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6c9ce8ed => Ok(Self::StarsStatus(Box::new(<crate::types::payments::StarsStatus>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::StarsStatus> for StarsStatus {
    fn from(v: crate::types::payments::StarsStatus) -> Self { Self::StarsStatus(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SuggestedStarRefBots {
    SuggestedStarRefBots(Box<crate::types::payments::SuggestedStarRefBots>),
}
impl crate::Serializable for SuggestedStarRefBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SuggestedStarRefBots(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SuggestedStarRefBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb4d5d859 => Ok(Self::SuggestedStarRefBots(Box::new(<crate::types::payments::SuggestedStarRefBots>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::SuggestedStarRefBots> for SuggestedStarRefBots {
    fn from(v: crate::types::payments::SuggestedStarRefBots) -> Self { Self::SuggestedStarRefBots(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UniqueStarGift {
    UniqueStarGift(Box<crate::types::payments::UniqueStarGift>),
}
impl crate::Serializable for UniqueStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UniqueStarGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UniqueStarGift {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x416c56e8 => Ok(Self::UniqueStarGift(Box::new(<crate::types::payments::UniqueStarGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::UniqueStarGift> for UniqueStarGift {
    fn from(v: crate::types::payments::UniqueStarGift) -> Self { Self::UniqueStarGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UniqueStarGiftValueInfo {
    UniqueStarGiftValueInfo(Box<crate::types::payments::UniqueStarGiftValueInfo>),
}
impl crate::Serializable for UniqueStarGiftValueInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UniqueStarGiftValueInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UniqueStarGiftValueInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x512fe446 => Ok(Self::UniqueStarGiftValueInfo(Box::new(<crate::types::payments::UniqueStarGiftValueInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::UniqueStarGiftValueInfo> for UniqueStarGiftValueInfo {
    fn from(v: crate::types::payments::UniqueStarGiftValueInfo) -> Self { Self::UniqueStarGiftValueInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ValidatedRequestedInfo {
    ValidatedRequestedInfo(Box<crate::types::payments::ValidatedRequestedInfo>),
}
impl crate::Serializable for ValidatedRequestedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ValidatedRequestedInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ValidatedRequestedInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd1451883 => Ok(Self::ValidatedRequestedInfo(Box::new(<crate::types::payments::ValidatedRequestedInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::payments::ValidatedRequestedInfo> for ValidatedRequestedInfo {
    fn from(v: crate::types::payments::ValidatedRequestedInfo) -> Self { Self::ValidatedRequestedInfo(Box::new(v)) }
}

