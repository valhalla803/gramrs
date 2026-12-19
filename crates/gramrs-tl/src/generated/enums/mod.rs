pub mod account;
pub mod aicompose;
pub mod auth;
pub mod bots;
pub mod channels;
pub mod chatlists;
pub mod communities;
pub mod contacts;
pub mod ephemeral;
pub mod feed;
pub mod fragment;
pub mod help;
pub mod messages;
pub mod payments;
pub mod phone;
pub mod photos;
pub mod premium;
pub mod smsjobs;
pub mod stats;
pub mod stickers;
pub mod storage;
pub mod stories;
pub mod toncenter;
pub mod updates;
pub mod upload;
pub mod users;
pub mod wallet;

#[derive(Clone, Debug, PartialEq)]
pub enum AccountDaysTTL {
    AccountDaysTTL(Box<crate::types::AccountDaysTTL>),
}
impl crate::Serializable for AccountDaysTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AccountDaysTTL(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AccountDaysTTL {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb8d0afdf => Ok(Self::AccountDaysTTL(Box::new(<crate::types::AccountDaysTTL>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AccountDaysTTL> for AccountDaysTTL {
    fn from(v: crate::types::AccountDaysTTL) -> Self { Self::AccountDaysTTL(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AiComposeTone {
    AiComposeTone(Box<crate::types::AiComposeTone>),
    AiComposeToneDefault(Box<crate::types::AiComposeToneDefault>),
}
impl crate::Serializable for AiComposeTone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AiComposeTone(v) => v.serialize(buf),
            Self::AiComposeToneDefault(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AiComposeTone {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcff63ea9 => Ok(Self::AiComposeTone(Box::new(<crate::types::AiComposeTone>::deserialize(buf)?))),
            0x9bad6414 => Ok(Self::AiComposeToneDefault(Box::new(<crate::types::AiComposeToneDefault>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AiComposeTone> for AiComposeTone {
    fn from(v: crate::types::AiComposeTone) -> Self { Self::AiComposeTone(Box::new(v)) }
}
impl From<crate::types::AiComposeToneDefault> for AiComposeTone {
    fn from(v: crate::types::AiComposeToneDefault) -> Self { Self::AiComposeToneDefault(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AiComposeToneExample {
    AiComposeToneExample(Box<crate::types::AiComposeToneExample>),
}
impl crate::Serializable for AiComposeToneExample {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AiComposeToneExample(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AiComposeToneExample {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf1d628ec => Ok(Self::AiComposeToneExample(Box::new(<crate::types::AiComposeToneExample>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AiComposeToneExample> for AiComposeToneExample {
    fn from(v: crate::types::AiComposeToneExample) -> Self { Self::AiComposeToneExample(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttachMenuBot {
    AttachMenuBot(Box<crate::types::AttachMenuBot>),
}
impl crate::Serializable for AttachMenuBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AttachMenuBot(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AttachMenuBot {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd90d8dfe => Ok(Self::AttachMenuBot(Box::new(<crate::types::AttachMenuBot>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AttachMenuBot> for AttachMenuBot {
    fn from(v: crate::types::AttachMenuBot) -> Self { Self::AttachMenuBot(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttachMenuBotIcon {
    AttachMenuBotIcon(Box<crate::types::AttachMenuBotIcon>),
}
impl crate::Serializable for AttachMenuBotIcon {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AttachMenuBotIcon(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AttachMenuBotIcon {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb2a7386b => Ok(Self::AttachMenuBotIcon(Box::new(<crate::types::AttachMenuBotIcon>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AttachMenuBotIcon> for AttachMenuBotIcon {
    fn from(v: crate::types::AttachMenuBotIcon) -> Self { Self::AttachMenuBotIcon(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttachMenuBotIconColor {
    AttachMenuBotIconColor(Box<crate::types::AttachMenuBotIconColor>),
}
impl crate::Serializable for AttachMenuBotIconColor {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AttachMenuBotIconColor(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AttachMenuBotIconColor {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4576f3f0 => Ok(Self::AttachMenuBotIconColor(Box::new(<crate::types::AttachMenuBotIconColor>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AttachMenuBotIconColor> for AttachMenuBotIconColor {
    fn from(v: crate::types::AttachMenuBotIconColor) -> Self { Self::AttachMenuBotIconColor(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttachMenuBots {
    AttachMenuBotsNotModified,
    AttachMenuBots(Box<crate::types::AttachMenuBots>),
}
impl crate::Serializable for AttachMenuBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AttachMenuBotsNotModified => 0xf1d88a5cu32.serialize(buf),
            Self::AttachMenuBots(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AttachMenuBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf1d88a5c => Ok(Self::AttachMenuBotsNotModified),
            0x3c4301c0 => Ok(Self::AttachMenuBots(Box::new(<crate::types::AttachMenuBots>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AttachMenuBotsNotModified> for AttachMenuBots {
    fn from(_: crate::types::AttachMenuBotsNotModified) -> Self { Self::AttachMenuBotsNotModified }
}
impl From<crate::types::AttachMenuBots> for AttachMenuBots {
    fn from(v: crate::types::AttachMenuBots) -> Self { Self::AttachMenuBots(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttachMenuBotsBot {
    AttachMenuBotsBot(Box<crate::types::AttachMenuBotsBot>),
}
impl crate::Serializable for AttachMenuBotsBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AttachMenuBotsBot(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AttachMenuBotsBot {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x93bf667f => Ok(Self::AttachMenuBotsBot(Box::new(<crate::types::AttachMenuBotsBot>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AttachMenuBotsBot> for AttachMenuBotsBot {
    fn from(v: crate::types::AttachMenuBotsBot) -> Self { Self::AttachMenuBotsBot(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttachMenuPeerType {
    AttachMenuPeerTypeSameBotPM,
    AttachMenuPeerTypeBotPM,
    AttachMenuPeerTypePM,
    AttachMenuPeerTypeChat,
    AttachMenuPeerTypeBroadcast,
}
impl crate::Serializable for AttachMenuPeerType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AttachMenuPeerTypeSameBotPM => 0x7d6be90eu32.serialize(buf),
            Self::AttachMenuPeerTypeBotPM => 0xc32bfa1au32.serialize(buf),
            Self::AttachMenuPeerTypePM => 0xf146d31fu32.serialize(buf),
            Self::AttachMenuPeerTypeChat => 0x0509113fu32.serialize(buf),
            Self::AttachMenuPeerTypeBroadcast => 0x7bfbdefcu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for AttachMenuPeerType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7d6be90e => Ok(Self::AttachMenuPeerTypeSameBotPM),
            0xc32bfa1a => Ok(Self::AttachMenuPeerTypeBotPM),
            0xf146d31f => Ok(Self::AttachMenuPeerTypePM),
            0x0509113f => Ok(Self::AttachMenuPeerTypeChat),
            0x7bfbdefc => Ok(Self::AttachMenuPeerTypeBroadcast),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AttachMenuPeerTypeSameBotPM> for AttachMenuPeerType {
    fn from(_: crate::types::AttachMenuPeerTypeSameBotPM) -> Self { Self::AttachMenuPeerTypeSameBotPM }
}
impl From<crate::types::AttachMenuPeerTypeBotPM> for AttachMenuPeerType {
    fn from(_: crate::types::AttachMenuPeerTypeBotPM) -> Self { Self::AttachMenuPeerTypeBotPM }
}
impl From<crate::types::AttachMenuPeerTypePM> for AttachMenuPeerType {
    fn from(_: crate::types::AttachMenuPeerTypePM) -> Self { Self::AttachMenuPeerTypePM }
}
impl From<crate::types::AttachMenuPeerTypeChat> for AttachMenuPeerType {
    fn from(_: crate::types::AttachMenuPeerTypeChat) -> Self { Self::AttachMenuPeerTypeChat }
}
impl From<crate::types::AttachMenuPeerTypeBroadcast> for AttachMenuPeerType {
    fn from(_: crate::types::AttachMenuPeerTypeBroadcast) -> Self { Self::AttachMenuPeerTypeBroadcast }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AuctionBidLevel {
    AuctionBidLevel(Box<crate::types::AuctionBidLevel>),
}
impl crate::Serializable for AuctionBidLevel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AuctionBidLevel(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AuctionBidLevel {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x310240cc => Ok(Self::AuctionBidLevel(Box::new(<crate::types::AuctionBidLevel>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AuctionBidLevel> for AuctionBidLevel {
    fn from(v: crate::types::AuctionBidLevel) -> Self { Self::AuctionBidLevel(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Authorization {
    Authorization(Box<crate::types::Authorization>),
}
impl crate::Serializable for Authorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Authorization(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Authorization {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xad01d61d => Ok(Self::Authorization(Box::new(<crate::types::Authorization>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Authorization> for Authorization {
    fn from(v: crate::types::Authorization) -> Self { Self::Authorization(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AutoDownloadSettings {
    AutoDownloadSettings(Box<crate::types::AutoDownloadSettings>),
}
impl crate::Serializable for AutoDownloadSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AutoDownloadSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AutoDownloadSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbaa57628 => Ok(Self::AutoDownloadSettings(Box::new(<crate::types::AutoDownloadSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AutoDownloadSettings> for AutoDownloadSettings {
    fn from(v: crate::types::AutoDownloadSettings) -> Self { Self::AutoDownloadSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AutoSaveException {
    AutoSaveException(Box<crate::types::AutoSaveException>),
}
impl crate::Serializable for AutoSaveException {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AutoSaveException(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AutoSaveException {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x81602d47 => Ok(Self::AutoSaveException(Box::new(<crate::types::AutoSaveException>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AutoSaveException> for AutoSaveException {
    fn from(v: crate::types::AutoSaveException) -> Self { Self::AutoSaveException(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AutoSaveSettings {
    AutoSaveSettings(Box<crate::types::AutoSaveSettings>),
}
impl crate::Serializable for AutoSaveSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AutoSaveSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AutoSaveSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc84834ce => Ok(Self::AutoSaveSettings(Box::new(<crate::types::AutoSaveSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AutoSaveSettings> for AutoSaveSettings {
    fn from(v: crate::types::AutoSaveSettings) -> Self { Self::AutoSaveSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AvailableEffect {
    AvailableEffect(Box<crate::types::AvailableEffect>),
}
impl crate::Serializable for AvailableEffect {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AvailableEffect(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AvailableEffect {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x93c3e27e => Ok(Self::AvailableEffect(Box::new(<crate::types::AvailableEffect>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AvailableEffect> for AvailableEffect {
    fn from(v: crate::types::AvailableEffect) -> Self { Self::AvailableEffect(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AvailableReaction {
    AvailableReaction(Box<crate::types::AvailableReaction>),
}
impl crate::Serializable for AvailableReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AvailableReaction(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AvailableReaction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc077ec01 => Ok(Self::AvailableReaction(Box::new(<crate::types::AvailableReaction>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::AvailableReaction> for AvailableReaction {
    fn from(v: crate::types::AvailableReaction) -> Self { Self::AvailableReaction(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BankCardOpenUrl {
    BankCardOpenUrl(Box<crate::types::BankCardOpenUrl>),
}
impl crate::Serializable for BankCardOpenUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BankCardOpenUrl(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BankCardOpenUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf568028a => Ok(Self::BankCardOpenUrl(Box::new(<crate::types::BankCardOpenUrl>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BankCardOpenUrl> for BankCardOpenUrl {
    fn from(v: crate::types::BankCardOpenUrl) -> Self { Self::BankCardOpenUrl(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BaseTheme {
    BaseThemeClassic,
    BaseThemeDay,
    BaseThemeNight,
    BaseThemeTinted,
    BaseThemeArctic,
}
impl crate::Serializable for BaseTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BaseThemeClassic => 0xc3a12462u32.serialize(buf),
            Self::BaseThemeDay => 0xfbd81688u32.serialize(buf),
            Self::BaseThemeNight => 0xb7b31ea8u32.serialize(buf),
            Self::BaseThemeTinted => 0x6d5f77eeu32.serialize(buf),
            Self::BaseThemeArctic => 0x5b11125au32.serialize(buf),
        }
    }
}
impl crate::Deserializable for BaseTheme {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc3a12462 => Ok(Self::BaseThemeClassic),
            0xfbd81688 => Ok(Self::BaseThemeDay),
            0xb7b31ea8 => Ok(Self::BaseThemeNight),
            0x6d5f77ee => Ok(Self::BaseThemeTinted),
            0x5b11125a => Ok(Self::BaseThemeArctic),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BaseThemeClassic> for BaseTheme {
    fn from(_: crate::types::BaseThemeClassic) -> Self { Self::BaseThemeClassic }
}
impl From<crate::types::BaseThemeDay> for BaseTheme {
    fn from(_: crate::types::BaseThemeDay) -> Self { Self::BaseThemeDay }
}
impl From<crate::types::BaseThemeNight> for BaseTheme {
    fn from(_: crate::types::BaseThemeNight) -> Self { Self::BaseThemeNight }
}
impl From<crate::types::BaseThemeTinted> for BaseTheme {
    fn from(_: crate::types::BaseThemeTinted) -> Self { Self::BaseThemeTinted }
}
impl From<crate::types::BaseThemeArctic> for BaseTheme {
    fn from(_: crate::types::BaseThemeArctic) -> Self { Self::BaseThemeArctic }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Birthday {
    Birthday(Box<crate::types::Birthday>),
}
impl crate::Serializable for Birthday {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Birthday(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Birthday {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6c8e1e06 => Ok(Self::Birthday(Box::new(<crate::types::Birthday>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Birthday> for Birthday {
    fn from(v: crate::types::Birthday) -> Self { Self::Birthday(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Boost {
    Boost(Box<crate::types::Boost>),
}
impl crate::Serializable for Boost {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Boost(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Boost {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4b3e14d6 => Ok(Self::Boost(Box::new(<crate::types::Boost>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Boost> for Boost {
    fn from(v: crate::types::Boost) -> Self { Self::Boost(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotApp {
    BotAppNotModified,
    BotApp(Box<crate::types::BotApp>),
}
impl crate::Serializable for BotApp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotAppNotModified => 0x5da674b7u32.serialize(buf),
            Self::BotApp(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotApp {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5da674b7 => Ok(Self::BotAppNotModified),
            0x95fcd1d6 => Ok(Self::BotApp(Box::new(<crate::types::BotApp>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotAppNotModified> for BotApp {
    fn from(_: crate::types::BotAppNotModified) -> Self { Self::BotAppNotModified }
}
impl From<crate::types::BotApp> for BotApp {
    fn from(v: crate::types::BotApp) -> Self { Self::BotApp(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotAppSettings {
    BotAppSettings(Box<crate::types::BotAppSettings>),
}
impl crate::Serializable for BotAppSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotAppSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotAppSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc99b1950 => Ok(Self::BotAppSettings(Box::new(<crate::types::BotAppSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotAppSettings> for BotAppSettings {
    fn from(v: crate::types::BotAppSettings) -> Self { Self::BotAppSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotBusinessConnection {
    BotBusinessConnection(Box<crate::types::BotBusinessConnection>),
}
impl crate::Serializable for BotBusinessConnection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotBusinessConnection(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotBusinessConnection {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8f34b2f5 => Ok(Self::BotBusinessConnection(Box::new(<crate::types::BotBusinessConnection>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotBusinessConnection> for BotBusinessConnection {
    fn from(v: crate::types::BotBusinessConnection) -> Self { Self::BotBusinessConnection(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotCommand {
    BotCommand(Box<crate::types::BotCommand>),
}
impl crate::Serializable for BotCommand {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotCommand(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotCommand {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9852d6d2 => Ok(Self::BotCommand(Box::new(<crate::types::BotCommand>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotCommand> for BotCommand {
    fn from(v: crate::types::BotCommand) -> Self { Self::BotCommand(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotCommandScope {
    BotCommandScopeDefault,
    BotCommandScopeUsers,
    BotCommandScopeChats,
    BotCommandScopeChatAdmins,
    BotCommandScopePeer(Box<crate::types::BotCommandScopePeer>),
    BotCommandScopePeerAdmins(Box<crate::types::BotCommandScopePeerAdmins>),
    BotCommandScopePeerUser(Box<crate::types::BotCommandScopePeerUser>),
}
impl crate::Serializable for BotCommandScope {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotCommandScopeDefault => 0x2f6cb2abu32.serialize(buf),
            Self::BotCommandScopeUsers => 0x3c4f04d8u32.serialize(buf),
            Self::BotCommandScopeChats => 0x6fe1a881u32.serialize(buf),
            Self::BotCommandScopeChatAdmins => 0xb9aa606au32.serialize(buf),
            Self::BotCommandScopePeer(v) => v.serialize(buf),
            Self::BotCommandScopePeerAdmins(v) => v.serialize(buf),
            Self::BotCommandScopePeerUser(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotCommandScope {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2f6cb2ab => Ok(Self::BotCommandScopeDefault),
            0x3c4f04d8 => Ok(Self::BotCommandScopeUsers),
            0x6fe1a881 => Ok(Self::BotCommandScopeChats),
            0xb9aa606a => Ok(Self::BotCommandScopeChatAdmins),
            0xdb9d897d => Ok(Self::BotCommandScopePeer(Box::new(<crate::types::BotCommandScopePeer>::deserialize(buf)?))),
            0x3fd863d1 => Ok(Self::BotCommandScopePeerAdmins(Box::new(<crate::types::BotCommandScopePeerAdmins>::deserialize(buf)?))),
            0x0a1321f3 => Ok(Self::BotCommandScopePeerUser(Box::new(<crate::types::BotCommandScopePeerUser>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotCommandScopeDefault> for BotCommandScope {
    fn from(_: crate::types::BotCommandScopeDefault) -> Self { Self::BotCommandScopeDefault }
}
impl From<crate::types::BotCommandScopeUsers> for BotCommandScope {
    fn from(_: crate::types::BotCommandScopeUsers) -> Self { Self::BotCommandScopeUsers }
}
impl From<crate::types::BotCommandScopeChats> for BotCommandScope {
    fn from(_: crate::types::BotCommandScopeChats) -> Self { Self::BotCommandScopeChats }
}
impl From<crate::types::BotCommandScopeChatAdmins> for BotCommandScope {
    fn from(_: crate::types::BotCommandScopeChatAdmins) -> Self { Self::BotCommandScopeChatAdmins }
}
impl From<crate::types::BotCommandScopePeer> for BotCommandScope {
    fn from(v: crate::types::BotCommandScopePeer) -> Self { Self::BotCommandScopePeer(Box::new(v)) }
}
impl From<crate::types::BotCommandScopePeerAdmins> for BotCommandScope {
    fn from(v: crate::types::BotCommandScopePeerAdmins) -> Self { Self::BotCommandScopePeerAdmins(Box::new(v)) }
}
impl From<crate::types::BotCommandScopePeerUser> for BotCommandScope {
    fn from(v: crate::types::BotCommandScopePeerUser) -> Self { Self::BotCommandScopePeerUser(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotInfo {
    BotInfo(Box<crate::types::BotInfo>),
}
impl crate::Serializable for BotInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4d8a0299 => Ok(Self::BotInfo(Box::new(<crate::types::BotInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotInfo> for BotInfo {
    fn from(v: crate::types::BotInfo) -> Self { Self::BotInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotInlineMessage {
    BotInlineMessageMediaAuto(Box<crate::types::BotInlineMessageMediaAuto>),
    BotInlineMessageText(Box<crate::types::BotInlineMessageText>),
    BotInlineMessageMediaGeo(Box<crate::types::BotInlineMessageMediaGeo>),
    BotInlineMessageMediaVenue(Box<crate::types::BotInlineMessageMediaVenue>),
    BotInlineMessageMediaContact(Box<crate::types::BotInlineMessageMediaContact>),
    BotInlineMessageMediaInvoice(Box<crate::types::BotInlineMessageMediaInvoice>),
    BotInlineMessageMediaWebPage(Box<crate::types::BotInlineMessageMediaWebPage>),
    BotInlineMessageRichMessage(Box<crate::types::BotInlineMessageRichMessage>),
    BotInlineMessageWidget(Box<crate::types::BotInlineMessageWidget>),
}
impl crate::Serializable for BotInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotInlineMessageMediaAuto(v) => v.serialize(buf),
            Self::BotInlineMessageText(v) => v.serialize(buf),
            Self::BotInlineMessageMediaGeo(v) => v.serialize(buf),
            Self::BotInlineMessageMediaVenue(v) => v.serialize(buf),
            Self::BotInlineMessageMediaContact(v) => v.serialize(buf),
            Self::BotInlineMessageMediaInvoice(v) => v.serialize(buf),
            Self::BotInlineMessageMediaWebPage(v) => v.serialize(buf),
            Self::BotInlineMessageRichMessage(v) => v.serialize(buf),
            Self::BotInlineMessageWidget(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotInlineMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x764cf810 => Ok(Self::BotInlineMessageMediaAuto(Box::new(<crate::types::BotInlineMessageMediaAuto>::deserialize(buf)?))),
            0x8c7f65e2 => Ok(Self::BotInlineMessageText(Box::new(<crate::types::BotInlineMessageText>::deserialize(buf)?))),
            0x051846fd => Ok(Self::BotInlineMessageMediaGeo(Box::new(<crate::types::BotInlineMessageMediaGeo>::deserialize(buf)?))),
            0x8a86659c => Ok(Self::BotInlineMessageMediaVenue(Box::new(<crate::types::BotInlineMessageMediaVenue>::deserialize(buf)?))),
            0x18d1cdc2 => Ok(Self::BotInlineMessageMediaContact(Box::new(<crate::types::BotInlineMessageMediaContact>::deserialize(buf)?))),
            0x354a9b09 => Ok(Self::BotInlineMessageMediaInvoice(Box::new(<crate::types::BotInlineMessageMediaInvoice>::deserialize(buf)?))),
            0x809ad9a6 => Ok(Self::BotInlineMessageMediaWebPage(Box::new(<crate::types::BotInlineMessageMediaWebPage>::deserialize(buf)?))),
            0x0a617e7b => Ok(Self::BotInlineMessageRichMessage(Box::new(<crate::types::BotInlineMessageRichMessage>::deserialize(buf)?))),
            0xbaa17834 => Ok(Self::BotInlineMessageWidget(Box::new(<crate::types::BotInlineMessageWidget>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotInlineMessageMediaAuto> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageMediaAuto) -> Self { Self::BotInlineMessageMediaAuto(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageText> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageText) -> Self { Self::BotInlineMessageText(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageMediaGeo> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageMediaGeo) -> Self { Self::BotInlineMessageMediaGeo(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageMediaVenue> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageMediaVenue) -> Self { Self::BotInlineMessageMediaVenue(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageMediaContact> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageMediaContact) -> Self { Self::BotInlineMessageMediaContact(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageMediaInvoice> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageMediaInvoice) -> Self { Self::BotInlineMessageMediaInvoice(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageMediaWebPage> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageMediaWebPage) -> Self { Self::BotInlineMessageMediaWebPage(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageRichMessage> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageRichMessage) -> Self { Self::BotInlineMessageRichMessage(Box::new(v)) }
}
impl From<crate::types::BotInlineMessageWidget> for BotInlineMessage {
    fn from(v: crate::types::BotInlineMessageWidget) -> Self { Self::BotInlineMessageWidget(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotInlineResult {
    BotInlineResult(Box<crate::types::BotInlineResult>),
    BotInlineMediaResult(Box<crate::types::BotInlineMediaResult>),
}
impl crate::Serializable for BotInlineResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotInlineResult(v) => v.serialize(buf),
            Self::BotInlineMediaResult(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotInlineResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x11965f3a => Ok(Self::BotInlineResult(Box::new(<crate::types::BotInlineResult>::deserialize(buf)?))),
            0x17db940b => Ok(Self::BotInlineMediaResult(Box::new(<crate::types::BotInlineMediaResult>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotInlineResult> for BotInlineResult {
    fn from(v: crate::types::BotInlineResult) -> Self { Self::BotInlineResult(Box::new(v)) }
}
impl From<crate::types::BotInlineMediaResult> for BotInlineResult {
    fn from(v: crate::types::BotInlineMediaResult) -> Self { Self::BotInlineMediaResult(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotMenuButton {
    BotMenuButtonDefault,
    BotMenuButtonCommands,
    BotMenuButton(Box<crate::types::BotMenuButton>),
}
impl crate::Serializable for BotMenuButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotMenuButtonDefault => 0x7533a588u32.serialize(buf),
            Self::BotMenuButtonCommands => 0x4258c205u32.serialize(buf),
            Self::BotMenuButton(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotMenuButton {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7533a588 => Ok(Self::BotMenuButtonDefault),
            0x4258c205 => Ok(Self::BotMenuButtonCommands),
            0xc7b57ce6 => Ok(Self::BotMenuButton(Box::new(<crate::types::BotMenuButton>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotMenuButtonDefault> for BotMenuButton {
    fn from(_: crate::types::BotMenuButtonDefault) -> Self { Self::BotMenuButtonDefault }
}
impl From<crate::types::BotMenuButtonCommands> for BotMenuButton {
    fn from(_: crate::types::BotMenuButtonCommands) -> Self { Self::BotMenuButtonCommands }
}
impl From<crate::types::BotMenuButton> for BotMenuButton {
    fn from(v: crate::types::BotMenuButton) -> Self { Self::BotMenuButton(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotPreviewMedia {
    BotPreviewMedia(Box<crate::types::BotPreviewMedia>),
}
impl crate::Serializable for BotPreviewMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotPreviewMedia(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotPreviewMedia {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x23e91ba3 => Ok(Self::BotPreviewMedia(Box::new(<crate::types::BotPreviewMedia>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotPreviewMedia> for BotPreviewMedia {
    fn from(v: crate::types::BotPreviewMedia) -> Self { Self::BotPreviewMedia(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotProfileWidget {
    BotProfileWidget(Box<crate::types::BotProfileWidget>),
}
impl crate::Serializable for BotProfileWidget {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotProfileWidget(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotProfileWidget {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7c1a8022 => Ok(Self::BotProfileWidget(Box::new(<crate::types::BotProfileWidget>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotProfileWidget> for BotProfileWidget {
    fn from(v: crate::types::BotProfileWidget) -> Self { Self::BotProfileWidget(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotVerification {
    BotVerification(Box<crate::types::BotVerification>),
}
impl crate::Serializable for BotVerification {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotVerification(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotVerification {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf72e0ed9 => Ok(Self::BotVerification(Box::new(<crate::types::BotVerification>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotVerification> for BotVerification {
    fn from(v: crate::types::BotVerification) -> Self { Self::BotVerification(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotVerifierSettings {
    BotVerifierSettings(Box<crate::types::BotVerifierSettings>),
}
impl crate::Serializable for BotVerifierSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotVerifierSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotVerifierSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa12aefff => Ok(Self::BotVerifierSettings(Box::new(<crate::types::BotVerifierSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BotVerifierSettings> for BotVerifierSettings {
    fn from(v: crate::types::BotVerifierSettings) -> Self { Self::BotVerifierSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessAwayMessage {
    BusinessAwayMessage(Box<crate::types::BusinessAwayMessage>),
}
impl crate::Serializable for BusinessAwayMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessAwayMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessAwayMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xef156a5c => Ok(Self::BusinessAwayMessage(Box::new(<crate::types::BusinessAwayMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessAwayMessage> for BusinessAwayMessage {
    fn from(v: crate::types::BusinessAwayMessage) -> Self { Self::BusinessAwayMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessAwayMessageSchedule {
    BusinessAwayMessageScheduleAlways,
    BusinessAwayMessageScheduleOutsideWorkHours,
    BusinessAwayMessageScheduleCustom(Box<crate::types::BusinessAwayMessageScheduleCustom>),
}
impl crate::Serializable for BusinessAwayMessageSchedule {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessAwayMessageScheduleAlways => 0xc9b9e2b9u32.serialize(buf),
            Self::BusinessAwayMessageScheduleOutsideWorkHours => 0xc3f2f501u32.serialize(buf),
            Self::BusinessAwayMessageScheduleCustom(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessAwayMessageSchedule {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc9b9e2b9 => Ok(Self::BusinessAwayMessageScheduleAlways),
            0xc3f2f501 => Ok(Self::BusinessAwayMessageScheduleOutsideWorkHours),
            0xcc4d9ecc => Ok(Self::BusinessAwayMessageScheduleCustom(Box::new(<crate::types::BusinessAwayMessageScheduleCustom>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessAwayMessageScheduleAlways> for BusinessAwayMessageSchedule {
    fn from(_: crate::types::BusinessAwayMessageScheduleAlways) -> Self { Self::BusinessAwayMessageScheduleAlways }
}
impl From<crate::types::BusinessAwayMessageScheduleOutsideWorkHours> for BusinessAwayMessageSchedule {
    fn from(_: crate::types::BusinessAwayMessageScheduleOutsideWorkHours) -> Self { Self::BusinessAwayMessageScheduleOutsideWorkHours }
}
impl From<crate::types::BusinessAwayMessageScheduleCustom> for BusinessAwayMessageSchedule {
    fn from(v: crate::types::BusinessAwayMessageScheduleCustom) -> Self { Self::BusinessAwayMessageScheduleCustom(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessBotRecipients {
    BusinessBotRecipients(Box<crate::types::BusinessBotRecipients>),
}
impl crate::Serializable for BusinessBotRecipients {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessBotRecipients(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessBotRecipients {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb88cf373 => Ok(Self::BusinessBotRecipients(Box::new(<crate::types::BusinessBotRecipients>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessBotRecipients> for BusinessBotRecipients {
    fn from(v: crate::types::BusinessBotRecipients) -> Self { Self::BusinessBotRecipients(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessBotRights {
    BusinessBotRights(Box<crate::types::BusinessBotRights>),
}
impl crate::Serializable for BusinessBotRights {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessBotRights(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessBotRights {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa0624cf7 => Ok(Self::BusinessBotRights(Box::new(<crate::types::BusinessBotRights>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessBotRights> for BusinessBotRights {
    fn from(v: crate::types::BusinessBotRights) -> Self { Self::BusinessBotRights(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessChatLink {
    BusinessChatLink(Box<crate::types::BusinessChatLink>),
}
impl crate::Serializable for BusinessChatLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessChatLink(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessChatLink {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb4ae666f => Ok(Self::BusinessChatLink(Box::new(<crate::types::BusinessChatLink>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessChatLink> for BusinessChatLink {
    fn from(v: crate::types::BusinessChatLink) -> Self { Self::BusinessChatLink(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessGreetingMessage {
    BusinessGreetingMessage(Box<crate::types::BusinessGreetingMessage>),
}
impl crate::Serializable for BusinessGreetingMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessGreetingMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessGreetingMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe519abab => Ok(Self::BusinessGreetingMessage(Box::new(<crate::types::BusinessGreetingMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessGreetingMessage> for BusinessGreetingMessage {
    fn from(v: crate::types::BusinessGreetingMessage) -> Self { Self::BusinessGreetingMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessIntro {
    BusinessIntro(Box<crate::types::BusinessIntro>),
}
impl crate::Serializable for BusinessIntro {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessIntro(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessIntro {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5a0a066d => Ok(Self::BusinessIntro(Box::new(<crate::types::BusinessIntro>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessIntro> for BusinessIntro {
    fn from(v: crate::types::BusinessIntro) -> Self { Self::BusinessIntro(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessLocation {
    BusinessLocation(Box<crate::types::BusinessLocation>),
}
impl crate::Serializable for BusinessLocation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessLocation(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessLocation {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xac5c1af7 => Ok(Self::BusinessLocation(Box::new(<crate::types::BusinessLocation>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessLocation> for BusinessLocation {
    fn from(v: crate::types::BusinessLocation) -> Self { Self::BusinessLocation(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessRecipients {
    BusinessRecipients(Box<crate::types::BusinessRecipients>),
}
impl crate::Serializable for BusinessRecipients {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessRecipients(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessRecipients {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x21108ff7 => Ok(Self::BusinessRecipients(Box::new(<crate::types::BusinessRecipients>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessRecipients> for BusinessRecipients {
    fn from(v: crate::types::BusinessRecipients) -> Self { Self::BusinessRecipients(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessWeeklyOpen {
    BusinessWeeklyOpen(Box<crate::types::BusinessWeeklyOpen>),
}
impl crate::Serializable for BusinessWeeklyOpen {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessWeeklyOpen(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessWeeklyOpen {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x120b1ab9 => Ok(Self::BusinessWeeklyOpen(Box::new(<crate::types::BusinessWeeklyOpen>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessWeeklyOpen> for BusinessWeeklyOpen {
    fn from(v: crate::types::BusinessWeeklyOpen) -> Self { Self::BusinessWeeklyOpen(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessWorkHours {
    BusinessWorkHours(Box<crate::types::BusinessWorkHours>),
}
impl crate::Serializable for BusinessWorkHours {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessWorkHours(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessWorkHours {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8c92b098 => Ok(Self::BusinessWorkHours(Box::new(<crate::types::BusinessWorkHours>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::BusinessWorkHours> for BusinessWorkHours {
    fn from(v: crate::types::BusinessWorkHours) -> Self { Self::BusinessWorkHours(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ButtonType {
    ButtonTypeDefault,
    ButtonTypeRequestPhone,
    ButtonTypeRequestGeoLocation,
    ButtonTypeRequestPoll(Box<crate::types::ButtonTypeRequestPoll>),
    ButtonTypeRequestPeer(Box<crate::types::ButtonTypeRequestPeer>),
    InputButtonTypeRequestPeer(Box<crate::types::InputButtonTypeRequestPeer>),
    ButtonTypeSimpleWebView(Box<crate::types::ButtonTypeSimpleWebView>),
}
impl crate::Serializable for ButtonType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ButtonTypeDefault => 0xc9dd90e9u32.serialize(buf),
            Self::ButtonTypeRequestPhone => 0xdf3d36f9u32.serialize(buf),
            Self::ButtonTypeRequestGeoLocation => 0x9beee140u32.serialize(buf),
            Self::ButtonTypeRequestPoll(v) => v.serialize(buf),
            Self::ButtonTypeRequestPeer(v) => v.serialize(buf),
            Self::InputButtonTypeRequestPeer(v) => v.serialize(buf),
            Self::ButtonTypeSimpleWebView(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ButtonType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc9dd90e9 => Ok(Self::ButtonTypeDefault),
            0xdf3d36f9 => Ok(Self::ButtonTypeRequestPhone),
            0x9beee140 => Ok(Self::ButtonTypeRequestGeoLocation),
            0xaacfff84 => Ok(Self::ButtonTypeRequestPoll(Box::new(<crate::types::ButtonTypeRequestPoll>::deserialize(buf)?))),
            0x4f58a237 => Ok(Self::ButtonTypeRequestPeer(Box::new(<crate::types::ButtonTypeRequestPeer>::deserialize(buf)?))),
            0x3fe268fe => Ok(Self::InputButtonTypeRequestPeer(Box::new(<crate::types::InputButtonTypeRequestPeer>::deserialize(buf)?))),
            0xc01a597a => Ok(Self::ButtonTypeSimpleWebView(Box::new(<crate::types::ButtonTypeSimpleWebView>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ButtonTypeDefault> for ButtonType {
    fn from(_: crate::types::ButtonTypeDefault) -> Self { Self::ButtonTypeDefault }
}
impl From<crate::types::ButtonTypeRequestPhone> for ButtonType {
    fn from(_: crate::types::ButtonTypeRequestPhone) -> Self { Self::ButtonTypeRequestPhone }
}
impl From<crate::types::ButtonTypeRequestGeoLocation> for ButtonType {
    fn from(_: crate::types::ButtonTypeRequestGeoLocation) -> Self { Self::ButtonTypeRequestGeoLocation }
}
impl From<crate::types::ButtonTypeRequestPoll> for ButtonType {
    fn from(v: crate::types::ButtonTypeRequestPoll) -> Self { Self::ButtonTypeRequestPoll(Box::new(v)) }
}
impl From<crate::types::ButtonTypeRequestPeer> for ButtonType {
    fn from(v: crate::types::ButtonTypeRequestPeer) -> Self { Self::ButtonTypeRequestPeer(Box::new(v)) }
}
impl From<crate::types::InputButtonTypeRequestPeer> for ButtonType {
    fn from(v: crate::types::InputButtonTypeRequestPeer) -> Self { Self::InputButtonTypeRequestPeer(Box::new(v)) }
}
impl From<crate::types::ButtonTypeSimpleWebView> for ButtonType {
    fn from(v: crate::types::ButtonTypeSimpleWebView) -> Self { Self::ButtonTypeSimpleWebView(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CdnConfig {
    CdnConfig(Box<crate::types::CdnConfig>),
}
impl crate::Serializable for CdnConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CdnConfig(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CdnConfig {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5725e40a => Ok(Self::CdnConfig(Box::new(<crate::types::CdnConfig>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::CdnConfig> for CdnConfig {
    fn from(v: crate::types::CdnConfig) -> Self { Self::CdnConfig(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CdnPublicKey {
    CdnPublicKey(Box<crate::types::CdnPublicKey>),
}
impl crate::Serializable for CdnPublicKey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CdnPublicKey(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CdnPublicKey {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc982eaba => Ok(Self::CdnPublicKey(Box::new(<crate::types::CdnPublicKey>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::CdnPublicKey> for CdnPublicKey {
    fn from(v: crate::types::CdnPublicKey) -> Self { Self::CdnPublicKey(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelAdminLogEvent {
    ChannelAdminLogEvent(Box<crate::types::ChannelAdminLogEvent>),
}
impl crate::Serializable for ChannelAdminLogEvent {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelAdminLogEvent(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelAdminLogEvent {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1fad68cd => Ok(Self::ChannelAdminLogEvent(Box::new(<crate::types::ChannelAdminLogEvent>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChannelAdminLogEvent> for ChannelAdminLogEvent {
    fn from(v: crate::types::ChannelAdminLogEvent) -> Self { Self::ChannelAdminLogEvent(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelAdminLogEventAction {
    ChannelAdminLogEventActionChangeTitle(Box<crate::types::ChannelAdminLogEventActionChangeTitle>),
    ChannelAdminLogEventActionChangeAbout(Box<crate::types::ChannelAdminLogEventActionChangeAbout>),
    ChannelAdminLogEventActionChangeUsername(Box<crate::types::ChannelAdminLogEventActionChangeUsername>),
    ChannelAdminLogEventActionChangePhoto(Box<crate::types::ChannelAdminLogEventActionChangePhoto>),
    ChannelAdminLogEventActionToggleInvites(Box<crate::types::ChannelAdminLogEventActionToggleInvites>),
    ChannelAdminLogEventActionToggleSignatures(Box<crate::types::ChannelAdminLogEventActionToggleSignatures>),
    ChannelAdminLogEventActionUpdatePinned(Box<crate::types::ChannelAdminLogEventActionUpdatePinned>),
    ChannelAdminLogEventActionEditMessage(Box<crate::types::ChannelAdminLogEventActionEditMessage>),
    ChannelAdminLogEventActionDeleteMessage(Box<crate::types::ChannelAdminLogEventActionDeleteMessage>),
    ChannelAdminLogEventActionParticipantJoin,
    ChannelAdminLogEventActionParticipantLeave,
    ChannelAdminLogEventActionParticipantInvite(Box<crate::types::ChannelAdminLogEventActionParticipantInvite>),
    ChannelAdminLogEventActionParticipantToggleBan(Box<crate::types::ChannelAdminLogEventActionParticipantToggleBan>),
    ChannelAdminLogEventActionParticipantToggleAdmin(Box<crate::types::ChannelAdminLogEventActionParticipantToggleAdmin>),
    ChannelAdminLogEventActionChangeStickerSet(Box<crate::types::ChannelAdminLogEventActionChangeStickerSet>),
    ChannelAdminLogEventActionTogglePreHistoryHidden(Box<crate::types::ChannelAdminLogEventActionTogglePreHistoryHidden>),
    ChannelAdminLogEventActionDefaultBannedRights(Box<crate::types::ChannelAdminLogEventActionDefaultBannedRights>),
    ChannelAdminLogEventActionStopPoll(Box<crate::types::ChannelAdminLogEventActionStopPoll>),
    ChannelAdminLogEventActionChangeLinkedChat(Box<crate::types::ChannelAdminLogEventActionChangeLinkedChat>),
    ChannelAdminLogEventActionChangeLocation(Box<crate::types::ChannelAdminLogEventActionChangeLocation>),
    ChannelAdminLogEventActionToggleSlowMode(Box<crate::types::ChannelAdminLogEventActionToggleSlowMode>),
    ChannelAdminLogEventActionStartGroupCall(Box<crate::types::ChannelAdminLogEventActionStartGroupCall>),
    ChannelAdminLogEventActionDiscardGroupCall(Box<crate::types::ChannelAdminLogEventActionDiscardGroupCall>),
    ChannelAdminLogEventActionParticipantMute(Box<crate::types::ChannelAdminLogEventActionParticipantMute>),
    ChannelAdminLogEventActionParticipantUnmute(Box<crate::types::ChannelAdminLogEventActionParticipantUnmute>),
    ChannelAdminLogEventActionToggleGroupCallSetting(Box<crate::types::ChannelAdminLogEventActionToggleGroupCallSetting>),
    ChannelAdminLogEventActionParticipantJoinByInvite(Box<crate::types::ChannelAdminLogEventActionParticipantJoinByInvite>),
    ChannelAdminLogEventActionExportedInviteDelete(Box<crate::types::ChannelAdminLogEventActionExportedInviteDelete>),
    ChannelAdminLogEventActionExportedInviteRevoke(Box<crate::types::ChannelAdminLogEventActionExportedInviteRevoke>),
    ChannelAdminLogEventActionExportedInviteEdit(Box<crate::types::ChannelAdminLogEventActionExportedInviteEdit>),
    ChannelAdminLogEventActionParticipantVolume(Box<crate::types::ChannelAdminLogEventActionParticipantVolume>),
    ChannelAdminLogEventActionChangeHistoryTTL(Box<crate::types::ChannelAdminLogEventActionChangeHistoryTTL>),
    ChannelAdminLogEventActionParticipantJoinByRequest(Box<crate::types::ChannelAdminLogEventActionParticipantJoinByRequest>),
    ChannelAdminLogEventActionToggleNoForwards(Box<crate::types::ChannelAdminLogEventActionToggleNoForwards>),
    ChannelAdminLogEventActionSendMessage(Box<crate::types::ChannelAdminLogEventActionSendMessage>),
    ChannelAdminLogEventActionChangeAvailableReactions(Box<crate::types::ChannelAdminLogEventActionChangeAvailableReactions>),
    ChannelAdminLogEventActionChangeUsernames(Box<crate::types::ChannelAdminLogEventActionChangeUsernames>),
    ChannelAdminLogEventActionToggleForum(Box<crate::types::ChannelAdminLogEventActionToggleForum>),
    ChannelAdminLogEventActionCreateTopic(Box<crate::types::ChannelAdminLogEventActionCreateTopic>),
    ChannelAdminLogEventActionEditTopic(Box<crate::types::ChannelAdminLogEventActionEditTopic>),
    ChannelAdminLogEventActionDeleteTopic(Box<crate::types::ChannelAdminLogEventActionDeleteTopic>),
    ChannelAdminLogEventActionPinTopic(Box<crate::types::ChannelAdminLogEventActionPinTopic>),
    ChannelAdminLogEventActionToggleAntiSpam(Box<crate::types::ChannelAdminLogEventActionToggleAntiSpam>),
    ChannelAdminLogEventActionChangePeerColor(Box<crate::types::ChannelAdminLogEventActionChangePeerColor>),
    ChannelAdminLogEventActionChangeProfilePeerColor(Box<crate::types::ChannelAdminLogEventActionChangeProfilePeerColor>),
    ChannelAdminLogEventActionChangeWallpaper(Box<crate::types::ChannelAdminLogEventActionChangeWallpaper>),
    ChannelAdminLogEventActionChangeEmojiStatus(Box<crate::types::ChannelAdminLogEventActionChangeEmojiStatus>),
    ChannelAdminLogEventActionChangeEmojiStickerSet(Box<crate::types::ChannelAdminLogEventActionChangeEmojiStickerSet>),
    ChannelAdminLogEventActionToggleSignatureProfiles(Box<crate::types::ChannelAdminLogEventActionToggleSignatureProfiles>),
    ChannelAdminLogEventActionParticipantSubExtend(Box<crate::types::ChannelAdminLogEventActionParticipantSubExtend>),
    ChannelAdminLogEventActionToggleAutotranslation(Box<crate::types::ChannelAdminLogEventActionToggleAutotranslation>),
    ChannelAdminLogEventActionParticipantEditRank(Box<crate::types::ChannelAdminLogEventActionParticipantEditRank>),
}
impl crate::Serializable for ChannelAdminLogEventAction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelAdminLogEventActionChangeTitle(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeAbout(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeUsername(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangePhoto(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleInvites(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleSignatures(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionUpdatePinned(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionEditMessage(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionDeleteMessage(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantJoin => 0x183040d3u32.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantLeave => 0xf89777f2u32.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantInvite(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantToggleBan(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantToggleAdmin(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeStickerSet(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionTogglePreHistoryHidden(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionDefaultBannedRights(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionStopPoll(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeLinkedChat(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeLocation(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleSlowMode(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionStartGroupCall(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionDiscardGroupCall(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantMute(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantUnmute(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleGroupCallSetting(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantJoinByInvite(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionExportedInviteDelete(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionExportedInviteRevoke(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionExportedInviteEdit(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantVolume(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeHistoryTTL(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantJoinByRequest(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleNoForwards(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionSendMessage(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeAvailableReactions(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeUsernames(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleForum(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionCreateTopic(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionEditTopic(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionDeleteTopic(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionPinTopic(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleAntiSpam(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangePeerColor(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeProfilePeerColor(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeWallpaper(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeEmojiStatus(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionChangeEmojiStickerSet(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleSignatureProfiles(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantSubExtend(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionToggleAutotranslation(v) => v.serialize(buf),
            Self::ChannelAdminLogEventActionParticipantEditRank(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelAdminLogEventAction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe6dfb825 => Ok(Self::ChannelAdminLogEventActionChangeTitle(Box::new(<crate::types::ChannelAdminLogEventActionChangeTitle>::deserialize(buf)?))),
            0x55188a2e => Ok(Self::ChannelAdminLogEventActionChangeAbout(Box::new(<crate::types::ChannelAdminLogEventActionChangeAbout>::deserialize(buf)?))),
            0x6a4afc38 => Ok(Self::ChannelAdminLogEventActionChangeUsername(Box::new(<crate::types::ChannelAdminLogEventActionChangeUsername>::deserialize(buf)?))),
            0x434bd2af => Ok(Self::ChannelAdminLogEventActionChangePhoto(Box::new(<crate::types::ChannelAdminLogEventActionChangePhoto>::deserialize(buf)?))),
            0x1b7907ae => Ok(Self::ChannelAdminLogEventActionToggleInvites(Box::new(<crate::types::ChannelAdminLogEventActionToggleInvites>::deserialize(buf)?))),
            0x26ae0971 => Ok(Self::ChannelAdminLogEventActionToggleSignatures(Box::new(<crate::types::ChannelAdminLogEventActionToggleSignatures>::deserialize(buf)?))),
            0xe9e82c18 => Ok(Self::ChannelAdminLogEventActionUpdatePinned(Box::new(<crate::types::ChannelAdminLogEventActionUpdatePinned>::deserialize(buf)?))),
            0x709b2405 => Ok(Self::ChannelAdminLogEventActionEditMessage(Box::new(<crate::types::ChannelAdminLogEventActionEditMessage>::deserialize(buf)?))),
            0x42e047bb => Ok(Self::ChannelAdminLogEventActionDeleteMessage(Box::new(<crate::types::ChannelAdminLogEventActionDeleteMessage>::deserialize(buf)?))),
            0x183040d3 => Ok(Self::ChannelAdminLogEventActionParticipantJoin),
            0xf89777f2 => Ok(Self::ChannelAdminLogEventActionParticipantLeave),
            0xe31c34d8 => Ok(Self::ChannelAdminLogEventActionParticipantInvite(Box::new(<crate::types::ChannelAdminLogEventActionParticipantInvite>::deserialize(buf)?))),
            0xe6d83d7e => Ok(Self::ChannelAdminLogEventActionParticipantToggleBan(Box::new(<crate::types::ChannelAdminLogEventActionParticipantToggleBan>::deserialize(buf)?))),
            0xd5676710 => Ok(Self::ChannelAdminLogEventActionParticipantToggleAdmin(Box::new(<crate::types::ChannelAdminLogEventActionParticipantToggleAdmin>::deserialize(buf)?))),
            0xb1c3caa7 => Ok(Self::ChannelAdminLogEventActionChangeStickerSet(Box::new(<crate::types::ChannelAdminLogEventActionChangeStickerSet>::deserialize(buf)?))),
            0x5f5c95f1 => Ok(Self::ChannelAdminLogEventActionTogglePreHistoryHidden(Box::new(<crate::types::ChannelAdminLogEventActionTogglePreHistoryHidden>::deserialize(buf)?))),
            0x2df5fc0a => Ok(Self::ChannelAdminLogEventActionDefaultBannedRights(Box::new(<crate::types::ChannelAdminLogEventActionDefaultBannedRights>::deserialize(buf)?))),
            0x8f079643 => Ok(Self::ChannelAdminLogEventActionStopPoll(Box::new(<crate::types::ChannelAdminLogEventActionStopPoll>::deserialize(buf)?))),
            0x050c7ac8 => Ok(Self::ChannelAdminLogEventActionChangeLinkedChat(Box::new(<crate::types::ChannelAdminLogEventActionChangeLinkedChat>::deserialize(buf)?))),
            0x0e6b76ae => Ok(Self::ChannelAdminLogEventActionChangeLocation(Box::new(<crate::types::ChannelAdminLogEventActionChangeLocation>::deserialize(buf)?))),
            0x53909779 => Ok(Self::ChannelAdminLogEventActionToggleSlowMode(Box::new(<crate::types::ChannelAdminLogEventActionToggleSlowMode>::deserialize(buf)?))),
            0x23209745 => Ok(Self::ChannelAdminLogEventActionStartGroupCall(Box::new(<crate::types::ChannelAdminLogEventActionStartGroupCall>::deserialize(buf)?))),
            0xdb9f9140 => Ok(Self::ChannelAdminLogEventActionDiscardGroupCall(Box::new(<crate::types::ChannelAdminLogEventActionDiscardGroupCall>::deserialize(buf)?))),
            0xf92424d2 => Ok(Self::ChannelAdminLogEventActionParticipantMute(Box::new(<crate::types::ChannelAdminLogEventActionParticipantMute>::deserialize(buf)?))),
            0xe64429c0 => Ok(Self::ChannelAdminLogEventActionParticipantUnmute(Box::new(<crate::types::ChannelAdminLogEventActionParticipantUnmute>::deserialize(buf)?))),
            0x56d6a247 => Ok(Self::ChannelAdminLogEventActionToggleGroupCallSetting(Box::new(<crate::types::ChannelAdminLogEventActionToggleGroupCallSetting>::deserialize(buf)?))),
            0xfe9fc158 => Ok(Self::ChannelAdminLogEventActionParticipantJoinByInvite(Box::new(<crate::types::ChannelAdminLogEventActionParticipantJoinByInvite>::deserialize(buf)?))),
            0x5a50fca4 => Ok(Self::ChannelAdminLogEventActionExportedInviteDelete(Box::new(<crate::types::ChannelAdminLogEventActionExportedInviteDelete>::deserialize(buf)?))),
            0x410a134e => Ok(Self::ChannelAdminLogEventActionExportedInviteRevoke(Box::new(<crate::types::ChannelAdminLogEventActionExportedInviteRevoke>::deserialize(buf)?))),
            0xe90ebb59 => Ok(Self::ChannelAdminLogEventActionExportedInviteEdit(Box::new(<crate::types::ChannelAdminLogEventActionExportedInviteEdit>::deserialize(buf)?))),
            0x3e7f6847 => Ok(Self::ChannelAdminLogEventActionParticipantVolume(Box::new(<crate::types::ChannelAdminLogEventActionParticipantVolume>::deserialize(buf)?))),
            0x6e941a38 => Ok(Self::ChannelAdminLogEventActionChangeHistoryTTL(Box::new(<crate::types::ChannelAdminLogEventActionChangeHistoryTTL>::deserialize(buf)?))),
            0xafb6144a => Ok(Self::ChannelAdminLogEventActionParticipantJoinByRequest(Box::new(<crate::types::ChannelAdminLogEventActionParticipantJoinByRequest>::deserialize(buf)?))),
            0xcb2ac766 => Ok(Self::ChannelAdminLogEventActionToggleNoForwards(Box::new(<crate::types::ChannelAdminLogEventActionToggleNoForwards>::deserialize(buf)?))),
            0x278f2868 => Ok(Self::ChannelAdminLogEventActionSendMessage(Box::new(<crate::types::ChannelAdminLogEventActionSendMessage>::deserialize(buf)?))),
            0xbe4e0ef8 => Ok(Self::ChannelAdminLogEventActionChangeAvailableReactions(Box::new(<crate::types::ChannelAdminLogEventActionChangeAvailableReactions>::deserialize(buf)?))),
            0xf04fb3a9 => Ok(Self::ChannelAdminLogEventActionChangeUsernames(Box::new(<crate::types::ChannelAdminLogEventActionChangeUsernames>::deserialize(buf)?))),
            0x02cc6383 => Ok(Self::ChannelAdminLogEventActionToggleForum(Box::new(<crate::types::ChannelAdminLogEventActionToggleForum>::deserialize(buf)?))),
            0x58707d28 => Ok(Self::ChannelAdminLogEventActionCreateTopic(Box::new(<crate::types::ChannelAdminLogEventActionCreateTopic>::deserialize(buf)?))),
            0xf06fe208 => Ok(Self::ChannelAdminLogEventActionEditTopic(Box::new(<crate::types::ChannelAdminLogEventActionEditTopic>::deserialize(buf)?))),
            0xae168909 => Ok(Self::ChannelAdminLogEventActionDeleteTopic(Box::new(<crate::types::ChannelAdminLogEventActionDeleteTopic>::deserialize(buf)?))),
            0x5d8d353b => Ok(Self::ChannelAdminLogEventActionPinTopic(Box::new(<crate::types::ChannelAdminLogEventActionPinTopic>::deserialize(buf)?))),
            0x64f36dfc => Ok(Self::ChannelAdminLogEventActionToggleAntiSpam(Box::new(<crate::types::ChannelAdminLogEventActionToggleAntiSpam>::deserialize(buf)?))),
            0x5796e780 => Ok(Self::ChannelAdminLogEventActionChangePeerColor(Box::new(<crate::types::ChannelAdminLogEventActionChangePeerColor>::deserialize(buf)?))),
            0x5e477b25 => Ok(Self::ChannelAdminLogEventActionChangeProfilePeerColor(Box::new(<crate::types::ChannelAdminLogEventActionChangeProfilePeerColor>::deserialize(buf)?))),
            0x31bb5d52 => Ok(Self::ChannelAdminLogEventActionChangeWallpaper(Box::new(<crate::types::ChannelAdminLogEventActionChangeWallpaper>::deserialize(buf)?))),
            0x3ea9feb1 => Ok(Self::ChannelAdminLogEventActionChangeEmojiStatus(Box::new(<crate::types::ChannelAdminLogEventActionChangeEmojiStatus>::deserialize(buf)?))),
            0x46d840ab => Ok(Self::ChannelAdminLogEventActionChangeEmojiStickerSet(Box::new(<crate::types::ChannelAdminLogEventActionChangeEmojiStickerSet>::deserialize(buf)?))),
            0x60a79c79 => Ok(Self::ChannelAdminLogEventActionToggleSignatureProfiles(Box::new(<crate::types::ChannelAdminLogEventActionToggleSignatureProfiles>::deserialize(buf)?))),
            0x64642db3 => Ok(Self::ChannelAdminLogEventActionParticipantSubExtend(Box::new(<crate::types::ChannelAdminLogEventActionParticipantSubExtend>::deserialize(buf)?))),
            0xc517f77e => Ok(Self::ChannelAdminLogEventActionToggleAutotranslation(Box::new(<crate::types::ChannelAdminLogEventActionToggleAutotranslation>::deserialize(buf)?))),
            0x5806b4ec => Ok(Self::ChannelAdminLogEventActionParticipantEditRank(Box::new(<crate::types::ChannelAdminLogEventActionParticipantEditRank>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChannelAdminLogEventActionChangeTitle> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeTitle) -> Self { Self::ChannelAdminLogEventActionChangeTitle(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeAbout> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeAbout) -> Self { Self::ChannelAdminLogEventActionChangeAbout(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeUsername> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeUsername) -> Self { Self::ChannelAdminLogEventActionChangeUsername(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangePhoto> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangePhoto) -> Self { Self::ChannelAdminLogEventActionChangePhoto(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleInvites> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleInvites) -> Self { Self::ChannelAdminLogEventActionToggleInvites(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleSignatures> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleSignatures) -> Self { Self::ChannelAdminLogEventActionToggleSignatures(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionUpdatePinned> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionUpdatePinned) -> Self { Self::ChannelAdminLogEventActionUpdatePinned(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionEditMessage> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionEditMessage) -> Self { Self::ChannelAdminLogEventActionEditMessage(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionDeleteMessage> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionDeleteMessage) -> Self { Self::ChannelAdminLogEventActionDeleteMessage(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantJoin> for ChannelAdminLogEventAction {
    fn from(_: crate::types::ChannelAdminLogEventActionParticipantJoin) -> Self { Self::ChannelAdminLogEventActionParticipantJoin }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantLeave> for ChannelAdminLogEventAction {
    fn from(_: crate::types::ChannelAdminLogEventActionParticipantLeave) -> Self { Self::ChannelAdminLogEventActionParticipantLeave }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantInvite> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantInvite) -> Self { Self::ChannelAdminLogEventActionParticipantInvite(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantToggleBan> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantToggleBan) -> Self { Self::ChannelAdminLogEventActionParticipantToggleBan(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantToggleAdmin> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantToggleAdmin) -> Self { Self::ChannelAdminLogEventActionParticipantToggleAdmin(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeStickerSet> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeStickerSet) -> Self { Self::ChannelAdminLogEventActionChangeStickerSet(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionTogglePreHistoryHidden> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionTogglePreHistoryHidden) -> Self { Self::ChannelAdminLogEventActionTogglePreHistoryHidden(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionDefaultBannedRights> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionDefaultBannedRights) -> Self { Self::ChannelAdminLogEventActionDefaultBannedRights(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionStopPoll> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionStopPoll) -> Self { Self::ChannelAdminLogEventActionStopPoll(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeLinkedChat> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeLinkedChat) -> Self { Self::ChannelAdminLogEventActionChangeLinkedChat(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeLocation> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeLocation) -> Self { Self::ChannelAdminLogEventActionChangeLocation(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleSlowMode> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleSlowMode) -> Self { Self::ChannelAdminLogEventActionToggleSlowMode(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionStartGroupCall> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionStartGroupCall) -> Self { Self::ChannelAdminLogEventActionStartGroupCall(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionDiscardGroupCall> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionDiscardGroupCall) -> Self { Self::ChannelAdminLogEventActionDiscardGroupCall(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantMute> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantMute) -> Self { Self::ChannelAdminLogEventActionParticipantMute(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantUnmute> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantUnmute) -> Self { Self::ChannelAdminLogEventActionParticipantUnmute(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleGroupCallSetting> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleGroupCallSetting) -> Self { Self::ChannelAdminLogEventActionToggleGroupCallSetting(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantJoinByInvite> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantJoinByInvite) -> Self { Self::ChannelAdminLogEventActionParticipantJoinByInvite(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionExportedInviteDelete> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionExportedInviteDelete) -> Self { Self::ChannelAdminLogEventActionExportedInviteDelete(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionExportedInviteRevoke> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionExportedInviteRevoke) -> Self { Self::ChannelAdminLogEventActionExportedInviteRevoke(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionExportedInviteEdit> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionExportedInviteEdit) -> Self { Self::ChannelAdminLogEventActionExportedInviteEdit(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantVolume> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantVolume) -> Self { Self::ChannelAdminLogEventActionParticipantVolume(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeHistoryTTL> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeHistoryTTL) -> Self { Self::ChannelAdminLogEventActionChangeHistoryTTL(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantJoinByRequest> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantJoinByRequest) -> Self { Self::ChannelAdminLogEventActionParticipantJoinByRequest(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleNoForwards> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleNoForwards) -> Self { Self::ChannelAdminLogEventActionToggleNoForwards(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionSendMessage> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionSendMessage) -> Self { Self::ChannelAdminLogEventActionSendMessage(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeAvailableReactions> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeAvailableReactions) -> Self { Self::ChannelAdminLogEventActionChangeAvailableReactions(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeUsernames> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeUsernames) -> Self { Self::ChannelAdminLogEventActionChangeUsernames(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleForum> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleForum) -> Self { Self::ChannelAdminLogEventActionToggleForum(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionCreateTopic> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionCreateTopic) -> Self { Self::ChannelAdminLogEventActionCreateTopic(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionEditTopic> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionEditTopic) -> Self { Self::ChannelAdminLogEventActionEditTopic(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionDeleteTopic> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionDeleteTopic) -> Self { Self::ChannelAdminLogEventActionDeleteTopic(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionPinTopic> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionPinTopic) -> Self { Self::ChannelAdminLogEventActionPinTopic(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleAntiSpam> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleAntiSpam) -> Self { Self::ChannelAdminLogEventActionToggleAntiSpam(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangePeerColor> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangePeerColor) -> Self { Self::ChannelAdminLogEventActionChangePeerColor(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeProfilePeerColor> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeProfilePeerColor) -> Self { Self::ChannelAdminLogEventActionChangeProfilePeerColor(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeWallpaper> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeWallpaper) -> Self { Self::ChannelAdminLogEventActionChangeWallpaper(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeEmojiStatus> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeEmojiStatus) -> Self { Self::ChannelAdminLogEventActionChangeEmojiStatus(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionChangeEmojiStickerSet> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionChangeEmojiStickerSet) -> Self { Self::ChannelAdminLogEventActionChangeEmojiStickerSet(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleSignatureProfiles> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleSignatureProfiles) -> Self { Self::ChannelAdminLogEventActionToggleSignatureProfiles(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantSubExtend> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantSubExtend) -> Self { Self::ChannelAdminLogEventActionParticipantSubExtend(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionToggleAutotranslation> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionToggleAutotranslation) -> Self { Self::ChannelAdminLogEventActionToggleAutotranslation(Box::new(v)) }
}
impl From<crate::types::ChannelAdminLogEventActionParticipantEditRank> for ChannelAdminLogEventAction {
    fn from(v: crate::types::ChannelAdminLogEventActionParticipantEditRank) -> Self { Self::ChannelAdminLogEventActionParticipantEditRank(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelAdminLogEventsFilter {
    ChannelAdminLogEventsFilter(Box<crate::types::ChannelAdminLogEventsFilter>),
}
impl crate::Serializable for ChannelAdminLogEventsFilter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelAdminLogEventsFilter(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelAdminLogEventsFilter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xea107ae4 => Ok(Self::ChannelAdminLogEventsFilter(Box::new(<crate::types::ChannelAdminLogEventsFilter>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChannelAdminLogEventsFilter> for ChannelAdminLogEventsFilter {
    fn from(v: crate::types::ChannelAdminLogEventsFilter) -> Self { Self::ChannelAdminLogEventsFilter(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelLocation {
    ChannelLocationEmpty,
    ChannelLocation(Box<crate::types::ChannelLocation>),
}
impl crate::Serializable for ChannelLocation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelLocationEmpty => 0xbfb5ad8bu32.serialize(buf),
            Self::ChannelLocation(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelLocation {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbfb5ad8b => Ok(Self::ChannelLocationEmpty),
            0x209b82db => Ok(Self::ChannelLocation(Box::new(<crate::types::ChannelLocation>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChannelLocationEmpty> for ChannelLocation {
    fn from(_: crate::types::ChannelLocationEmpty) -> Self { Self::ChannelLocationEmpty }
}
impl From<crate::types::ChannelLocation> for ChannelLocation {
    fn from(v: crate::types::ChannelLocation) -> Self { Self::ChannelLocation(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelMessagesFilter {
    ChannelMessagesFilterEmpty,
    ChannelMessagesFilter(Box<crate::types::ChannelMessagesFilter>),
}
impl crate::Serializable for ChannelMessagesFilter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelMessagesFilterEmpty => 0x94d42ee7u32.serialize(buf),
            Self::ChannelMessagesFilter(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelMessagesFilter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x94d42ee7 => Ok(Self::ChannelMessagesFilterEmpty),
            0xcd77d957 => Ok(Self::ChannelMessagesFilter(Box::new(<crate::types::ChannelMessagesFilter>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChannelMessagesFilterEmpty> for ChannelMessagesFilter {
    fn from(_: crate::types::ChannelMessagesFilterEmpty) -> Self { Self::ChannelMessagesFilterEmpty }
}
impl From<crate::types::ChannelMessagesFilter> for ChannelMessagesFilter {
    fn from(v: crate::types::ChannelMessagesFilter) -> Self { Self::ChannelMessagesFilter(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelParticipant {
    ChannelParticipant(Box<crate::types::ChannelParticipant>),
    ChannelParticipantSelf(Box<crate::types::ChannelParticipantSelf>),
    ChannelParticipantCreator(Box<crate::types::ChannelParticipantCreator>),
    ChannelParticipantAdmin(Box<crate::types::ChannelParticipantAdmin>),
    ChannelParticipantBanned(Box<crate::types::ChannelParticipantBanned>),
    ChannelParticipantLeft(Box<crate::types::ChannelParticipantLeft>),
}
impl crate::Serializable for ChannelParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelParticipant(v) => v.serialize(buf),
            Self::ChannelParticipantSelf(v) => v.serialize(buf),
            Self::ChannelParticipantCreator(v) => v.serialize(buf),
            Self::ChannelParticipantAdmin(v) => v.serialize(buf),
            Self::ChannelParticipantBanned(v) => v.serialize(buf),
            Self::ChannelParticipantLeft(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelParticipant {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1bd54456 => Ok(Self::ChannelParticipant(Box::new(<crate::types::ChannelParticipant>::deserialize(buf)?))),
            0xa9478a1a => Ok(Self::ChannelParticipantSelf(Box::new(<crate::types::ChannelParticipantSelf>::deserialize(buf)?))),
            0x2fe601d3 => Ok(Self::ChannelParticipantCreator(Box::new(<crate::types::ChannelParticipantCreator>::deserialize(buf)?))),
            0x34c3bb53 => Ok(Self::ChannelParticipantAdmin(Box::new(<crate::types::ChannelParticipantAdmin>::deserialize(buf)?))),
            0xd5f0ad91 => Ok(Self::ChannelParticipantBanned(Box::new(<crate::types::ChannelParticipantBanned>::deserialize(buf)?))),
            0x1b03f006 => Ok(Self::ChannelParticipantLeft(Box::new(<crate::types::ChannelParticipantLeft>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChannelParticipant> for ChannelParticipant {
    fn from(v: crate::types::ChannelParticipant) -> Self { Self::ChannelParticipant(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantSelf> for ChannelParticipant {
    fn from(v: crate::types::ChannelParticipantSelf) -> Self { Self::ChannelParticipantSelf(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantCreator> for ChannelParticipant {
    fn from(v: crate::types::ChannelParticipantCreator) -> Self { Self::ChannelParticipantCreator(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantAdmin> for ChannelParticipant {
    fn from(v: crate::types::ChannelParticipantAdmin) -> Self { Self::ChannelParticipantAdmin(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantBanned> for ChannelParticipant {
    fn from(v: crate::types::ChannelParticipantBanned) -> Self { Self::ChannelParticipantBanned(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantLeft> for ChannelParticipant {
    fn from(v: crate::types::ChannelParticipantLeft) -> Self { Self::ChannelParticipantLeft(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChannelParticipantsFilter {
    ChannelParticipantsRecent,
    ChannelParticipantsAdmins,
    ChannelParticipantsKicked(Box<crate::types::ChannelParticipantsKicked>),
    ChannelParticipantsBots,
    ChannelParticipantsBanned(Box<crate::types::ChannelParticipantsBanned>),
    ChannelParticipantsSearch(Box<crate::types::ChannelParticipantsSearch>),
    ChannelParticipantsContacts(Box<crate::types::ChannelParticipantsContacts>),
    ChannelParticipantsMentions(Box<crate::types::ChannelParticipantsMentions>),
}
impl crate::Serializable for ChannelParticipantsFilter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChannelParticipantsRecent => 0xde3f3c79u32.serialize(buf),
            Self::ChannelParticipantsAdmins => 0xb4608969u32.serialize(buf),
            Self::ChannelParticipantsKicked(v) => v.serialize(buf),
            Self::ChannelParticipantsBots => 0xb0d1865bu32.serialize(buf),
            Self::ChannelParticipantsBanned(v) => v.serialize(buf),
            Self::ChannelParticipantsSearch(v) => v.serialize(buf),
            Self::ChannelParticipantsContacts(v) => v.serialize(buf),
            Self::ChannelParticipantsMentions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChannelParticipantsFilter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xde3f3c79 => Ok(Self::ChannelParticipantsRecent),
            0xb4608969 => Ok(Self::ChannelParticipantsAdmins),
            0xa3b54985 => Ok(Self::ChannelParticipantsKicked(Box::new(<crate::types::ChannelParticipantsKicked>::deserialize(buf)?))),
            0xb0d1865b => Ok(Self::ChannelParticipantsBots),
            0x1427a5e1 => Ok(Self::ChannelParticipantsBanned(Box::new(<crate::types::ChannelParticipantsBanned>::deserialize(buf)?))),
            0x0656ac4b => Ok(Self::ChannelParticipantsSearch(Box::new(<crate::types::ChannelParticipantsSearch>::deserialize(buf)?))),
            0xbb6ae88d => Ok(Self::ChannelParticipantsContacts(Box::new(<crate::types::ChannelParticipantsContacts>::deserialize(buf)?))),
            0xe04b5ceb => Ok(Self::ChannelParticipantsMentions(Box::new(<crate::types::ChannelParticipantsMentions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChannelParticipantsRecent> for ChannelParticipantsFilter {
    fn from(_: crate::types::ChannelParticipantsRecent) -> Self { Self::ChannelParticipantsRecent }
}
impl From<crate::types::ChannelParticipantsAdmins> for ChannelParticipantsFilter {
    fn from(_: crate::types::ChannelParticipantsAdmins) -> Self { Self::ChannelParticipantsAdmins }
}
impl From<crate::types::ChannelParticipantsKicked> for ChannelParticipantsFilter {
    fn from(v: crate::types::ChannelParticipantsKicked) -> Self { Self::ChannelParticipantsKicked(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantsBots> for ChannelParticipantsFilter {
    fn from(_: crate::types::ChannelParticipantsBots) -> Self { Self::ChannelParticipantsBots }
}
impl From<crate::types::ChannelParticipantsBanned> for ChannelParticipantsFilter {
    fn from(v: crate::types::ChannelParticipantsBanned) -> Self { Self::ChannelParticipantsBanned(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantsSearch> for ChannelParticipantsFilter {
    fn from(v: crate::types::ChannelParticipantsSearch) -> Self { Self::ChannelParticipantsSearch(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantsContacts> for ChannelParticipantsFilter {
    fn from(v: crate::types::ChannelParticipantsContacts) -> Self { Self::ChannelParticipantsContacts(Box::new(v)) }
}
impl From<crate::types::ChannelParticipantsMentions> for ChannelParticipantsFilter {
    fn from(v: crate::types::ChannelParticipantsMentions) -> Self { Self::ChannelParticipantsMentions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Chat {
    ChatEmpty(Box<crate::types::ChatEmpty>),
    Chat(Box<crate::types::Chat>),
    ChatForbidden(Box<crate::types::ChatForbidden>),
    Channel(Box<crate::types::Channel>),
    ChannelForbidden(Box<crate::types::ChannelForbidden>),
    CommunityForbidden(Box<crate::types::CommunityForbidden>),
    Community(Box<crate::types::Community>),
}
impl crate::Serializable for Chat {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatEmpty(v) => v.serialize(buf),
            Self::Chat(v) => v.serialize(buf),
            Self::ChatForbidden(v) => v.serialize(buf),
            Self::Channel(v) => v.serialize(buf),
            Self::ChannelForbidden(v) => v.serialize(buf),
            Self::CommunityForbidden(v) => v.serialize(buf),
            Self::Community(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Chat {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x29562865 => Ok(Self::ChatEmpty(Box::new(<crate::types::ChatEmpty>::deserialize(buf)?))),
            0x41cbf256 => Ok(Self::Chat(Box::new(<crate::types::Chat>::deserialize(buf)?))),
            0x6592a1a7 => Ok(Self::ChatForbidden(Box::new(<crate::types::ChatForbidden>::deserialize(buf)?))),
            0x7ad15240 => Ok(Self::Channel(Box::new(<crate::types::Channel>::deserialize(buf)?))),
            0x17d493d5 => Ok(Self::ChannelForbidden(Box::new(<crate::types::ChannelForbidden>::deserialize(buf)?))),
            0xfd3cdab8 => Ok(Self::CommunityForbidden(Box::new(<crate::types::CommunityForbidden>::deserialize(buf)?))),
            0x65efe954 => Ok(Self::Community(Box::new(<crate::types::Community>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatEmpty> for Chat {
    fn from(v: crate::types::ChatEmpty) -> Self { Self::ChatEmpty(Box::new(v)) }
}
impl From<crate::types::Chat> for Chat {
    fn from(v: crate::types::Chat) -> Self { Self::Chat(Box::new(v)) }
}
impl From<crate::types::ChatForbidden> for Chat {
    fn from(v: crate::types::ChatForbidden) -> Self { Self::ChatForbidden(Box::new(v)) }
}
impl From<crate::types::Channel> for Chat {
    fn from(v: crate::types::Channel) -> Self { Self::Channel(Box::new(v)) }
}
impl From<crate::types::ChannelForbidden> for Chat {
    fn from(v: crate::types::ChannelForbidden) -> Self { Self::ChannelForbidden(Box::new(v)) }
}
impl From<crate::types::CommunityForbidden> for Chat {
    fn from(v: crate::types::CommunityForbidden) -> Self { Self::CommunityForbidden(Box::new(v)) }
}
impl From<crate::types::Community> for Chat {
    fn from(v: crate::types::Community) -> Self { Self::Community(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatAdminRights {
    ChatAdminRights(Box<crate::types::ChatAdminRights>),
}
impl crate::Serializable for ChatAdminRights {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatAdminRights(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatAdminRights {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5fb224d5 => Ok(Self::ChatAdminRights(Box::new(<crate::types::ChatAdminRights>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatAdminRights> for ChatAdminRights {
    fn from(v: crate::types::ChatAdminRights) -> Self { Self::ChatAdminRights(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatAdminWithInvites {
    ChatAdminWithInvites(Box<crate::types::ChatAdminWithInvites>),
}
impl crate::Serializable for ChatAdminWithInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatAdminWithInvites(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatAdminWithInvites {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf2ecef23 => Ok(Self::ChatAdminWithInvites(Box::new(<crate::types::ChatAdminWithInvites>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatAdminWithInvites> for ChatAdminWithInvites {
    fn from(v: crate::types::ChatAdminWithInvites) -> Self { Self::ChatAdminWithInvites(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatBannedRights {
    ChatBannedRights(Box<crate::types::ChatBannedRights>),
}
impl crate::Serializable for ChatBannedRights {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatBannedRights(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatBannedRights {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9f120418 => Ok(Self::ChatBannedRights(Box::new(<crate::types::ChatBannedRights>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatBannedRights> for ChatBannedRights {
    fn from(v: crate::types::ChatBannedRights) -> Self { Self::ChatBannedRights(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatFull {
    ChatFull(Box<crate::types::ChatFull>),
    ChannelFull(Box<crate::types::ChannelFull>),
    CommunityFull(Box<crate::types::CommunityFull>),
}
impl crate::Serializable for ChatFull {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatFull(v) => v.serialize(buf),
            Self::ChannelFull(v) => v.serialize(buf),
            Self::CommunityFull(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatFull {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2633421b => Ok(Self::ChatFull(Box::new(<crate::types::ChatFull>::deserialize(buf)?))),
            0xc4c4dd40 => Ok(Self::ChannelFull(Box::new(<crate::types::ChannelFull>::deserialize(buf)?))),
            0x706702fb => Ok(Self::CommunityFull(Box::new(<crate::types::CommunityFull>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatFull> for ChatFull {
    fn from(v: crate::types::ChatFull) -> Self { Self::ChatFull(Box::new(v)) }
}
impl From<crate::types::ChannelFull> for ChatFull {
    fn from(v: crate::types::ChannelFull) -> Self { Self::ChannelFull(Box::new(v)) }
}
impl From<crate::types::CommunityFull> for ChatFull {
    fn from(v: crate::types::CommunityFull) -> Self { Self::CommunityFull(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatInvite {
    ChatInviteAlready(Box<crate::types::ChatInviteAlready>),
    ChatInvite(Box<crate::types::ChatInvite>),
    ChatInvitePeek(Box<crate::types::ChatInvitePeek>),
}
impl crate::Serializable for ChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatInviteAlready(v) => v.serialize(buf),
            Self::ChatInvite(v) => v.serialize(buf),
            Self::ChatInvitePeek(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5a686d7c => Ok(Self::ChatInviteAlready(Box::new(<crate::types::ChatInviteAlready>::deserialize(buf)?))),
            0x5c9d3702 => Ok(Self::ChatInvite(Box::new(<crate::types::ChatInvite>::deserialize(buf)?))),
            0x61695cb0 => Ok(Self::ChatInvitePeek(Box::new(<crate::types::ChatInvitePeek>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatInviteAlready> for ChatInvite {
    fn from(v: crate::types::ChatInviteAlready) -> Self { Self::ChatInviteAlready(Box::new(v)) }
}
impl From<crate::types::ChatInvite> for ChatInvite {
    fn from(v: crate::types::ChatInvite) -> Self { Self::ChatInvite(Box::new(v)) }
}
impl From<crate::types::ChatInvitePeek> for ChatInvite {
    fn from(v: crate::types::ChatInvitePeek) -> Self { Self::ChatInvitePeek(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatInviteImporter {
    ChatInviteImporter(Box<crate::types::ChatInviteImporter>),
}
impl crate::Serializable for ChatInviteImporter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatInviteImporter(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatInviteImporter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8c5adfd9 => Ok(Self::ChatInviteImporter(Box::new(<crate::types::ChatInviteImporter>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatInviteImporter> for ChatInviteImporter {
    fn from(v: crate::types::ChatInviteImporter) -> Self { Self::ChatInviteImporter(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatOnlines {
    ChatOnlines(Box<crate::types::ChatOnlines>),
}
impl crate::Serializable for ChatOnlines {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatOnlines(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatOnlines {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf041e250 => Ok(Self::ChatOnlines(Box::new(<crate::types::ChatOnlines>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatOnlines> for ChatOnlines {
    fn from(v: crate::types::ChatOnlines) -> Self { Self::ChatOnlines(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatParticipant {
    ChatParticipant(Box<crate::types::ChatParticipant>),
    ChatParticipantCreator(Box<crate::types::ChatParticipantCreator>),
    ChatParticipantAdmin(Box<crate::types::ChatParticipantAdmin>),
}
impl crate::Serializable for ChatParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatParticipant(v) => v.serialize(buf),
            Self::ChatParticipantCreator(v) => v.serialize(buf),
            Self::ChatParticipantAdmin(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatParticipant {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x38e79fde => Ok(Self::ChatParticipant(Box::new(<crate::types::ChatParticipant>::deserialize(buf)?))),
            0xe1f867b8 => Ok(Self::ChatParticipantCreator(Box::new(<crate::types::ChatParticipantCreator>::deserialize(buf)?))),
            0x0360d5d2 => Ok(Self::ChatParticipantAdmin(Box::new(<crate::types::ChatParticipantAdmin>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatParticipant> for ChatParticipant {
    fn from(v: crate::types::ChatParticipant) -> Self { Self::ChatParticipant(Box::new(v)) }
}
impl From<crate::types::ChatParticipantCreator> for ChatParticipant {
    fn from(v: crate::types::ChatParticipantCreator) -> Self { Self::ChatParticipantCreator(Box::new(v)) }
}
impl From<crate::types::ChatParticipantAdmin> for ChatParticipant {
    fn from(v: crate::types::ChatParticipantAdmin) -> Self { Self::ChatParticipantAdmin(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatParticipants {
    ChatParticipantsForbidden(Box<crate::types::ChatParticipantsForbidden>),
    ChatParticipants(Box<crate::types::ChatParticipants>),
}
impl crate::Serializable for ChatParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatParticipantsForbidden(v) => v.serialize(buf),
            Self::ChatParticipants(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatParticipants {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8763d3e1 => Ok(Self::ChatParticipantsForbidden(Box::new(<crate::types::ChatParticipantsForbidden>::deserialize(buf)?))),
            0x3cbc93f8 => Ok(Self::ChatParticipants(Box::new(<crate::types::ChatParticipants>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatParticipantsForbidden> for ChatParticipants {
    fn from(v: crate::types::ChatParticipantsForbidden) -> Self { Self::ChatParticipantsForbidden(Box::new(v)) }
}
impl From<crate::types::ChatParticipants> for ChatParticipants {
    fn from(v: crate::types::ChatParticipants) -> Self { Self::ChatParticipants(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatPhoto {
    ChatPhotoEmpty,
    ChatPhoto(Box<crate::types::ChatPhoto>),
}
impl crate::Serializable for ChatPhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatPhotoEmpty => 0x37c1011cu32.serialize(buf),
            Self::ChatPhoto(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatPhoto {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x37c1011c => Ok(Self::ChatPhotoEmpty),
            0x1c6e1c11 => Ok(Self::ChatPhoto(Box::new(<crate::types::ChatPhoto>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatPhotoEmpty> for ChatPhoto {
    fn from(_: crate::types::ChatPhotoEmpty) -> Self { Self::ChatPhotoEmpty }
}
impl From<crate::types::ChatPhoto> for ChatPhoto {
    fn from(v: crate::types::ChatPhoto) -> Self { Self::ChatPhoto(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatReactions {
    ChatReactionsNone,
    ChatReactionsAll(Box<crate::types::ChatReactionsAll>),
    ChatReactionsSome(Box<crate::types::ChatReactionsSome>),
}
impl crate::Serializable for ChatReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatReactionsNone => 0xeafc32bcu32.serialize(buf),
            Self::ChatReactionsAll(v) => v.serialize(buf),
            Self::ChatReactionsSome(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatReactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xeafc32bc => Ok(Self::ChatReactionsNone),
            0x52928bca => Ok(Self::ChatReactionsAll(Box::new(<crate::types::ChatReactionsAll>::deserialize(buf)?))),
            0x661d4037 => Ok(Self::ChatReactionsSome(Box::new(<crate::types::ChatReactionsSome>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatReactionsNone> for ChatReactions {
    fn from(_: crate::types::ChatReactionsNone) -> Self { Self::ChatReactionsNone }
}
impl From<crate::types::ChatReactionsAll> for ChatReactions {
    fn from(v: crate::types::ChatReactionsAll) -> Self { Self::ChatReactionsAll(Box::new(v)) }
}
impl From<crate::types::ChatReactionsSome> for ChatReactions {
    fn from(v: crate::types::ChatReactionsSome) -> Self { Self::ChatReactionsSome(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatTheme {
    ChatTheme(Box<crate::types::ChatTheme>),
    ChatThemeUniqueGift(Box<crate::types::ChatThemeUniqueGift>),
}
impl crate::Serializable for ChatTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatTheme(v) => v.serialize(buf),
            Self::ChatThemeUniqueGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatTheme {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc3dffc04 => Ok(Self::ChatTheme(Box::new(<crate::types::ChatTheme>::deserialize(buf)?))),
            0x3458f9c8 => Ok(Self::ChatThemeUniqueGift(Box::new(<crate::types::ChatThemeUniqueGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatTheme> for ChatTheme {
    fn from(v: crate::types::ChatTheme) -> Self { Self::ChatTheme(Box::new(v)) }
}
impl From<crate::types::ChatThemeUniqueGift> for ChatTheme {
    fn from(v: crate::types::ChatThemeUniqueGift) -> Self { Self::ChatThemeUniqueGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CodeSettings {
    CodeSettings(Box<crate::types::CodeSettings>),
}
impl crate::Serializable for CodeSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CodeSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CodeSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xad253d78 => Ok(Self::CodeSettings(Box::new(<crate::types::CodeSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::CodeSettings> for CodeSettings {
    fn from(v: crate::types::CodeSettings) -> Self { Self::CodeSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CommunityPeer {
    CommunityPeer(Box<crate::types::CommunityPeer>),
}
impl crate::Serializable for CommunityPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CommunityPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CommunityPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x76141ebd => Ok(Self::CommunityPeer(Box::new(<crate::types::CommunityPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::CommunityPeer> for CommunityPeer {
    fn from(v: crate::types::CommunityPeer) -> Self { Self::CommunityPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CommunityPeerRequest {
    CommunityPeerRequest(Box<crate::types::CommunityPeerRequest>),
}
impl crate::Serializable for CommunityPeerRequest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CommunityPeerRequest(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CommunityPeerRequest {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7beafa85 => Ok(Self::CommunityPeerRequest(Box::new(<crate::types::CommunityPeerRequest>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::CommunityPeerRequest> for CommunityPeerRequest {
    fn from(v: crate::types::CommunityPeerRequest) -> Self { Self::CommunityPeerRequest(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Config {
    Config(Box<crate::types::Config>),
}
impl crate::Serializable for Config {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Config(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Config {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcc1a241e => Ok(Self::Config(Box::new(<crate::types::Config>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Config> for Config {
    fn from(v: crate::types::Config) -> Self { Self::Config(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConnectedBot {
    ConnectedBot(Box<crate::types::ConnectedBot>),
}
impl crate::Serializable for ConnectedBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ConnectedBot(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ConnectedBot {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x033ed001 => Ok(Self::ConnectedBot(Box::new(<crate::types::ConnectedBot>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ConnectedBot> for ConnectedBot {
    fn from(v: crate::types::ConnectedBot) -> Self { Self::ConnectedBot(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConnectedBotStarRef {
    ConnectedBotStarRef(Box<crate::types::ConnectedBotStarRef>),
}
impl crate::Serializable for ConnectedBotStarRef {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ConnectedBotStarRef(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ConnectedBotStarRef {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x19a13f71 => Ok(Self::ConnectedBotStarRef(Box::new(<crate::types::ConnectedBotStarRef>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ConnectedBotStarRef> for ConnectedBotStarRef {
    fn from(v: crate::types::ConnectedBotStarRef) -> Self { Self::ConnectedBotStarRef(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Contact {
    Contact(Box<crate::types::Contact>),
}
impl crate::Serializable for Contact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Contact(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Contact {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x145ade0b => Ok(Self::Contact(Box::new(<crate::types::Contact>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Contact> for Contact {
    fn from(v: crate::types::Contact) -> Self { Self::Contact(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContactBirthday {
    ContactBirthday(Box<crate::types::ContactBirthday>),
}
impl crate::Serializable for ContactBirthday {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ContactBirthday(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ContactBirthday {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1d998733 => Ok(Self::ContactBirthday(Box::new(<crate::types::ContactBirthday>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ContactBirthday> for ContactBirthday {
    fn from(v: crate::types::ContactBirthday) -> Self { Self::ContactBirthday(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContactStatus {
    ContactStatus(Box<crate::types::ContactStatus>),
}
impl crate::Serializable for ContactStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ContactStatus(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ContactStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x16d9703b => Ok(Self::ContactStatus(Box::new(<crate::types::ContactStatus>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ContactStatus> for ContactStatus {
    fn from(v: crate::types::ContactStatus) -> Self { Self::ContactStatus(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CurrencyRate {
    CurrencyRate(Box<crate::types::CurrencyRate>),
}
impl crate::Serializable for CurrencyRate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CurrencyRate(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CurrencyRate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x30d9743c => Ok(Self::CurrencyRate(Box::new(<crate::types::CurrencyRate>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::CurrencyRate> for CurrencyRate {
    fn from(v: crate::types::CurrencyRate) -> Self { Self::CurrencyRate(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DataJSON {
    DataJSON(Box<crate::types::DataJSON>),
}
impl crate::Serializable for DataJSON {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DataJSON(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DataJSON {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7d748d04 => Ok(Self::DataJSON(Box::new(<crate::types::DataJSON>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DataJSON> for DataJSON {
    fn from(v: crate::types::DataJSON) -> Self { Self::DataJSON(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DcOption {
    DcOption(Box<crate::types::DcOption>),
}
impl crate::Serializable for DcOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DcOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DcOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x18b7a10d => Ok(Self::DcOption(Box::new(<crate::types::DcOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DcOption> for DcOption {
    fn from(v: crate::types::DcOption) -> Self { Self::DcOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DefaultHistoryTTL {
    DefaultHistoryTTL(Box<crate::types::DefaultHistoryTTL>),
}
impl crate::Serializable for DefaultHistoryTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DefaultHistoryTTL(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DefaultHistoryTTL {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x43b46b20 => Ok(Self::DefaultHistoryTTL(Box::new(<crate::types::DefaultHistoryTTL>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DefaultHistoryTTL> for DefaultHistoryTTL {
    fn from(v: crate::types::DefaultHistoryTTL) -> Self { Self::DefaultHistoryTTL(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    Dialog(Box<crate::types::Dialog>),
    DialogFolder(Box<crate::types::DialogFolder>),
    DialogCommunity(Box<crate::types::DialogCommunity>),
}
impl crate::Serializable for Dialog {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Dialog(v) => v.serialize(buf),
            Self::DialogFolder(v) => v.serialize(buf),
            Self::DialogCommunity(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Dialog {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfc89f7f3 => Ok(Self::Dialog(Box::new(<crate::types::Dialog>::deserialize(buf)?))),
            0x71bd134c => Ok(Self::DialogFolder(Box::new(<crate::types::DialogFolder>::deserialize(buf)?))),
            0xf78a0973 => Ok(Self::DialogCommunity(Box::new(<crate::types::DialogCommunity>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Dialog> for Dialog {
    fn from(v: crate::types::Dialog) -> Self { Self::Dialog(Box::new(v)) }
}
impl From<crate::types::DialogFolder> for Dialog {
    fn from(v: crate::types::DialogFolder) -> Self { Self::DialogFolder(Box::new(v)) }
}
impl From<crate::types::DialogCommunity> for Dialog {
    fn from(v: crate::types::DialogCommunity) -> Self { Self::DialogCommunity(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DialogFilter {
    DialogFilter(Box<crate::types::DialogFilter>),
    DialogFilterDefault,
    DialogFilterChatlist(Box<crate::types::DialogFilterChatlist>),
}
impl crate::Serializable for DialogFilter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DialogFilter(v) => v.serialize(buf),
            Self::DialogFilterDefault => 0x363293aeu32.serialize(buf),
            Self::DialogFilterChatlist(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DialogFilter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xaa472651 => Ok(Self::DialogFilter(Box::new(<crate::types::DialogFilter>::deserialize(buf)?))),
            0x363293ae => Ok(Self::DialogFilterDefault),
            0x96537bd7 => Ok(Self::DialogFilterChatlist(Box::new(<crate::types::DialogFilterChatlist>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DialogFilter> for DialogFilter {
    fn from(v: crate::types::DialogFilter) -> Self { Self::DialogFilter(Box::new(v)) }
}
impl From<crate::types::DialogFilterDefault> for DialogFilter {
    fn from(_: crate::types::DialogFilterDefault) -> Self { Self::DialogFilterDefault }
}
impl From<crate::types::DialogFilterChatlist> for DialogFilter {
    fn from(v: crate::types::DialogFilterChatlist) -> Self { Self::DialogFilterChatlist(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DialogFilterSuggested {
    DialogFilterSuggested(Box<crate::types::DialogFilterSuggested>),
}
impl crate::Serializable for DialogFilterSuggested {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DialogFilterSuggested(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DialogFilterSuggested {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x77744d4a => Ok(Self::DialogFilterSuggested(Box::new(<crate::types::DialogFilterSuggested>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DialogFilterSuggested> for DialogFilterSuggested {
    fn from(v: crate::types::DialogFilterSuggested) -> Self { Self::DialogFilterSuggested(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DialogPeer {
    DialogPeer(Box<crate::types::DialogPeer>),
    DialogPeerFolder(Box<crate::types::DialogPeerFolder>),
    DialogPeerCommunity(Box<crate::types::DialogPeerCommunity>),
}
impl crate::Serializable for DialogPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DialogPeer(v) => v.serialize(buf),
            Self::DialogPeerFolder(v) => v.serialize(buf),
            Self::DialogPeerCommunity(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DialogPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe56dbf05 => Ok(Self::DialogPeer(Box::new(<crate::types::DialogPeer>::deserialize(buf)?))),
            0x514519e2 => Ok(Self::DialogPeerFolder(Box::new(<crate::types::DialogPeerFolder>::deserialize(buf)?))),
            0x2f65c8e4 => Ok(Self::DialogPeerCommunity(Box::new(<crate::types::DialogPeerCommunity>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DialogPeer> for DialogPeer {
    fn from(v: crate::types::DialogPeer) -> Self { Self::DialogPeer(Box::new(v)) }
}
impl From<crate::types::DialogPeerFolder> for DialogPeer {
    fn from(v: crate::types::DialogPeerFolder) -> Self { Self::DialogPeerFolder(Box::new(v)) }
}
impl From<crate::types::DialogPeerCommunity> for DialogPeer {
    fn from(v: crate::types::DialogPeerCommunity) -> Self { Self::DialogPeerCommunity(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DisallowedGiftsSettings {
    DisallowedGiftsSettings(Box<crate::types::DisallowedGiftsSettings>),
}
impl crate::Serializable for DisallowedGiftsSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DisallowedGiftsSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DisallowedGiftsSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x71f276c4 => Ok(Self::DisallowedGiftsSettings(Box::new(<crate::types::DisallowedGiftsSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DisallowedGiftsSettings> for DisallowedGiftsSettings {
    fn from(v: crate::types::DisallowedGiftsSettings) -> Self { Self::DisallowedGiftsSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Document {
    DocumentEmpty(Box<crate::types::DocumentEmpty>),
    Document(Box<crate::types::Document>),
}
impl crate::Serializable for Document {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DocumentEmpty(v) => v.serialize(buf),
            Self::Document(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Document {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x36f8c871 => Ok(Self::DocumentEmpty(Box::new(<crate::types::DocumentEmpty>::deserialize(buf)?))),
            0x8fd4c4d8 => Ok(Self::Document(Box::new(<crate::types::Document>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DocumentEmpty> for Document {
    fn from(v: crate::types::DocumentEmpty) -> Self { Self::DocumentEmpty(Box::new(v)) }
}
impl From<crate::types::Document> for Document {
    fn from(v: crate::types::Document) -> Self { Self::Document(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DocumentAttribute {
    DocumentAttributeImageSize(Box<crate::types::DocumentAttributeImageSize>),
    DocumentAttributeAnimated,
    DocumentAttributeSticker(Box<crate::types::DocumentAttributeSticker>),
    DocumentAttributeVideo(Box<crate::types::DocumentAttributeVideo>),
    DocumentAttributeAudio(Box<crate::types::DocumentAttributeAudio>),
    DocumentAttributeFilename(Box<crate::types::DocumentAttributeFilename>),
    DocumentAttributeHasStickers,
    DocumentAttributeCustomEmoji(Box<crate::types::DocumentAttributeCustomEmoji>),
}
impl crate::Serializable for DocumentAttribute {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DocumentAttributeImageSize(v) => v.serialize(buf),
            Self::DocumentAttributeAnimated => 0x11b58939u32.serialize(buf),
            Self::DocumentAttributeSticker(v) => v.serialize(buf),
            Self::DocumentAttributeVideo(v) => v.serialize(buf),
            Self::DocumentAttributeAudio(v) => v.serialize(buf),
            Self::DocumentAttributeFilename(v) => v.serialize(buf),
            Self::DocumentAttributeHasStickers => 0x9801d2f7u32.serialize(buf),
            Self::DocumentAttributeCustomEmoji(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DocumentAttribute {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6c37c15c => Ok(Self::DocumentAttributeImageSize(Box::new(<crate::types::DocumentAttributeImageSize>::deserialize(buf)?))),
            0x11b58939 => Ok(Self::DocumentAttributeAnimated),
            0x6319d612 => Ok(Self::DocumentAttributeSticker(Box::new(<crate::types::DocumentAttributeSticker>::deserialize(buf)?))),
            0x43c57c48 => Ok(Self::DocumentAttributeVideo(Box::new(<crate::types::DocumentAttributeVideo>::deserialize(buf)?))),
            0x9852f9c6 => Ok(Self::DocumentAttributeAudio(Box::new(<crate::types::DocumentAttributeAudio>::deserialize(buf)?))),
            0x15590068 => Ok(Self::DocumentAttributeFilename(Box::new(<crate::types::DocumentAttributeFilename>::deserialize(buf)?))),
            0x9801d2f7 => Ok(Self::DocumentAttributeHasStickers),
            0xfd149899 => Ok(Self::DocumentAttributeCustomEmoji(Box::new(<crate::types::DocumentAttributeCustomEmoji>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DocumentAttributeImageSize> for DocumentAttribute {
    fn from(v: crate::types::DocumentAttributeImageSize) -> Self { Self::DocumentAttributeImageSize(Box::new(v)) }
}
impl From<crate::types::DocumentAttributeAnimated> for DocumentAttribute {
    fn from(_: crate::types::DocumentAttributeAnimated) -> Self { Self::DocumentAttributeAnimated }
}
impl From<crate::types::DocumentAttributeSticker> for DocumentAttribute {
    fn from(v: crate::types::DocumentAttributeSticker) -> Self { Self::DocumentAttributeSticker(Box::new(v)) }
}
impl From<crate::types::DocumentAttributeVideo> for DocumentAttribute {
    fn from(v: crate::types::DocumentAttributeVideo) -> Self { Self::DocumentAttributeVideo(Box::new(v)) }
}
impl From<crate::types::DocumentAttributeAudio> for DocumentAttribute {
    fn from(v: crate::types::DocumentAttributeAudio) -> Self { Self::DocumentAttributeAudio(Box::new(v)) }
}
impl From<crate::types::DocumentAttributeFilename> for DocumentAttribute {
    fn from(v: crate::types::DocumentAttributeFilename) -> Self { Self::DocumentAttributeFilename(Box::new(v)) }
}
impl From<crate::types::DocumentAttributeHasStickers> for DocumentAttribute {
    fn from(_: crate::types::DocumentAttributeHasStickers) -> Self { Self::DocumentAttributeHasStickers }
}
impl From<crate::types::DocumentAttributeCustomEmoji> for DocumentAttribute {
    fn from(v: crate::types::DocumentAttributeCustomEmoji) -> Self { Self::DocumentAttributeCustomEmoji(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DraftMessage {
    DraftMessageEmpty(Box<crate::types::DraftMessageEmpty>),
    DraftMessage(Box<crate::types::DraftMessage>),
}
impl crate::Serializable for DraftMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DraftMessageEmpty(v) => v.serialize(buf),
            Self::DraftMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DraftMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x22c44bc8 => Ok(Self::DraftMessageEmpty(Box::new(<crate::types::DraftMessageEmpty>::deserialize(buf)?))),
            0x9cb1d4fa => Ok(Self::DraftMessage(Box::new(<crate::types::DraftMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::DraftMessageEmpty> for DraftMessage {
    fn from(v: crate::types::DraftMessageEmpty) -> Self { Self::DraftMessageEmpty(Box::new(v)) }
}
impl From<crate::types::DraftMessage> for DraftMessage {
    fn from(v: crate::types::DraftMessage) -> Self { Self::DraftMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmailVerification {
    EmailVerificationCode(Box<crate::types::EmailVerificationCode>),
    EmailVerificationGoogle(Box<crate::types::EmailVerificationGoogle>),
    EmailVerificationApple(Box<crate::types::EmailVerificationApple>),
}
impl crate::Serializable for EmailVerification {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmailVerificationCode(v) => v.serialize(buf),
            Self::EmailVerificationGoogle(v) => v.serialize(buf),
            Self::EmailVerificationApple(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmailVerification {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x922e55a9 => Ok(Self::EmailVerificationCode(Box::new(<crate::types::EmailVerificationCode>::deserialize(buf)?))),
            0xdb909ec2 => Ok(Self::EmailVerificationGoogle(Box::new(<crate::types::EmailVerificationGoogle>::deserialize(buf)?))),
            0x96d074fd => Ok(Self::EmailVerificationApple(Box::new(<crate::types::EmailVerificationApple>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmailVerificationCode> for EmailVerification {
    fn from(v: crate::types::EmailVerificationCode) -> Self { Self::EmailVerificationCode(Box::new(v)) }
}
impl From<crate::types::EmailVerificationGoogle> for EmailVerification {
    fn from(v: crate::types::EmailVerificationGoogle) -> Self { Self::EmailVerificationGoogle(Box::new(v)) }
}
impl From<crate::types::EmailVerificationApple> for EmailVerification {
    fn from(v: crate::types::EmailVerificationApple) -> Self { Self::EmailVerificationApple(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmailVerifyPurpose {
    EmailVerifyPurposeLoginSetup(Box<crate::types::EmailVerifyPurposeLoginSetup>),
    EmailVerifyPurposeLoginChange,
    EmailVerifyPurposePassport,
}
impl crate::Serializable for EmailVerifyPurpose {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmailVerifyPurposeLoginSetup(v) => v.serialize(buf),
            Self::EmailVerifyPurposeLoginChange => 0x527d22ebu32.serialize(buf),
            Self::EmailVerifyPurposePassport => 0xbbf51685u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmailVerifyPurpose {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4345be73 => Ok(Self::EmailVerifyPurposeLoginSetup(Box::new(<crate::types::EmailVerifyPurposeLoginSetup>::deserialize(buf)?))),
            0x527d22eb => Ok(Self::EmailVerifyPurposeLoginChange),
            0xbbf51685 => Ok(Self::EmailVerifyPurposePassport),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmailVerifyPurposeLoginSetup> for EmailVerifyPurpose {
    fn from(v: crate::types::EmailVerifyPurposeLoginSetup) -> Self { Self::EmailVerifyPurposeLoginSetup(Box::new(v)) }
}
impl From<crate::types::EmailVerifyPurposeLoginChange> for EmailVerifyPurpose {
    fn from(_: crate::types::EmailVerifyPurposeLoginChange) -> Self { Self::EmailVerifyPurposeLoginChange }
}
impl From<crate::types::EmailVerifyPurposePassport> for EmailVerifyPurpose {
    fn from(_: crate::types::EmailVerifyPurposePassport) -> Self { Self::EmailVerifyPurposePassport }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiGroup {
    EmojiGroup(Box<crate::types::EmojiGroup>),
    EmojiGroupGreeting(Box<crate::types::EmojiGroupGreeting>),
    EmojiGroupPremium(Box<crate::types::EmojiGroupPremium>),
}
impl crate::Serializable for EmojiGroup {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiGroup(v) => v.serialize(buf),
            Self::EmojiGroupGreeting(v) => v.serialize(buf),
            Self::EmojiGroupPremium(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiGroup {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7a9abda9 => Ok(Self::EmojiGroup(Box::new(<crate::types::EmojiGroup>::deserialize(buf)?))),
            0x80d26cc7 => Ok(Self::EmojiGroupGreeting(Box::new(<crate::types::EmojiGroupGreeting>::deserialize(buf)?))),
            0x093bcf34 => Ok(Self::EmojiGroupPremium(Box::new(<crate::types::EmojiGroupPremium>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmojiGroup> for EmojiGroup {
    fn from(v: crate::types::EmojiGroup) -> Self { Self::EmojiGroup(Box::new(v)) }
}
impl From<crate::types::EmojiGroupGreeting> for EmojiGroup {
    fn from(v: crate::types::EmojiGroupGreeting) -> Self { Self::EmojiGroupGreeting(Box::new(v)) }
}
impl From<crate::types::EmojiGroupPremium> for EmojiGroup {
    fn from(v: crate::types::EmojiGroupPremium) -> Self { Self::EmojiGroupPremium(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiKeyword {
    EmojiKeyword(Box<crate::types::EmojiKeyword>),
    EmojiKeywordDeleted(Box<crate::types::EmojiKeywordDeleted>),
}
impl crate::Serializable for EmojiKeyword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiKeyword(v) => v.serialize(buf),
            Self::EmojiKeywordDeleted(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiKeyword {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd5b3b9f9 => Ok(Self::EmojiKeyword(Box::new(<crate::types::EmojiKeyword>::deserialize(buf)?))),
            0x236df622 => Ok(Self::EmojiKeywordDeleted(Box::new(<crate::types::EmojiKeywordDeleted>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmojiKeyword> for EmojiKeyword {
    fn from(v: crate::types::EmojiKeyword) -> Self { Self::EmojiKeyword(Box::new(v)) }
}
impl From<crate::types::EmojiKeywordDeleted> for EmojiKeyword {
    fn from(v: crate::types::EmojiKeywordDeleted) -> Self { Self::EmojiKeywordDeleted(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiKeywordsDifference {
    EmojiKeywordsDifference(Box<crate::types::EmojiKeywordsDifference>),
}
impl crate::Serializable for EmojiKeywordsDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiKeywordsDifference(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiKeywordsDifference {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5cc761bd => Ok(Self::EmojiKeywordsDifference(Box::new(<crate::types::EmojiKeywordsDifference>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmojiKeywordsDifference> for EmojiKeywordsDifference {
    fn from(v: crate::types::EmojiKeywordsDifference) -> Self { Self::EmojiKeywordsDifference(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiLanguage {
    EmojiLanguage(Box<crate::types::EmojiLanguage>),
}
impl crate::Serializable for EmojiLanguage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiLanguage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiLanguage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb3fb5361 => Ok(Self::EmojiLanguage(Box::new(<crate::types::EmojiLanguage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmojiLanguage> for EmojiLanguage {
    fn from(v: crate::types::EmojiLanguage) -> Self { Self::EmojiLanguage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiList {
    EmojiListNotModified,
    EmojiList(Box<crate::types::EmojiList>),
}
impl crate::Serializable for EmojiList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiListNotModified => 0x481eadfau32.serialize(buf),
            Self::EmojiList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x481eadfa => Ok(Self::EmojiListNotModified),
            0x7a1e11d1 => Ok(Self::EmojiList(Box::new(<crate::types::EmojiList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmojiListNotModified> for EmojiList {
    fn from(_: crate::types::EmojiListNotModified) -> Self { Self::EmojiListNotModified }
}
impl From<crate::types::EmojiList> for EmojiList {
    fn from(v: crate::types::EmojiList) -> Self { Self::EmojiList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiStatus {
    EmojiStatusEmpty,
    EmojiStatus(Box<crate::types::EmojiStatus>),
    EmojiStatusCollectible(Box<crate::types::EmojiStatusCollectible>),
    InputEmojiStatusCollectible(Box<crate::types::InputEmojiStatusCollectible>),
}
impl crate::Serializable for EmojiStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiStatusEmpty => 0x2de11aaeu32.serialize(buf),
            Self::EmojiStatus(v) => v.serialize(buf),
            Self::EmojiStatusCollectible(v) => v.serialize(buf),
            Self::InputEmojiStatusCollectible(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2de11aae => Ok(Self::EmojiStatusEmpty),
            0xe7ff068a => Ok(Self::EmojiStatus(Box::new(<crate::types::EmojiStatus>::deserialize(buf)?))),
            0x7184603b => Ok(Self::EmojiStatusCollectible(Box::new(<crate::types::EmojiStatusCollectible>::deserialize(buf)?))),
            0x07141dbf => Ok(Self::InputEmojiStatusCollectible(Box::new(<crate::types::InputEmojiStatusCollectible>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmojiStatusEmpty> for EmojiStatus {
    fn from(_: crate::types::EmojiStatusEmpty) -> Self { Self::EmojiStatusEmpty }
}
impl From<crate::types::EmojiStatus> for EmojiStatus {
    fn from(v: crate::types::EmojiStatus) -> Self { Self::EmojiStatus(Box::new(v)) }
}
impl From<crate::types::EmojiStatusCollectible> for EmojiStatus {
    fn from(v: crate::types::EmojiStatusCollectible) -> Self { Self::EmojiStatusCollectible(Box::new(v)) }
}
impl From<crate::types::InputEmojiStatusCollectible> for EmojiStatus {
    fn from(v: crate::types::InputEmojiStatusCollectible) -> Self { Self::InputEmojiStatusCollectible(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiURL {
    EmojiURL(Box<crate::types::EmojiURL>),
}
impl crate::Serializable for EmojiURL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiURL(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiURL {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa575739d => Ok(Self::EmojiURL(Box::new(<crate::types::EmojiURL>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EmojiURL> for EmojiURL {
    fn from(v: crate::types::EmojiURL) -> Self { Self::EmojiURL(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EncryptedChat {
    EncryptedChatEmpty(Box<crate::types::EncryptedChatEmpty>),
    EncryptedChatWaiting(Box<crate::types::EncryptedChatWaiting>),
    EncryptedChatRequested(Box<crate::types::EncryptedChatRequested>),
    EncryptedChat(Box<crate::types::EncryptedChat>),
    EncryptedChatDiscarded(Box<crate::types::EncryptedChatDiscarded>),
}
impl crate::Serializable for EncryptedChat {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EncryptedChatEmpty(v) => v.serialize(buf),
            Self::EncryptedChatWaiting(v) => v.serialize(buf),
            Self::EncryptedChatRequested(v) => v.serialize(buf),
            Self::EncryptedChat(v) => v.serialize(buf),
            Self::EncryptedChatDiscarded(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EncryptedChat {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xab7ec0a0 => Ok(Self::EncryptedChatEmpty(Box::new(<crate::types::EncryptedChatEmpty>::deserialize(buf)?))),
            0x66b25953 => Ok(Self::EncryptedChatWaiting(Box::new(<crate::types::EncryptedChatWaiting>::deserialize(buf)?))),
            0x48f1d94c => Ok(Self::EncryptedChatRequested(Box::new(<crate::types::EncryptedChatRequested>::deserialize(buf)?))),
            0x61f0d4c7 => Ok(Self::EncryptedChat(Box::new(<crate::types::EncryptedChat>::deserialize(buf)?))),
            0x1e1c7c45 => Ok(Self::EncryptedChatDiscarded(Box::new(<crate::types::EncryptedChatDiscarded>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EncryptedChatEmpty> for EncryptedChat {
    fn from(v: crate::types::EncryptedChatEmpty) -> Self { Self::EncryptedChatEmpty(Box::new(v)) }
}
impl From<crate::types::EncryptedChatWaiting> for EncryptedChat {
    fn from(v: crate::types::EncryptedChatWaiting) -> Self { Self::EncryptedChatWaiting(Box::new(v)) }
}
impl From<crate::types::EncryptedChatRequested> for EncryptedChat {
    fn from(v: crate::types::EncryptedChatRequested) -> Self { Self::EncryptedChatRequested(Box::new(v)) }
}
impl From<crate::types::EncryptedChat> for EncryptedChat {
    fn from(v: crate::types::EncryptedChat) -> Self { Self::EncryptedChat(Box::new(v)) }
}
impl From<crate::types::EncryptedChatDiscarded> for EncryptedChat {
    fn from(v: crate::types::EncryptedChatDiscarded) -> Self { Self::EncryptedChatDiscarded(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EncryptedFile {
    EncryptedFileEmpty,
    EncryptedFile(Box<crate::types::EncryptedFile>),
}
impl crate::Serializable for EncryptedFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EncryptedFileEmpty => 0xc21f497eu32.serialize(buf),
            Self::EncryptedFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EncryptedFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc21f497e => Ok(Self::EncryptedFileEmpty),
            0xa8008cd8 => Ok(Self::EncryptedFile(Box::new(<crate::types::EncryptedFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EncryptedFileEmpty> for EncryptedFile {
    fn from(_: crate::types::EncryptedFileEmpty) -> Self { Self::EncryptedFileEmpty }
}
impl From<crate::types::EncryptedFile> for EncryptedFile {
    fn from(v: crate::types::EncryptedFile) -> Self { Self::EncryptedFile(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EncryptedMessage {
    EncryptedMessage(Box<crate::types::EncryptedMessage>),
    EncryptedMessageService(Box<crate::types::EncryptedMessageService>),
}
impl crate::Serializable for EncryptedMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EncryptedMessage(v) => v.serialize(buf),
            Self::EncryptedMessageService(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EncryptedMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xed18c118 => Ok(Self::EncryptedMessage(Box::new(<crate::types::EncryptedMessage>::deserialize(buf)?))),
            0x23734b06 => Ok(Self::EncryptedMessageService(Box::new(<crate::types::EncryptedMessageService>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EncryptedMessage> for EncryptedMessage {
    fn from(v: crate::types::EncryptedMessage) -> Self { Self::EncryptedMessage(Box::new(v)) }
}
impl From<crate::types::EncryptedMessageService> for EncryptedMessage {
    fn from(v: crate::types::EncryptedMessageService) -> Self { Self::EncryptedMessageService(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EphemeralMessage {
    EphemeralMessage(Box<crate::types::EphemeralMessage>),
}
impl crate::Serializable for EphemeralMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EphemeralMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EphemeralMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdd27bee9 => Ok(Self::EphemeralMessage(Box::new(<crate::types::EphemeralMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::EphemeralMessage> for EphemeralMessage {
    fn from(v: crate::types::EphemeralMessage) -> Self { Self::EphemeralMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    Error(Box<crate::types::Error>),
}
impl crate::Serializable for Error {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Error(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Error {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc4b9f9bb => Ok(Self::Error(Box::new(<crate::types::Error>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Error> for Error {
    fn from(v: crate::types::Error) -> Self { Self::Error(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedChatInvite {
    ChatInviteExported(Box<crate::types::ChatInviteExported>),
    ChatInvitePublicJoinRequests,
}
impl crate::Serializable for ExportedChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatInviteExported(v) => v.serialize(buf),
            Self::ChatInvitePublicJoinRequests => 0xed107ab7u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedChatInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa22cbd96 => Ok(Self::ChatInviteExported(Box::new(<crate::types::ChatInviteExported>::deserialize(buf)?))),
            0xed107ab7 => Ok(Self::ChatInvitePublicJoinRequests),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ChatInviteExported> for ExportedChatInvite {
    fn from(v: crate::types::ChatInviteExported) -> Self { Self::ChatInviteExported(Box::new(v)) }
}
impl From<crate::types::ChatInvitePublicJoinRequests> for ExportedChatInvite {
    fn from(_: crate::types::ChatInvitePublicJoinRequests) -> Self { Self::ChatInvitePublicJoinRequests }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedChatlistInvite {
    ExportedChatlistInvite(Box<crate::types::ExportedChatlistInvite>),
}
impl crate::Serializable for ExportedChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedChatlistInvite(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedChatlistInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0c5181ac => Ok(Self::ExportedChatlistInvite(Box::new(<crate::types::ExportedChatlistInvite>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ExportedChatlistInvite> for ExportedChatlistInvite {
    fn from(v: crate::types::ExportedChatlistInvite) -> Self { Self::ExportedChatlistInvite(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedContactToken {
    ExportedContactToken(Box<crate::types::ExportedContactToken>),
}
impl crate::Serializable for ExportedContactToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedContactToken(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedContactToken {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x41bf109b => Ok(Self::ExportedContactToken(Box::new(<crate::types::ExportedContactToken>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ExportedContactToken> for ExportedContactToken {
    fn from(v: crate::types::ExportedContactToken) -> Self { Self::ExportedContactToken(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedMessageLink {
    ExportedMessageLink(Box<crate::types::ExportedMessageLink>),
}
impl crate::Serializable for ExportedMessageLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedMessageLink(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedMessageLink {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5dab1af4 => Ok(Self::ExportedMessageLink(Box::new(<crate::types::ExportedMessageLink>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ExportedMessageLink> for ExportedMessageLink {
    fn from(v: crate::types::ExportedMessageLink) -> Self { Self::ExportedMessageLink(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedNoPaidMessagesToken {
    ExportedNoPaidMessagesToken(Box<crate::types::ExportedNoPaidMessagesToken>),
}
impl crate::Serializable for ExportedNoPaidMessagesToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedNoPaidMessagesToken(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedNoPaidMessagesToken {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x695dd042 => Ok(Self::ExportedNoPaidMessagesToken(Box::new(<crate::types::ExportedNoPaidMessagesToken>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ExportedNoPaidMessagesToken> for ExportedNoPaidMessagesToken {
    fn from(v: crate::types::ExportedNoPaidMessagesToken) -> Self { Self::ExportedNoPaidMessagesToken(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedStoryLink {
    ExportedStoryLink(Box<crate::types::ExportedStoryLink>),
}
impl crate::Serializable for ExportedStoryLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedStoryLink(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedStoryLink {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3fc9053b => Ok(Self::ExportedStoryLink(Box::new(<crate::types::ExportedStoryLink>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ExportedStoryLink> for ExportedStoryLink {
    fn from(v: crate::types::ExportedStoryLink) -> Self { Self::ExportedStoryLink(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FactCheck {
    FactCheck(Box<crate::types::FactCheck>),
}
impl crate::Serializable for FactCheck {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FactCheck(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FactCheck {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb89bfccf => Ok(Self::FactCheck(Box::new(<crate::types::FactCheck>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FactCheck> for FactCheck {
    fn from(v: crate::types::FactCheck) -> Self { Self::FactCheck(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeedItem {
    FeedItemMessage(Box<crate::types::FeedItemMessage>),
    FeedItemMessageGroup(Box<crate::types::FeedItemMessageGroup>),
    FeedItemInterestCategories,
}
impl crate::Serializable for FeedItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FeedItemMessage(v) => v.serialize(buf),
            Self::FeedItemMessageGroup(v) => v.serialize(buf),
            Self::FeedItemInterestCategories => 0x6be7187bu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for FeedItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7e73b3a5 => Ok(Self::FeedItemMessage(Box::new(<crate::types::FeedItemMessage>::deserialize(buf)?))),
            0x652f4c71 => Ok(Self::FeedItemMessageGroup(Box::new(<crate::types::FeedItemMessageGroup>::deserialize(buf)?))),
            0x6be7187b => Ok(Self::FeedItemInterestCategories),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FeedItemMessage> for FeedItem {
    fn from(v: crate::types::FeedItemMessage) -> Self { Self::FeedItemMessage(Box::new(v)) }
}
impl From<crate::types::FeedItemMessageGroup> for FeedItem {
    fn from(v: crate::types::FeedItemMessageGroup) -> Self { Self::FeedItemMessageGroup(Box::new(v)) }
}
impl From<crate::types::FeedItemInterestCategories> for FeedItem {
    fn from(_: crate::types::FeedItemInterestCategories) -> Self { Self::FeedItemInterestCategories }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeedPosition {
    FeedPosition(Box<crate::types::FeedPosition>),
}
impl crate::Serializable for FeedPosition {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FeedPosition(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FeedPosition {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5059dc73 => Ok(Self::FeedPosition(Box::new(<crate::types::FeedPosition>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FeedPosition> for FeedPosition {
    fn from(v: crate::types::FeedPosition) -> Self { Self::FeedPosition(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeedSettings {
    FeedSettings(Box<crate::types::FeedSettings>),
}
impl crate::Serializable for FeedSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FeedSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FeedSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x721251fe => Ok(Self::FeedSettings(Box::new(<crate::types::FeedSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FeedSettings> for FeedSettings {
    fn from(v: crate::types::FeedSettings) -> Self { Self::FeedSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeedSourcesSettings {
    FeedSourcesSettings(Box<crate::types::FeedSourcesSettings>),
}
impl crate::Serializable for FeedSourcesSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FeedSourcesSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FeedSourcesSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x13e71cbc => Ok(Self::FeedSourcesSettings(Box::new(<crate::types::FeedSourcesSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FeedSourcesSettings> for FeedSourcesSettings {
    fn from(v: crate::types::FeedSourcesSettings) -> Self { Self::FeedSourcesSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FileHash {
    FileHash(Box<crate::types::FileHash>),
}
impl crate::Serializable for FileHash {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FileHash(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FileHash {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf39b035c => Ok(Self::FileHash(Box::new(<crate::types::FileHash>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FileHash> for FileHash {
    fn from(v: crate::types::FileHash) -> Self { Self::FileHash(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Folder {
    Folder(Box<crate::types::Folder>),
}
impl crate::Serializable for Folder {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Folder(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Folder {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xff544e65 => Ok(Self::Folder(Box::new(<crate::types::Folder>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Folder> for Folder {
    fn from(v: crate::types::Folder) -> Self { Self::Folder(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FolderPeer {
    FolderPeer(Box<crate::types::FolderPeer>),
}
impl crate::Serializable for FolderPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FolderPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FolderPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe9baa668 => Ok(Self::FolderPeer(Box::new(<crate::types::FolderPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FolderPeer> for FolderPeer {
    fn from(v: crate::types::FolderPeer) -> Self { Self::FolderPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ForumTopic {
    ForumTopicDeleted(Box<crate::types::ForumTopicDeleted>),
    ForumTopic(Box<crate::types::ForumTopic>),
}
impl crate::Serializable for ForumTopic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ForumTopicDeleted(v) => v.serialize(buf),
            Self::ForumTopic(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ForumTopic {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x023f109b => Ok(Self::ForumTopicDeleted(Box::new(<crate::types::ForumTopicDeleted>::deserialize(buf)?))),
            0xfcdad815 => Ok(Self::ForumTopic(Box::new(<crate::types::ForumTopic>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ForumTopicDeleted> for ForumTopic {
    fn from(v: crate::types::ForumTopicDeleted) -> Self { Self::ForumTopicDeleted(Box::new(v)) }
}
impl From<crate::types::ForumTopic> for ForumTopic {
    fn from(v: crate::types::ForumTopic) -> Self { Self::ForumTopic(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FoundStory {
    FoundStory(Box<crate::types::FoundStory>),
}
impl crate::Serializable for FoundStory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FoundStory(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FoundStory {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe87acbc0 => Ok(Self::FoundStory(Box::new(<crate::types::FoundStory>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::FoundStory> for FoundStory {
    fn from(v: crate::types::FoundStory) -> Self { Self::FoundStory(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Game {
    Game(Box<crate::types::Game>),
}
impl crate::Serializable for Game {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Game(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Game {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbdf9653b => Ok(Self::Game(Box::new(<crate::types::Game>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Game> for Game {
    fn from(v: crate::types::Game) -> Self { Self::Game(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GeoPoint {
    GeoPointEmpty,
    GeoPoint(Box<crate::types::GeoPoint>),
}
impl crate::Serializable for GeoPoint {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GeoPointEmpty => 0x1117dd5fu32.serialize(buf),
            Self::GeoPoint(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GeoPoint {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1117dd5f => Ok(Self::GeoPointEmpty),
            0xb2a2f663 => Ok(Self::GeoPoint(Box::new(<crate::types::GeoPoint>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GeoPointEmpty> for GeoPoint {
    fn from(_: crate::types::GeoPointEmpty) -> Self { Self::GeoPointEmpty }
}
impl From<crate::types::GeoPoint> for GeoPoint {
    fn from(v: crate::types::GeoPoint) -> Self { Self::GeoPoint(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GeoPointAddress {
    GeoPointAddress(Box<crate::types::GeoPointAddress>),
}
impl crate::Serializable for GeoPointAddress {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GeoPointAddress(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GeoPointAddress {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xde4c5d93 => Ok(Self::GeoPointAddress(Box::new(<crate::types::GeoPointAddress>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GeoPointAddress> for GeoPointAddress {
    fn from(v: crate::types::GeoPointAddress) -> Self { Self::GeoPointAddress(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GlobalPrivacySettings {
    GlobalPrivacySettings(Box<crate::types::GlobalPrivacySettings>),
}
impl crate::Serializable for GlobalPrivacySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GlobalPrivacySettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GlobalPrivacySettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfe41b34f => Ok(Self::GlobalPrivacySettings(Box::new(<crate::types::GlobalPrivacySettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GlobalPrivacySettings> for GlobalPrivacySettings {
    fn from(v: crate::types::GlobalPrivacySettings) -> Self { Self::GlobalPrivacySettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCall {
    GroupCallDiscarded(Box<crate::types::GroupCallDiscarded>),
    GroupCall(Box<crate::types::GroupCall>),
}
impl crate::Serializable for GroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallDiscarded(v) => v.serialize(buf),
            Self::GroupCall(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7780bcb4 => Ok(Self::GroupCallDiscarded(Box::new(<crate::types::GroupCallDiscarded>::deserialize(buf)?))),
            0xefb2b617 => Ok(Self::GroupCall(Box::new(<crate::types::GroupCall>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GroupCallDiscarded> for GroupCall {
    fn from(v: crate::types::GroupCallDiscarded) -> Self { Self::GroupCallDiscarded(Box::new(v)) }
}
impl From<crate::types::GroupCall> for GroupCall {
    fn from(v: crate::types::GroupCall) -> Self { Self::GroupCall(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallDonor {
    GroupCallDonor(Box<crate::types::GroupCallDonor>),
}
impl crate::Serializable for GroupCallDonor {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallDonor(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallDonor {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xee430c85 => Ok(Self::GroupCallDonor(Box::new(<crate::types::GroupCallDonor>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GroupCallDonor> for GroupCallDonor {
    fn from(v: crate::types::GroupCallDonor) -> Self { Self::GroupCallDonor(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallMessage {
    GroupCallMessage(Box<crate::types::GroupCallMessage>),
}
impl crate::Serializable for GroupCallMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1a8afc7e => Ok(Self::GroupCallMessage(Box::new(<crate::types::GroupCallMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GroupCallMessage> for GroupCallMessage {
    fn from(v: crate::types::GroupCallMessage) -> Self { Self::GroupCallMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallParticipant {
    GroupCallParticipant(Box<crate::types::GroupCallParticipant>),
}
impl crate::Serializable for GroupCallParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallParticipant(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallParticipant {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2a3dc7ac => Ok(Self::GroupCallParticipant(Box::new(<crate::types::GroupCallParticipant>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GroupCallParticipant> for GroupCallParticipant {
    fn from(v: crate::types::GroupCallParticipant) -> Self { Self::GroupCallParticipant(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallParticipantVideo {
    GroupCallParticipantVideo(Box<crate::types::GroupCallParticipantVideo>),
}
impl crate::Serializable for GroupCallParticipantVideo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallParticipantVideo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallParticipantVideo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x67753ac8 => Ok(Self::GroupCallParticipantVideo(Box::new(<crate::types::GroupCallParticipantVideo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GroupCallParticipantVideo> for GroupCallParticipantVideo {
    fn from(v: crate::types::GroupCallParticipantVideo) -> Self { Self::GroupCallParticipantVideo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallParticipantVideoSourceGroup {
    GroupCallParticipantVideoSourceGroup(Box<crate::types::GroupCallParticipantVideoSourceGroup>),
}
impl crate::Serializable for GroupCallParticipantVideoSourceGroup {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallParticipantVideoSourceGroup(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallParticipantVideoSourceGroup {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdcb118b7 => Ok(Self::GroupCallParticipantVideoSourceGroup(Box::new(<crate::types::GroupCallParticipantVideoSourceGroup>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GroupCallParticipantVideoSourceGroup> for GroupCallParticipantVideoSourceGroup {
    fn from(v: crate::types::GroupCallParticipantVideoSourceGroup) -> Self { Self::GroupCallParticipantVideoSourceGroup(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallStreamChannel {
    GroupCallStreamChannel(Box<crate::types::GroupCallStreamChannel>),
}
impl crate::Serializable for GroupCallStreamChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallStreamChannel(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallStreamChannel {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x80eb48af => Ok(Self::GroupCallStreamChannel(Box::new(<crate::types::GroupCallStreamChannel>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::GroupCallStreamChannel> for GroupCallStreamChannel {
    fn from(v: crate::types::GroupCallStreamChannel) -> Self { Self::GroupCallStreamChannel(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HighScore {
    HighScore(Box<crate::types::HighScore>),
}
impl crate::Serializable for HighScore {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::HighScore(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for HighScore {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x73a379eb => Ok(Self::HighScore(Box::new(<crate::types::HighScore>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::HighScore> for HighScore {
    fn from(v: crate::types::HighScore) -> Self { Self::HighScore(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImportedContact {
    ImportedContact(Box<crate::types::ImportedContact>),
}
impl crate::Serializable for ImportedContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ImportedContact(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ImportedContact {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc13e3c50 => Ok(Self::ImportedContact(Box::new(<crate::types::ImportedContact>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ImportedContact> for ImportedContact {
    fn from(v: crate::types::ImportedContact) -> Self { Self::ImportedContact(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InlineBotSwitchPM {
    InlineBotSwitchPM(Box<crate::types::InlineBotSwitchPM>),
}
impl crate::Serializable for InlineBotSwitchPM {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InlineBotSwitchPM(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InlineBotSwitchPM {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3c20629f => Ok(Self::InlineBotSwitchPM(Box::new(<crate::types::InlineBotSwitchPM>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InlineBotSwitchPM> for InlineBotSwitchPM {
    fn from(v: crate::types::InlineBotSwitchPM) -> Self { Self::InlineBotSwitchPM(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InlineBotWebView {
    InlineBotWebView(Box<crate::types::InlineBotWebView>),
}
impl crate::Serializable for InlineBotWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InlineBotWebView(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InlineBotWebView {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb57295d5 => Ok(Self::InlineBotWebView(Box::new(<crate::types::InlineBotWebView>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InlineBotWebView> for InlineBotWebView {
    fn from(v: crate::types::InlineBotWebView) -> Self { Self::InlineBotWebView(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InlineButtonType {
    InlineButtonTypeUrl(Box<crate::types::InlineButtonTypeUrl>),
    InlineButtonTypeUrlAuth(Box<crate::types::InlineButtonTypeUrlAuth>),
    InputInlineButtonTypeUrlAuth(Box<crate::types::InputInlineButtonTypeUrlAuth>),
    InlineButtonTypeWebView(Box<crate::types::InlineButtonTypeWebView>),
    InlineButtonTypeCallback(Box<crate::types::InlineButtonTypeCallback>),
    InlineButtonTypeGame,
    InlineButtonTypeBuy,
    InlineButtonTypeSwitchInline(Box<crate::types::InlineButtonTypeSwitchInline>),
    InlineButtonTypeUserProfile(Box<crate::types::InlineButtonTypeUserProfile>),
    InputInlineButtonTypeUserProfile(Box<crate::types::InputInlineButtonTypeUserProfile>),
    InlineButtonTypeCopy(Box<crate::types::InlineButtonTypeCopy>),
    InlineButtonTypeDisabled,
}
impl crate::Serializable for InlineButtonType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InlineButtonTypeUrl(v) => v.serialize(buf),
            Self::InlineButtonTypeUrlAuth(v) => v.serialize(buf),
            Self::InputInlineButtonTypeUrlAuth(v) => v.serialize(buf),
            Self::InlineButtonTypeWebView(v) => v.serialize(buf),
            Self::InlineButtonTypeCallback(v) => v.serialize(buf),
            Self::InlineButtonTypeGame => 0x5cd3709du32.serialize(buf),
            Self::InlineButtonTypeBuy => 0x48bad7a5u32.serialize(buf),
            Self::InlineButtonTypeSwitchInline(v) => v.serialize(buf),
            Self::InlineButtonTypeUserProfile(v) => v.serialize(buf),
            Self::InputInlineButtonTypeUserProfile(v) => v.serialize(buf),
            Self::InlineButtonTypeCopy(v) => v.serialize(buf),
            Self::InlineButtonTypeDisabled => 0xa438619du32.serialize(buf),
        }
    }
}
impl crate::Deserializable for InlineButtonType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xeca4f8d4 => Ok(Self::InlineButtonTypeUrl(Box::new(<crate::types::InlineButtonTypeUrl>::deserialize(buf)?))),
            0xbfd02da2 => Ok(Self::InlineButtonTypeUrlAuth(Box::new(<crate::types::InlineButtonTypeUrlAuth>::deserialize(buf)?))),
            0x9961bcb4 => Ok(Self::InputInlineButtonTypeUrlAuth(Box::new(<crate::types::InputInlineButtonTypeUrlAuth>::deserialize(buf)?))),
            0x3bcab5b4 => Ok(Self::InlineButtonTypeWebView(Box::new(<crate::types::InlineButtonTypeWebView>::deserialize(buf)?))),
            0x2955bc38 => Ok(Self::InlineButtonTypeCallback(Box::new(<crate::types::InlineButtonTypeCallback>::deserialize(buf)?))),
            0x5cd3709d => Ok(Self::InlineButtonTypeGame),
            0x48bad7a5 => Ok(Self::InlineButtonTypeBuy),
            0x93773ff5 => Ok(Self::InlineButtonTypeSwitchInline(Box::new(<crate::types::InlineButtonTypeSwitchInline>::deserialize(buf)?))),
            0x3fa33fcf => Ok(Self::InlineButtonTypeUserProfile(Box::new(<crate::types::InlineButtonTypeUserProfile>::deserialize(buf)?))),
            0x53f3ce5a => Ok(Self::InputInlineButtonTypeUserProfile(Box::new(<crate::types::InputInlineButtonTypeUserProfile>::deserialize(buf)?))),
            0xb41d3272 => Ok(Self::InlineButtonTypeCopy(Box::new(<crate::types::InlineButtonTypeCopy>::deserialize(buf)?))),
            0xa438619d => Ok(Self::InlineButtonTypeDisabled),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InlineButtonTypeUrl> for InlineButtonType {
    fn from(v: crate::types::InlineButtonTypeUrl) -> Self { Self::InlineButtonTypeUrl(Box::new(v)) }
}
impl From<crate::types::InlineButtonTypeUrlAuth> for InlineButtonType {
    fn from(v: crate::types::InlineButtonTypeUrlAuth) -> Self { Self::InlineButtonTypeUrlAuth(Box::new(v)) }
}
impl From<crate::types::InputInlineButtonTypeUrlAuth> for InlineButtonType {
    fn from(v: crate::types::InputInlineButtonTypeUrlAuth) -> Self { Self::InputInlineButtonTypeUrlAuth(Box::new(v)) }
}
impl From<crate::types::InlineButtonTypeWebView> for InlineButtonType {
    fn from(v: crate::types::InlineButtonTypeWebView) -> Self { Self::InlineButtonTypeWebView(Box::new(v)) }
}
impl From<crate::types::InlineButtonTypeCallback> for InlineButtonType {
    fn from(v: crate::types::InlineButtonTypeCallback) -> Self { Self::InlineButtonTypeCallback(Box::new(v)) }
}
impl From<crate::types::InlineButtonTypeGame> for InlineButtonType {
    fn from(_: crate::types::InlineButtonTypeGame) -> Self { Self::InlineButtonTypeGame }
}
impl From<crate::types::InlineButtonTypeBuy> for InlineButtonType {
    fn from(_: crate::types::InlineButtonTypeBuy) -> Self { Self::InlineButtonTypeBuy }
}
impl From<crate::types::InlineButtonTypeSwitchInline> for InlineButtonType {
    fn from(v: crate::types::InlineButtonTypeSwitchInline) -> Self { Self::InlineButtonTypeSwitchInline(Box::new(v)) }
}
impl From<crate::types::InlineButtonTypeUserProfile> for InlineButtonType {
    fn from(v: crate::types::InlineButtonTypeUserProfile) -> Self { Self::InlineButtonTypeUserProfile(Box::new(v)) }
}
impl From<crate::types::InputInlineButtonTypeUserProfile> for InlineButtonType {
    fn from(v: crate::types::InputInlineButtonTypeUserProfile) -> Self { Self::InputInlineButtonTypeUserProfile(Box::new(v)) }
}
impl From<crate::types::InlineButtonTypeCopy> for InlineButtonType {
    fn from(v: crate::types::InlineButtonTypeCopy) -> Self { Self::InlineButtonTypeCopy(Box::new(v)) }
}
impl From<crate::types::InlineButtonTypeDisabled> for InlineButtonType {
    fn from(_: crate::types::InlineButtonTypeDisabled) -> Self { Self::InlineButtonTypeDisabled }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InlineQueryPeerType {
    InlineQueryPeerTypeSameBotPM,
    InlineQueryPeerTypePM,
    InlineQueryPeerTypeChat,
    InlineQueryPeerTypeMegagroup,
    InlineQueryPeerTypeBroadcast,
    InlineQueryPeerTypeBotPM,
}
impl crate::Serializable for InlineQueryPeerType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InlineQueryPeerTypeSameBotPM => 0x3081ed9du32.serialize(buf),
            Self::InlineQueryPeerTypePM => 0x833c0facu32.serialize(buf),
            Self::InlineQueryPeerTypeChat => 0xd766c50au32.serialize(buf),
            Self::InlineQueryPeerTypeMegagroup => 0x5ec4be43u32.serialize(buf),
            Self::InlineQueryPeerTypeBroadcast => 0x6334ee9au32.serialize(buf),
            Self::InlineQueryPeerTypeBotPM => 0x0e3b2d0cu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for InlineQueryPeerType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3081ed9d => Ok(Self::InlineQueryPeerTypeSameBotPM),
            0x833c0fac => Ok(Self::InlineQueryPeerTypePM),
            0xd766c50a => Ok(Self::InlineQueryPeerTypeChat),
            0x5ec4be43 => Ok(Self::InlineQueryPeerTypeMegagroup),
            0x6334ee9a => Ok(Self::InlineQueryPeerTypeBroadcast),
            0x0e3b2d0c => Ok(Self::InlineQueryPeerTypeBotPM),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InlineQueryPeerTypeSameBotPM> for InlineQueryPeerType {
    fn from(_: crate::types::InlineQueryPeerTypeSameBotPM) -> Self { Self::InlineQueryPeerTypeSameBotPM }
}
impl From<crate::types::InlineQueryPeerTypePM> for InlineQueryPeerType {
    fn from(_: crate::types::InlineQueryPeerTypePM) -> Self { Self::InlineQueryPeerTypePM }
}
impl From<crate::types::InlineQueryPeerTypeChat> for InlineQueryPeerType {
    fn from(_: crate::types::InlineQueryPeerTypeChat) -> Self { Self::InlineQueryPeerTypeChat }
}
impl From<crate::types::InlineQueryPeerTypeMegagroup> for InlineQueryPeerType {
    fn from(_: crate::types::InlineQueryPeerTypeMegagroup) -> Self { Self::InlineQueryPeerTypeMegagroup }
}
impl From<crate::types::InlineQueryPeerTypeBroadcast> for InlineQueryPeerType {
    fn from(_: crate::types::InlineQueryPeerTypeBroadcast) -> Self { Self::InlineQueryPeerTypeBroadcast }
}
impl From<crate::types::InlineQueryPeerTypeBotPM> for InlineQueryPeerType {
    fn from(_: crate::types::InlineQueryPeerTypeBotPM) -> Self { Self::InlineQueryPeerTypeBotPM }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputAiComposeStyle {
    InputAiComposeStyle(Box<crate::types::InputAiComposeStyle>),
}
impl crate::Serializable for InputAiComposeStyle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputAiComposeStyle(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputAiComposeStyle {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa82101f0 => Ok(Self::InputAiComposeStyle(Box::new(<crate::types::InputAiComposeStyle>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputAiComposeStyle> for InputAiComposeStyle {
    fn from(v: crate::types::InputAiComposeStyle) -> Self { Self::InputAiComposeStyle(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputAiComposeTone {
    InputAiComposeToneDefault(Box<crate::types::InputAiComposeToneDefault>),
    InputAiComposeToneID(Box<crate::types::InputAiComposeToneID>),
    InputAiComposeToneSlug(Box<crate::types::InputAiComposeToneSlug>),
    InputAiComposeToneSingleUse(Box<crate::types::InputAiComposeToneSingleUse>),
}
impl crate::Serializable for InputAiComposeTone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputAiComposeToneDefault(v) => v.serialize(buf),
            Self::InputAiComposeToneID(v) => v.serialize(buf),
            Self::InputAiComposeToneSlug(v) => v.serialize(buf),
            Self::InputAiComposeToneSingleUse(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputAiComposeTone {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1fe9a9bf => Ok(Self::InputAiComposeToneDefault(Box::new(<crate::types::InputAiComposeToneDefault>::deserialize(buf)?))),
            0x0773c080 => Ok(Self::InputAiComposeToneID(Box::new(<crate::types::InputAiComposeToneID>::deserialize(buf)?))),
            0x1fa01357 => Ok(Self::InputAiComposeToneSlug(Box::new(<crate::types::InputAiComposeToneSlug>::deserialize(buf)?))),
            0x0e0c35af => Ok(Self::InputAiComposeToneSingleUse(Box::new(<crate::types::InputAiComposeToneSingleUse>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputAiComposeToneDefault> for InputAiComposeTone {
    fn from(v: crate::types::InputAiComposeToneDefault) -> Self { Self::InputAiComposeToneDefault(Box::new(v)) }
}
impl From<crate::types::InputAiComposeToneID> for InputAiComposeTone {
    fn from(v: crate::types::InputAiComposeToneID) -> Self { Self::InputAiComposeToneID(Box::new(v)) }
}
impl From<crate::types::InputAiComposeToneSlug> for InputAiComposeTone {
    fn from(v: crate::types::InputAiComposeToneSlug) -> Self { Self::InputAiComposeToneSlug(Box::new(v)) }
}
impl From<crate::types::InputAiComposeToneSingleUse> for InputAiComposeTone {
    fn from(v: crate::types::InputAiComposeToneSingleUse) -> Self { Self::InputAiComposeToneSingleUse(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputAppEvent {
    InputAppEvent(Box<crate::types::InputAppEvent>),
}
impl crate::Serializable for InputAppEvent {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputAppEvent(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputAppEvent {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1d1b1245 => Ok(Self::InputAppEvent(Box::new(<crate::types::InputAppEvent>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputAppEvent> for InputAppEvent {
    fn from(v: crate::types::InputAppEvent) -> Self { Self::InputAppEvent(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBotApp {
    InputBotAppID(Box<crate::types::InputBotAppID>),
    InputBotAppShortName(Box<crate::types::InputBotAppShortName>),
}
impl crate::Serializable for InputBotApp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBotAppID(v) => v.serialize(buf),
            Self::InputBotAppShortName(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBotApp {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa920bd7a => Ok(Self::InputBotAppID(Box::new(<crate::types::InputBotAppID>::deserialize(buf)?))),
            0x908c0407 => Ok(Self::InputBotAppShortName(Box::new(<crate::types::InputBotAppShortName>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBotAppID> for InputBotApp {
    fn from(v: crate::types::InputBotAppID) -> Self { Self::InputBotAppID(Box::new(v)) }
}
impl From<crate::types::InputBotAppShortName> for InputBotApp {
    fn from(v: crate::types::InputBotAppShortName) -> Self { Self::InputBotAppShortName(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBotInlineMessage {
    InputBotInlineMessageMediaAuto(Box<crate::types::InputBotInlineMessageMediaAuto>),
    InputBotInlineMessageText(Box<crate::types::InputBotInlineMessageText>),
    InputBotInlineMessageMediaGeo(Box<crate::types::InputBotInlineMessageMediaGeo>),
    InputBotInlineMessageMediaVenue(Box<crate::types::InputBotInlineMessageMediaVenue>),
    InputBotInlineMessageMediaContact(Box<crate::types::InputBotInlineMessageMediaContact>),
    InputBotInlineMessageGame(Box<crate::types::InputBotInlineMessageGame>),
    InputBotInlineMessageMediaInvoice(Box<crate::types::InputBotInlineMessageMediaInvoice>),
    InputBotInlineMessageMediaWebPage(Box<crate::types::InputBotInlineMessageMediaWebPage>),
    InputBotInlineMessageRichMessage(Box<crate::types::InputBotInlineMessageRichMessage>),
    InputBotInlineMessageWidget(Box<crate::types::InputBotInlineMessageWidget>),
    InputBotInlineMessageWidgetId(Box<crate::types::InputBotInlineMessageWidgetId>),
}
impl crate::Serializable for InputBotInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBotInlineMessageMediaAuto(v) => v.serialize(buf),
            Self::InputBotInlineMessageText(v) => v.serialize(buf),
            Self::InputBotInlineMessageMediaGeo(v) => v.serialize(buf),
            Self::InputBotInlineMessageMediaVenue(v) => v.serialize(buf),
            Self::InputBotInlineMessageMediaContact(v) => v.serialize(buf),
            Self::InputBotInlineMessageGame(v) => v.serialize(buf),
            Self::InputBotInlineMessageMediaInvoice(v) => v.serialize(buf),
            Self::InputBotInlineMessageMediaWebPage(v) => v.serialize(buf),
            Self::InputBotInlineMessageRichMessage(v) => v.serialize(buf),
            Self::InputBotInlineMessageWidget(v) => v.serialize(buf),
            Self::InputBotInlineMessageWidgetId(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBotInlineMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3380c786 => Ok(Self::InputBotInlineMessageMediaAuto(Box::new(<crate::types::InputBotInlineMessageMediaAuto>::deserialize(buf)?))),
            0x3dcd7a87 => Ok(Self::InputBotInlineMessageText(Box::new(<crate::types::InputBotInlineMessageText>::deserialize(buf)?))),
            0x96929a85 => Ok(Self::InputBotInlineMessageMediaGeo(Box::new(<crate::types::InputBotInlineMessageMediaGeo>::deserialize(buf)?))),
            0x417bbf11 => Ok(Self::InputBotInlineMessageMediaVenue(Box::new(<crate::types::InputBotInlineMessageMediaVenue>::deserialize(buf)?))),
            0xa6edbffd => Ok(Self::InputBotInlineMessageMediaContact(Box::new(<crate::types::InputBotInlineMessageMediaContact>::deserialize(buf)?))),
            0x4b425864 => Ok(Self::InputBotInlineMessageGame(Box::new(<crate::types::InputBotInlineMessageGame>::deserialize(buf)?))),
            0xd7e78225 => Ok(Self::InputBotInlineMessageMediaInvoice(Box::new(<crate::types::InputBotInlineMessageMediaInvoice>::deserialize(buf)?))),
            0xbddcc510 => Ok(Self::InputBotInlineMessageMediaWebPage(Box::new(<crate::types::InputBotInlineMessageMediaWebPage>::deserialize(buf)?))),
            0xb43df56c => Ok(Self::InputBotInlineMessageRichMessage(Box::new(<crate::types::InputBotInlineMessageRichMessage>::deserialize(buf)?))),
            0xf597a3f0 => Ok(Self::InputBotInlineMessageWidget(Box::new(<crate::types::InputBotInlineMessageWidget>::deserialize(buf)?))),
            0xfe8b792b => Ok(Self::InputBotInlineMessageWidgetId(Box::new(<crate::types::InputBotInlineMessageWidgetId>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBotInlineMessageMediaAuto> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageMediaAuto) -> Self { Self::InputBotInlineMessageMediaAuto(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageText> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageText) -> Self { Self::InputBotInlineMessageText(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageMediaGeo> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageMediaGeo) -> Self { Self::InputBotInlineMessageMediaGeo(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageMediaVenue> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageMediaVenue) -> Self { Self::InputBotInlineMessageMediaVenue(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageMediaContact> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageMediaContact) -> Self { Self::InputBotInlineMessageMediaContact(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageGame> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageGame) -> Self { Self::InputBotInlineMessageGame(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageMediaInvoice> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageMediaInvoice) -> Self { Self::InputBotInlineMessageMediaInvoice(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageMediaWebPage> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageMediaWebPage) -> Self { Self::InputBotInlineMessageMediaWebPage(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageRichMessage> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageRichMessage) -> Self { Self::InputBotInlineMessageRichMessage(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageWidget> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageWidget) -> Self { Self::InputBotInlineMessageWidget(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageWidgetId> for InputBotInlineMessage {
    fn from(v: crate::types::InputBotInlineMessageWidgetId) -> Self { Self::InputBotInlineMessageWidgetId(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBotInlineMessageID {
    InputBotInlineMessageID(Box<crate::types::InputBotInlineMessageID>),
    InputBotInlineMessageID64(Box<crate::types::InputBotInlineMessageID64>),
}
impl crate::Serializable for InputBotInlineMessageID {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBotInlineMessageID(v) => v.serialize(buf),
            Self::InputBotInlineMessageID64(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBotInlineMessageID {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x890c3d89 => Ok(Self::InputBotInlineMessageID(Box::new(<crate::types::InputBotInlineMessageID>::deserialize(buf)?))),
            0xb6d915d7 => Ok(Self::InputBotInlineMessageID64(Box::new(<crate::types::InputBotInlineMessageID64>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBotInlineMessageID> for InputBotInlineMessageID {
    fn from(v: crate::types::InputBotInlineMessageID) -> Self { Self::InputBotInlineMessageID(Box::new(v)) }
}
impl From<crate::types::InputBotInlineMessageID64> for InputBotInlineMessageID {
    fn from(v: crate::types::InputBotInlineMessageID64) -> Self { Self::InputBotInlineMessageID64(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBotInlineResult {
    InputBotInlineResult(Box<crate::types::InputBotInlineResult>),
    InputBotInlineResultPhoto(Box<crate::types::InputBotInlineResultPhoto>),
    InputBotInlineResultDocument(Box<crate::types::InputBotInlineResultDocument>),
    InputBotInlineResultGame(Box<crate::types::InputBotInlineResultGame>),
}
impl crate::Serializable for InputBotInlineResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBotInlineResult(v) => v.serialize(buf),
            Self::InputBotInlineResultPhoto(v) => v.serialize(buf),
            Self::InputBotInlineResultDocument(v) => v.serialize(buf),
            Self::InputBotInlineResultGame(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBotInlineResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x88bf9319 => Ok(Self::InputBotInlineResult(Box::new(<crate::types::InputBotInlineResult>::deserialize(buf)?))),
            0xa8d864a7 => Ok(Self::InputBotInlineResultPhoto(Box::new(<crate::types::InputBotInlineResultPhoto>::deserialize(buf)?))),
            0xfff8fdc4 => Ok(Self::InputBotInlineResultDocument(Box::new(<crate::types::InputBotInlineResultDocument>::deserialize(buf)?))),
            0x4fa417f2 => Ok(Self::InputBotInlineResultGame(Box::new(<crate::types::InputBotInlineResultGame>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBotInlineResult> for InputBotInlineResult {
    fn from(v: crate::types::InputBotInlineResult) -> Self { Self::InputBotInlineResult(Box::new(v)) }
}
impl From<crate::types::InputBotInlineResultPhoto> for InputBotInlineResult {
    fn from(v: crate::types::InputBotInlineResultPhoto) -> Self { Self::InputBotInlineResultPhoto(Box::new(v)) }
}
impl From<crate::types::InputBotInlineResultDocument> for InputBotInlineResult {
    fn from(v: crate::types::InputBotInlineResultDocument) -> Self { Self::InputBotInlineResultDocument(Box::new(v)) }
}
impl From<crate::types::InputBotInlineResultGame> for InputBotInlineResult {
    fn from(v: crate::types::InputBotInlineResultGame) -> Self { Self::InputBotInlineResultGame(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBusinessAwayMessage {
    InputBusinessAwayMessage(Box<crate::types::InputBusinessAwayMessage>),
}
impl crate::Serializable for InputBusinessAwayMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBusinessAwayMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBusinessAwayMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x832175e0 => Ok(Self::InputBusinessAwayMessage(Box::new(<crate::types::InputBusinessAwayMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBusinessAwayMessage> for InputBusinessAwayMessage {
    fn from(v: crate::types::InputBusinessAwayMessage) -> Self { Self::InputBusinessAwayMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBusinessBotRecipients {
    InputBusinessBotRecipients(Box<crate::types::InputBusinessBotRecipients>),
}
impl crate::Serializable for InputBusinessBotRecipients {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBusinessBotRecipients(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBusinessBotRecipients {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc4e5921e => Ok(Self::InputBusinessBotRecipients(Box::new(<crate::types::InputBusinessBotRecipients>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBusinessBotRecipients> for InputBusinessBotRecipients {
    fn from(v: crate::types::InputBusinessBotRecipients) -> Self { Self::InputBusinessBotRecipients(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBusinessChatLink {
    InputBusinessChatLink(Box<crate::types::InputBusinessChatLink>),
}
impl crate::Serializable for InputBusinessChatLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBusinessChatLink(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBusinessChatLink {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x11679fa7 => Ok(Self::InputBusinessChatLink(Box::new(<crate::types::InputBusinessChatLink>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBusinessChatLink> for InputBusinessChatLink {
    fn from(v: crate::types::InputBusinessChatLink) -> Self { Self::InputBusinessChatLink(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBusinessGreetingMessage {
    InputBusinessGreetingMessage(Box<crate::types::InputBusinessGreetingMessage>),
}
impl crate::Serializable for InputBusinessGreetingMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBusinessGreetingMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBusinessGreetingMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0194cb3b => Ok(Self::InputBusinessGreetingMessage(Box::new(<crate::types::InputBusinessGreetingMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBusinessGreetingMessage> for InputBusinessGreetingMessage {
    fn from(v: crate::types::InputBusinessGreetingMessage) -> Self { Self::InputBusinessGreetingMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBusinessIntro {
    InputBusinessIntro(Box<crate::types::InputBusinessIntro>),
}
impl crate::Serializable for InputBusinessIntro {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBusinessIntro(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBusinessIntro {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x09c469cd => Ok(Self::InputBusinessIntro(Box::new(<crate::types::InputBusinessIntro>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBusinessIntro> for InputBusinessIntro {
    fn from(v: crate::types::InputBusinessIntro) -> Self { Self::InputBusinessIntro(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputBusinessRecipients {
    InputBusinessRecipients(Box<crate::types::InputBusinessRecipients>),
}
impl crate::Serializable for InputBusinessRecipients {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputBusinessRecipients(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputBusinessRecipients {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6f8b32aa => Ok(Self::InputBusinessRecipients(Box::new(<crate::types::InputBusinessRecipients>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputBusinessRecipients> for InputBusinessRecipients {
    fn from(v: crate::types::InputBusinessRecipients) -> Self { Self::InputBusinessRecipients(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputChannel {
    InputChannelEmpty,
    InputChannel(Box<crate::types::InputChannel>),
    InputChannelFromMessage(Box<crate::types::InputChannelFromMessage>),
}
impl crate::Serializable for InputChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputChannelEmpty => 0xee8c1e86u32.serialize(buf),
            Self::InputChannel(v) => v.serialize(buf),
            Self::InputChannelFromMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputChannel {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xee8c1e86 => Ok(Self::InputChannelEmpty),
            0xf35aec28 => Ok(Self::InputChannel(Box::new(<crate::types::InputChannel>::deserialize(buf)?))),
            0x5b934f9d => Ok(Self::InputChannelFromMessage(Box::new(<crate::types::InputChannelFromMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputChannelEmpty> for InputChannel {
    fn from(_: crate::types::InputChannelEmpty) -> Self { Self::InputChannelEmpty }
}
impl From<crate::types::InputChannel> for InputChannel {
    fn from(v: crate::types::InputChannel) -> Self { Self::InputChannel(Box::new(v)) }
}
impl From<crate::types::InputChannelFromMessage> for InputChannel {
    fn from(v: crate::types::InputChannelFromMessage) -> Self { Self::InputChannelFromMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputChatPhoto {
    InputChatPhotoEmpty,
    InputChatUploadedPhoto(Box<crate::types::InputChatUploadedPhoto>),
    InputChatPhoto(Box<crate::types::InputChatPhoto>),
}
impl crate::Serializable for InputChatPhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputChatPhotoEmpty => 0x1ca48f57u32.serialize(buf),
            Self::InputChatUploadedPhoto(v) => v.serialize(buf),
            Self::InputChatPhoto(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputChatPhoto {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1ca48f57 => Ok(Self::InputChatPhotoEmpty),
            0xbdcdaec0 => Ok(Self::InputChatUploadedPhoto(Box::new(<crate::types::InputChatUploadedPhoto>::deserialize(buf)?))),
            0x8953ad37 => Ok(Self::InputChatPhoto(Box::new(<crate::types::InputChatPhoto>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputChatPhotoEmpty> for InputChatPhoto {
    fn from(_: crate::types::InputChatPhotoEmpty) -> Self { Self::InputChatPhotoEmpty }
}
impl From<crate::types::InputChatUploadedPhoto> for InputChatPhoto {
    fn from(v: crate::types::InputChatUploadedPhoto) -> Self { Self::InputChatUploadedPhoto(Box::new(v)) }
}
impl From<crate::types::InputChatPhoto> for InputChatPhoto {
    fn from(v: crate::types::InputChatPhoto) -> Self { Self::InputChatPhoto(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputChatTheme {
    InputChatThemeEmpty,
    InputChatTheme(Box<crate::types::InputChatTheme>),
    InputChatThemeUniqueGift(Box<crate::types::InputChatThemeUniqueGift>),
}
impl crate::Serializable for InputChatTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputChatThemeEmpty => 0x83268483u32.serialize(buf),
            Self::InputChatTheme(v) => v.serialize(buf),
            Self::InputChatThemeUniqueGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputChatTheme {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x83268483 => Ok(Self::InputChatThemeEmpty),
            0xc93de95c => Ok(Self::InputChatTheme(Box::new(<crate::types::InputChatTheme>::deserialize(buf)?))),
            0x87e5dfe4 => Ok(Self::InputChatThemeUniqueGift(Box::new(<crate::types::InputChatThemeUniqueGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputChatThemeEmpty> for InputChatTheme {
    fn from(_: crate::types::InputChatThemeEmpty) -> Self { Self::InputChatThemeEmpty }
}
impl From<crate::types::InputChatTheme> for InputChatTheme {
    fn from(v: crate::types::InputChatTheme) -> Self { Self::InputChatTheme(Box::new(v)) }
}
impl From<crate::types::InputChatThemeUniqueGift> for InputChatTheme {
    fn from(v: crate::types::InputChatThemeUniqueGift) -> Self { Self::InputChatThemeUniqueGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputChatlist {
    InputChatlistDialogFilter(Box<crate::types::InputChatlistDialogFilter>),
}
impl crate::Serializable for InputChatlist {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputChatlistDialogFilter(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputChatlist {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf3e0da33 => Ok(Self::InputChatlistDialogFilter(Box::new(<crate::types::InputChatlistDialogFilter>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputChatlistDialogFilter> for InputChatlist {
    fn from(v: crate::types::InputChatlistDialogFilter) -> Self { Self::InputChatlistDialogFilter(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputCheckPasswordSRP {
    InputCheckPasswordEmpty,
    InputCheckPasswordSRP(Box<crate::types::InputCheckPasswordSRP>),
}
impl crate::Serializable for InputCheckPasswordSRP {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputCheckPasswordEmpty => 0x9880f658u32.serialize(buf),
            Self::InputCheckPasswordSRP(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputCheckPasswordSRP {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9880f658 => Ok(Self::InputCheckPasswordEmpty),
            0xd27ff082 => Ok(Self::InputCheckPasswordSRP(Box::new(<crate::types::InputCheckPasswordSRP>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputCheckPasswordEmpty> for InputCheckPasswordSRP {
    fn from(_: crate::types::InputCheckPasswordEmpty) -> Self { Self::InputCheckPasswordEmpty }
}
impl From<crate::types::InputCheckPasswordSRP> for InputCheckPasswordSRP {
    fn from(v: crate::types::InputCheckPasswordSRP) -> Self { Self::InputCheckPasswordSRP(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputClientProxy {
    InputClientProxy(Box<crate::types::InputClientProxy>),
}
impl crate::Serializable for InputClientProxy {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputClientProxy(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputClientProxy {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x75588b3f => Ok(Self::InputClientProxy(Box::new(<crate::types::InputClientProxy>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputClientProxy> for InputClientProxy {
    fn from(v: crate::types::InputClientProxy) -> Self { Self::InputClientProxy(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputCollectible {
    InputCollectibleUsername(Box<crate::types::InputCollectibleUsername>),
    InputCollectiblePhone(Box<crate::types::InputCollectiblePhone>),
}
impl crate::Serializable for InputCollectible {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputCollectibleUsername(v) => v.serialize(buf),
            Self::InputCollectiblePhone(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputCollectible {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe39460a9 => Ok(Self::InputCollectibleUsername(Box::new(<crate::types::InputCollectibleUsername>::deserialize(buf)?))),
            0xa2e214a4 => Ok(Self::InputCollectiblePhone(Box::new(<crate::types::InputCollectiblePhone>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputCollectibleUsername> for InputCollectible {
    fn from(v: crate::types::InputCollectibleUsername) -> Self { Self::InputCollectibleUsername(Box::new(v)) }
}
impl From<crate::types::InputCollectiblePhone> for InputCollectible {
    fn from(v: crate::types::InputCollectiblePhone) -> Self { Self::InputCollectiblePhone(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputContact {
    InputPhoneContact(Box<crate::types::InputPhoneContact>),
}
impl crate::Serializable for InputContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPhoneContact(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputContact {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6a1dc4be => Ok(Self::InputPhoneContact(Box::new(<crate::types::InputPhoneContact>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPhoneContact> for InputContact {
    fn from(v: crate::types::InputPhoneContact) -> Self { Self::InputPhoneContact(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputDialogPeer {
    InputDialogPeer(Box<crate::types::InputDialogPeer>),
    InputDialogPeerFolder(Box<crate::types::InputDialogPeerFolder>),
    InputDialogPeerCommunity(Box<crate::types::InputDialogPeerCommunity>),
}
impl crate::Serializable for InputDialogPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputDialogPeer(v) => v.serialize(buf),
            Self::InputDialogPeerFolder(v) => v.serialize(buf),
            Self::InputDialogPeerCommunity(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputDialogPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfcaafeb7 => Ok(Self::InputDialogPeer(Box::new(<crate::types::InputDialogPeer>::deserialize(buf)?))),
            0x64600527 => Ok(Self::InputDialogPeerFolder(Box::new(<crate::types::InputDialogPeerFolder>::deserialize(buf)?))),
            0x69ef72c4 => Ok(Self::InputDialogPeerCommunity(Box::new(<crate::types::InputDialogPeerCommunity>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputDialogPeer> for InputDialogPeer {
    fn from(v: crate::types::InputDialogPeer) -> Self { Self::InputDialogPeer(Box::new(v)) }
}
impl From<crate::types::InputDialogPeerFolder> for InputDialogPeer {
    fn from(v: crate::types::InputDialogPeerFolder) -> Self { Self::InputDialogPeerFolder(Box::new(v)) }
}
impl From<crate::types::InputDialogPeerCommunity> for InputDialogPeer {
    fn from(v: crate::types::InputDialogPeerCommunity) -> Self { Self::InputDialogPeerCommunity(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputDocument {
    InputDocumentEmpty,
    InputDocument(Box<crate::types::InputDocument>),
}
impl crate::Serializable for InputDocument {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputDocumentEmpty => 0x72f0eaaeu32.serialize(buf),
            Self::InputDocument(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputDocument {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x72f0eaae => Ok(Self::InputDocumentEmpty),
            0x1abfb575 => Ok(Self::InputDocument(Box::new(<crate::types::InputDocument>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputDocumentEmpty> for InputDocument {
    fn from(_: crate::types::InputDocumentEmpty) -> Self { Self::InputDocumentEmpty }
}
impl From<crate::types::InputDocument> for InputDocument {
    fn from(v: crate::types::InputDocument) -> Self { Self::InputDocument(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputEncryptedChat {
    InputEncryptedChat(Box<crate::types::InputEncryptedChat>),
}
impl crate::Serializable for InputEncryptedChat {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputEncryptedChat(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputEncryptedChat {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf141b5e1 => Ok(Self::InputEncryptedChat(Box::new(<crate::types::InputEncryptedChat>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputEncryptedChat> for InputEncryptedChat {
    fn from(v: crate::types::InputEncryptedChat) -> Self { Self::InputEncryptedChat(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputEncryptedFile {
    InputEncryptedFileEmpty,
    InputEncryptedFileUploaded(Box<crate::types::InputEncryptedFileUploaded>),
    InputEncryptedFile(Box<crate::types::InputEncryptedFile>),
    InputEncryptedFileBigUploaded(Box<crate::types::InputEncryptedFileBigUploaded>),
}
impl crate::Serializable for InputEncryptedFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputEncryptedFileEmpty => 0x1837c364u32.serialize(buf),
            Self::InputEncryptedFileUploaded(v) => v.serialize(buf),
            Self::InputEncryptedFile(v) => v.serialize(buf),
            Self::InputEncryptedFileBigUploaded(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputEncryptedFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1837c364 => Ok(Self::InputEncryptedFileEmpty),
            0x64bd0306 => Ok(Self::InputEncryptedFileUploaded(Box::new(<crate::types::InputEncryptedFileUploaded>::deserialize(buf)?))),
            0x5a17b5e5 => Ok(Self::InputEncryptedFile(Box::new(<crate::types::InputEncryptedFile>::deserialize(buf)?))),
            0x2dc173c8 => Ok(Self::InputEncryptedFileBigUploaded(Box::new(<crate::types::InputEncryptedFileBigUploaded>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputEncryptedFileEmpty> for InputEncryptedFile {
    fn from(_: crate::types::InputEncryptedFileEmpty) -> Self { Self::InputEncryptedFileEmpty }
}
impl From<crate::types::InputEncryptedFileUploaded> for InputEncryptedFile {
    fn from(v: crate::types::InputEncryptedFileUploaded) -> Self { Self::InputEncryptedFileUploaded(Box::new(v)) }
}
impl From<crate::types::InputEncryptedFile> for InputEncryptedFile {
    fn from(v: crate::types::InputEncryptedFile) -> Self { Self::InputEncryptedFile(Box::new(v)) }
}
impl From<crate::types::InputEncryptedFileBigUploaded> for InputEncryptedFile {
    fn from(v: crate::types::InputEncryptedFileBigUploaded) -> Self { Self::InputEncryptedFileBigUploaded(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputFeedEvent {
    InputFeedEvent(Box<crate::types::InputFeedEvent>),
}
impl crate::Serializable for InputFeedEvent {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputFeedEvent(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputFeedEvent {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6f89170e => Ok(Self::InputFeedEvent(Box::new(<crate::types::InputFeedEvent>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputFeedEvent> for InputFeedEvent {
    fn from(v: crate::types::InputFeedEvent) -> Self { Self::InputFeedEvent(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputFeedPost {
    InputFeedPost(Box<crate::types::InputFeedPost>),
    InputFeedPostText(Box<crate::types::InputFeedPostText>),
}
impl crate::Serializable for InputFeedPost {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputFeedPost(v) => v.serialize(buf),
            Self::InputFeedPostText(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputFeedPost {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x86083459 => Ok(Self::InputFeedPost(Box::new(<crate::types::InputFeedPost>::deserialize(buf)?))),
            0xebbccfce => Ok(Self::InputFeedPostText(Box::new(<crate::types::InputFeedPostText>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputFeedPost> for InputFeedPost {
    fn from(v: crate::types::InputFeedPost) -> Self { Self::InputFeedPost(Box::new(v)) }
}
impl From<crate::types::InputFeedPostText> for InputFeedPost {
    fn from(v: crate::types::InputFeedPostText) -> Self { Self::InputFeedPostText(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputFile {
    InputFile(Box<crate::types::InputFile>),
    InputFileBig(Box<crate::types::InputFileBig>),
    InputFileStoryDocument(Box<crate::types::InputFileStoryDocument>),
}
impl crate::Serializable for InputFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputFile(v) => v.serialize(buf),
            Self::InputFileBig(v) => v.serialize(buf),
            Self::InputFileStoryDocument(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf52ff27f => Ok(Self::InputFile(Box::new(<crate::types::InputFile>::deserialize(buf)?))),
            0xfa4f0bb5 => Ok(Self::InputFileBig(Box::new(<crate::types::InputFileBig>::deserialize(buf)?))),
            0x62dc8b48 => Ok(Self::InputFileStoryDocument(Box::new(<crate::types::InputFileStoryDocument>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputFile> for InputFile {
    fn from(v: crate::types::InputFile) -> Self { Self::InputFile(Box::new(v)) }
}
impl From<crate::types::InputFileBig> for InputFile {
    fn from(v: crate::types::InputFileBig) -> Self { Self::InputFileBig(Box::new(v)) }
}
impl From<crate::types::InputFileStoryDocument> for InputFile {
    fn from(v: crate::types::InputFileStoryDocument) -> Self { Self::InputFileStoryDocument(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputFileLocation {
    InputFileLocation(Box<crate::types::InputFileLocation>),
    InputEncryptedFileLocation(Box<crate::types::InputEncryptedFileLocation>),
    InputDocumentFileLocation(Box<crate::types::InputDocumentFileLocation>),
    InputSecureFileLocation(Box<crate::types::InputSecureFileLocation>),
    InputTakeoutFileLocation,
    InputPhotoFileLocation(Box<crate::types::InputPhotoFileLocation>),
    InputPhotoLegacyFileLocation(Box<crate::types::InputPhotoLegacyFileLocation>),
    InputPeerPhotoFileLocation(Box<crate::types::InputPeerPhotoFileLocation>),
    InputStickerSetThumb(Box<crate::types::InputStickerSetThumb>),
    InputGroupCallStream(Box<crate::types::InputGroupCallStream>),
}
impl crate::Serializable for InputFileLocation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputFileLocation(v) => v.serialize(buf),
            Self::InputEncryptedFileLocation(v) => v.serialize(buf),
            Self::InputDocumentFileLocation(v) => v.serialize(buf),
            Self::InputSecureFileLocation(v) => v.serialize(buf),
            Self::InputTakeoutFileLocation => 0x29be5899u32.serialize(buf),
            Self::InputPhotoFileLocation(v) => v.serialize(buf),
            Self::InputPhotoLegacyFileLocation(v) => v.serialize(buf),
            Self::InputPeerPhotoFileLocation(v) => v.serialize(buf),
            Self::InputStickerSetThumb(v) => v.serialize(buf),
            Self::InputGroupCallStream(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputFileLocation {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdfdaabe1 => Ok(Self::InputFileLocation(Box::new(<crate::types::InputFileLocation>::deserialize(buf)?))),
            0xf5235d55 => Ok(Self::InputEncryptedFileLocation(Box::new(<crate::types::InputEncryptedFileLocation>::deserialize(buf)?))),
            0xbad07584 => Ok(Self::InputDocumentFileLocation(Box::new(<crate::types::InputDocumentFileLocation>::deserialize(buf)?))),
            0xcbc7ee28 => Ok(Self::InputSecureFileLocation(Box::new(<crate::types::InputSecureFileLocation>::deserialize(buf)?))),
            0x29be5899 => Ok(Self::InputTakeoutFileLocation),
            0x40181ffe => Ok(Self::InputPhotoFileLocation(Box::new(<crate::types::InputPhotoFileLocation>::deserialize(buf)?))),
            0xd83466f3 => Ok(Self::InputPhotoLegacyFileLocation(Box::new(<crate::types::InputPhotoLegacyFileLocation>::deserialize(buf)?))),
            0x37257e99 => Ok(Self::InputPeerPhotoFileLocation(Box::new(<crate::types::InputPeerPhotoFileLocation>::deserialize(buf)?))),
            0x9d84f3db => Ok(Self::InputStickerSetThumb(Box::new(<crate::types::InputStickerSetThumb>::deserialize(buf)?))),
            0x0598a92a => Ok(Self::InputGroupCallStream(Box::new(<crate::types::InputGroupCallStream>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputFileLocation> for InputFileLocation {
    fn from(v: crate::types::InputFileLocation) -> Self { Self::InputFileLocation(Box::new(v)) }
}
impl From<crate::types::InputEncryptedFileLocation> for InputFileLocation {
    fn from(v: crate::types::InputEncryptedFileLocation) -> Self { Self::InputEncryptedFileLocation(Box::new(v)) }
}
impl From<crate::types::InputDocumentFileLocation> for InputFileLocation {
    fn from(v: crate::types::InputDocumentFileLocation) -> Self { Self::InputDocumentFileLocation(Box::new(v)) }
}
impl From<crate::types::InputSecureFileLocation> for InputFileLocation {
    fn from(v: crate::types::InputSecureFileLocation) -> Self { Self::InputSecureFileLocation(Box::new(v)) }
}
impl From<crate::types::InputTakeoutFileLocation> for InputFileLocation {
    fn from(_: crate::types::InputTakeoutFileLocation) -> Self { Self::InputTakeoutFileLocation }
}
impl From<crate::types::InputPhotoFileLocation> for InputFileLocation {
    fn from(v: crate::types::InputPhotoFileLocation) -> Self { Self::InputPhotoFileLocation(Box::new(v)) }
}
impl From<crate::types::InputPhotoLegacyFileLocation> for InputFileLocation {
    fn from(v: crate::types::InputPhotoLegacyFileLocation) -> Self { Self::InputPhotoLegacyFileLocation(Box::new(v)) }
}
impl From<crate::types::InputPeerPhotoFileLocation> for InputFileLocation {
    fn from(v: crate::types::InputPeerPhotoFileLocation) -> Self { Self::InputPeerPhotoFileLocation(Box::new(v)) }
}
impl From<crate::types::InputStickerSetThumb> for InputFileLocation {
    fn from(v: crate::types::InputStickerSetThumb) -> Self { Self::InputStickerSetThumb(Box::new(v)) }
}
impl From<crate::types::InputGroupCallStream> for InputFileLocation {
    fn from(v: crate::types::InputGroupCallStream) -> Self { Self::InputGroupCallStream(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputFolderPeer {
    InputFolderPeer(Box<crate::types::InputFolderPeer>),
}
impl crate::Serializable for InputFolderPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputFolderPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputFolderPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfbd2c296 => Ok(Self::InputFolderPeer(Box::new(<crate::types::InputFolderPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputFolderPeer> for InputFolderPeer {
    fn from(v: crate::types::InputFolderPeer) -> Self { Self::InputFolderPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputGame {
    InputGameID(Box<crate::types::InputGameID>),
    InputGameShortName(Box<crate::types::InputGameShortName>),
}
impl crate::Serializable for InputGame {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputGameID(v) => v.serialize(buf),
            Self::InputGameShortName(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputGame {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x032c3e77 => Ok(Self::InputGameID(Box::new(<crate::types::InputGameID>::deserialize(buf)?))),
            0xc331e80a => Ok(Self::InputGameShortName(Box::new(<crate::types::InputGameShortName>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputGameID> for InputGame {
    fn from(v: crate::types::InputGameID) -> Self { Self::InputGameID(Box::new(v)) }
}
impl From<crate::types::InputGameShortName> for InputGame {
    fn from(v: crate::types::InputGameShortName) -> Self { Self::InputGameShortName(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputGeoPoint {
    InputGeoPointEmpty,
    InputGeoPoint(Box<crate::types::InputGeoPoint>),
}
impl crate::Serializable for InputGeoPoint {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputGeoPointEmpty => 0xe4c123d6u32.serialize(buf),
            Self::InputGeoPoint(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputGeoPoint {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe4c123d6 => Ok(Self::InputGeoPointEmpty),
            0x48222faf => Ok(Self::InputGeoPoint(Box::new(<crate::types::InputGeoPoint>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputGeoPointEmpty> for InputGeoPoint {
    fn from(_: crate::types::InputGeoPointEmpty) -> Self { Self::InputGeoPointEmpty }
}
impl From<crate::types::InputGeoPoint> for InputGeoPoint {
    fn from(v: crate::types::InputGeoPoint) -> Self { Self::InputGeoPoint(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputGroupCall {
    InputGroupCall(Box<crate::types::InputGroupCall>),
    InputGroupCallSlug(Box<crate::types::InputGroupCallSlug>),
    InputGroupCallInviteMessage(Box<crate::types::InputGroupCallInviteMessage>),
}
impl crate::Serializable for InputGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputGroupCall(v) => v.serialize(buf),
            Self::InputGroupCallSlug(v) => v.serialize(buf),
            Self::InputGroupCallInviteMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputGroupCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd8aa840f => Ok(Self::InputGroupCall(Box::new(<crate::types::InputGroupCall>::deserialize(buf)?))),
            0xfe06823f => Ok(Self::InputGroupCallSlug(Box::new(<crate::types::InputGroupCallSlug>::deserialize(buf)?))),
            0x8c10603f => Ok(Self::InputGroupCallInviteMessage(Box::new(<crate::types::InputGroupCallInviteMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputGroupCall> for InputGroupCall {
    fn from(v: crate::types::InputGroupCall) -> Self { Self::InputGroupCall(Box::new(v)) }
}
impl From<crate::types::InputGroupCallSlug> for InputGroupCall {
    fn from(v: crate::types::InputGroupCallSlug) -> Self { Self::InputGroupCallSlug(Box::new(v)) }
}
impl From<crate::types::InputGroupCallInviteMessage> for InputGroupCall {
    fn from(v: crate::types::InputGroupCallInviteMessage) -> Self { Self::InputGroupCallInviteMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputInvoice {
    InputInvoiceMessage(Box<crate::types::InputInvoiceMessage>),
    InputInvoiceSlug(Box<crate::types::InputInvoiceSlug>),
    InputInvoicePremiumGiftCode(Box<crate::types::InputInvoicePremiumGiftCode>),
    InputInvoiceStars(Box<crate::types::InputInvoiceStars>),
    InputInvoiceChatInviteSubscription(Box<crate::types::InputInvoiceChatInviteSubscription>),
    InputInvoiceStarGift(Box<crate::types::InputInvoiceStarGift>),
    InputInvoiceStarGiftUpgrade(Box<crate::types::InputInvoiceStarGiftUpgrade>),
    InputInvoiceStarGiftTransfer(Box<crate::types::InputInvoiceStarGiftTransfer>),
    InputInvoicePremiumGiftStars(Box<crate::types::InputInvoicePremiumGiftStars>),
    InputInvoiceBusinessBotTransferStars(Box<crate::types::InputInvoiceBusinessBotTransferStars>),
    InputInvoiceStarGiftResale(Box<crate::types::InputInvoiceStarGiftResale>),
    InputInvoiceStarGiftPrepaidUpgrade(Box<crate::types::InputInvoiceStarGiftPrepaidUpgrade>),
    InputInvoicePremiumAuthCode(Box<crate::types::InputInvoicePremiumAuthCode>),
    InputInvoiceStarGiftDropOriginalDetails(Box<crate::types::InputInvoiceStarGiftDropOriginalDetails>),
    InputInvoiceStarGiftAuctionBid(Box<crate::types::InputInvoiceStarGiftAuctionBid>),
}
impl crate::Serializable for InputInvoice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputInvoiceMessage(v) => v.serialize(buf),
            Self::InputInvoiceSlug(v) => v.serialize(buf),
            Self::InputInvoicePremiumGiftCode(v) => v.serialize(buf),
            Self::InputInvoiceStars(v) => v.serialize(buf),
            Self::InputInvoiceChatInviteSubscription(v) => v.serialize(buf),
            Self::InputInvoiceStarGift(v) => v.serialize(buf),
            Self::InputInvoiceStarGiftUpgrade(v) => v.serialize(buf),
            Self::InputInvoiceStarGiftTransfer(v) => v.serialize(buf),
            Self::InputInvoicePremiumGiftStars(v) => v.serialize(buf),
            Self::InputInvoiceBusinessBotTransferStars(v) => v.serialize(buf),
            Self::InputInvoiceStarGiftResale(v) => v.serialize(buf),
            Self::InputInvoiceStarGiftPrepaidUpgrade(v) => v.serialize(buf),
            Self::InputInvoicePremiumAuthCode(v) => v.serialize(buf),
            Self::InputInvoiceStarGiftDropOriginalDetails(v) => v.serialize(buf),
            Self::InputInvoiceStarGiftAuctionBid(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputInvoice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc5b56859 => Ok(Self::InputInvoiceMessage(Box::new(<crate::types::InputInvoiceMessage>::deserialize(buf)?))),
            0xc326caef => Ok(Self::InputInvoiceSlug(Box::new(<crate::types::InputInvoiceSlug>::deserialize(buf)?))),
            0x98986c0d => Ok(Self::InputInvoicePremiumGiftCode(Box::new(<crate::types::InputInvoicePremiumGiftCode>::deserialize(buf)?))),
            0x65f00ce3 => Ok(Self::InputInvoiceStars(Box::new(<crate::types::InputInvoiceStars>::deserialize(buf)?))),
            0x34e793f1 => Ok(Self::InputInvoiceChatInviteSubscription(Box::new(<crate::types::InputInvoiceChatInviteSubscription>::deserialize(buf)?))),
            0xe8625e92 => Ok(Self::InputInvoiceStarGift(Box::new(<crate::types::InputInvoiceStarGift>::deserialize(buf)?))),
            0x4d818d5d => Ok(Self::InputInvoiceStarGiftUpgrade(Box::new(<crate::types::InputInvoiceStarGiftUpgrade>::deserialize(buf)?))),
            0x4a5f5bd9 => Ok(Self::InputInvoiceStarGiftTransfer(Box::new(<crate::types::InputInvoiceStarGiftTransfer>::deserialize(buf)?))),
            0xdabab2ef => Ok(Self::InputInvoicePremiumGiftStars(Box::new(<crate::types::InputInvoicePremiumGiftStars>::deserialize(buf)?))),
            0xf4997e42 => Ok(Self::InputInvoiceBusinessBotTransferStars(Box::new(<crate::types::InputInvoiceBusinessBotTransferStars>::deserialize(buf)?))),
            0xe9b0c658 => Ok(Self::InputInvoiceStarGiftResale(Box::new(<crate::types::InputInvoiceStarGiftResale>::deserialize(buf)?))),
            0x9a0b48b8 => Ok(Self::InputInvoiceStarGiftPrepaidUpgrade(Box::new(<crate::types::InputInvoiceStarGiftPrepaidUpgrade>::deserialize(buf)?))),
            0x3e77f614 => Ok(Self::InputInvoicePremiumAuthCode(Box::new(<crate::types::InputInvoicePremiumAuthCode>::deserialize(buf)?))),
            0x0923d8d1 => Ok(Self::InputInvoiceStarGiftDropOriginalDetails(Box::new(<crate::types::InputInvoiceStarGiftDropOriginalDetails>::deserialize(buf)?))),
            0x1ecafa10 => Ok(Self::InputInvoiceStarGiftAuctionBid(Box::new(<crate::types::InputInvoiceStarGiftAuctionBid>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputInvoiceMessage> for InputInvoice {
    fn from(v: crate::types::InputInvoiceMessage) -> Self { Self::InputInvoiceMessage(Box::new(v)) }
}
impl From<crate::types::InputInvoiceSlug> for InputInvoice {
    fn from(v: crate::types::InputInvoiceSlug) -> Self { Self::InputInvoiceSlug(Box::new(v)) }
}
impl From<crate::types::InputInvoicePremiumGiftCode> for InputInvoice {
    fn from(v: crate::types::InputInvoicePremiumGiftCode) -> Self { Self::InputInvoicePremiumGiftCode(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStars> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStars) -> Self { Self::InputInvoiceStars(Box::new(v)) }
}
impl From<crate::types::InputInvoiceChatInviteSubscription> for InputInvoice {
    fn from(v: crate::types::InputInvoiceChatInviteSubscription) -> Self { Self::InputInvoiceChatInviteSubscription(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStarGift> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStarGift) -> Self { Self::InputInvoiceStarGift(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStarGiftUpgrade> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStarGiftUpgrade) -> Self { Self::InputInvoiceStarGiftUpgrade(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStarGiftTransfer> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStarGiftTransfer) -> Self { Self::InputInvoiceStarGiftTransfer(Box::new(v)) }
}
impl From<crate::types::InputInvoicePremiumGiftStars> for InputInvoice {
    fn from(v: crate::types::InputInvoicePremiumGiftStars) -> Self { Self::InputInvoicePremiumGiftStars(Box::new(v)) }
}
impl From<crate::types::InputInvoiceBusinessBotTransferStars> for InputInvoice {
    fn from(v: crate::types::InputInvoiceBusinessBotTransferStars) -> Self { Self::InputInvoiceBusinessBotTransferStars(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStarGiftResale> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStarGiftResale) -> Self { Self::InputInvoiceStarGiftResale(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStarGiftPrepaidUpgrade> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStarGiftPrepaidUpgrade) -> Self { Self::InputInvoiceStarGiftPrepaidUpgrade(Box::new(v)) }
}
impl From<crate::types::InputInvoicePremiumAuthCode> for InputInvoice {
    fn from(v: crate::types::InputInvoicePremiumAuthCode) -> Self { Self::InputInvoicePremiumAuthCode(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStarGiftDropOriginalDetails> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStarGiftDropOriginalDetails) -> Self { Self::InputInvoiceStarGiftDropOriginalDetails(Box::new(v)) }
}
impl From<crate::types::InputInvoiceStarGiftAuctionBid> for InputInvoice {
    fn from(v: crate::types::InputInvoiceStarGiftAuctionBid) -> Self { Self::InputInvoiceStarGiftAuctionBid(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputMedia {
    InputMediaEmpty,
    InputMediaUploadedPhoto(Box<crate::types::InputMediaUploadedPhoto>),
    InputMediaPhoto(Box<crate::types::InputMediaPhoto>),
    InputMediaGeoPoint(Box<crate::types::InputMediaGeoPoint>),
    InputMediaContact(Box<crate::types::InputMediaContact>),
    InputMediaUploadedDocument(Box<crate::types::InputMediaUploadedDocument>),
    InputMediaDocument(Box<crate::types::InputMediaDocument>),
    InputMediaVenue(Box<crate::types::InputMediaVenue>),
    InputMediaPhotoExternal(Box<crate::types::InputMediaPhotoExternal>),
    InputMediaDocumentExternal(Box<crate::types::InputMediaDocumentExternal>),
    InputMediaGame(Box<crate::types::InputMediaGame>),
    InputMediaInvoice(Box<crate::types::InputMediaInvoice>),
    InputMediaGeoLive(Box<crate::types::InputMediaGeoLive>),
    InputMediaPoll(Box<crate::types::InputMediaPoll>),
    InputMediaDice(Box<crate::types::InputMediaDice>),
    InputMediaStory(Box<crate::types::InputMediaStory>),
    InputMediaWebPage(Box<crate::types::InputMediaWebPage>),
    InputMediaPaidMedia(Box<crate::types::InputMediaPaidMedia>),
    InputMediaTodo(Box<crate::types::InputMediaTodo>),
    InputMediaStakeDice(Box<crate::types::InputMediaStakeDice>),
    InputMediaWidget(Box<crate::types::InputMediaWidget>),
    InputMediaWidgetId(Box<crate::types::InputMediaWidgetId>),
}
impl crate::Serializable for InputMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputMediaEmpty => 0x9664f57fu32.serialize(buf),
            Self::InputMediaUploadedPhoto(v) => v.serialize(buf),
            Self::InputMediaPhoto(v) => v.serialize(buf),
            Self::InputMediaGeoPoint(v) => v.serialize(buf),
            Self::InputMediaContact(v) => v.serialize(buf),
            Self::InputMediaUploadedDocument(v) => v.serialize(buf),
            Self::InputMediaDocument(v) => v.serialize(buf),
            Self::InputMediaVenue(v) => v.serialize(buf),
            Self::InputMediaPhotoExternal(v) => v.serialize(buf),
            Self::InputMediaDocumentExternal(v) => v.serialize(buf),
            Self::InputMediaGame(v) => v.serialize(buf),
            Self::InputMediaInvoice(v) => v.serialize(buf),
            Self::InputMediaGeoLive(v) => v.serialize(buf),
            Self::InputMediaPoll(v) => v.serialize(buf),
            Self::InputMediaDice(v) => v.serialize(buf),
            Self::InputMediaStory(v) => v.serialize(buf),
            Self::InputMediaWebPage(v) => v.serialize(buf),
            Self::InputMediaPaidMedia(v) => v.serialize(buf),
            Self::InputMediaTodo(v) => v.serialize(buf),
            Self::InputMediaStakeDice(v) => v.serialize(buf),
            Self::InputMediaWidget(v) => v.serialize(buf),
            Self::InputMediaWidgetId(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputMedia {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9664f57f => Ok(Self::InputMediaEmpty),
            0x7d8375da => Ok(Self::InputMediaUploadedPhoto(Box::new(<crate::types::InputMediaUploadedPhoto>::deserialize(buf)?))),
            0xe3af4434 => Ok(Self::InputMediaPhoto(Box::new(<crate::types::InputMediaPhoto>::deserialize(buf)?))),
            0xf9c44144 => Ok(Self::InputMediaGeoPoint(Box::new(<crate::types::InputMediaGeoPoint>::deserialize(buf)?))),
            0xf8ab7dfb => Ok(Self::InputMediaContact(Box::new(<crate::types::InputMediaContact>::deserialize(buf)?))),
            0x037c9330 => Ok(Self::InputMediaUploadedDocument(Box::new(<crate::types::InputMediaUploadedDocument>::deserialize(buf)?))),
            0xa8763ab5 => Ok(Self::InputMediaDocument(Box::new(<crate::types::InputMediaDocument>::deserialize(buf)?))),
            0xc13d1c11 => Ok(Self::InputMediaVenue(Box::new(<crate::types::InputMediaVenue>::deserialize(buf)?))),
            0xe5bbfe1a => Ok(Self::InputMediaPhotoExternal(Box::new(<crate::types::InputMediaPhotoExternal>::deserialize(buf)?))),
            0x779600f9 => Ok(Self::InputMediaDocumentExternal(Box::new(<crate::types::InputMediaDocumentExternal>::deserialize(buf)?))),
            0xd33f43f3 => Ok(Self::InputMediaGame(Box::new(<crate::types::InputMediaGame>::deserialize(buf)?))),
            0x405fef0d => Ok(Self::InputMediaInvoice(Box::new(<crate::types::InputMediaInvoice>::deserialize(buf)?))),
            0x971fa843 => Ok(Self::InputMediaGeoLive(Box::new(<crate::types::InputMediaGeoLive>::deserialize(buf)?))),
            0x883a4108 => Ok(Self::InputMediaPoll(Box::new(<crate::types::InputMediaPoll>::deserialize(buf)?))),
            0xe66fbf7b => Ok(Self::InputMediaDice(Box::new(<crate::types::InputMediaDice>::deserialize(buf)?))),
            0x89fdd778 => Ok(Self::InputMediaStory(Box::new(<crate::types::InputMediaStory>::deserialize(buf)?))),
            0xc21b8849 => Ok(Self::InputMediaWebPage(Box::new(<crate::types::InputMediaWebPage>::deserialize(buf)?))),
            0xc4103386 => Ok(Self::InputMediaPaidMedia(Box::new(<crate::types::InputMediaPaidMedia>::deserialize(buf)?))),
            0x9fc55fde => Ok(Self::InputMediaTodo(Box::new(<crate::types::InputMediaTodo>::deserialize(buf)?))),
            0xf3a9244a => Ok(Self::InputMediaStakeDice(Box::new(<crate::types::InputMediaStakeDice>::deserialize(buf)?))),
            0x44f6c04e => Ok(Self::InputMediaWidget(Box::new(<crate::types::InputMediaWidget>::deserialize(buf)?))),
            0x7c855cb5 => Ok(Self::InputMediaWidgetId(Box::new(<crate::types::InputMediaWidgetId>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputMediaEmpty> for InputMedia {
    fn from(_: crate::types::InputMediaEmpty) -> Self { Self::InputMediaEmpty }
}
impl From<crate::types::InputMediaUploadedPhoto> for InputMedia {
    fn from(v: crate::types::InputMediaUploadedPhoto) -> Self { Self::InputMediaUploadedPhoto(Box::new(v)) }
}
impl From<crate::types::InputMediaPhoto> for InputMedia {
    fn from(v: crate::types::InputMediaPhoto) -> Self { Self::InputMediaPhoto(Box::new(v)) }
}
impl From<crate::types::InputMediaGeoPoint> for InputMedia {
    fn from(v: crate::types::InputMediaGeoPoint) -> Self { Self::InputMediaGeoPoint(Box::new(v)) }
}
impl From<crate::types::InputMediaContact> for InputMedia {
    fn from(v: crate::types::InputMediaContact) -> Self { Self::InputMediaContact(Box::new(v)) }
}
impl From<crate::types::InputMediaUploadedDocument> for InputMedia {
    fn from(v: crate::types::InputMediaUploadedDocument) -> Self { Self::InputMediaUploadedDocument(Box::new(v)) }
}
impl From<crate::types::InputMediaDocument> for InputMedia {
    fn from(v: crate::types::InputMediaDocument) -> Self { Self::InputMediaDocument(Box::new(v)) }
}
impl From<crate::types::InputMediaVenue> for InputMedia {
    fn from(v: crate::types::InputMediaVenue) -> Self { Self::InputMediaVenue(Box::new(v)) }
}
impl From<crate::types::InputMediaPhotoExternal> for InputMedia {
    fn from(v: crate::types::InputMediaPhotoExternal) -> Self { Self::InputMediaPhotoExternal(Box::new(v)) }
}
impl From<crate::types::InputMediaDocumentExternal> for InputMedia {
    fn from(v: crate::types::InputMediaDocumentExternal) -> Self { Self::InputMediaDocumentExternal(Box::new(v)) }
}
impl From<crate::types::InputMediaGame> for InputMedia {
    fn from(v: crate::types::InputMediaGame) -> Self { Self::InputMediaGame(Box::new(v)) }
}
impl From<crate::types::InputMediaInvoice> for InputMedia {
    fn from(v: crate::types::InputMediaInvoice) -> Self { Self::InputMediaInvoice(Box::new(v)) }
}
impl From<crate::types::InputMediaGeoLive> for InputMedia {
    fn from(v: crate::types::InputMediaGeoLive) -> Self { Self::InputMediaGeoLive(Box::new(v)) }
}
impl From<crate::types::InputMediaPoll> for InputMedia {
    fn from(v: crate::types::InputMediaPoll) -> Self { Self::InputMediaPoll(Box::new(v)) }
}
impl From<crate::types::InputMediaDice> for InputMedia {
    fn from(v: crate::types::InputMediaDice) -> Self { Self::InputMediaDice(Box::new(v)) }
}
impl From<crate::types::InputMediaStory> for InputMedia {
    fn from(v: crate::types::InputMediaStory) -> Self { Self::InputMediaStory(Box::new(v)) }
}
impl From<crate::types::InputMediaWebPage> for InputMedia {
    fn from(v: crate::types::InputMediaWebPage) -> Self { Self::InputMediaWebPage(Box::new(v)) }
}
impl From<crate::types::InputMediaPaidMedia> for InputMedia {
    fn from(v: crate::types::InputMediaPaidMedia) -> Self { Self::InputMediaPaidMedia(Box::new(v)) }
}
impl From<crate::types::InputMediaTodo> for InputMedia {
    fn from(v: crate::types::InputMediaTodo) -> Self { Self::InputMediaTodo(Box::new(v)) }
}
impl From<crate::types::InputMediaStakeDice> for InputMedia {
    fn from(v: crate::types::InputMediaStakeDice) -> Self { Self::InputMediaStakeDice(Box::new(v)) }
}
impl From<crate::types::InputMediaWidget> for InputMedia {
    fn from(v: crate::types::InputMediaWidget) -> Self { Self::InputMediaWidget(Box::new(v)) }
}
impl From<crate::types::InputMediaWidgetId> for InputMedia {
    fn from(v: crate::types::InputMediaWidgetId) -> Self { Self::InputMediaWidgetId(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputMessage {
    InputMessageID(Box<crate::types::InputMessageID>),
    InputMessageReplyTo(Box<crate::types::InputMessageReplyTo>),
    InputMessagePinned,
    InputMessageCallbackQuery(Box<crate::types::InputMessageCallbackQuery>),
}
impl crate::Serializable for InputMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputMessageID(v) => v.serialize(buf),
            Self::InputMessageReplyTo(v) => v.serialize(buf),
            Self::InputMessagePinned => 0x86872538u32.serialize(buf),
            Self::InputMessageCallbackQuery(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa676a322 => Ok(Self::InputMessageID(Box::new(<crate::types::InputMessageID>::deserialize(buf)?))),
            0xbad88395 => Ok(Self::InputMessageReplyTo(Box::new(<crate::types::InputMessageReplyTo>::deserialize(buf)?))),
            0x86872538 => Ok(Self::InputMessagePinned),
            0xacfa1a7e => Ok(Self::InputMessageCallbackQuery(Box::new(<crate::types::InputMessageCallbackQuery>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputMessageID> for InputMessage {
    fn from(v: crate::types::InputMessageID) -> Self { Self::InputMessageID(Box::new(v)) }
}
impl From<crate::types::InputMessageReplyTo> for InputMessage {
    fn from(v: crate::types::InputMessageReplyTo) -> Self { Self::InputMessageReplyTo(Box::new(v)) }
}
impl From<crate::types::InputMessagePinned> for InputMessage {
    fn from(_: crate::types::InputMessagePinned) -> Self { Self::InputMessagePinned }
}
impl From<crate::types::InputMessageCallbackQuery> for InputMessage {
    fn from(v: crate::types::InputMessageCallbackQuery) -> Self { Self::InputMessageCallbackQuery(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputMessageReadMetric {
    InputMessageReadMetric(Box<crate::types::InputMessageReadMetric>),
}
impl crate::Serializable for InputMessageReadMetric {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputMessageReadMetric(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputMessageReadMetric {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xea8fc40d => Ok(Self::InputMessageReadMetric(Box::new(<crate::types::InputMessageReadMetric>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputMessageReadMetric> for InputMessageReadMetric {
    fn from(v: crate::types::InputMessageReadMetric) -> Self { Self::InputMessageReadMetric(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputNotifyPeer {
    InputNotifyPeer(Box<crate::types::InputNotifyPeer>),
    InputNotifyUsers,
    InputNotifyChats,
    InputNotifyBroadcasts,
    InputNotifyForumTopic(Box<crate::types::InputNotifyForumTopic>),
    InputNotifyCommunity(Box<crate::types::InputNotifyCommunity>),
}
impl crate::Serializable for InputNotifyPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputNotifyPeer(v) => v.serialize(buf),
            Self::InputNotifyUsers => 0x193b4417u32.serialize(buf),
            Self::InputNotifyChats => 0x4a95e84eu32.serialize(buf),
            Self::InputNotifyBroadcasts => 0xb1db7c7eu32.serialize(buf),
            Self::InputNotifyForumTopic(v) => v.serialize(buf),
            Self::InputNotifyCommunity(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputNotifyPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb8bc5b0c => Ok(Self::InputNotifyPeer(Box::new(<crate::types::InputNotifyPeer>::deserialize(buf)?))),
            0x193b4417 => Ok(Self::InputNotifyUsers),
            0x4a95e84e => Ok(Self::InputNotifyChats),
            0xb1db7c7e => Ok(Self::InputNotifyBroadcasts),
            0x5c467992 => Ok(Self::InputNotifyForumTopic(Box::new(<crate::types::InputNotifyForumTopic>::deserialize(buf)?))),
            0x27bb1adc => Ok(Self::InputNotifyCommunity(Box::new(<crate::types::InputNotifyCommunity>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputNotifyPeer> for InputNotifyPeer {
    fn from(v: crate::types::InputNotifyPeer) -> Self { Self::InputNotifyPeer(Box::new(v)) }
}
impl From<crate::types::InputNotifyUsers> for InputNotifyPeer {
    fn from(_: crate::types::InputNotifyUsers) -> Self { Self::InputNotifyUsers }
}
impl From<crate::types::InputNotifyChats> for InputNotifyPeer {
    fn from(_: crate::types::InputNotifyChats) -> Self { Self::InputNotifyChats }
}
impl From<crate::types::InputNotifyBroadcasts> for InputNotifyPeer {
    fn from(_: crate::types::InputNotifyBroadcasts) -> Self { Self::InputNotifyBroadcasts }
}
impl From<crate::types::InputNotifyForumTopic> for InputNotifyPeer {
    fn from(v: crate::types::InputNotifyForumTopic) -> Self { Self::InputNotifyForumTopic(Box::new(v)) }
}
impl From<crate::types::InputNotifyCommunity> for InputNotifyPeer {
    fn from(v: crate::types::InputNotifyCommunity) -> Self { Self::InputNotifyCommunity(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPasskeyCredential {
    InputPasskeyCredentialPublicKey(Box<crate::types::InputPasskeyCredentialPublicKey>),
}
impl crate::Serializable for InputPasskeyCredential {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPasskeyCredentialPublicKey(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPasskeyCredential {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3c27b78f => Ok(Self::InputPasskeyCredentialPublicKey(Box::new(<crate::types::InputPasskeyCredentialPublicKey>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPasskeyCredentialPublicKey> for InputPasskeyCredential {
    fn from(v: crate::types::InputPasskeyCredentialPublicKey) -> Self { Self::InputPasskeyCredentialPublicKey(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPasskeyResponse {
    InputPasskeyResponseRegister(Box<crate::types::InputPasskeyResponseRegister>),
    InputPasskeyResponseLogin(Box<crate::types::InputPasskeyResponseLogin>),
}
impl crate::Serializable for InputPasskeyResponse {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPasskeyResponseRegister(v) => v.serialize(buf),
            Self::InputPasskeyResponseLogin(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPasskeyResponse {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3e63935c => Ok(Self::InputPasskeyResponseRegister(Box::new(<crate::types::InputPasskeyResponseRegister>::deserialize(buf)?))),
            0xc31fc14a => Ok(Self::InputPasskeyResponseLogin(Box::new(<crate::types::InputPasskeyResponseLogin>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPasskeyResponseRegister> for InputPasskeyResponse {
    fn from(v: crate::types::InputPasskeyResponseRegister) -> Self { Self::InputPasskeyResponseRegister(Box::new(v)) }
}
impl From<crate::types::InputPasskeyResponseLogin> for InputPasskeyResponse {
    fn from(v: crate::types::InputPasskeyResponseLogin) -> Self { Self::InputPasskeyResponseLogin(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPaymentCredentials {
    InputPaymentCredentialsSaved(Box<crate::types::InputPaymentCredentialsSaved>),
    InputPaymentCredentials(Box<crate::types::InputPaymentCredentials>),
    InputPaymentCredentialsApplePay(Box<crate::types::InputPaymentCredentialsApplePay>),
    InputPaymentCredentialsGooglePay(Box<crate::types::InputPaymentCredentialsGooglePay>),
}
impl crate::Serializable for InputPaymentCredentials {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPaymentCredentialsSaved(v) => v.serialize(buf),
            Self::InputPaymentCredentials(v) => v.serialize(buf),
            Self::InputPaymentCredentialsApplePay(v) => v.serialize(buf),
            Self::InputPaymentCredentialsGooglePay(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPaymentCredentials {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc10eb2cf => Ok(Self::InputPaymentCredentialsSaved(Box::new(<crate::types::InputPaymentCredentialsSaved>::deserialize(buf)?))),
            0x3417d728 => Ok(Self::InputPaymentCredentials(Box::new(<crate::types::InputPaymentCredentials>::deserialize(buf)?))),
            0x0aa1c39f => Ok(Self::InputPaymentCredentialsApplePay(Box::new(<crate::types::InputPaymentCredentialsApplePay>::deserialize(buf)?))),
            0x8ac32801 => Ok(Self::InputPaymentCredentialsGooglePay(Box::new(<crate::types::InputPaymentCredentialsGooglePay>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPaymentCredentialsSaved> for InputPaymentCredentials {
    fn from(v: crate::types::InputPaymentCredentialsSaved) -> Self { Self::InputPaymentCredentialsSaved(Box::new(v)) }
}
impl From<crate::types::InputPaymentCredentials> for InputPaymentCredentials {
    fn from(v: crate::types::InputPaymentCredentials) -> Self { Self::InputPaymentCredentials(Box::new(v)) }
}
impl From<crate::types::InputPaymentCredentialsApplePay> for InputPaymentCredentials {
    fn from(v: crate::types::InputPaymentCredentialsApplePay) -> Self { Self::InputPaymentCredentialsApplePay(Box::new(v)) }
}
impl From<crate::types::InputPaymentCredentialsGooglePay> for InputPaymentCredentials {
    fn from(v: crate::types::InputPaymentCredentialsGooglePay) -> Self { Self::InputPaymentCredentialsGooglePay(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPeer {
    InputPeerEmpty,
    InputPeerSelf,
    InputPeerChat(Box<crate::types::InputPeerChat>),
    InputPeerUser(Box<crate::types::InputPeerUser>),
    InputPeerChannel(Box<crate::types::InputPeerChannel>),
    InputPeerUserFromMessage(Box<crate::types::InputPeerUserFromMessage>),
    InputPeerChannelFromMessage(Box<crate::types::InputPeerChannelFromMessage>),
}
impl crate::Serializable for InputPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPeerEmpty => 0x7f3b18eau32.serialize(buf),
            Self::InputPeerSelf => 0x7da07ec9u32.serialize(buf),
            Self::InputPeerChat(v) => v.serialize(buf),
            Self::InputPeerUser(v) => v.serialize(buf),
            Self::InputPeerChannel(v) => v.serialize(buf),
            Self::InputPeerUserFromMessage(v) => v.serialize(buf),
            Self::InputPeerChannelFromMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7f3b18ea => Ok(Self::InputPeerEmpty),
            0x7da07ec9 => Ok(Self::InputPeerSelf),
            0x35a95cb9 => Ok(Self::InputPeerChat(Box::new(<crate::types::InputPeerChat>::deserialize(buf)?))),
            0xdde8a54c => Ok(Self::InputPeerUser(Box::new(<crate::types::InputPeerUser>::deserialize(buf)?))),
            0x27bcbbfc => Ok(Self::InputPeerChannel(Box::new(<crate::types::InputPeerChannel>::deserialize(buf)?))),
            0xa87b0a1c => Ok(Self::InputPeerUserFromMessage(Box::new(<crate::types::InputPeerUserFromMessage>::deserialize(buf)?))),
            0xbd2a0840 => Ok(Self::InputPeerChannelFromMessage(Box::new(<crate::types::InputPeerChannelFromMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPeerEmpty> for InputPeer {
    fn from(_: crate::types::InputPeerEmpty) -> Self { Self::InputPeerEmpty }
}
impl From<crate::types::InputPeerSelf> for InputPeer {
    fn from(_: crate::types::InputPeerSelf) -> Self { Self::InputPeerSelf }
}
impl From<crate::types::InputPeerChat> for InputPeer {
    fn from(v: crate::types::InputPeerChat) -> Self { Self::InputPeerChat(Box::new(v)) }
}
impl From<crate::types::InputPeerUser> for InputPeer {
    fn from(v: crate::types::InputPeerUser) -> Self { Self::InputPeerUser(Box::new(v)) }
}
impl From<crate::types::InputPeerChannel> for InputPeer {
    fn from(v: crate::types::InputPeerChannel) -> Self { Self::InputPeerChannel(Box::new(v)) }
}
impl From<crate::types::InputPeerUserFromMessage> for InputPeer {
    fn from(v: crate::types::InputPeerUserFromMessage) -> Self { Self::InputPeerUserFromMessage(Box::new(v)) }
}
impl From<crate::types::InputPeerChannelFromMessage> for InputPeer {
    fn from(v: crate::types::InputPeerChannelFromMessage) -> Self { Self::InputPeerChannelFromMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPeerNotifySettings {
    InputPeerNotifySettings(Box<crate::types::InputPeerNotifySettings>),
}
impl crate::Serializable for InputPeerNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPeerNotifySettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPeerNotifySettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcacb6ae2 => Ok(Self::InputPeerNotifySettings(Box::new(<crate::types::InputPeerNotifySettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPeerNotifySettings> for InputPeerNotifySettings {
    fn from(v: crate::types::InputPeerNotifySettings) -> Self { Self::InputPeerNotifySettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPhoneCall {
    InputPhoneCall(Box<crate::types::InputPhoneCall>),
}
impl crate::Serializable for InputPhoneCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPhoneCall(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPhoneCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1e36fded => Ok(Self::InputPhoneCall(Box::new(<crate::types::InputPhoneCall>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPhoneCall> for InputPhoneCall {
    fn from(v: crate::types::InputPhoneCall) -> Self { Self::InputPhoneCall(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPhoto {
    InputPhotoEmpty,
    InputPhoto(Box<crate::types::InputPhoto>),
}
impl crate::Serializable for InputPhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPhotoEmpty => 0x1cd7bf0du32.serialize(buf),
            Self::InputPhoto(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPhoto {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1cd7bf0d => Ok(Self::InputPhotoEmpty),
            0x3bb3b94a => Ok(Self::InputPhoto(Box::new(<crate::types::InputPhoto>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPhotoEmpty> for InputPhoto {
    fn from(_: crate::types::InputPhotoEmpty) -> Self { Self::InputPhotoEmpty }
}
impl From<crate::types::InputPhoto> for InputPhoto {
    fn from(v: crate::types::InputPhoto) -> Self { Self::InputPhoto(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPrivacyKey {
    InputPrivacyKeyStatusTimestamp,
    InputPrivacyKeyChatInvite,
    InputPrivacyKeyPhoneCall,
    InputPrivacyKeyPhoneP2P,
    InputPrivacyKeyForwards,
    InputPrivacyKeyProfilePhoto,
    InputPrivacyKeyPhoneNumber,
    InputPrivacyKeyAddedByPhone,
    InputPrivacyKeyVoiceMessages,
    InputPrivacyKeyAbout,
    InputPrivacyKeyBirthday,
    InputPrivacyKeyStarGiftsAutoSave,
    InputPrivacyKeyNoPaidMessages,
    InputPrivacyKeySavedMusic,
}
impl crate::Serializable for InputPrivacyKey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPrivacyKeyStatusTimestamp => 0x4f96cb18u32.serialize(buf),
            Self::InputPrivacyKeyChatInvite => 0xbdfb0426u32.serialize(buf),
            Self::InputPrivacyKeyPhoneCall => 0xfabadc5fu32.serialize(buf),
            Self::InputPrivacyKeyPhoneP2P => 0xdb9e70d2u32.serialize(buf),
            Self::InputPrivacyKeyForwards => 0xa4dd4c08u32.serialize(buf),
            Self::InputPrivacyKeyProfilePhoto => 0x5719baccu32.serialize(buf),
            Self::InputPrivacyKeyPhoneNumber => 0x0352dafau32.serialize(buf),
            Self::InputPrivacyKeyAddedByPhone => 0xd1219bddu32.serialize(buf),
            Self::InputPrivacyKeyVoiceMessages => 0xaee69d68u32.serialize(buf),
            Self::InputPrivacyKeyAbout => 0x3823cc40u32.serialize(buf),
            Self::InputPrivacyKeyBirthday => 0xd65a11ccu32.serialize(buf),
            Self::InputPrivacyKeyStarGiftsAutoSave => 0xe1732341u32.serialize(buf),
            Self::InputPrivacyKeyNoPaidMessages => 0xbdc597b4u32.serialize(buf),
            Self::InputPrivacyKeySavedMusic => 0x4dbe9226u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPrivacyKey {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4f96cb18 => Ok(Self::InputPrivacyKeyStatusTimestamp),
            0xbdfb0426 => Ok(Self::InputPrivacyKeyChatInvite),
            0xfabadc5f => Ok(Self::InputPrivacyKeyPhoneCall),
            0xdb9e70d2 => Ok(Self::InputPrivacyKeyPhoneP2P),
            0xa4dd4c08 => Ok(Self::InputPrivacyKeyForwards),
            0x5719bacc => Ok(Self::InputPrivacyKeyProfilePhoto),
            0x0352dafa => Ok(Self::InputPrivacyKeyPhoneNumber),
            0xd1219bdd => Ok(Self::InputPrivacyKeyAddedByPhone),
            0xaee69d68 => Ok(Self::InputPrivacyKeyVoiceMessages),
            0x3823cc40 => Ok(Self::InputPrivacyKeyAbout),
            0xd65a11cc => Ok(Self::InputPrivacyKeyBirthday),
            0xe1732341 => Ok(Self::InputPrivacyKeyStarGiftsAutoSave),
            0xbdc597b4 => Ok(Self::InputPrivacyKeyNoPaidMessages),
            0x4dbe9226 => Ok(Self::InputPrivacyKeySavedMusic),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPrivacyKeyStatusTimestamp> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyStatusTimestamp) -> Self { Self::InputPrivacyKeyStatusTimestamp }
}
impl From<crate::types::InputPrivacyKeyChatInvite> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyChatInvite) -> Self { Self::InputPrivacyKeyChatInvite }
}
impl From<crate::types::InputPrivacyKeyPhoneCall> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyPhoneCall) -> Self { Self::InputPrivacyKeyPhoneCall }
}
impl From<crate::types::InputPrivacyKeyPhoneP2P> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyPhoneP2P) -> Self { Self::InputPrivacyKeyPhoneP2P }
}
impl From<crate::types::InputPrivacyKeyForwards> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyForwards) -> Self { Self::InputPrivacyKeyForwards }
}
impl From<crate::types::InputPrivacyKeyProfilePhoto> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyProfilePhoto) -> Self { Self::InputPrivacyKeyProfilePhoto }
}
impl From<crate::types::InputPrivacyKeyPhoneNumber> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyPhoneNumber) -> Self { Self::InputPrivacyKeyPhoneNumber }
}
impl From<crate::types::InputPrivacyKeyAddedByPhone> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyAddedByPhone) -> Self { Self::InputPrivacyKeyAddedByPhone }
}
impl From<crate::types::InputPrivacyKeyVoiceMessages> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyVoiceMessages) -> Self { Self::InputPrivacyKeyVoiceMessages }
}
impl From<crate::types::InputPrivacyKeyAbout> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyAbout) -> Self { Self::InputPrivacyKeyAbout }
}
impl From<crate::types::InputPrivacyKeyBirthday> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyBirthday) -> Self { Self::InputPrivacyKeyBirthday }
}
impl From<crate::types::InputPrivacyKeyStarGiftsAutoSave> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyStarGiftsAutoSave) -> Self { Self::InputPrivacyKeyStarGiftsAutoSave }
}
impl From<crate::types::InputPrivacyKeyNoPaidMessages> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeyNoPaidMessages) -> Self { Self::InputPrivacyKeyNoPaidMessages }
}
impl From<crate::types::InputPrivacyKeySavedMusic> for InputPrivacyKey {
    fn from(_: crate::types::InputPrivacyKeySavedMusic) -> Self { Self::InputPrivacyKeySavedMusic }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputPrivacyRule {
    InputPrivacyValueAllowContacts,
    InputPrivacyValueAllowAll,
    InputPrivacyValueAllowUsers(Box<crate::types::InputPrivacyValueAllowUsers>),
    InputPrivacyValueDisallowContacts,
    InputPrivacyValueDisallowAll,
    InputPrivacyValueDisallowUsers(Box<crate::types::InputPrivacyValueDisallowUsers>),
    InputPrivacyValueAllowChatParticipants(Box<crate::types::InputPrivacyValueAllowChatParticipants>),
    InputPrivacyValueDisallowChatParticipants(Box<crate::types::InputPrivacyValueDisallowChatParticipants>),
    InputPrivacyValueAllowCloseFriends,
    InputPrivacyValueAllowPremium,
    InputPrivacyValueAllowBots,
    InputPrivacyValueDisallowBots,
}
impl crate::Serializable for InputPrivacyRule {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputPrivacyValueAllowContacts => 0x0d09e07bu32.serialize(buf),
            Self::InputPrivacyValueAllowAll => 0x184b35ceu32.serialize(buf),
            Self::InputPrivacyValueAllowUsers(v) => v.serialize(buf),
            Self::InputPrivacyValueDisallowContacts => 0x0ba52007u32.serialize(buf),
            Self::InputPrivacyValueDisallowAll => 0xd66b66c9u32.serialize(buf),
            Self::InputPrivacyValueDisallowUsers(v) => v.serialize(buf),
            Self::InputPrivacyValueAllowChatParticipants(v) => v.serialize(buf),
            Self::InputPrivacyValueDisallowChatParticipants(v) => v.serialize(buf),
            Self::InputPrivacyValueAllowCloseFriends => 0x2f453e49u32.serialize(buf),
            Self::InputPrivacyValueAllowPremium => 0x77cdc9f1u32.serialize(buf),
            Self::InputPrivacyValueAllowBots => 0x5a4fcce5u32.serialize(buf),
            Self::InputPrivacyValueDisallowBots => 0xc4e57915u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputPrivacyRule {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0d09e07b => Ok(Self::InputPrivacyValueAllowContacts),
            0x184b35ce => Ok(Self::InputPrivacyValueAllowAll),
            0x131cc67f => Ok(Self::InputPrivacyValueAllowUsers(Box::new(<crate::types::InputPrivacyValueAllowUsers>::deserialize(buf)?))),
            0x0ba52007 => Ok(Self::InputPrivacyValueDisallowContacts),
            0xd66b66c9 => Ok(Self::InputPrivacyValueDisallowAll),
            0x90110467 => Ok(Self::InputPrivacyValueDisallowUsers(Box::new(<crate::types::InputPrivacyValueDisallowUsers>::deserialize(buf)?))),
            0x840649cf => Ok(Self::InputPrivacyValueAllowChatParticipants(Box::new(<crate::types::InputPrivacyValueAllowChatParticipants>::deserialize(buf)?))),
            0xe94f0f86 => Ok(Self::InputPrivacyValueDisallowChatParticipants(Box::new(<crate::types::InputPrivacyValueDisallowChatParticipants>::deserialize(buf)?))),
            0x2f453e49 => Ok(Self::InputPrivacyValueAllowCloseFriends),
            0x77cdc9f1 => Ok(Self::InputPrivacyValueAllowPremium),
            0x5a4fcce5 => Ok(Self::InputPrivacyValueAllowBots),
            0xc4e57915 => Ok(Self::InputPrivacyValueDisallowBots),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputPrivacyValueAllowContacts> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueAllowContacts) -> Self { Self::InputPrivacyValueAllowContacts }
}
impl From<crate::types::InputPrivacyValueAllowAll> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueAllowAll) -> Self { Self::InputPrivacyValueAllowAll }
}
impl From<crate::types::InputPrivacyValueAllowUsers> for InputPrivacyRule {
    fn from(v: crate::types::InputPrivacyValueAllowUsers) -> Self { Self::InputPrivacyValueAllowUsers(Box::new(v)) }
}
impl From<crate::types::InputPrivacyValueDisallowContacts> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueDisallowContacts) -> Self { Self::InputPrivacyValueDisallowContacts }
}
impl From<crate::types::InputPrivacyValueDisallowAll> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueDisallowAll) -> Self { Self::InputPrivacyValueDisallowAll }
}
impl From<crate::types::InputPrivacyValueDisallowUsers> for InputPrivacyRule {
    fn from(v: crate::types::InputPrivacyValueDisallowUsers) -> Self { Self::InputPrivacyValueDisallowUsers(Box::new(v)) }
}
impl From<crate::types::InputPrivacyValueAllowChatParticipants> for InputPrivacyRule {
    fn from(v: crate::types::InputPrivacyValueAllowChatParticipants) -> Self { Self::InputPrivacyValueAllowChatParticipants(Box::new(v)) }
}
impl From<crate::types::InputPrivacyValueDisallowChatParticipants> for InputPrivacyRule {
    fn from(v: crate::types::InputPrivacyValueDisallowChatParticipants) -> Self { Self::InputPrivacyValueDisallowChatParticipants(Box::new(v)) }
}
impl From<crate::types::InputPrivacyValueAllowCloseFriends> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueAllowCloseFriends) -> Self { Self::InputPrivacyValueAllowCloseFriends }
}
impl From<crate::types::InputPrivacyValueAllowPremium> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueAllowPremium) -> Self { Self::InputPrivacyValueAllowPremium }
}
impl From<crate::types::InputPrivacyValueAllowBots> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueAllowBots) -> Self { Self::InputPrivacyValueAllowBots }
}
impl From<crate::types::InputPrivacyValueDisallowBots> for InputPrivacyRule {
    fn from(_: crate::types::InputPrivacyValueDisallowBots) -> Self { Self::InputPrivacyValueDisallowBots }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputQuickReplyShortcut {
    InputQuickReplyShortcut(Box<crate::types::InputQuickReplyShortcut>),
    InputQuickReplyShortcutId(Box<crate::types::InputQuickReplyShortcutId>),
}
impl crate::Serializable for InputQuickReplyShortcut {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputQuickReplyShortcut(v) => v.serialize(buf),
            Self::InputQuickReplyShortcutId(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputQuickReplyShortcut {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x24596d41 => Ok(Self::InputQuickReplyShortcut(Box::new(<crate::types::InputQuickReplyShortcut>::deserialize(buf)?))),
            0x01190cf1 => Ok(Self::InputQuickReplyShortcutId(Box::new(<crate::types::InputQuickReplyShortcutId>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputQuickReplyShortcut> for InputQuickReplyShortcut {
    fn from(v: crate::types::InputQuickReplyShortcut) -> Self { Self::InputQuickReplyShortcut(Box::new(v)) }
}
impl From<crate::types::InputQuickReplyShortcutId> for InputQuickReplyShortcut {
    fn from(v: crate::types::InputQuickReplyShortcutId) -> Self { Self::InputQuickReplyShortcutId(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputReplyTo {
    InputReplyToMessage(Box<crate::types::InputReplyToMessage>),
    InputReplyToStory(Box<crate::types::InputReplyToStory>),
    InputReplyToMonoForum(Box<crate::types::InputReplyToMonoForum>),
    InputReplyToEphemeralMessage(Box<crate::types::InputReplyToEphemeralMessage>),
}
impl crate::Serializable for InputReplyTo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputReplyToMessage(v) => v.serialize(buf),
            Self::InputReplyToStory(v) => v.serialize(buf),
            Self::InputReplyToMonoForum(v) => v.serialize(buf),
            Self::InputReplyToEphemeralMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputReplyTo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x75c1ad70 => Ok(Self::InputReplyToMessage(Box::new(<crate::types::InputReplyToMessage>::deserialize(buf)?))),
            0x5881323a => Ok(Self::InputReplyToStory(Box::new(<crate::types::InputReplyToStory>::deserialize(buf)?))),
            0x69d66c45 => Ok(Self::InputReplyToMonoForum(Box::new(<crate::types::InputReplyToMonoForum>::deserialize(buf)?))),
            0x4119b95e => Ok(Self::InputReplyToEphemeralMessage(Box::new(<crate::types::InputReplyToEphemeralMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputReplyToMessage> for InputReplyTo {
    fn from(v: crate::types::InputReplyToMessage) -> Self { Self::InputReplyToMessage(Box::new(v)) }
}
impl From<crate::types::InputReplyToStory> for InputReplyTo {
    fn from(v: crate::types::InputReplyToStory) -> Self { Self::InputReplyToStory(Box::new(v)) }
}
impl From<crate::types::InputReplyToMonoForum> for InputReplyTo {
    fn from(v: crate::types::InputReplyToMonoForum) -> Self { Self::InputReplyToMonoForum(Box::new(v)) }
}
impl From<crate::types::InputReplyToEphemeralMessage> for InputReplyTo {
    fn from(v: crate::types::InputReplyToEphemeralMessage) -> Self { Self::InputReplyToEphemeralMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputRichFile {
    InputRichFilePhoto(Box<crate::types::InputRichFilePhoto>),
    InputRichFileDocument(Box<crate::types::InputRichFileDocument>),
}
impl crate::Serializable for InputRichFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputRichFilePhoto(v) => v.serialize(buf),
            Self::InputRichFileDocument(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputRichFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9b00622b => Ok(Self::InputRichFilePhoto(Box::new(<crate::types::InputRichFilePhoto>::deserialize(buf)?))),
            0x83281dbd => Ok(Self::InputRichFileDocument(Box::new(<crate::types::InputRichFileDocument>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputRichFilePhoto> for InputRichFile {
    fn from(v: crate::types::InputRichFilePhoto) -> Self { Self::InputRichFilePhoto(Box::new(v)) }
}
impl From<crate::types::InputRichFileDocument> for InputRichFile {
    fn from(v: crate::types::InputRichFileDocument) -> Self { Self::InputRichFileDocument(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputRichMessage {
    InputRichMessage(Box<crate::types::InputRichMessage>),
    InputRichMessageHTML(Box<crate::types::InputRichMessageHTML>),
    InputRichMessageMarkdown(Box<crate::types::InputRichMessageMarkdown>),
}
impl crate::Serializable for InputRichMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputRichMessage(v) => v.serialize(buf),
            Self::InputRichMessageHTML(v) => v.serialize(buf),
            Self::InputRichMessageMarkdown(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputRichMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe4c449fc => Ok(Self::InputRichMessage(Box::new(<crate::types::InputRichMessage>::deserialize(buf)?))),
            0xdacb836a => Ok(Self::InputRichMessageHTML(Box::new(<crate::types::InputRichMessageHTML>::deserialize(buf)?))),
            0x004b572c => Ok(Self::InputRichMessageMarkdown(Box::new(<crate::types::InputRichMessageMarkdown>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputRichMessage> for InputRichMessage {
    fn from(v: crate::types::InputRichMessage) -> Self { Self::InputRichMessage(Box::new(v)) }
}
impl From<crate::types::InputRichMessageHTML> for InputRichMessage {
    fn from(v: crate::types::InputRichMessageHTML) -> Self { Self::InputRichMessageHTML(Box::new(v)) }
}
impl From<crate::types::InputRichMessageMarkdown> for InputRichMessage {
    fn from(v: crate::types::InputRichMessageMarkdown) -> Self { Self::InputRichMessageMarkdown(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSavedStarGift {
    InputSavedStarGiftUser(Box<crate::types::InputSavedStarGiftUser>),
    InputSavedStarGiftChat(Box<crate::types::InputSavedStarGiftChat>),
    InputSavedStarGiftSlug(Box<crate::types::InputSavedStarGiftSlug>),
}
impl crate::Serializable for InputSavedStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputSavedStarGiftUser(v) => v.serialize(buf),
            Self::InputSavedStarGiftChat(v) => v.serialize(buf),
            Self::InputSavedStarGiftSlug(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputSavedStarGift {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x69279795 => Ok(Self::InputSavedStarGiftUser(Box::new(<crate::types::InputSavedStarGiftUser>::deserialize(buf)?))),
            0xf101aa7f => Ok(Self::InputSavedStarGiftChat(Box::new(<crate::types::InputSavedStarGiftChat>::deserialize(buf)?))),
            0x2085c238 => Ok(Self::InputSavedStarGiftSlug(Box::new(<crate::types::InputSavedStarGiftSlug>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputSavedStarGiftUser> for InputSavedStarGift {
    fn from(v: crate::types::InputSavedStarGiftUser) -> Self { Self::InputSavedStarGiftUser(Box::new(v)) }
}
impl From<crate::types::InputSavedStarGiftChat> for InputSavedStarGift {
    fn from(v: crate::types::InputSavedStarGiftChat) -> Self { Self::InputSavedStarGiftChat(Box::new(v)) }
}
impl From<crate::types::InputSavedStarGiftSlug> for InputSavedStarGift {
    fn from(v: crate::types::InputSavedStarGiftSlug) -> Self { Self::InputSavedStarGiftSlug(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSecureFile {
    InputSecureFileUploaded(Box<crate::types::InputSecureFileUploaded>),
    InputSecureFile(Box<crate::types::InputSecureFile>),
}
impl crate::Serializable for InputSecureFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputSecureFileUploaded(v) => v.serialize(buf),
            Self::InputSecureFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputSecureFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3334b0f0 => Ok(Self::InputSecureFileUploaded(Box::new(<crate::types::InputSecureFileUploaded>::deserialize(buf)?))),
            0x5367e5be => Ok(Self::InputSecureFile(Box::new(<crate::types::InputSecureFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputSecureFileUploaded> for InputSecureFile {
    fn from(v: crate::types::InputSecureFileUploaded) -> Self { Self::InputSecureFileUploaded(Box::new(v)) }
}
impl From<crate::types::InputSecureFile> for InputSecureFile {
    fn from(v: crate::types::InputSecureFile) -> Self { Self::InputSecureFile(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSecureValue {
    InputSecureValue(Box<crate::types::InputSecureValue>),
}
impl crate::Serializable for InputSecureValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputSecureValue(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputSecureValue {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdb21d0a7 => Ok(Self::InputSecureValue(Box::new(<crate::types::InputSecureValue>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputSecureValue> for InputSecureValue {
    fn from(v: crate::types::InputSecureValue) -> Self { Self::InputSecureValue(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSimBindDiagnosticEvent {
    InputSimBindDiagnosticEvent(Box<crate::types::InputSimBindDiagnosticEvent>),
}
impl crate::Serializable for InputSimBindDiagnosticEvent {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputSimBindDiagnosticEvent(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputSimBindDiagnosticEvent {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xca57b6f6 => Ok(Self::InputSimBindDiagnosticEvent(Box::new(<crate::types::InputSimBindDiagnosticEvent>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputSimBindDiagnosticEvent> for InputSimBindDiagnosticEvent {
    fn from(v: crate::types::InputSimBindDiagnosticEvent) -> Self { Self::InputSimBindDiagnosticEvent(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSimBindDiagnosticSubscription {
    InputSimBindDiagnosticSubscription(Box<crate::types::InputSimBindDiagnosticSubscription>),
}
impl crate::Serializable for InputSimBindDiagnosticSubscription {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputSimBindDiagnosticSubscription(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputSimBindDiagnosticSubscription {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x24ece61c => Ok(Self::InputSimBindDiagnosticSubscription(Box::new(<crate::types::InputSimBindDiagnosticSubscription>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputSimBindDiagnosticSubscription> for InputSimBindDiagnosticSubscription {
    fn from(v: crate::types::InputSimBindDiagnosticSubscription) -> Self { Self::InputSimBindDiagnosticSubscription(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSimInfo {
    InputSimInfo(Box<crate::types::InputSimInfo>),
}
impl crate::Serializable for InputSimInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputSimInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputSimInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xaa73cfff => Ok(Self::InputSimInfo(Box::new(<crate::types::InputSimInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputSimInfo> for InputSimInfo {
    fn from(v: crate::types::InputSimInfo) -> Self { Self::InputSimInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputSingleMedia {
    InputSingleMedia(Box<crate::types::InputSingleMedia>),
}
impl crate::Serializable for InputSingleMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputSingleMedia(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputSingleMedia {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1cc6e91f => Ok(Self::InputSingleMedia(Box::new(<crate::types::InputSingleMedia>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputSingleMedia> for InputSingleMedia {
    fn from(v: crate::types::InputSingleMedia) -> Self { Self::InputSingleMedia(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputStarGiftAuction {
    InputStarGiftAuction(Box<crate::types::InputStarGiftAuction>),
    InputStarGiftAuctionSlug(Box<crate::types::InputStarGiftAuctionSlug>),
}
impl crate::Serializable for InputStarGiftAuction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputStarGiftAuction(v) => v.serialize(buf),
            Self::InputStarGiftAuctionSlug(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputStarGiftAuction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x02e16c98 => Ok(Self::InputStarGiftAuction(Box::new(<crate::types::InputStarGiftAuction>::deserialize(buf)?))),
            0x7ab58308 => Ok(Self::InputStarGiftAuctionSlug(Box::new(<crate::types::InputStarGiftAuctionSlug>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputStarGiftAuction> for InputStarGiftAuction {
    fn from(v: crate::types::InputStarGiftAuction) -> Self { Self::InputStarGiftAuction(Box::new(v)) }
}
impl From<crate::types::InputStarGiftAuctionSlug> for InputStarGiftAuction {
    fn from(v: crate::types::InputStarGiftAuctionSlug) -> Self { Self::InputStarGiftAuctionSlug(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputStarsTransaction {
    InputStarsTransaction(Box<crate::types::InputStarsTransaction>),
}
impl crate::Serializable for InputStarsTransaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputStarsTransaction(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputStarsTransaction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x206ae6d1 => Ok(Self::InputStarsTransaction(Box::new(<crate::types::InputStarsTransaction>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputStarsTransaction> for InputStarsTransaction {
    fn from(v: crate::types::InputStarsTransaction) -> Self { Self::InputStarsTransaction(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputStickerSet {
    InputStickerSetEmpty,
    InputStickerSetID(Box<crate::types::InputStickerSetID>),
    InputStickerSetShortName(Box<crate::types::InputStickerSetShortName>),
    InputStickerSetAnimatedEmoji,
    InputStickerSetDice(Box<crate::types::InputStickerSetDice>),
    InputStickerSetAnimatedEmojiAnimations,
    InputStickerSetPremiumGifts,
    InputStickerSetEmojiGenericAnimations,
    InputStickerSetEmojiDefaultStatuses,
    InputStickerSetEmojiDefaultTopicIcons,
    InputStickerSetEmojiChannelDefaultStatuses,
    InputStickerSetTonGifts,
}
impl crate::Serializable for InputStickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputStickerSetEmpty => 0xffb62b95u32.serialize(buf),
            Self::InputStickerSetID(v) => v.serialize(buf),
            Self::InputStickerSetShortName(v) => v.serialize(buf),
            Self::InputStickerSetAnimatedEmoji => 0x028703c8u32.serialize(buf),
            Self::InputStickerSetDice(v) => v.serialize(buf),
            Self::InputStickerSetAnimatedEmojiAnimations => 0x0cde3739u32.serialize(buf),
            Self::InputStickerSetPremiumGifts => 0xc88b3b02u32.serialize(buf),
            Self::InputStickerSetEmojiGenericAnimations => 0x04c4d4ceu32.serialize(buf),
            Self::InputStickerSetEmojiDefaultStatuses => 0x29d0f5eeu32.serialize(buf),
            Self::InputStickerSetEmojiDefaultTopicIcons => 0x44c1f8e9u32.serialize(buf),
            Self::InputStickerSetEmojiChannelDefaultStatuses => 0x49748553u32.serialize(buf),
            Self::InputStickerSetTonGifts => 0x1cf671a0u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputStickerSet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xffb62b95 => Ok(Self::InputStickerSetEmpty),
            0x9de7a269 => Ok(Self::InputStickerSetID(Box::new(<crate::types::InputStickerSetID>::deserialize(buf)?))),
            0x861cc8a0 => Ok(Self::InputStickerSetShortName(Box::new(<crate::types::InputStickerSetShortName>::deserialize(buf)?))),
            0x028703c8 => Ok(Self::InputStickerSetAnimatedEmoji),
            0xe67f520e => Ok(Self::InputStickerSetDice(Box::new(<crate::types::InputStickerSetDice>::deserialize(buf)?))),
            0x0cde3739 => Ok(Self::InputStickerSetAnimatedEmojiAnimations),
            0xc88b3b02 => Ok(Self::InputStickerSetPremiumGifts),
            0x04c4d4ce => Ok(Self::InputStickerSetEmojiGenericAnimations),
            0x29d0f5ee => Ok(Self::InputStickerSetEmojiDefaultStatuses),
            0x44c1f8e9 => Ok(Self::InputStickerSetEmojiDefaultTopicIcons),
            0x49748553 => Ok(Self::InputStickerSetEmojiChannelDefaultStatuses),
            0x1cf671a0 => Ok(Self::InputStickerSetTonGifts),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputStickerSetEmpty> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetEmpty) -> Self { Self::InputStickerSetEmpty }
}
impl From<crate::types::InputStickerSetID> for InputStickerSet {
    fn from(v: crate::types::InputStickerSetID) -> Self { Self::InputStickerSetID(Box::new(v)) }
}
impl From<crate::types::InputStickerSetShortName> for InputStickerSet {
    fn from(v: crate::types::InputStickerSetShortName) -> Self { Self::InputStickerSetShortName(Box::new(v)) }
}
impl From<crate::types::InputStickerSetAnimatedEmoji> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetAnimatedEmoji) -> Self { Self::InputStickerSetAnimatedEmoji }
}
impl From<crate::types::InputStickerSetDice> for InputStickerSet {
    fn from(v: crate::types::InputStickerSetDice) -> Self { Self::InputStickerSetDice(Box::new(v)) }
}
impl From<crate::types::InputStickerSetAnimatedEmojiAnimations> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetAnimatedEmojiAnimations) -> Self { Self::InputStickerSetAnimatedEmojiAnimations }
}
impl From<crate::types::InputStickerSetPremiumGifts> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetPremiumGifts) -> Self { Self::InputStickerSetPremiumGifts }
}
impl From<crate::types::InputStickerSetEmojiGenericAnimations> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetEmojiGenericAnimations) -> Self { Self::InputStickerSetEmojiGenericAnimations }
}
impl From<crate::types::InputStickerSetEmojiDefaultStatuses> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetEmojiDefaultStatuses) -> Self { Self::InputStickerSetEmojiDefaultStatuses }
}
impl From<crate::types::InputStickerSetEmojiDefaultTopicIcons> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetEmojiDefaultTopicIcons) -> Self { Self::InputStickerSetEmojiDefaultTopicIcons }
}
impl From<crate::types::InputStickerSetEmojiChannelDefaultStatuses> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetEmojiChannelDefaultStatuses) -> Self { Self::InputStickerSetEmojiChannelDefaultStatuses }
}
impl From<crate::types::InputStickerSetTonGifts> for InputStickerSet {
    fn from(_: crate::types::InputStickerSetTonGifts) -> Self { Self::InputStickerSetTonGifts }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputStickerSetItem {
    InputStickerSetItem(Box<crate::types::InputStickerSetItem>),
}
impl crate::Serializable for InputStickerSetItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputStickerSetItem(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputStickerSetItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x32da9e9c => Ok(Self::InputStickerSetItem(Box::new(<crate::types::InputStickerSetItem>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputStickerSetItem> for InputStickerSetItem {
    fn from(v: crate::types::InputStickerSetItem) -> Self { Self::InputStickerSetItem(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputStickeredMedia {
    InputStickeredMediaPhoto(Box<crate::types::InputStickeredMediaPhoto>),
    InputStickeredMediaDocument(Box<crate::types::InputStickeredMediaDocument>),
}
impl crate::Serializable for InputStickeredMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputStickeredMediaPhoto(v) => v.serialize(buf),
            Self::InputStickeredMediaDocument(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputStickeredMedia {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4a992157 => Ok(Self::InputStickeredMediaPhoto(Box::new(<crate::types::InputStickeredMediaPhoto>::deserialize(buf)?))),
            0x0438865b => Ok(Self::InputStickeredMediaDocument(Box::new(<crate::types::InputStickeredMediaDocument>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputStickeredMediaPhoto> for InputStickeredMedia {
    fn from(v: crate::types::InputStickeredMediaPhoto) -> Self { Self::InputStickeredMediaPhoto(Box::new(v)) }
}
impl From<crate::types::InputStickeredMediaDocument> for InputStickeredMedia {
    fn from(v: crate::types::InputStickeredMediaDocument) -> Self { Self::InputStickeredMediaDocument(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputStorePaymentPurpose {
    InputStorePaymentPremiumSubscription(Box<crate::types::InputStorePaymentPremiumSubscription>),
    InputStorePaymentGiftPremium(Box<crate::types::InputStorePaymentGiftPremium>),
    InputStorePaymentPremiumGiftCode(Box<crate::types::InputStorePaymentPremiumGiftCode>),
    InputStorePaymentPremiumGiveaway(Box<crate::types::InputStorePaymentPremiumGiveaway>),
    InputStorePaymentStarsTopup(Box<crate::types::InputStorePaymentStarsTopup>),
    InputStorePaymentStarsGift(Box<crate::types::InputStorePaymentStarsGift>),
    InputStorePaymentStarsGiveaway(Box<crate::types::InputStorePaymentStarsGiveaway>),
    InputStorePaymentAuthCode(Box<crate::types::InputStorePaymentAuthCode>),
}
impl crate::Serializable for InputStorePaymentPurpose {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputStorePaymentPremiumSubscription(v) => v.serialize(buf),
            Self::InputStorePaymentGiftPremium(v) => v.serialize(buf),
            Self::InputStorePaymentPremiumGiftCode(v) => v.serialize(buf),
            Self::InputStorePaymentPremiumGiveaway(v) => v.serialize(buf),
            Self::InputStorePaymentStarsTopup(v) => v.serialize(buf),
            Self::InputStorePaymentStarsGift(v) => v.serialize(buf),
            Self::InputStorePaymentStarsGiveaway(v) => v.serialize(buf),
            Self::InputStorePaymentAuthCode(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputStorePaymentPurpose {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa6751e66 => Ok(Self::InputStorePaymentPremiumSubscription(Box::new(<crate::types::InputStorePaymentPremiumSubscription>::deserialize(buf)?))),
            0x616f7fe8 => Ok(Self::InputStorePaymentGiftPremium(Box::new(<crate::types::InputStorePaymentGiftPremium>::deserialize(buf)?))),
            0xfb790393 => Ok(Self::InputStorePaymentPremiumGiftCode(Box::new(<crate::types::InputStorePaymentPremiumGiftCode>::deserialize(buf)?))),
            0x160544ca => Ok(Self::InputStorePaymentPremiumGiveaway(Box::new(<crate::types::InputStorePaymentPremiumGiveaway>::deserialize(buf)?))),
            0xf9a2a6cb => Ok(Self::InputStorePaymentStarsTopup(Box::new(<crate::types::InputStorePaymentStarsTopup>::deserialize(buf)?))),
            0x1d741ef7 => Ok(Self::InputStorePaymentStarsGift(Box::new(<crate::types::InputStorePaymentStarsGift>::deserialize(buf)?))),
            0x751f08fa => Ok(Self::InputStorePaymentStarsGiveaway(Box::new(<crate::types::InputStorePaymentStarsGiveaway>::deserialize(buf)?))),
            0x3fc18057 => Ok(Self::InputStorePaymentAuthCode(Box::new(<crate::types::InputStorePaymentAuthCode>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputStorePaymentPremiumSubscription> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentPremiumSubscription) -> Self { Self::InputStorePaymentPremiumSubscription(Box::new(v)) }
}
impl From<crate::types::InputStorePaymentGiftPremium> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentGiftPremium) -> Self { Self::InputStorePaymentGiftPremium(Box::new(v)) }
}
impl From<crate::types::InputStorePaymentPremiumGiftCode> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentPremiumGiftCode) -> Self { Self::InputStorePaymentPremiumGiftCode(Box::new(v)) }
}
impl From<crate::types::InputStorePaymentPremiumGiveaway> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentPremiumGiveaway) -> Self { Self::InputStorePaymentPremiumGiveaway(Box::new(v)) }
}
impl From<crate::types::InputStorePaymentStarsTopup> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentStarsTopup) -> Self { Self::InputStorePaymentStarsTopup(Box::new(v)) }
}
impl From<crate::types::InputStorePaymentStarsGift> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentStarsGift) -> Self { Self::InputStorePaymentStarsGift(Box::new(v)) }
}
impl From<crate::types::InputStorePaymentStarsGiveaway> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentStarsGiveaway) -> Self { Self::InputStorePaymentStarsGiveaway(Box::new(v)) }
}
impl From<crate::types::InputStorePaymentAuthCode> for InputStorePaymentPurpose {
    fn from(v: crate::types::InputStorePaymentAuthCode) -> Self { Self::InputStorePaymentAuthCode(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputTheme {
    InputTheme(Box<crate::types::InputTheme>),
    InputThemeSlug(Box<crate::types::InputThemeSlug>),
}
impl crate::Serializable for InputTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputTheme(v) => v.serialize(buf),
            Self::InputThemeSlug(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputTheme {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3c5693e9 => Ok(Self::InputTheme(Box::new(<crate::types::InputTheme>::deserialize(buf)?))),
            0xf5890df1 => Ok(Self::InputThemeSlug(Box::new(<crate::types::InputThemeSlug>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputTheme> for InputTheme {
    fn from(v: crate::types::InputTheme) -> Self { Self::InputTheme(Box::new(v)) }
}
impl From<crate::types::InputThemeSlug> for InputTheme {
    fn from(v: crate::types::InputThemeSlug) -> Self { Self::InputThemeSlug(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputThemeSettings {
    InputThemeSettings(Box<crate::types::InputThemeSettings>),
}
impl crate::Serializable for InputThemeSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputThemeSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputThemeSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8fde504f => Ok(Self::InputThemeSettings(Box::new(<crate::types::InputThemeSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputThemeSettings> for InputThemeSettings {
    fn from(v: crate::types::InputThemeSettings) -> Self { Self::InputThemeSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputTonConnectOauthSession {
    InputTonConnectOauthSession(Box<crate::types::InputTonConnectOauthSession>),
}
impl crate::Serializable for InputTonConnectOauthSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputTonConnectOauthSession(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputTonConnectOauthSession {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x629f66ce => Ok(Self::InputTonConnectOauthSession(Box::new(<crate::types::InputTonConnectOauthSession>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputTonConnectOauthSession> for InputTonConnectOauthSession {
    fn from(v: crate::types::InputTonConnectOauthSession) -> Self { Self::InputTonConnectOauthSession(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputUser {
    InputUserEmpty,
    InputUserSelf,
    InputUser(Box<crate::types::InputUser>),
    InputUserFromMessage(Box<crate::types::InputUserFromMessage>),
}
impl crate::Serializable for InputUser {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputUserEmpty => 0xb98886cfu32.serialize(buf),
            Self::InputUserSelf => 0xf7c1b13fu32.serialize(buf),
            Self::InputUser(v) => v.serialize(buf),
            Self::InputUserFromMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputUser {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb98886cf => Ok(Self::InputUserEmpty),
            0xf7c1b13f => Ok(Self::InputUserSelf),
            0xf21158c6 => Ok(Self::InputUser(Box::new(<crate::types::InputUser>::deserialize(buf)?))),
            0x1da448e2 => Ok(Self::InputUserFromMessage(Box::new(<crate::types::InputUserFromMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputUserEmpty> for InputUser {
    fn from(_: crate::types::InputUserEmpty) -> Self { Self::InputUserEmpty }
}
impl From<crate::types::InputUserSelf> for InputUser {
    fn from(_: crate::types::InputUserSelf) -> Self { Self::InputUserSelf }
}
impl From<crate::types::InputUser> for InputUser {
    fn from(v: crate::types::InputUser) -> Self { Self::InputUser(Box::new(v)) }
}
impl From<crate::types::InputUserFromMessage> for InputUser {
    fn from(v: crate::types::InputUserFromMessage) -> Self { Self::InputUserFromMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputWallPaper {
    InputWallPaper(Box<crate::types::InputWallPaper>),
    InputWallPaperSlug(Box<crate::types::InputWallPaperSlug>),
    InputWallPaperNoFile(Box<crate::types::InputWallPaperNoFile>),
}
impl crate::Serializable for InputWallPaper {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputWallPaper(v) => v.serialize(buf),
            Self::InputWallPaperSlug(v) => v.serialize(buf),
            Self::InputWallPaperNoFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputWallPaper {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe630b979 => Ok(Self::InputWallPaper(Box::new(<crate::types::InputWallPaper>::deserialize(buf)?))),
            0x72091c80 => Ok(Self::InputWallPaperSlug(Box::new(<crate::types::InputWallPaperSlug>::deserialize(buf)?))),
            0x967a462e => Ok(Self::InputWallPaperNoFile(Box::new(<crate::types::InputWallPaperNoFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputWallPaper> for InputWallPaper {
    fn from(v: crate::types::InputWallPaper) -> Self { Self::InputWallPaper(Box::new(v)) }
}
impl From<crate::types::InputWallPaperSlug> for InputWallPaper {
    fn from(v: crate::types::InputWallPaperSlug) -> Self { Self::InputWallPaperSlug(Box::new(v)) }
}
impl From<crate::types::InputWallPaperNoFile> for InputWallPaper {
    fn from(v: crate::types::InputWallPaperNoFile) -> Self { Self::InputWallPaperNoFile(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputWalletCardSticker {
    InputWalletCardSticker(Box<crate::types::InputWalletCardSticker>),
}
impl crate::Serializable for InputWalletCardSticker {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputWalletCardSticker(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputWalletCardSticker {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x57df45a7 => Ok(Self::InputWalletCardSticker(Box::new(<crate::types::InputWalletCardSticker>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputWalletCardSticker> for InputWalletCardSticker {
    fn from(v: crate::types::InputWalletCardSticker) -> Self { Self::InputWalletCardSticker(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputWalletReplacement {
    InputWalletNew,
    InputWalletImported(Box<crate::types::InputWalletImported>),
}
impl crate::Serializable for InputWalletReplacement {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputWalletNew => 0x63a440dcu32.serialize(buf),
            Self::InputWalletImported(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputWalletReplacement {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x63a440dc => Ok(Self::InputWalletNew),
            0x66a66a3b => Ok(Self::InputWalletImported(Box::new(<crate::types::InputWalletImported>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputWalletNew> for InputWalletReplacement {
    fn from(_: crate::types::InputWalletNew) -> Self { Self::InputWalletNew }
}
impl From<crate::types::InputWalletImported> for InputWalletReplacement {
    fn from(v: crate::types::InputWalletImported) -> Self { Self::InputWalletImported(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputWebDocument {
    InputWebDocument(Box<crate::types::InputWebDocument>),
}
impl crate::Serializable for InputWebDocument {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputWebDocument(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputWebDocument {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9bed434d => Ok(Self::InputWebDocument(Box::new(<crate::types::InputWebDocument>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputWebDocument> for InputWebDocument {
    fn from(v: crate::types::InputWebDocument) -> Self { Self::InputWebDocument(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputWebFileLocation {
    InputWebFileLocation(Box<crate::types::InputWebFileLocation>),
    InputWebFileGeoPointLocation(Box<crate::types::InputWebFileGeoPointLocation>),
    InputWebFileAudioAlbumThumbLocation(Box<crate::types::InputWebFileAudioAlbumThumbLocation>),
}
impl crate::Serializable for InputWebFileLocation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputWebFileLocation(v) => v.serialize(buf),
            Self::InputWebFileGeoPointLocation(v) => v.serialize(buf),
            Self::InputWebFileAudioAlbumThumbLocation(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InputWebFileLocation {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc239d686 => Ok(Self::InputWebFileLocation(Box::new(<crate::types::InputWebFileLocation>::deserialize(buf)?))),
            0x9f2221c9 => Ok(Self::InputWebFileGeoPointLocation(Box::new(<crate::types::InputWebFileGeoPointLocation>::deserialize(buf)?))),
            0xf46fe924 => Ok(Self::InputWebFileAudioAlbumThumbLocation(Box::new(<crate::types::InputWebFileAudioAlbumThumbLocation>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputWebFileLocation> for InputWebFileLocation {
    fn from(v: crate::types::InputWebFileLocation) -> Self { Self::InputWebFileLocation(Box::new(v)) }
}
impl From<crate::types::InputWebFileGeoPointLocation> for InputWebFileLocation {
    fn from(v: crate::types::InputWebFileGeoPointLocation) -> Self { Self::InputWebFileGeoPointLocation(Box::new(v)) }
}
impl From<crate::types::InputWebFileAudioAlbumThumbLocation> for InputWebFileLocation {
    fn from(v: crate::types::InputWebFileAudioAlbumThumbLocation) -> Self { Self::InputWebFileAudioAlbumThumbLocation(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Invoice {
    Invoice(Box<crate::types::Invoice>),
}
impl crate::Serializable for Invoice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Invoice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Invoice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x049ee584 => Ok(Self::Invoice(Box::new(<crate::types::Invoice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Invoice> for Invoice {
    fn from(v: crate::types::Invoice) -> Self { Self::Invoice(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum JSONObjectValue {
    JsonObjectValue(Box<crate::types::JsonObjectValue>),
}
impl crate::Serializable for JSONObjectValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::JsonObjectValue(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for JSONObjectValue {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc0de1bd9 => Ok(Self::JsonObjectValue(Box::new(<crate::types::JsonObjectValue>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::JsonObjectValue> for JSONObjectValue {
    fn from(v: crate::types::JsonObjectValue) -> Self { Self::JsonObjectValue(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum JSONValue {
    JsonNull,
    JsonBool(Box<crate::types::JsonBool>),
    JsonNumber(Box<crate::types::JsonNumber>),
    JsonString(Box<crate::types::JsonString>),
    JsonArray(Box<crate::types::JsonArray>),
    JsonObject(Box<crate::types::JsonObject>),
}
impl crate::Serializable for JSONValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::JsonNull => 0x3f6d7b68u32.serialize(buf),
            Self::JsonBool(v) => v.serialize(buf),
            Self::JsonNumber(v) => v.serialize(buf),
            Self::JsonString(v) => v.serialize(buf),
            Self::JsonArray(v) => v.serialize(buf),
            Self::JsonObject(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for JSONValue {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3f6d7b68 => Ok(Self::JsonNull),
            0xc7345e6a => Ok(Self::JsonBool(Box::new(<crate::types::JsonBool>::deserialize(buf)?))),
            0x2be0dfa4 => Ok(Self::JsonNumber(Box::new(<crate::types::JsonNumber>::deserialize(buf)?))),
            0xb71e767a => Ok(Self::JsonString(Box::new(<crate::types::JsonString>::deserialize(buf)?))),
            0xf7444763 => Ok(Self::JsonArray(Box::new(<crate::types::JsonArray>::deserialize(buf)?))),
            0x99c1d49d => Ok(Self::JsonObject(Box::new(<crate::types::JsonObject>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::JsonNull> for JSONValue {
    fn from(_: crate::types::JsonNull) -> Self { Self::JsonNull }
}
impl From<crate::types::JsonBool> for JSONValue {
    fn from(v: crate::types::JsonBool) -> Self { Self::JsonBool(Box::new(v)) }
}
impl From<crate::types::JsonNumber> for JSONValue {
    fn from(v: crate::types::JsonNumber) -> Self { Self::JsonNumber(Box::new(v)) }
}
impl From<crate::types::JsonString> for JSONValue {
    fn from(v: crate::types::JsonString) -> Self { Self::JsonString(Box::new(v)) }
}
impl From<crate::types::JsonArray> for JSONValue {
    fn from(v: crate::types::JsonArray) -> Self { Self::JsonArray(Box::new(v)) }
}
impl From<crate::types::JsonObject> for JSONValue {
    fn from(v: crate::types::JsonObject) -> Self { Self::JsonObject(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum JoinChatBotResult {
    JoinChatBotResultApproved,
    JoinChatBotResultDeclined,
    JoinChatBotResultQueued,
    JoinChatBotResultWebView(Box<crate::types::JoinChatBotResultWebView>),
}
impl crate::Serializable for JoinChatBotResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::JoinChatBotResultApproved => 0xae152a69u32.serialize(buf),
            Self::JoinChatBotResultDeclined => 0x0efa0194u32.serialize(buf),
            Self::JoinChatBotResultQueued => 0x98a3a840u32.serialize(buf),
            Self::JoinChatBotResultWebView(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for JoinChatBotResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xae152a69 => Ok(Self::JoinChatBotResultApproved),
            0x0efa0194 => Ok(Self::JoinChatBotResultDeclined),
            0x98a3a840 => Ok(Self::JoinChatBotResultQueued),
            0xd6e3b813 => Ok(Self::JoinChatBotResultWebView(Box::new(<crate::types::JoinChatBotResultWebView>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::JoinChatBotResultApproved> for JoinChatBotResult {
    fn from(_: crate::types::JoinChatBotResultApproved) -> Self { Self::JoinChatBotResultApproved }
}
impl From<crate::types::JoinChatBotResultDeclined> for JoinChatBotResult {
    fn from(_: crate::types::JoinChatBotResultDeclined) -> Self { Self::JoinChatBotResultDeclined }
}
impl From<crate::types::JoinChatBotResultQueued> for JoinChatBotResult {
    fn from(_: crate::types::JoinChatBotResultQueued) -> Self { Self::JoinChatBotResultQueued }
}
impl From<crate::types::JoinChatBotResultWebView> for JoinChatBotResult {
    fn from(v: crate::types::JoinChatBotResultWebView) -> Self { Self::JoinChatBotResultWebView(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyboardButton {
    KeyboardButton(Box<crate::types::KeyboardButton>),
}
impl crate::Serializable for KeyboardButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::KeyboardButton(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for KeyboardButton {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2f67a72f => Ok(Self::KeyboardButton(Box::new(<crate::types::KeyboardButton>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::KeyboardButton> for KeyboardButton {
    fn from(v: crate::types::KeyboardButton) -> Self { Self::KeyboardButton(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyboardButtonRow {
    KeyboardButtonRow(Box<crate::types::KeyboardButtonRow>),
}
impl crate::Serializable for KeyboardButtonRow {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::KeyboardButtonRow(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for KeyboardButtonRow {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x77608b83 => Ok(Self::KeyboardButtonRow(Box::new(<crate::types::KeyboardButtonRow>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::KeyboardButtonRow> for KeyboardButtonRow {
    fn from(v: crate::types::KeyboardButtonRow) -> Self { Self::KeyboardButtonRow(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyboardButtonStyle {
    KeyboardButtonStyle(Box<crate::types::KeyboardButtonStyle>),
}
impl crate::Serializable for KeyboardButtonStyle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::KeyboardButtonStyle(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for KeyboardButtonStyle {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4fdd3430 => Ok(Self::KeyboardButtonStyle(Box::new(<crate::types::KeyboardButtonStyle>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::KeyboardButtonStyle> for KeyboardButtonStyle {
    fn from(v: crate::types::KeyboardButtonStyle) -> Self { Self::KeyboardButtonStyle(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyboardInlineButton {
    KeyboardInlineButton(Box<crate::types::KeyboardInlineButton>),
}
impl crate::Serializable for KeyboardInlineButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::KeyboardInlineButton(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for KeyboardInlineButton {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x11c1a322 => Ok(Self::KeyboardInlineButton(Box::new(<crate::types::KeyboardInlineButton>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::KeyboardInlineButton> for KeyboardInlineButton {
    fn from(v: crate::types::KeyboardInlineButton) -> Self { Self::KeyboardInlineButton(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyboardInlineButtonRow {
    KeyboardInlineButtonRow(Box<crate::types::KeyboardInlineButtonRow>),
}
impl crate::Serializable for KeyboardInlineButtonRow {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::KeyboardInlineButtonRow(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for KeyboardInlineButtonRow {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x19420af6 => Ok(Self::KeyboardInlineButtonRow(Box::new(<crate::types::KeyboardInlineButtonRow>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::KeyboardInlineButtonRow> for KeyboardInlineButtonRow {
    fn from(v: crate::types::KeyboardInlineButtonRow) -> Self { Self::KeyboardInlineButtonRow(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LabeledPrice {
    LabeledPrice(Box<crate::types::LabeledPrice>),
}
impl crate::Serializable for LabeledPrice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::LabeledPrice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for LabeledPrice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcb296bf8 => Ok(Self::LabeledPrice(Box::new(<crate::types::LabeledPrice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::LabeledPrice> for LabeledPrice {
    fn from(v: crate::types::LabeledPrice) -> Self { Self::LabeledPrice(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LangPackDifference {
    LangPackDifference(Box<crate::types::LangPackDifference>),
}
impl crate::Serializable for LangPackDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::LangPackDifference(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for LangPackDifference {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf385c1f6 => Ok(Self::LangPackDifference(Box::new(<crate::types::LangPackDifference>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::LangPackDifference> for LangPackDifference {
    fn from(v: crate::types::LangPackDifference) -> Self { Self::LangPackDifference(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LangPackLanguage {
    LangPackLanguage(Box<crate::types::LangPackLanguage>),
}
impl crate::Serializable for LangPackLanguage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::LangPackLanguage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for LangPackLanguage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xeeca5ce3 => Ok(Self::LangPackLanguage(Box::new(<crate::types::LangPackLanguage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::LangPackLanguage> for LangPackLanguage {
    fn from(v: crate::types::LangPackLanguage) -> Self { Self::LangPackLanguage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LangPackString {
    LangPackString(Box<crate::types::LangPackString>),
    LangPackStringPluralized(Box<crate::types::LangPackStringPluralized>),
    LangPackStringDeleted(Box<crate::types::LangPackStringDeleted>),
}
impl crate::Serializable for LangPackString {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::LangPackString(v) => v.serialize(buf),
            Self::LangPackStringPluralized(v) => v.serialize(buf),
            Self::LangPackStringDeleted(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for LangPackString {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcad181f6 => Ok(Self::LangPackString(Box::new(<crate::types::LangPackString>::deserialize(buf)?))),
            0x6c47ac9f => Ok(Self::LangPackStringPluralized(Box::new(<crate::types::LangPackStringPluralized>::deserialize(buf)?))),
            0x2979eeb2 => Ok(Self::LangPackStringDeleted(Box::new(<crate::types::LangPackStringDeleted>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::LangPackString> for LangPackString {
    fn from(v: crate::types::LangPackString) -> Self { Self::LangPackString(Box::new(v)) }
}
impl From<crate::types::LangPackStringPluralized> for LangPackString {
    fn from(v: crate::types::LangPackStringPluralized) -> Self { Self::LangPackStringPluralized(Box::new(v)) }
}
impl From<crate::types::LangPackStringDeleted> for LangPackString {
    fn from(v: crate::types::LangPackStringDeleted) -> Self { Self::LangPackStringDeleted(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MaskCoords {
    MaskCoords(Box<crate::types::MaskCoords>),
}
impl crate::Serializable for MaskCoords {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MaskCoords(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MaskCoords {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xaed6dbb2 => Ok(Self::MaskCoords(Box::new(<crate::types::MaskCoords>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MaskCoords> for MaskCoords {
    fn from(v: crate::types::MaskCoords) -> Self { Self::MaskCoords(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MediaArea {
    MediaAreaVenue(Box<crate::types::MediaAreaVenue>),
    InputMediaAreaVenue(Box<crate::types::InputMediaAreaVenue>),
    MediaAreaGeoPoint(Box<crate::types::MediaAreaGeoPoint>),
    MediaAreaSuggestedReaction(Box<crate::types::MediaAreaSuggestedReaction>),
    MediaAreaChannelPost(Box<crate::types::MediaAreaChannelPost>),
    InputMediaAreaChannelPost(Box<crate::types::InputMediaAreaChannelPost>),
    MediaAreaUrl(Box<crate::types::MediaAreaUrl>),
    MediaAreaWeather(Box<crate::types::MediaAreaWeather>),
    MediaAreaStarGift(Box<crate::types::MediaAreaStarGift>),
}
impl crate::Serializable for MediaArea {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MediaAreaVenue(v) => v.serialize(buf),
            Self::InputMediaAreaVenue(v) => v.serialize(buf),
            Self::MediaAreaGeoPoint(v) => v.serialize(buf),
            Self::MediaAreaSuggestedReaction(v) => v.serialize(buf),
            Self::MediaAreaChannelPost(v) => v.serialize(buf),
            Self::InputMediaAreaChannelPost(v) => v.serialize(buf),
            Self::MediaAreaUrl(v) => v.serialize(buf),
            Self::MediaAreaWeather(v) => v.serialize(buf),
            Self::MediaAreaStarGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MediaArea {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbe82db9c => Ok(Self::MediaAreaVenue(Box::new(<crate::types::MediaAreaVenue>::deserialize(buf)?))),
            0xb282217f => Ok(Self::InputMediaAreaVenue(Box::new(<crate::types::InputMediaAreaVenue>::deserialize(buf)?))),
            0xcad5452d => Ok(Self::MediaAreaGeoPoint(Box::new(<crate::types::MediaAreaGeoPoint>::deserialize(buf)?))),
            0x14455871 => Ok(Self::MediaAreaSuggestedReaction(Box::new(<crate::types::MediaAreaSuggestedReaction>::deserialize(buf)?))),
            0x770416af => Ok(Self::MediaAreaChannelPost(Box::new(<crate::types::MediaAreaChannelPost>::deserialize(buf)?))),
            0x2271f2bf => Ok(Self::InputMediaAreaChannelPost(Box::new(<crate::types::InputMediaAreaChannelPost>::deserialize(buf)?))),
            0x37381085 => Ok(Self::MediaAreaUrl(Box::new(<crate::types::MediaAreaUrl>::deserialize(buf)?))),
            0x49a6549c => Ok(Self::MediaAreaWeather(Box::new(<crate::types::MediaAreaWeather>::deserialize(buf)?))),
            0x5787686d => Ok(Self::MediaAreaStarGift(Box::new(<crate::types::MediaAreaStarGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MediaAreaVenue> for MediaArea {
    fn from(v: crate::types::MediaAreaVenue) -> Self { Self::MediaAreaVenue(Box::new(v)) }
}
impl From<crate::types::InputMediaAreaVenue> for MediaArea {
    fn from(v: crate::types::InputMediaAreaVenue) -> Self { Self::InputMediaAreaVenue(Box::new(v)) }
}
impl From<crate::types::MediaAreaGeoPoint> for MediaArea {
    fn from(v: crate::types::MediaAreaGeoPoint) -> Self { Self::MediaAreaGeoPoint(Box::new(v)) }
}
impl From<crate::types::MediaAreaSuggestedReaction> for MediaArea {
    fn from(v: crate::types::MediaAreaSuggestedReaction) -> Self { Self::MediaAreaSuggestedReaction(Box::new(v)) }
}
impl From<crate::types::MediaAreaChannelPost> for MediaArea {
    fn from(v: crate::types::MediaAreaChannelPost) -> Self { Self::MediaAreaChannelPost(Box::new(v)) }
}
impl From<crate::types::InputMediaAreaChannelPost> for MediaArea {
    fn from(v: crate::types::InputMediaAreaChannelPost) -> Self { Self::InputMediaAreaChannelPost(Box::new(v)) }
}
impl From<crate::types::MediaAreaUrl> for MediaArea {
    fn from(v: crate::types::MediaAreaUrl) -> Self { Self::MediaAreaUrl(Box::new(v)) }
}
impl From<crate::types::MediaAreaWeather> for MediaArea {
    fn from(v: crate::types::MediaAreaWeather) -> Self { Self::MediaAreaWeather(Box::new(v)) }
}
impl From<crate::types::MediaAreaStarGift> for MediaArea {
    fn from(v: crate::types::MediaAreaStarGift) -> Self { Self::MediaAreaStarGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MediaAreaCoordinates {
    MediaAreaCoordinates(Box<crate::types::MediaAreaCoordinates>),
}
impl crate::Serializable for MediaAreaCoordinates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MediaAreaCoordinates(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MediaAreaCoordinates {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcfc9e002 => Ok(Self::MediaAreaCoordinates(Box::new(<crate::types::MediaAreaCoordinates>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MediaAreaCoordinates> for MediaAreaCoordinates {
    fn from(v: crate::types::MediaAreaCoordinates) -> Self { Self::MediaAreaCoordinates(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    MessageEmpty(Box<crate::types::MessageEmpty>),
    Message(Box<crate::types::Message>),
    MessageService(Box<crate::types::MessageService>),
}
impl crate::Serializable for Message {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageEmpty(v) => v.serialize(buf),
            Self::Message(v) => v.serialize(buf),
            Self::MessageService(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Message {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x90a6ca84 => Ok(Self::MessageEmpty(Box::new(<crate::types::MessageEmpty>::deserialize(buf)?))),
            0x7600b9d3 => Ok(Self::Message(Box::new(<crate::types::Message>::deserialize(buf)?))),
            0x7a800e0a => Ok(Self::MessageService(Box::new(<crate::types::MessageService>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageEmpty> for Message {
    fn from(v: crate::types::MessageEmpty) -> Self { Self::MessageEmpty(Box::new(v)) }
}
impl From<crate::types::Message> for Message {
    fn from(v: crate::types::Message) -> Self { Self::Message(Box::new(v)) }
}
impl From<crate::types::MessageService> for Message {
    fn from(v: crate::types::MessageService) -> Self { Self::MessageService(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageAction {
    MessageActionEmpty,
    MessageActionChatCreate(Box<crate::types::MessageActionChatCreate>),
    MessageActionChatEditTitle(Box<crate::types::MessageActionChatEditTitle>),
    MessageActionChatEditPhoto(Box<crate::types::MessageActionChatEditPhoto>),
    MessageActionChatDeletePhoto,
    MessageActionChatAddUser(Box<crate::types::MessageActionChatAddUser>),
    MessageActionChatDeleteUser(Box<crate::types::MessageActionChatDeleteUser>),
    MessageActionChatJoinedByLink(Box<crate::types::MessageActionChatJoinedByLink>),
    MessageActionChannelCreate(Box<crate::types::MessageActionChannelCreate>),
    MessageActionChatMigrateTo(Box<crate::types::MessageActionChatMigrateTo>),
    MessageActionChannelMigrateFrom(Box<crate::types::MessageActionChannelMigrateFrom>),
    MessageActionPinMessage,
    MessageActionHistoryClear,
    MessageActionGameScore(Box<crate::types::MessageActionGameScore>),
    MessageActionPaymentSentMe(Box<crate::types::MessageActionPaymentSentMe>),
    MessageActionPaymentSent(Box<crate::types::MessageActionPaymentSent>),
    MessageActionPhoneCall(Box<crate::types::MessageActionPhoneCall>),
    MessageActionScreenshotTaken,
    MessageActionCustomAction(Box<crate::types::MessageActionCustomAction>),
    MessageActionBotAllowed(Box<crate::types::MessageActionBotAllowed>),
    MessageActionSecureValuesSentMe(Box<crate::types::MessageActionSecureValuesSentMe>),
    MessageActionSecureValuesSent(Box<crate::types::MessageActionSecureValuesSent>),
    MessageActionContactSignUp,
    MessageActionGeoProximityReached(Box<crate::types::MessageActionGeoProximityReached>),
    MessageActionGroupCall(Box<crate::types::MessageActionGroupCall>),
    MessageActionInviteToGroupCall(Box<crate::types::MessageActionInviteToGroupCall>),
    MessageActionSetMessagesTTL(Box<crate::types::MessageActionSetMessagesTTL>),
    MessageActionGroupCallScheduled(Box<crate::types::MessageActionGroupCallScheduled>),
    MessageActionSetChatTheme(Box<crate::types::MessageActionSetChatTheme>),
    MessageActionChatJoinedByRequest,
    MessageActionWebViewDataSentMe(Box<crate::types::MessageActionWebViewDataSentMe>),
    MessageActionWebViewDataSent(Box<crate::types::MessageActionWebViewDataSent>),
    MessageActionGiftPremium(Box<crate::types::MessageActionGiftPremium>),
    MessageActionTopicCreate(Box<crate::types::MessageActionTopicCreate>),
    MessageActionTopicEdit(Box<crate::types::MessageActionTopicEdit>),
    MessageActionSuggestProfilePhoto(Box<crate::types::MessageActionSuggestProfilePhoto>),
    MessageActionRequestedPeer(Box<crate::types::MessageActionRequestedPeer>),
    MessageActionSetChatWallPaper(Box<crate::types::MessageActionSetChatWallPaper>),
    MessageActionGiftCode(Box<crate::types::MessageActionGiftCode>),
    MessageActionGiveawayLaunch(Box<crate::types::MessageActionGiveawayLaunch>),
    MessageActionGiveawayResults(Box<crate::types::MessageActionGiveawayResults>),
    MessageActionBoostApply(Box<crate::types::MessageActionBoostApply>),
    MessageActionRequestedPeerSentMe(Box<crate::types::MessageActionRequestedPeerSentMe>),
    MessageActionPaymentRefunded(Box<crate::types::MessageActionPaymentRefunded>),
    MessageActionGiftStars(Box<crate::types::MessageActionGiftStars>),
    MessageActionPrizeStars(Box<crate::types::MessageActionPrizeStars>),
    MessageActionStarGift(Box<crate::types::MessageActionStarGift>),
    MessageActionStarGiftUnique(Box<crate::types::MessageActionStarGiftUnique>),
    MessageActionPaidMessagesRefunded(Box<crate::types::MessageActionPaidMessagesRefunded>),
    MessageActionPaidMessagesPrice(Box<crate::types::MessageActionPaidMessagesPrice>),
    MessageActionConferenceCall(Box<crate::types::MessageActionConferenceCall>),
    MessageActionTodoCompletions(Box<crate::types::MessageActionTodoCompletions>),
    MessageActionTodoAppendTasks(Box<crate::types::MessageActionTodoAppendTasks>),
    MessageActionSuggestedPostApproval(Box<crate::types::MessageActionSuggestedPostApproval>),
    MessageActionSuggestedPostSuccess(Box<crate::types::MessageActionSuggestedPostSuccess>),
    MessageActionSuggestedPostRefund(Box<crate::types::MessageActionSuggestedPostRefund>),
    MessageActionGiftTon(Box<crate::types::MessageActionGiftTon>),
    MessageActionSuggestBirthday(Box<crate::types::MessageActionSuggestBirthday>),
    MessageActionStarGiftPurchaseOffer(Box<crate::types::MessageActionStarGiftPurchaseOffer>),
    MessageActionStarGiftPurchaseOfferDeclined(Box<crate::types::MessageActionStarGiftPurchaseOfferDeclined>),
    MessageActionNewCreatorPending(Box<crate::types::MessageActionNewCreatorPending>),
    MessageActionChangeCreator(Box<crate::types::MessageActionChangeCreator>),
    MessageActionNoForwardsToggle(Box<crate::types::MessageActionNoForwardsToggle>),
    MessageActionNoForwardsRequest(Box<crate::types::MessageActionNoForwardsRequest>),
    MessageActionPollAppendAnswer(Box<crate::types::MessageActionPollAppendAnswer>),
    MessageActionPollDeleteAnswer(Box<crate::types::MessageActionPollDeleteAnswer>),
    MessageActionManagedBotCreated(Box<crate::types::MessageActionManagedBotCreated>),
    MessageActionChangeCommunity(Box<crate::types::MessageActionChangeCommunity>),
    MessageActionChatJoinedViaCommunity(Box<crate::types::MessageActionChatJoinedViaCommunity>),
    MessageActionGramTransfer(Box<crate::types::MessageActionGramTransfer>),
    MessageActionWalletTonConnectRequest(Box<crate::types::MessageActionWalletTonConnectRequest>),
    MessageActionNoPaidMessagesTokenUsed,
    MessageActionStarGiftOnchainOffer(Box<crate::types::MessageActionStarGiftOnchainOffer>),
    MessageActionBotInvite(Box<crate::types::MessageActionBotInvite>),
}
impl crate::Serializable for MessageAction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageActionEmpty => 0xb6aef7b0u32.serialize(buf),
            Self::MessageActionChatCreate(v) => v.serialize(buf),
            Self::MessageActionChatEditTitle(v) => v.serialize(buf),
            Self::MessageActionChatEditPhoto(v) => v.serialize(buf),
            Self::MessageActionChatDeletePhoto => 0x95e3fbefu32.serialize(buf),
            Self::MessageActionChatAddUser(v) => v.serialize(buf),
            Self::MessageActionChatDeleteUser(v) => v.serialize(buf),
            Self::MessageActionChatJoinedByLink(v) => v.serialize(buf),
            Self::MessageActionChannelCreate(v) => v.serialize(buf),
            Self::MessageActionChatMigrateTo(v) => v.serialize(buf),
            Self::MessageActionChannelMigrateFrom(v) => v.serialize(buf),
            Self::MessageActionPinMessage => 0x94bd38edu32.serialize(buf),
            Self::MessageActionHistoryClear => 0x9fbab604u32.serialize(buf),
            Self::MessageActionGameScore(v) => v.serialize(buf),
            Self::MessageActionPaymentSentMe(v) => v.serialize(buf),
            Self::MessageActionPaymentSent(v) => v.serialize(buf),
            Self::MessageActionPhoneCall(v) => v.serialize(buf),
            Self::MessageActionScreenshotTaken => 0x4792929bu32.serialize(buf),
            Self::MessageActionCustomAction(v) => v.serialize(buf),
            Self::MessageActionBotAllowed(v) => v.serialize(buf),
            Self::MessageActionSecureValuesSentMe(v) => v.serialize(buf),
            Self::MessageActionSecureValuesSent(v) => v.serialize(buf),
            Self::MessageActionContactSignUp => 0xf3f25f76u32.serialize(buf),
            Self::MessageActionGeoProximityReached(v) => v.serialize(buf),
            Self::MessageActionGroupCall(v) => v.serialize(buf),
            Self::MessageActionInviteToGroupCall(v) => v.serialize(buf),
            Self::MessageActionSetMessagesTTL(v) => v.serialize(buf),
            Self::MessageActionGroupCallScheduled(v) => v.serialize(buf),
            Self::MessageActionSetChatTheme(v) => v.serialize(buf),
            Self::MessageActionChatJoinedByRequest => 0xebbca3cbu32.serialize(buf),
            Self::MessageActionWebViewDataSentMe(v) => v.serialize(buf),
            Self::MessageActionWebViewDataSent(v) => v.serialize(buf),
            Self::MessageActionGiftPremium(v) => v.serialize(buf),
            Self::MessageActionTopicCreate(v) => v.serialize(buf),
            Self::MessageActionTopicEdit(v) => v.serialize(buf),
            Self::MessageActionSuggestProfilePhoto(v) => v.serialize(buf),
            Self::MessageActionRequestedPeer(v) => v.serialize(buf),
            Self::MessageActionSetChatWallPaper(v) => v.serialize(buf),
            Self::MessageActionGiftCode(v) => v.serialize(buf),
            Self::MessageActionGiveawayLaunch(v) => v.serialize(buf),
            Self::MessageActionGiveawayResults(v) => v.serialize(buf),
            Self::MessageActionBoostApply(v) => v.serialize(buf),
            Self::MessageActionRequestedPeerSentMe(v) => v.serialize(buf),
            Self::MessageActionPaymentRefunded(v) => v.serialize(buf),
            Self::MessageActionGiftStars(v) => v.serialize(buf),
            Self::MessageActionPrizeStars(v) => v.serialize(buf),
            Self::MessageActionStarGift(v) => v.serialize(buf),
            Self::MessageActionStarGiftUnique(v) => v.serialize(buf),
            Self::MessageActionPaidMessagesRefunded(v) => v.serialize(buf),
            Self::MessageActionPaidMessagesPrice(v) => v.serialize(buf),
            Self::MessageActionConferenceCall(v) => v.serialize(buf),
            Self::MessageActionTodoCompletions(v) => v.serialize(buf),
            Self::MessageActionTodoAppendTasks(v) => v.serialize(buf),
            Self::MessageActionSuggestedPostApproval(v) => v.serialize(buf),
            Self::MessageActionSuggestedPostSuccess(v) => v.serialize(buf),
            Self::MessageActionSuggestedPostRefund(v) => v.serialize(buf),
            Self::MessageActionGiftTon(v) => v.serialize(buf),
            Self::MessageActionSuggestBirthday(v) => v.serialize(buf),
            Self::MessageActionStarGiftPurchaseOffer(v) => v.serialize(buf),
            Self::MessageActionStarGiftPurchaseOfferDeclined(v) => v.serialize(buf),
            Self::MessageActionNewCreatorPending(v) => v.serialize(buf),
            Self::MessageActionChangeCreator(v) => v.serialize(buf),
            Self::MessageActionNoForwardsToggle(v) => v.serialize(buf),
            Self::MessageActionNoForwardsRequest(v) => v.serialize(buf),
            Self::MessageActionPollAppendAnswer(v) => v.serialize(buf),
            Self::MessageActionPollDeleteAnswer(v) => v.serialize(buf),
            Self::MessageActionManagedBotCreated(v) => v.serialize(buf),
            Self::MessageActionChangeCommunity(v) => v.serialize(buf),
            Self::MessageActionChatJoinedViaCommunity(v) => v.serialize(buf),
            Self::MessageActionGramTransfer(v) => v.serialize(buf),
            Self::MessageActionWalletTonConnectRequest(v) => v.serialize(buf),
            Self::MessageActionNoPaidMessagesTokenUsed => 0xc1d2f1c6u32.serialize(buf),
            Self::MessageActionStarGiftOnchainOffer(v) => v.serialize(buf),
            Self::MessageActionBotInvite(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageAction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb6aef7b0 => Ok(Self::MessageActionEmpty),
            0xbd47cbad => Ok(Self::MessageActionChatCreate(Box::new(<crate::types::MessageActionChatCreate>::deserialize(buf)?))),
            0xb5a1ce5a => Ok(Self::MessageActionChatEditTitle(Box::new(<crate::types::MessageActionChatEditTitle>::deserialize(buf)?))),
            0x7fcb13a8 => Ok(Self::MessageActionChatEditPhoto(Box::new(<crate::types::MessageActionChatEditPhoto>::deserialize(buf)?))),
            0x95e3fbef => Ok(Self::MessageActionChatDeletePhoto),
            0x15cefd00 => Ok(Self::MessageActionChatAddUser(Box::new(<crate::types::MessageActionChatAddUser>::deserialize(buf)?))),
            0xa43f30cc => Ok(Self::MessageActionChatDeleteUser(Box::new(<crate::types::MessageActionChatDeleteUser>::deserialize(buf)?))),
            0x031224c3 => Ok(Self::MessageActionChatJoinedByLink(Box::new(<crate::types::MessageActionChatJoinedByLink>::deserialize(buf)?))),
            0x95d2ac92 => Ok(Self::MessageActionChannelCreate(Box::new(<crate::types::MessageActionChannelCreate>::deserialize(buf)?))),
            0xe1037f92 => Ok(Self::MessageActionChatMigrateTo(Box::new(<crate::types::MessageActionChatMigrateTo>::deserialize(buf)?))),
            0xea3948e9 => Ok(Self::MessageActionChannelMigrateFrom(Box::new(<crate::types::MessageActionChannelMigrateFrom>::deserialize(buf)?))),
            0x94bd38ed => Ok(Self::MessageActionPinMessage),
            0x9fbab604 => Ok(Self::MessageActionHistoryClear),
            0x92a72876 => Ok(Self::MessageActionGameScore(Box::new(<crate::types::MessageActionGameScore>::deserialize(buf)?))),
            0xffa00ccc => Ok(Self::MessageActionPaymentSentMe(Box::new(<crate::types::MessageActionPaymentSentMe>::deserialize(buf)?))),
            0xc624b16e => Ok(Self::MessageActionPaymentSent(Box::new(<crate::types::MessageActionPaymentSent>::deserialize(buf)?))),
            0x80e11a7f => Ok(Self::MessageActionPhoneCall(Box::new(<crate::types::MessageActionPhoneCall>::deserialize(buf)?))),
            0x4792929b => Ok(Self::MessageActionScreenshotTaken),
            0xfae69f56 => Ok(Self::MessageActionCustomAction(Box::new(<crate::types::MessageActionCustomAction>::deserialize(buf)?))),
            0xc516d679 => Ok(Self::MessageActionBotAllowed(Box::new(<crate::types::MessageActionBotAllowed>::deserialize(buf)?))),
            0x1b287353 => Ok(Self::MessageActionSecureValuesSentMe(Box::new(<crate::types::MessageActionSecureValuesSentMe>::deserialize(buf)?))),
            0xd95c6154 => Ok(Self::MessageActionSecureValuesSent(Box::new(<crate::types::MessageActionSecureValuesSent>::deserialize(buf)?))),
            0xf3f25f76 => Ok(Self::MessageActionContactSignUp),
            0x98e0d697 => Ok(Self::MessageActionGeoProximityReached(Box::new(<crate::types::MessageActionGeoProximityReached>::deserialize(buf)?))),
            0x7a0d7f42 => Ok(Self::MessageActionGroupCall(Box::new(<crate::types::MessageActionGroupCall>::deserialize(buf)?))),
            0x502f92f7 => Ok(Self::MessageActionInviteToGroupCall(Box::new(<crate::types::MessageActionInviteToGroupCall>::deserialize(buf)?))),
            0x3c134d7b => Ok(Self::MessageActionSetMessagesTTL(Box::new(<crate::types::MessageActionSetMessagesTTL>::deserialize(buf)?))),
            0xb3a07661 => Ok(Self::MessageActionGroupCallScheduled(Box::new(<crate::types::MessageActionGroupCallScheduled>::deserialize(buf)?))),
            0xb91bbd3a => Ok(Self::MessageActionSetChatTheme(Box::new(<crate::types::MessageActionSetChatTheme>::deserialize(buf)?))),
            0xebbca3cb => Ok(Self::MessageActionChatJoinedByRequest),
            0x47dd8079 => Ok(Self::MessageActionWebViewDataSentMe(Box::new(<crate::types::MessageActionWebViewDataSentMe>::deserialize(buf)?))),
            0xb4c38cb5 => Ok(Self::MessageActionWebViewDataSent(Box::new(<crate::types::MessageActionWebViewDataSent>::deserialize(buf)?))),
            0x48e91302 => Ok(Self::MessageActionGiftPremium(Box::new(<crate::types::MessageActionGiftPremium>::deserialize(buf)?))),
            0x0d999256 => Ok(Self::MessageActionTopicCreate(Box::new(<crate::types::MessageActionTopicCreate>::deserialize(buf)?))),
            0xc0944820 => Ok(Self::MessageActionTopicEdit(Box::new(<crate::types::MessageActionTopicEdit>::deserialize(buf)?))),
            0x57de635e => Ok(Self::MessageActionSuggestProfilePhoto(Box::new(<crate::types::MessageActionSuggestProfilePhoto>::deserialize(buf)?))),
            0x31518e9b => Ok(Self::MessageActionRequestedPeer(Box::new(<crate::types::MessageActionRequestedPeer>::deserialize(buf)?))),
            0x5060a3f4 => Ok(Self::MessageActionSetChatWallPaper(Box::new(<crate::types::MessageActionSetChatWallPaper>::deserialize(buf)?))),
            0x31c48347 => Ok(Self::MessageActionGiftCode(Box::new(<crate::types::MessageActionGiftCode>::deserialize(buf)?))),
            0xa80f51e4 => Ok(Self::MessageActionGiveawayLaunch(Box::new(<crate::types::MessageActionGiveawayLaunch>::deserialize(buf)?))),
            0x87e2f155 => Ok(Self::MessageActionGiveawayResults(Box::new(<crate::types::MessageActionGiveawayResults>::deserialize(buf)?))),
            0xcc02aa6d => Ok(Self::MessageActionBoostApply(Box::new(<crate::types::MessageActionBoostApply>::deserialize(buf)?))),
            0x93b31848 => Ok(Self::MessageActionRequestedPeerSentMe(Box::new(<crate::types::MessageActionRequestedPeerSentMe>::deserialize(buf)?))),
            0x41b3e202 => Ok(Self::MessageActionPaymentRefunded(Box::new(<crate::types::MessageActionPaymentRefunded>::deserialize(buf)?))),
            0x45d5b021 => Ok(Self::MessageActionGiftStars(Box::new(<crate::types::MessageActionGiftStars>::deserialize(buf)?))),
            0xb00c47a2 => Ok(Self::MessageActionPrizeStars(Box::new(<crate::types::MessageActionPrizeStars>::deserialize(buf)?))),
            0xea2c31d3 => Ok(Self::MessageActionStarGift(Box::new(<crate::types::MessageActionStarGift>::deserialize(buf)?))),
            0x7e1c1187 => Ok(Self::MessageActionStarGiftUnique(Box::new(<crate::types::MessageActionStarGiftUnique>::deserialize(buf)?))),
            0xac1f1fcd => Ok(Self::MessageActionPaidMessagesRefunded(Box::new(<crate::types::MessageActionPaidMessagesRefunded>::deserialize(buf)?))),
            0x84b88578 => Ok(Self::MessageActionPaidMessagesPrice(Box::new(<crate::types::MessageActionPaidMessagesPrice>::deserialize(buf)?))),
            0x2ffe2f7a => Ok(Self::MessageActionConferenceCall(Box::new(<crate::types::MessageActionConferenceCall>::deserialize(buf)?))),
            0xcc7c5c89 => Ok(Self::MessageActionTodoCompletions(Box::new(<crate::types::MessageActionTodoCompletions>::deserialize(buf)?))),
            0xc7edbc83 => Ok(Self::MessageActionTodoAppendTasks(Box::new(<crate::types::MessageActionTodoAppendTasks>::deserialize(buf)?))),
            0xee7a1596 => Ok(Self::MessageActionSuggestedPostApproval(Box::new(<crate::types::MessageActionSuggestedPostApproval>::deserialize(buf)?))),
            0x95ddcf69 => Ok(Self::MessageActionSuggestedPostSuccess(Box::new(<crate::types::MessageActionSuggestedPostSuccess>::deserialize(buf)?))),
            0x69f916f8 => Ok(Self::MessageActionSuggestedPostRefund(Box::new(<crate::types::MessageActionSuggestedPostRefund>::deserialize(buf)?))),
            0xa8a3c699 => Ok(Self::MessageActionGiftTon(Box::new(<crate::types::MessageActionGiftTon>::deserialize(buf)?))),
            0x2c8f2a25 => Ok(Self::MessageActionSuggestBirthday(Box::new(<crate::types::MessageActionSuggestBirthday>::deserialize(buf)?))),
            0x774278d4 => Ok(Self::MessageActionStarGiftPurchaseOffer(Box::new(<crate::types::MessageActionStarGiftPurchaseOffer>::deserialize(buf)?))),
            0x73ada76b => Ok(Self::MessageActionStarGiftPurchaseOfferDeclined(Box::new(<crate::types::MessageActionStarGiftPurchaseOfferDeclined>::deserialize(buf)?))),
            0xb07ed085 => Ok(Self::MessageActionNewCreatorPending(Box::new(<crate::types::MessageActionNewCreatorPending>::deserialize(buf)?))),
            0xe188503b => Ok(Self::MessageActionChangeCreator(Box::new(<crate::types::MessageActionChangeCreator>::deserialize(buf)?))),
            0xbf7d6572 => Ok(Self::MessageActionNoForwardsToggle(Box::new(<crate::types::MessageActionNoForwardsToggle>::deserialize(buf)?))),
            0x3e2793ba => Ok(Self::MessageActionNoForwardsRequest(Box::new(<crate::types::MessageActionNoForwardsRequest>::deserialize(buf)?))),
            0x9da1cd6c => Ok(Self::MessageActionPollAppendAnswer(Box::new(<crate::types::MessageActionPollAppendAnswer>::deserialize(buf)?))),
            0x399674dc => Ok(Self::MessageActionPollDeleteAnswer(Box::new(<crate::types::MessageActionPollDeleteAnswer>::deserialize(buf)?))),
            0x16605e3e => Ok(Self::MessageActionManagedBotCreated(Box::new(<crate::types::MessageActionManagedBotCreated>::deserialize(buf)?))),
            0x5d20bae8 => Ok(Self::MessageActionChangeCommunity(Box::new(<crate::types::MessageActionChangeCommunity>::deserialize(buf)?))),
            0x4a8bfe80 => Ok(Self::MessageActionChatJoinedViaCommunity(Box::new(<crate::types::MessageActionChatJoinedViaCommunity>::deserialize(buf)?))),
            0x34f87469 => Ok(Self::MessageActionGramTransfer(Box::new(<crate::types::MessageActionGramTransfer>::deserialize(buf)?))),
            0x69b8c4bf => Ok(Self::MessageActionWalletTonConnectRequest(Box::new(<crate::types::MessageActionWalletTonConnectRequest>::deserialize(buf)?))),
            0xc1d2f1c6 => Ok(Self::MessageActionNoPaidMessagesTokenUsed),
            0x444a6568 => Ok(Self::MessageActionStarGiftOnchainOffer(Box::new(<crate::types::MessageActionStarGiftOnchainOffer>::deserialize(buf)?))),
            0xe509b17b => Ok(Self::MessageActionBotInvite(Box::new(<crate::types::MessageActionBotInvite>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageActionEmpty> for MessageAction {
    fn from(_: crate::types::MessageActionEmpty) -> Self { Self::MessageActionEmpty }
}
impl From<crate::types::MessageActionChatCreate> for MessageAction {
    fn from(v: crate::types::MessageActionChatCreate) -> Self { Self::MessageActionChatCreate(Box::new(v)) }
}
impl From<crate::types::MessageActionChatEditTitle> for MessageAction {
    fn from(v: crate::types::MessageActionChatEditTitle) -> Self { Self::MessageActionChatEditTitle(Box::new(v)) }
}
impl From<crate::types::MessageActionChatEditPhoto> for MessageAction {
    fn from(v: crate::types::MessageActionChatEditPhoto) -> Self { Self::MessageActionChatEditPhoto(Box::new(v)) }
}
impl From<crate::types::MessageActionChatDeletePhoto> for MessageAction {
    fn from(_: crate::types::MessageActionChatDeletePhoto) -> Self { Self::MessageActionChatDeletePhoto }
}
impl From<crate::types::MessageActionChatAddUser> for MessageAction {
    fn from(v: crate::types::MessageActionChatAddUser) -> Self { Self::MessageActionChatAddUser(Box::new(v)) }
}
impl From<crate::types::MessageActionChatDeleteUser> for MessageAction {
    fn from(v: crate::types::MessageActionChatDeleteUser) -> Self { Self::MessageActionChatDeleteUser(Box::new(v)) }
}
impl From<crate::types::MessageActionChatJoinedByLink> for MessageAction {
    fn from(v: crate::types::MessageActionChatJoinedByLink) -> Self { Self::MessageActionChatJoinedByLink(Box::new(v)) }
}
impl From<crate::types::MessageActionChannelCreate> for MessageAction {
    fn from(v: crate::types::MessageActionChannelCreate) -> Self { Self::MessageActionChannelCreate(Box::new(v)) }
}
impl From<crate::types::MessageActionChatMigrateTo> for MessageAction {
    fn from(v: crate::types::MessageActionChatMigrateTo) -> Self { Self::MessageActionChatMigrateTo(Box::new(v)) }
}
impl From<crate::types::MessageActionChannelMigrateFrom> for MessageAction {
    fn from(v: crate::types::MessageActionChannelMigrateFrom) -> Self { Self::MessageActionChannelMigrateFrom(Box::new(v)) }
}
impl From<crate::types::MessageActionPinMessage> for MessageAction {
    fn from(_: crate::types::MessageActionPinMessage) -> Self { Self::MessageActionPinMessage }
}
impl From<crate::types::MessageActionHistoryClear> for MessageAction {
    fn from(_: crate::types::MessageActionHistoryClear) -> Self { Self::MessageActionHistoryClear }
}
impl From<crate::types::MessageActionGameScore> for MessageAction {
    fn from(v: crate::types::MessageActionGameScore) -> Self { Self::MessageActionGameScore(Box::new(v)) }
}
impl From<crate::types::MessageActionPaymentSentMe> for MessageAction {
    fn from(v: crate::types::MessageActionPaymentSentMe) -> Self { Self::MessageActionPaymentSentMe(Box::new(v)) }
}
impl From<crate::types::MessageActionPaymentSent> for MessageAction {
    fn from(v: crate::types::MessageActionPaymentSent) -> Self { Self::MessageActionPaymentSent(Box::new(v)) }
}
impl From<crate::types::MessageActionPhoneCall> for MessageAction {
    fn from(v: crate::types::MessageActionPhoneCall) -> Self { Self::MessageActionPhoneCall(Box::new(v)) }
}
impl From<crate::types::MessageActionScreenshotTaken> for MessageAction {
    fn from(_: crate::types::MessageActionScreenshotTaken) -> Self { Self::MessageActionScreenshotTaken }
}
impl From<crate::types::MessageActionCustomAction> for MessageAction {
    fn from(v: crate::types::MessageActionCustomAction) -> Self { Self::MessageActionCustomAction(Box::new(v)) }
}
impl From<crate::types::MessageActionBotAllowed> for MessageAction {
    fn from(v: crate::types::MessageActionBotAllowed) -> Self { Self::MessageActionBotAllowed(Box::new(v)) }
}
impl From<crate::types::MessageActionSecureValuesSentMe> for MessageAction {
    fn from(v: crate::types::MessageActionSecureValuesSentMe) -> Self { Self::MessageActionSecureValuesSentMe(Box::new(v)) }
}
impl From<crate::types::MessageActionSecureValuesSent> for MessageAction {
    fn from(v: crate::types::MessageActionSecureValuesSent) -> Self { Self::MessageActionSecureValuesSent(Box::new(v)) }
}
impl From<crate::types::MessageActionContactSignUp> for MessageAction {
    fn from(_: crate::types::MessageActionContactSignUp) -> Self { Self::MessageActionContactSignUp }
}
impl From<crate::types::MessageActionGeoProximityReached> for MessageAction {
    fn from(v: crate::types::MessageActionGeoProximityReached) -> Self { Self::MessageActionGeoProximityReached(Box::new(v)) }
}
impl From<crate::types::MessageActionGroupCall> for MessageAction {
    fn from(v: crate::types::MessageActionGroupCall) -> Self { Self::MessageActionGroupCall(Box::new(v)) }
}
impl From<crate::types::MessageActionInviteToGroupCall> for MessageAction {
    fn from(v: crate::types::MessageActionInviteToGroupCall) -> Self { Self::MessageActionInviteToGroupCall(Box::new(v)) }
}
impl From<crate::types::MessageActionSetMessagesTTL> for MessageAction {
    fn from(v: crate::types::MessageActionSetMessagesTTL) -> Self { Self::MessageActionSetMessagesTTL(Box::new(v)) }
}
impl From<crate::types::MessageActionGroupCallScheduled> for MessageAction {
    fn from(v: crate::types::MessageActionGroupCallScheduled) -> Self { Self::MessageActionGroupCallScheduled(Box::new(v)) }
}
impl From<crate::types::MessageActionSetChatTheme> for MessageAction {
    fn from(v: crate::types::MessageActionSetChatTheme) -> Self { Self::MessageActionSetChatTheme(Box::new(v)) }
}
impl From<crate::types::MessageActionChatJoinedByRequest> for MessageAction {
    fn from(_: crate::types::MessageActionChatJoinedByRequest) -> Self { Self::MessageActionChatJoinedByRequest }
}
impl From<crate::types::MessageActionWebViewDataSentMe> for MessageAction {
    fn from(v: crate::types::MessageActionWebViewDataSentMe) -> Self { Self::MessageActionWebViewDataSentMe(Box::new(v)) }
}
impl From<crate::types::MessageActionWebViewDataSent> for MessageAction {
    fn from(v: crate::types::MessageActionWebViewDataSent) -> Self { Self::MessageActionWebViewDataSent(Box::new(v)) }
}
impl From<crate::types::MessageActionGiftPremium> for MessageAction {
    fn from(v: crate::types::MessageActionGiftPremium) -> Self { Self::MessageActionGiftPremium(Box::new(v)) }
}
impl From<crate::types::MessageActionTopicCreate> for MessageAction {
    fn from(v: crate::types::MessageActionTopicCreate) -> Self { Self::MessageActionTopicCreate(Box::new(v)) }
}
impl From<crate::types::MessageActionTopicEdit> for MessageAction {
    fn from(v: crate::types::MessageActionTopicEdit) -> Self { Self::MessageActionTopicEdit(Box::new(v)) }
}
impl From<crate::types::MessageActionSuggestProfilePhoto> for MessageAction {
    fn from(v: crate::types::MessageActionSuggestProfilePhoto) -> Self { Self::MessageActionSuggestProfilePhoto(Box::new(v)) }
}
impl From<crate::types::MessageActionRequestedPeer> for MessageAction {
    fn from(v: crate::types::MessageActionRequestedPeer) -> Self { Self::MessageActionRequestedPeer(Box::new(v)) }
}
impl From<crate::types::MessageActionSetChatWallPaper> for MessageAction {
    fn from(v: crate::types::MessageActionSetChatWallPaper) -> Self { Self::MessageActionSetChatWallPaper(Box::new(v)) }
}
impl From<crate::types::MessageActionGiftCode> for MessageAction {
    fn from(v: crate::types::MessageActionGiftCode) -> Self { Self::MessageActionGiftCode(Box::new(v)) }
}
impl From<crate::types::MessageActionGiveawayLaunch> for MessageAction {
    fn from(v: crate::types::MessageActionGiveawayLaunch) -> Self { Self::MessageActionGiveawayLaunch(Box::new(v)) }
}
impl From<crate::types::MessageActionGiveawayResults> for MessageAction {
    fn from(v: crate::types::MessageActionGiveawayResults) -> Self { Self::MessageActionGiveawayResults(Box::new(v)) }
}
impl From<crate::types::MessageActionBoostApply> for MessageAction {
    fn from(v: crate::types::MessageActionBoostApply) -> Self { Self::MessageActionBoostApply(Box::new(v)) }
}
impl From<crate::types::MessageActionRequestedPeerSentMe> for MessageAction {
    fn from(v: crate::types::MessageActionRequestedPeerSentMe) -> Self { Self::MessageActionRequestedPeerSentMe(Box::new(v)) }
}
impl From<crate::types::MessageActionPaymentRefunded> for MessageAction {
    fn from(v: crate::types::MessageActionPaymentRefunded) -> Self { Self::MessageActionPaymentRefunded(Box::new(v)) }
}
impl From<crate::types::MessageActionGiftStars> for MessageAction {
    fn from(v: crate::types::MessageActionGiftStars) -> Self { Self::MessageActionGiftStars(Box::new(v)) }
}
impl From<crate::types::MessageActionPrizeStars> for MessageAction {
    fn from(v: crate::types::MessageActionPrizeStars) -> Self { Self::MessageActionPrizeStars(Box::new(v)) }
}
impl From<crate::types::MessageActionStarGift> for MessageAction {
    fn from(v: crate::types::MessageActionStarGift) -> Self { Self::MessageActionStarGift(Box::new(v)) }
}
impl From<crate::types::MessageActionStarGiftUnique> for MessageAction {
    fn from(v: crate::types::MessageActionStarGiftUnique) -> Self { Self::MessageActionStarGiftUnique(Box::new(v)) }
}
impl From<crate::types::MessageActionPaidMessagesRefunded> for MessageAction {
    fn from(v: crate::types::MessageActionPaidMessagesRefunded) -> Self { Self::MessageActionPaidMessagesRefunded(Box::new(v)) }
}
impl From<crate::types::MessageActionPaidMessagesPrice> for MessageAction {
    fn from(v: crate::types::MessageActionPaidMessagesPrice) -> Self { Self::MessageActionPaidMessagesPrice(Box::new(v)) }
}
impl From<crate::types::MessageActionConferenceCall> for MessageAction {
    fn from(v: crate::types::MessageActionConferenceCall) -> Self { Self::MessageActionConferenceCall(Box::new(v)) }
}
impl From<crate::types::MessageActionTodoCompletions> for MessageAction {
    fn from(v: crate::types::MessageActionTodoCompletions) -> Self { Self::MessageActionTodoCompletions(Box::new(v)) }
}
impl From<crate::types::MessageActionTodoAppendTasks> for MessageAction {
    fn from(v: crate::types::MessageActionTodoAppendTasks) -> Self { Self::MessageActionTodoAppendTasks(Box::new(v)) }
}
impl From<crate::types::MessageActionSuggestedPostApproval> for MessageAction {
    fn from(v: crate::types::MessageActionSuggestedPostApproval) -> Self { Self::MessageActionSuggestedPostApproval(Box::new(v)) }
}
impl From<crate::types::MessageActionSuggestedPostSuccess> for MessageAction {
    fn from(v: crate::types::MessageActionSuggestedPostSuccess) -> Self { Self::MessageActionSuggestedPostSuccess(Box::new(v)) }
}
impl From<crate::types::MessageActionSuggestedPostRefund> for MessageAction {
    fn from(v: crate::types::MessageActionSuggestedPostRefund) -> Self { Self::MessageActionSuggestedPostRefund(Box::new(v)) }
}
impl From<crate::types::MessageActionGiftTon> for MessageAction {
    fn from(v: crate::types::MessageActionGiftTon) -> Self { Self::MessageActionGiftTon(Box::new(v)) }
}
impl From<crate::types::MessageActionSuggestBirthday> for MessageAction {
    fn from(v: crate::types::MessageActionSuggestBirthday) -> Self { Self::MessageActionSuggestBirthday(Box::new(v)) }
}
impl From<crate::types::MessageActionStarGiftPurchaseOffer> for MessageAction {
    fn from(v: crate::types::MessageActionStarGiftPurchaseOffer) -> Self { Self::MessageActionStarGiftPurchaseOffer(Box::new(v)) }
}
impl From<crate::types::MessageActionStarGiftPurchaseOfferDeclined> for MessageAction {
    fn from(v: crate::types::MessageActionStarGiftPurchaseOfferDeclined) -> Self { Self::MessageActionStarGiftPurchaseOfferDeclined(Box::new(v)) }
}
impl From<crate::types::MessageActionNewCreatorPending> for MessageAction {
    fn from(v: crate::types::MessageActionNewCreatorPending) -> Self { Self::MessageActionNewCreatorPending(Box::new(v)) }
}
impl From<crate::types::MessageActionChangeCreator> for MessageAction {
    fn from(v: crate::types::MessageActionChangeCreator) -> Self { Self::MessageActionChangeCreator(Box::new(v)) }
}
impl From<crate::types::MessageActionNoForwardsToggle> for MessageAction {
    fn from(v: crate::types::MessageActionNoForwardsToggle) -> Self { Self::MessageActionNoForwardsToggle(Box::new(v)) }
}
impl From<crate::types::MessageActionNoForwardsRequest> for MessageAction {
    fn from(v: crate::types::MessageActionNoForwardsRequest) -> Self { Self::MessageActionNoForwardsRequest(Box::new(v)) }
}
impl From<crate::types::MessageActionPollAppendAnswer> for MessageAction {
    fn from(v: crate::types::MessageActionPollAppendAnswer) -> Self { Self::MessageActionPollAppendAnswer(Box::new(v)) }
}
impl From<crate::types::MessageActionPollDeleteAnswer> for MessageAction {
    fn from(v: crate::types::MessageActionPollDeleteAnswer) -> Self { Self::MessageActionPollDeleteAnswer(Box::new(v)) }
}
impl From<crate::types::MessageActionManagedBotCreated> for MessageAction {
    fn from(v: crate::types::MessageActionManagedBotCreated) -> Self { Self::MessageActionManagedBotCreated(Box::new(v)) }
}
impl From<crate::types::MessageActionChangeCommunity> for MessageAction {
    fn from(v: crate::types::MessageActionChangeCommunity) -> Self { Self::MessageActionChangeCommunity(Box::new(v)) }
}
impl From<crate::types::MessageActionChatJoinedViaCommunity> for MessageAction {
    fn from(v: crate::types::MessageActionChatJoinedViaCommunity) -> Self { Self::MessageActionChatJoinedViaCommunity(Box::new(v)) }
}
impl From<crate::types::MessageActionGramTransfer> for MessageAction {
    fn from(v: crate::types::MessageActionGramTransfer) -> Self { Self::MessageActionGramTransfer(Box::new(v)) }
}
impl From<crate::types::MessageActionWalletTonConnectRequest> for MessageAction {
    fn from(v: crate::types::MessageActionWalletTonConnectRequest) -> Self { Self::MessageActionWalletTonConnectRequest(Box::new(v)) }
}
impl From<crate::types::MessageActionNoPaidMessagesTokenUsed> for MessageAction {
    fn from(_: crate::types::MessageActionNoPaidMessagesTokenUsed) -> Self { Self::MessageActionNoPaidMessagesTokenUsed }
}
impl From<crate::types::MessageActionStarGiftOnchainOffer> for MessageAction {
    fn from(v: crate::types::MessageActionStarGiftOnchainOffer) -> Self { Self::MessageActionStarGiftOnchainOffer(Box::new(v)) }
}
impl From<crate::types::MessageActionBotInvite> for MessageAction {
    fn from(v: crate::types::MessageActionBotInvite) -> Self { Self::MessageActionBotInvite(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageEntity {
    MessageEntityUnknown(Box<crate::types::MessageEntityUnknown>),
    MessageEntityMention(Box<crate::types::MessageEntityMention>),
    MessageEntityHashtag(Box<crate::types::MessageEntityHashtag>),
    MessageEntityBotCommand(Box<crate::types::MessageEntityBotCommand>),
    MessageEntityUrl(Box<crate::types::MessageEntityUrl>),
    MessageEntityEmail(Box<crate::types::MessageEntityEmail>),
    MessageEntityBold(Box<crate::types::MessageEntityBold>),
    MessageEntityItalic(Box<crate::types::MessageEntityItalic>),
    MessageEntityCode(Box<crate::types::MessageEntityCode>),
    MessageEntityPre(Box<crate::types::MessageEntityPre>),
    MessageEntityTextUrl(Box<crate::types::MessageEntityTextUrl>),
    MessageEntityMentionName(Box<crate::types::MessageEntityMentionName>),
    InputMessageEntityMentionName(Box<crate::types::InputMessageEntityMentionName>),
    MessageEntityPhone(Box<crate::types::MessageEntityPhone>),
    MessageEntityCashtag(Box<crate::types::MessageEntityCashtag>),
    MessageEntityUnderline(Box<crate::types::MessageEntityUnderline>),
    MessageEntityStrike(Box<crate::types::MessageEntityStrike>),
    MessageEntityBankCard(Box<crate::types::MessageEntityBankCard>),
    MessageEntitySpoiler(Box<crate::types::MessageEntitySpoiler>),
    MessageEntityCustomEmoji(Box<crate::types::MessageEntityCustomEmoji>),
    MessageEntityBlockquote(Box<crate::types::MessageEntityBlockquote>),
    MessageEntityFormattedDate(Box<crate::types::MessageEntityFormattedDate>),
    MessageEntityDiffInsert(Box<crate::types::MessageEntityDiffInsert>),
    MessageEntityDiffReplace(Box<crate::types::MessageEntityDiffReplace>),
    MessageEntityDiffDelete(Box<crate::types::MessageEntityDiffDelete>),
    MessageEntityTonAddress(Box<crate::types::MessageEntityTonAddress>),
}
impl crate::Serializable for MessageEntity {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageEntityUnknown(v) => v.serialize(buf),
            Self::MessageEntityMention(v) => v.serialize(buf),
            Self::MessageEntityHashtag(v) => v.serialize(buf),
            Self::MessageEntityBotCommand(v) => v.serialize(buf),
            Self::MessageEntityUrl(v) => v.serialize(buf),
            Self::MessageEntityEmail(v) => v.serialize(buf),
            Self::MessageEntityBold(v) => v.serialize(buf),
            Self::MessageEntityItalic(v) => v.serialize(buf),
            Self::MessageEntityCode(v) => v.serialize(buf),
            Self::MessageEntityPre(v) => v.serialize(buf),
            Self::MessageEntityTextUrl(v) => v.serialize(buf),
            Self::MessageEntityMentionName(v) => v.serialize(buf),
            Self::InputMessageEntityMentionName(v) => v.serialize(buf),
            Self::MessageEntityPhone(v) => v.serialize(buf),
            Self::MessageEntityCashtag(v) => v.serialize(buf),
            Self::MessageEntityUnderline(v) => v.serialize(buf),
            Self::MessageEntityStrike(v) => v.serialize(buf),
            Self::MessageEntityBankCard(v) => v.serialize(buf),
            Self::MessageEntitySpoiler(v) => v.serialize(buf),
            Self::MessageEntityCustomEmoji(v) => v.serialize(buf),
            Self::MessageEntityBlockquote(v) => v.serialize(buf),
            Self::MessageEntityFormattedDate(v) => v.serialize(buf),
            Self::MessageEntityDiffInsert(v) => v.serialize(buf),
            Self::MessageEntityDiffReplace(v) => v.serialize(buf),
            Self::MessageEntityDiffDelete(v) => v.serialize(buf),
            Self::MessageEntityTonAddress(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageEntity {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbb92ba95 => Ok(Self::MessageEntityUnknown(Box::new(<crate::types::MessageEntityUnknown>::deserialize(buf)?))),
            0xfa04579d => Ok(Self::MessageEntityMention(Box::new(<crate::types::MessageEntityMention>::deserialize(buf)?))),
            0x6f635b0d => Ok(Self::MessageEntityHashtag(Box::new(<crate::types::MessageEntityHashtag>::deserialize(buf)?))),
            0x6cef8ac7 => Ok(Self::MessageEntityBotCommand(Box::new(<crate::types::MessageEntityBotCommand>::deserialize(buf)?))),
            0x6ed02538 => Ok(Self::MessageEntityUrl(Box::new(<crate::types::MessageEntityUrl>::deserialize(buf)?))),
            0x64e475c2 => Ok(Self::MessageEntityEmail(Box::new(<crate::types::MessageEntityEmail>::deserialize(buf)?))),
            0xbd610bc9 => Ok(Self::MessageEntityBold(Box::new(<crate::types::MessageEntityBold>::deserialize(buf)?))),
            0x826f8b60 => Ok(Self::MessageEntityItalic(Box::new(<crate::types::MessageEntityItalic>::deserialize(buf)?))),
            0x28a20571 => Ok(Self::MessageEntityCode(Box::new(<crate::types::MessageEntityCode>::deserialize(buf)?))),
            0x73924be0 => Ok(Self::MessageEntityPre(Box::new(<crate::types::MessageEntityPre>::deserialize(buf)?))),
            0x76a6d327 => Ok(Self::MessageEntityTextUrl(Box::new(<crate::types::MessageEntityTextUrl>::deserialize(buf)?))),
            0xdc7b1140 => Ok(Self::MessageEntityMentionName(Box::new(<crate::types::MessageEntityMentionName>::deserialize(buf)?))),
            0x208e68c9 => Ok(Self::InputMessageEntityMentionName(Box::new(<crate::types::InputMessageEntityMentionName>::deserialize(buf)?))),
            0x9b69e34b => Ok(Self::MessageEntityPhone(Box::new(<crate::types::MessageEntityPhone>::deserialize(buf)?))),
            0x4c4e743f => Ok(Self::MessageEntityCashtag(Box::new(<crate::types::MessageEntityCashtag>::deserialize(buf)?))),
            0x9c4e7e8b => Ok(Self::MessageEntityUnderline(Box::new(<crate::types::MessageEntityUnderline>::deserialize(buf)?))),
            0xbf0693d4 => Ok(Self::MessageEntityStrike(Box::new(<crate::types::MessageEntityStrike>::deserialize(buf)?))),
            0x761e6af4 => Ok(Self::MessageEntityBankCard(Box::new(<crate::types::MessageEntityBankCard>::deserialize(buf)?))),
            0x32ca960f => Ok(Self::MessageEntitySpoiler(Box::new(<crate::types::MessageEntitySpoiler>::deserialize(buf)?))),
            0xc8cf05f8 => Ok(Self::MessageEntityCustomEmoji(Box::new(<crate::types::MessageEntityCustomEmoji>::deserialize(buf)?))),
            0xf1ccaaac => Ok(Self::MessageEntityBlockquote(Box::new(<crate::types::MessageEntityBlockquote>::deserialize(buf)?))),
            0x904ac7c7 => Ok(Self::MessageEntityFormattedDate(Box::new(<crate::types::MessageEntityFormattedDate>::deserialize(buf)?))),
            0x71777116 => Ok(Self::MessageEntityDiffInsert(Box::new(<crate::types::MessageEntityDiffInsert>::deserialize(buf)?))),
            0xc6c1e5a7 => Ok(Self::MessageEntityDiffReplace(Box::new(<crate::types::MessageEntityDiffReplace>::deserialize(buf)?))),
            0x0652c1c5 => Ok(Self::MessageEntityDiffDelete(Box::new(<crate::types::MessageEntityDiffDelete>::deserialize(buf)?))),
            0xfdabbfcd => Ok(Self::MessageEntityTonAddress(Box::new(<crate::types::MessageEntityTonAddress>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageEntityUnknown> for MessageEntity {
    fn from(v: crate::types::MessageEntityUnknown) -> Self { Self::MessageEntityUnknown(Box::new(v)) }
}
impl From<crate::types::MessageEntityMention> for MessageEntity {
    fn from(v: crate::types::MessageEntityMention) -> Self { Self::MessageEntityMention(Box::new(v)) }
}
impl From<crate::types::MessageEntityHashtag> for MessageEntity {
    fn from(v: crate::types::MessageEntityHashtag) -> Self { Self::MessageEntityHashtag(Box::new(v)) }
}
impl From<crate::types::MessageEntityBotCommand> for MessageEntity {
    fn from(v: crate::types::MessageEntityBotCommand) -> Self { Self::MessageEntityBotCommand(Box::new(v)) }
}
impl From<crate::types::MessageEntityUrl> for MessageEntity {
    fn from(v: crate::types::MessageEntityUrl) -> Self { Self::MessageEntityUrl(Box::new(v)) }
}
impl From<crate::types::MessageEntityEmail> for MessageEntity {
    fn from(v: crate::types::MessageEntityEmail) -> Self { Self::MessageEntityEmail(Box::new(v)) }
}
impl From<crate::types::MessageEntityBold> for MessageEntity {
    fn from(v: crate::types::MessageEntityBold) -> Self { Self::MessageEntityBold(Box::new(v)) }
}
impl From<crate::types::MessageEntityItalic> for MessageEntity {
    fn from(v: crate::types::MessageEntityItalic) -> Self { Self::MessageEntityItalic(Box::new(v)) }
}
impl From<crate::types::MessageEntityCode> for MessageEntity {
    fn from(v: crate::types::MessageEntityCode) -> Self { Self::MessageEntityCode(Box::new(v)) }
}
impl From<crate::types::MessageEntityPre> for MessageEntity {
    fn from(v: crate::types::MessageEntityPre) -> Self { Self::MessageEntityPre(Box::new(v)) }
}
impl From<crate::types::MessageEntityTextUrl> for MessageEntity {
    fn from(v: crate::types::MessageEntityTextUrl) -> Self { Self::MessageEntityTextUrl(Box::new(v)) }
}
impl From<crate::types::MessageEntityMentionName> for MessageEntity {
    fn from(v: crate::types::MessageEntityMentionName) -> Self { Self::MessageEntityMentionName(Box::new(v)) }
}
impl From<crate::types::InputMessageEntityMentionName> for MessageEntity {
    fn from(v: crate::types::InputMessageEntityMentionName) -> Self { Self::InputMessageEntityMentionName(Box::new(v)) }
}
impl From<crate::types::MessageEntityPhone> for MessageEntity {
    fn from(v: crate::types::MessageEntityPhone) -> Self { Self::MessageEntityPhone(Box::new(v)) }
}
impl From<crate::types::MessageEntityCashtag> for MessageEntity {
    fn from(v: crate::types::MessageEntityCashtag) -> Self { Self::MessageEntityCashtag(Box::new(v)) }
}
impl From<crate::types::MessageEntityUnderline> for MessageEntity {
    fn from(v: crate::types::MessageEntityUnderline) -> Self { Self::MessageEntityUnderline(Box::new(v)) }
}
impl From<crate::types::MessageEntityStrike> for MessageEntity {
    fn from(v: crate::types::MessageEntityStrike) -> Self { Self::MessageEntityStrike(Box::new(v)) }
}
impl From<crate::types::MessageEntityBankCard> for MessageEntity {
    fn from(v: crate::types::MessageEntityBankCard) -> Self { Self::MessageEntityBankCard(Box::new(v)) }
}
impl From<crate::types::MessageEntitySpoiler> for MessageEntity {
    fn from(v: crate::types::MessageEntitySpoiler) -> Self { Self::MessageEntitySpoiler(Box::new(v)) }
}
impl From<crate::types::MessageEntityCustomEmoji> for MessageEntity {
    fn from(v: crate::types::MessageEntityCustomEmoji) -> Self { Self::MessageEntityCustomEmoji(Box::new(v)) }
}
impl From<crate::types::MessageEntityBlockquote> for MessageEntity {
    fn from(v: crate::types::MessageEntityBlockquote) -> Self { Self::MessageEntityBlockquote(Box::new(v)) }
}
impl From<crate::types::MessageEntityFormattedDate> for MessageEntity {
    fn from(v: crate::types::MessageEntityFormattedDate) -> Self { Self::MessageEntityFormattedDate(Box::new(v)) }
}
impl From<crate::types::MessageEntityDiffInsert> for MessageEntity {
    fn from(v: crate::types::MessageEntityDiffInsert) -> Self { Self::MessageEntityDiffInsert(Box::new(v)) }
}
impl From<crate::types::MessageEntityDiffReplace> for MessageEntity {
    fn from(v: crate::types::MessageEntityDiffReplace) -> Self { Self::MessageEntityDiffReplace(Box::new(v)) }
}
impl From<crate::types::MessageEntityDiffDelete> for MessageEntity {
    fn from(v: crate::types::MessageEntityDiffDelete) -> Self { Self::MessageEntityDiffDelete(Box::new(v)) }
}
impl From<crate::types::MessageEntityTonAddress> for MessageEntity {
    fn from(v: crate::types::MessageEntityTonAddress) -> Self { Self::MessageEntityTonAddress(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageExtendedMedia {
    MessageExtendedMediaPreview(Box<crate::types::MessageExtendedMediaPreview>),
    MessageExtendedMedia(Box<crate::types::MessageExtendedMedia>),
}
impl crate::Serializable for MessageExtendedMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageExtendedMediaPreview(v) => v.serialize(buf),
            Self::MessageExtendedMedia(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageExtendedMedia {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xad628cc8 => Ok(Self::MessageExtendedMediaPreview(Box::new(<crate::types::MessageExtendedMediaPreview>::deserialize(buf)?))),
            0xee479c64 => Ok(Self::MessageExtendedMedia(Box::new(<crate::types::MessageExtendedMedia>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageExtendedMediaPreview> for MessageExtendedMedia {
    fn from(v: crate::types::MessageExtendedMediaPreview) -> Self { Self::MessageExtendedMediaPreview(Box::new(v)) }
}
impl From<crate::types::MessageExtendedMedia> for MessageExtendedMedia {
    fn from(v: crate::types::MessageExtendedMedia) -> Self { Self::MessageExtendedMedia(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageFwdHeader {
    MessageFwdHeader(Box<crate::types::MessageFwdHeader>),
}
impl crate::Serializable for MessageFwdHeader {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageFwdHeader(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageFwdHeader {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4e4df4bb => Ok(Self::MessageFwdHeader(Box::new(<crate::types::MessageFwdHeader>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageFwdHeader> for MessageFwdHeader {
    fn from(v: crate::types::MessageFwdHeader) -> Self { Self::MessageFwdHeader(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageMedia {
    MessageMediaEmpty,
    MessageMediaPhoto(Box<crate::types::MessageMediaPhoto>),
    MessageMediaGeo(Box<crate::types::MessageMediaGeo>),
    MessageMediaContact(Box<crate::types::MessageMediaContact>),
    MessageMediaUnsupported,
    MessageMediaDocument(Box<crate::types::MessageMediaDocument>),
    MessageMediaWebPage(Box<crate::types::MessageMediaWebPage>),
    MessageMediaVenue(Box<crate::types::MessageMediaVenue>),
    MessageMediaGame(Box<crate::types::MessageMediaGame>),
    MessageMediaInvoice(Box<crate::types::MessageMediaInvoice>),
    MessageMediaGeoLive(Box<crate::types::MessageMediaGeoLive>),
    MessageMediaPoll(Box<crate::types::MessageMediaPoll>),
    MessageMediaDice(Box<crate::types::MessageMediaDice>),
    MessageMediaStory(Box<crate::types::MessageMediaStory>),
    MessageMediaGiveaway(Box<crate::types::MessageMediaGiveaway>),
    MessageMediaGiveawayResults(Box<crate::types::MessageMediaGiveawayResults>),
    MessageMediaPaidMedia(Box<crate::types::MessageMediaPaidMedia>),
    MessageMediaToDo(Box<crate::types::MessageMediaToDo>),
    MessageMediaVideoStream(Box<crate::types::MessageMediaVideoStream>),
    MessageMediaWidget(Box<crate::types::MessageMediaWidget>),
}
impl crate::Serializable for MessageMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageMediaEmpty => 0x3ded6320u32.serialize(buf),
            Self::MessageMediaPhoto(v) => v.serialize(buf),
            Self::MessageMediaGeo(v) => v.serialize(buf),
            Self::MessageMediaContact(v) => v.serialize(buf),
            Self::MessageMediaUnsupported => 0x9f84f49eu32.serialize(buf),
            Self::MessageMediaDocument(v) => v.serialize(buf),
            Self::MessageMediaWebPage(v) => v.serialize(buf),
            Self::MessageMediaVenue(v) => v.serialize(buf),
            Self::MessageMediaGame(v) => v.serialize(buf),
            Self::MessageMediaInvoice(v) => v.serialize(buf),
            Self::MessageMediaGeoLive(v) => v.serialize(buf),
            Self::MessageMediaPoll(v) => v.serialize(buf),
            Self::MessageMediaDice(v) => v.serialize(buf),
            Self::MessageMediaStory(v) => v.serialize(buf),
            Self::MessageMediaGiveaway(v) => v.serialize(buf),
            Self::MessageMediaGiveawayResults(v) => v.serialize(buf),
            Self::MessageMediaPaidMedia(v) => v.serialize(buf),
            Self::MessageMediaToDo(v) => v.serialize(buf),
            Self::MessageMediaVideoStream(v) => v.serialize(buf),
            Self::MessageMediaWidget(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageMedia {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3ded6320 => Ok(Self::MessageMediaEmpty),
            0xe216eb63 => Ok(Self::MessageMediaPhoto(Box::new(<crate::types::MessageMediaPhoto>::deserialize(buf)?))),
            0x56e0d474 => Ok(Self::MessageMediaGeo(Box::new(<crate::types::MessageMediaGeo>::deserialize(buf)?))),
            0x70322949 => Ok(Self::MessageMediaContact(Box::new(<crate::types::MessageMediaContact>::deserialize(buf)?))),
            0x9f84f49e => Ok(Self::MessageMediaUnsupported),
            0x52d8ccd9 => Ok(Self::MessageMediaDocument(Box::new(<crate::types::MessageMediaDocument>::deserialize(buf)?))),
            0xddf10c3b => Ok(Self::MessageMediaWebPage(Box::new(<crate::types::MessageMediaWebPage>::deserialize(buf)?))),
            0x2ec0533f => Ok(Self::MessageMediaVenue(Box::new(<crate::types::MessageMediaVenue>::deserialize(buf)?))),
            0xfdb19008 => Ok(Self::MessageMediaGame(Box::new(<crate::types::MessageMediaGame>::deserialize(buf)?))),
            0xf6a548d3 => Ok(Self::MessageMediaInvoice(Box::new(<crate::types::MessageMediaInvoice>::deserialize(buf)?))),
            0xb940c666 => Ok(Self::MessageMediaGeoLive(Box::new(<crate::types::MessageMediaGeoLive>::deserialize(buf)?))),
            0x773f4e66 => Ok(Self::MessageMediaPoll(Box::new(<crate::types::MessageMediaPoll>::deserialize(buf)?))),
            0x08cbec07 => Ok(Self::MessageMediaDice(Box::new(<crate::types::MessageMediaDice>::deserialize(buf)?))),
            0x68cb6283 => Ok(Self::MessageMediaStory(Box::new(<crate::types::MessageMediaStory>::deserialize(buf)?))),
            0xaa073beb => Ok(Self::MessageMediaGiveaway(Box::new(<crate::types::MessageMediaGiveaway>::deserialize(buf)?))),
            0xceaa3ea1 => Ok(Self::MessageMediaGiveawayResults(Box::new(<crate::types::MessageMediaGiveawayResults>::deserialize(buf)?))),
            0xa8852491 => Ok(Self::MessageMediaPaidMedia(Box::new(<crate::types::MessageMediaPaidMedia>::deserialize(buf)?))),
            0x8a53b014 => Ok(Self::MessageMediaToDo(Box::new(<crate::types::MessageMediaToDo>::deserialize(buf)?))),
            0xca5cab89 => Ok(Self::MessageMediaVideoStream(Box::new(<crate::types::MessageMediaVideoStream>::deserialize(buf)?))),
            0x2238f214 => Ok(Self::MessageMediaWidget(Box::new(<crate::types::MessageMediaWidget>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageMediaEmpty> for MessageMedia {
    fn from(_: crate::types::MessageMediaEmpty) -> Self { Self::MessageMediaEmpty }
}
impl From<crate::types::MessageMediaPhoto> for MessageMedia {
    fn from(v: crate::types::MessageMediaPhoto) -> Self { Self::MessageMediaPhoto(Box::new(v)) }
}
impl From<crate::types::MessageMediaGeo> for MessageMedia {
    fn from(v: crate::types::MessageMediaGeo) -> Self { Self::MessageMediaGeo(Box::new(v)) }
}
impl From<crate::types::MessageMediaContact> for MessageMedia {
    fn from(v: crate::types::MessageMediaContact) -> Self { Self::MessageMediaContact(Box::new(v)) }
}
impl From<crate::types::MessageMediaUnsupported> for MessageMedia {
    fn from(_: crate::types::MessageMediaUnsupported) -> Self { Self::MessageMediaUnsupported }
}
impl From<crate::types::MessageMediaDocument> for MessageMedia {
    fn from(v: crate::types::MessageMediaDocument) -> Self { Self::MessageMediaDocument(Box::new(v)) }
}
impl From<crate::types::MessageMediaWebPage> for MessageMedia {
    fn from(v: crate::types::MessageMediaWebPage) -> Self { Self::MessageMediaWebPage(Box::new(v)) }
}
impl From<crate::types::MessageMediaVenue> for MessageMedia {
    fn from(v: crate::types::MessageMediaVenue) -> Self { Self::MessageMediaVenue(Box::new(v)) }
}
impl From<crate::types::MessageMediaGame> for MessageMedia {
    fn from(v: crate::types::MessageMediaGame) -> Self { Self::MessageMediaGame(Box::new(v)) }
}
impl From<crate::types::MessageMediaInvoice> for MessageMedia {
    fn from(v: crate::types::MessageMediaInvoice) -> Self { Self::MessageMediaInvoice(Box::new(v)) }
}
impl From<crate::types::MessageMediaGeoLive> for MessageMedia {
    fn from(v: crate::types::MessageMediaGeoLive) -> Self { Self::MessageMediaGeoLive(Box::new(v)) }
}
impl From<crate::types::MessageMediaPoll> for MessageMedia {
    fn from(v: crate::types::MessageMediaPoll) -> Self { Self::MessageMediaPoll(Box::new(v)) }
}
impl From<crate::types::MessageMediaDice> for MessageMedia {
    fn from(v: crate::types::MessageMediaDice) -> Self { Self::MessageMediaDice(Box::new(v)) }
}
impl From<crate::types::MessageMediaStory> for MessageMedia {
    fn from(v: crate::types::MessageMediaStory) -> Self { Self::MessageMediaStory(Box::new(v)) }
}
impl From<crate::types::MessageMediaGiveaway> for MessageMedia {
    fn from(v: crate::types::MessageMediaGiveaway) -> Self { Self::MessageMediaGiveaway(Box::new(v)) }
}
impl From<crate::types::MessageMediaGiveawayResults> for MessageMedia {
    fn from(v: crate::types::MessageMediaGiveawayResults) -> Self { Self::MessageMediaGiveawayResults(Box::new(v)) }
}
impl From<crate::types::MessageMediaPaidMedia> for MessageMedia {
    fn from(v: crate::types::MessageMediaPaidMedia) -> Self { Self::MessageMediaPaidMedia(Box::new(v)) }
}
impl From<crate::types::MessageMediaToDo> for MessageMedia {
    fn from(v: crate::types::MessageMediaToDo) -> Self { Self::MessageMediaToDo(Box::new(v)) }
}
impl From<crate::types::MessageMediaVideoStream> for MessageMedia {
    fn from(v: crate::types::MessageMediaVideoStream) -> Self { Self::MessageMediaVideoStream(Box::new(v)) }
}
impl From<crate::types::MessageMediaWidget> for MessageMedia {
    fn from(v: crate::types::MessageMediaWidget) -> Self { Self::MessageMediaWidget(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessagePeerReaction {
    MessagePeerReaction(Box<crate::types::MessagePeerReaction>),
}
impl crate::Serializable for MessagePeerReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessagePeerReaction(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessagePeerReaction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8c79b63c => Ok(Self::MessagePeerReaction(Box::new(<crate::types::MessagePeerReaction>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessagePeerReaction> for MessagePeerReaction {
    fn from(v: crate::types::MessagePeerReaction) -> Self { Self::MessagePeerReaction(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessagePeerVote {
    MessagePeerVote(Box<crate::types::MessagePeerVote>),
    MessagePeerVoteInputOption(Box<crate::types::MessagePeerVoteInputOption>),
    MessagePeerVoteMultiple(Box<crate::types::MessagePeerVoteMultiple>),
}
impl crate::Serializable for MessagePeerVote {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessagePeerVote(v) => v.serialize(buf),
            Self::MessagePeerVoteInputOption(v) => v.serialize(buf),
            Self::MessagePeerVoteMultiple(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessagePeerVote {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb6cc2d5c => Ok(Self::MessagePeerVote(Box::new(<crate::types::MessagePeerVote>::deserialize(buf)?))),
            0x74cda504 => Ok(Self::MessagePeerVoteInputOption(Box::new(<crate::types::MessagePeerVoteInputOption>::deserialize(buf)?))),
            0x4628f6e6 => Ok(Self::MessagePeerVoteMultiple(Box::new(<crate::types::MessagePeerVoteMultiple>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessagePeerVote> for MessagePeerVote {
    fn from(v: crate::types::MessagePeerVote) -> Self { Self::MessagePeerVote(Box::new(v)) }
}
impl From<crate::types::MessagePeerVoteInputOption> for MessagePeerVote {
    fn from(v: crate::types::MessagePeerVoteInputOption) -> Self { Self::MessagePeerVoteInputOption(Box::new(v)) }
}
impl From<crate::types::MessagePeerVoteMultiple> for MessagePeerVote {
    fn from(v: crate::types::MessagePeerVoteMultiple) -> Self { Self::MessagePeerVoteMultiple(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageRange {
    MessageRange(Box<crate::types::MessageRange>),
}
impl crate::Serializable for MessageRange {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageRange(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageRange {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0ae30253 => Ok(Self::MessageRange(Box::new(<crate::types::MessageRange>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageRange> for MessageRange {
    fn from(v: crate::types::MessageRange) -> Self { Self::MessageRange(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageReactions {
    MessageReactions(Box<crate::types::MessageReactions>),
}
impl crate::Serializable for MessageReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageReactions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageReactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0a339f0b => Ok(Self::MessageReactions(Box::new(<crate::types::MessageReactions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageReactions> for MessageReactions {
    fn from(v: crate::types::MessageReactions) -> Self { Self::MessageReactions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageReactor {
    MessageReactor(Box<crate::types::MessageReactor>),
}
impl crate::Serializable for MessageReactor {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageReactor(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageReactor {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4ba3a95a => Ok(Self::MessageReactor(Box::new(<crate::types::MessageReactor>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageReactor> for MessageReactor {
    fn from(v: crate::types::MessageReactor) -> Self { Self::MessageReactor(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageReplies {
    MessageReplies(Box<crate::types::MessageReplies>),
}
impl crate::Serializable for MessageReplies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageReplies(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageReplies {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x83d60fc2 => Ok(Self::MessageReplies(Box::new(<crate::types::MessageReplies>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageReplies> for MessageReplies {
    fn from(v: crate::types::MessageReplies) -> Self { Self::MessageReplies(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageReplyHeader {
    MessageReplyHeader(Box<crate::types::MessageReplyHeader>),
    MessageReplyStoryHeader(Box<crate::types::MessageReplyStoryHeader>),
}
impl crate::Serializable for MessageReplyHeader {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageReplyHeader(v) => v.serialize(buf),
            Self::MessageReplyStoryHeader(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageReplyHeader {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xddb5ab75 => Ok(Self::MessageReplyHeader(Box::new(<crate::types::MessageReplyHeader>::deserialize(buf)?))),
            0x0e5af939 => Ok(Self::MessageReplyStoryHeader(Box::new(<crate::types::MessageReplyStoryHeader>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageReplyHeader> for MessageReplyHeader {
    fn from(v: crate::types::MessageReplyHeader) -> Self { Self::MessageReplyHeader(Box::new(v)) }
}
impl From<crate::types::MessageReplyStoryHeader> for MessageReplyHeader {
    fn from(v: crate::types::MessageReplyStoryHeader) -> Self { Self::MessageReplyStoryHeader(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageReportOption {
    MessageReportOption(Box<crate::types::MessageReportOption>),
}
impl crate::Serializable for MessageReportOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageReportOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageReportOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7903e3d9 => Ok(Self::MessageReportOption(Box::new(<crate::types::MessageReportOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageReportOption> for MessageReportOption {
    fn from(v: crate::types::MessageReportOption) -> Self { Self::MessageReportOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageViews {
    MessageViews(Box<crate::types::MessageViews>),
}
impl crate::Serializable for MessageViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageViews(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageViews {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x455b853d => Ok(Self::MessageViews(Box::new(<crate::types::MessageViews>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MessageViews> for MessageViews {
    fn from(v: crate::types::MessageViews) -> Self { Self::MessageViews(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessagesFilter {
    InputMessagesFilterEmpty,
    InputMessagesFilterPhotos,
    InputMessagesFilterVideo,
    InputMessagesFilterPhotoVideo,
    InputMessagesFilterDocument,
    InputMessagesFilterUrl,
    InputMessagesFilterGif,
    InputMessagesFilterVoice,
    InputMessagesFilterMusic,
    InputMessagesFilterChatPhotos,
    InputMessagesFilterPhoneCalls(Box<crate::types::InputMessagesFilterPhoneCalls>),
    InputMessagesFilterRoundVoice,
    InputMessagesFilterRoundVideo,
    InputMessagesFilterMyMentions,
    InputMessagesFilterGeo,
    InputMessagesFilterContacts,
    InputMessagesFilterPinned,
    InputMessagesFilterPoll,
}
impl crate::Serializable for MessagesFilter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputMessagesFilterEmpty => 0x57e2f66cu32.serialize(buf),
            Self::InputMessagesFilterPhotos => 0x9609a51cu32.serialize(buf),
            Self::InputMessagesFilterVideo => 0x9fc00e65u32.serialize(buf),
            Self::InputMessagesFilterPhotoVideo => 0x56e9f0e4u32.serialize(buf),
            Self::InputMessagesFilterDocument => 0x9eddf188u32.serialize(buf),
            Self::InputMessagesFilterUrl => 0x7ef0dd87u32.serialize(buf),
            Self::InputMessagesFilterGif => 0xffc86587u32.serialize(buf),
            Self::InputMessagesFilterVoice => 0x50f5c392u32.serialize(buf),
            Self::InputMessagesFilterMusic => 0x3751b49eu32.serialize(buf),
            Self::InputMessagesFilterChatPhotos => 0x3a20ecb8u32.serialize(buf),
            Self::InputMessagesFilterPhoneCalls(v) => v.serialize(buf),
            Self::InputMessagesFilterRoundVoice => 0x7a7c17a4u32.serialize(buf),
            Self::InputMessagesFilterRoundVideo => 0xb549da53u32.serialize(buf),
            Self::InputMessagesFilterMyMentions => 0xc1f8e69au32.serialize(buf),
            Self::InputMessagesFilterGeo => 0xe7026d0du32.serialize(buf),
            Self::InputMessagesFilterContacts => 0xe062db83u32.serialize(buf),
            Self::InputMessagesFilterPinned => 0x1bb00451u32.serialize(buf),
            Self::InputMessagesFilterPoll => 0xfa2bc90au32.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessagesFilter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x57e2f66c => Ok(Self::InputMessagesFilterEmpty),
            0x9609a51c => Ok(Self::InputMessagesFilterPhotos),
            0x9fc00e65 => Ok(Self::InputMessagesFilterVideo),
            0x56e9f0e4 => Ok(Self::InputMessagesFilterPhotoVideo),
            0x9eddf188 => Ok(Self::InputMessagesFilterDocument),
            0x7ef0dd87 => Ok(Self::InputMessagesFilterUrl),
            0xffc86587 => Ok(Self::InputMessagesFilterGif),
            0x50f5c392 => Ok(Self::InputMessagesFilterVoice),
            0x3751b49e => Ok(Self::InputMessagesFilterMusic),
            0x3a20ecb8 => Ok(Self::InputMessagesFilterChatPhotos),
            0x80c99768 => Ok(Self::InputMessagesFilterPhoneCalls(Box::new(<crate::types::InputMessagesFilterPhoneCalls>::deserialize(buf)?))),
            0x7a7c17a4 => Ok(Self::InputMessagesFilterRoundVoice),
            0xb549da53 => Ok(Self::InputMessagesFilterRoundVideo),
            0xc1f8e69a => Ok(Self::InputMessagesFilterMyMentions),
            0xe7026d0d => Ok(Self::InputMessagesFilterGeo),
            0xe062db83 => Ok(Self::InputMessagesFilterContacts),
            0x1bb00451 => Ok(Self::InputMessagesFilterPinned),
            0xfa2bc90a => Ok(Self::InputMessagesFilterPoll),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputMessagesFilterEmpty> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterEmpty) -> Self { Self::InputMessagesFilterEmpty }
}
impl From<crate::types::InputMessagesFilterPhotos> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterPhotos) -> Self { Self::InputMessagesFilterPhotos }
}
impl From<crate::types::InputMessagesFilterVideo> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterVideo) -> Self { Self::InputMessagesFilterVideo }
}
impl From<crate::types::InputMessagesFilterPhotoVideo> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterPhotoVideo) -> Self { Self::InputMessagesFilterPhotoVideo }
}
impl From<crate::types::InputMessagesFilterDocument> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterDocument) -> Self { Self::InputMessagesFilterDocument }
}
impl From<crate::types::InputMessagesFilterUrl> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterUrl) -> Self { Self::InputMessagesFilterUrl }
}
impl From<crate::types::InputMessagesFilterGif> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterGif) -> Self { Self::InputMessagesFilterGif }
}
impl From<crate::types::InputMessagesFilterVoice> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterVoice) -> Self { Self::InputMessagesFilterVoice }
}
impl From<crate::types::InputMessagesFilterMusic> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterMusic) -> Self { Self::InputMessagesFilterMusic }
}
impl From<crate::types::InputMessagesFilterChatPhotos> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterChatPhotos) -> Self { Self::InputMessagesFilterChatPhotos }
}
impl From<crate::types::InputMessagesFilterPhoneCalls> for MessagesFilter {
    fn from(v: crate::types::InputMessagesFilterPhoneCalls) -> Self { Self::InputMessagesFilterPhoneCalls(Box::new(v)) }
}
impl From<crate::types::InputMessagesFilterRoundVoice> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterRoundVoice) -> Self { Self::InputMessagesFilterRoundVoice }
}
impl From<crate::types::InputMessagesFilterRoundVideo> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterRoundVideo) -> Self { Self::InputMessagesFilterRoundVideo }
}
impl From<crate::types::InputMessagesFilterMyMentions> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterMyMentions) -> Self { Self::InputMessagesFilterMyMentions }
}
impl From<crate::types::InputMessagesFilterGeo> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterGeo) -> Self { Self::InputMessagesFilterGeo }
}
impl From<crate::types::InputMessagesFilterContacts> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterContacts) -> Self { Self::InputMessagesFilterContacts }
}
impl From<crate::types::InputMessagesFilterPinned> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterPinned) -> Self { Self::InputMessagesFilterPinned }
}
impl From<crate::types::InputMessagesFilterPoll> for MessagesFilter {
    fn from(_: crate::types::InputMessagesFilterPoll) -> Self { Self::InputMessagesFilterPoll }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MissingInvitee {
    MissingInvitee(Box<crate::types::MissingInvitee>),
}
impl crate::Serializable for MissingInvitee {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MissingInvitee(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MissingInvitee {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x628c9224 => Ok(Self::MissingInvitee(Box::new(<crate::types::MissingInvitee>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MissingInvitee> for MissingInvitee {
    fn from(v: crate::types::MissingInvitee) -> Self { Self::MissingInvitee(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MyBoost {
    MyBoost(Box<crate::types::MyBoost>),
}
impl crate::Serializable for MyBoost {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MyBoost(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MyBoost {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc448415c => Ok(Self::MyBoost(Box::new(<crate::types::MyBoost>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::MyBoost> for MyBoost {
    fn from(v: crate::types::MyBoost) -> Self { Self::MyBoost(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NearestDc {
    NearestDc(Box<crate::types::NearestDc>),
}
impl crate::Serializable for NearestDc {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::NearestDc(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for NearestDc {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8e1a1775 => Ok(Self::NearestDc(Box::new(<crate::types::NearestDc>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::NearestDc> for NearestDc {
    fn from(v: crate::types::NearestDc) -> Self { Self::NearestDc(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NotificationSound {
    NotificationSoundDefault,
    NotificationSoundNone,
    NotificationSoundLocal(Box<crate::types::NotificationSoundLocal>),
    NotificationSoundRingtone(Box<crate::types::NotificationSoundRingtone>),
}
impl crate::Serializable for NotificationSound {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::NotificationSoundDefault => 0x97e8bebeu32.serialize(buf),
            Self::NotificationSoundNone => 0x6f0c34dfu32.serialize(buf),
            Self::NotificationSoundLocal(v) => v.serialize(buf),
            Self::NotificationSoundRingtone(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for NotificationSound {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x97e8bebe => Ok(Self::NotificationSoundDefault),
            0x6f0c34df => Ok(Self::NotificationSoundNone),
            0x830b9ae4 => Ok(Self::NotificationSoundLocal(Box::new(<crate::types::NotificationSoundLocal>::deserialize(buf)?))),
            0xff6c8049 => Ok(Self::NotificationSoundRingtone(Box::new(<crate::types::NotificationSoundRingtone>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::NotificationSoundDefault> for NotificationSound {
    fn from(_: crate::types::NotificationSoundDefault) -> Self { Self::NotificationSoundDefault }
}
impl From<crate::types::NotificationSoundNone> for NotificationSound {
    fn from(_: crate::types::NotificationSoundNone) -> Self { Self::NotificationSoundNone }
}
impl From<crate::types::NotificationSoundLocal> for NotificationSound {
    fn from(v: crate::types::NotificationSoundLocal) -> Self { Self::NotificationSoundLocal(Box::new(v)) }
}
impl From<crate::types::NotificationSoundRingtone> for NotificationSound {
    fn from(v: crate::types::NotificationSoundRingtone) -> Self { Self::NotificationSoundRingtone(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NotifyPeer {
    NotifyPeer(Box<crate::types::NotifyPeer>),
    NotifyUsers,
    NotifyChats,
    NotifyBroadcasts,
    NotifyForumTopic(Box<crate::types::NotifyForumTopic>),
    NotifyCommunity(Box<crate::types::NotifyCommunity>),
}
impl crate::Serializable for NotifyPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::NotifyPeer(v) => v.serialize(buf),
            Self::NotifyUsers => 0xb4c83b4cu32.serialize(buf),
            Self::NotifyChats => 0xc007cec3u32.serialize(buf),
            Self::NotifyBroadcasts => 0xd612e8efu32.serialize(buf),
            Self::NotifyForumTopic(v) => v.serialize(buf),
            Self::NotifyCommunity(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for NotifyPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9fd40bd8 => Ok(Self::NotifyPeer(Box::new(<crate::types::NotifyPeer>::deserialize(buf)?))),
            0xb4c83b4c => Ok(Self::NotifyUsers),
            0xc007cec3 => Ok(Self::NotifyChats),
            0xd612e8ef => Ok(Self::NotifyBroadcasts),
            0x226e6308 => Ok(Self::NotifyForumTopic(Box::new(<crate::types::NotifyForumTopic>::deserialize(buf)?))),
            0xbe376999 => Ok(Self::NotifyCommunity(Box::new(<crate::types::NotifyCommunity>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::NotifyPeer> for NotifyPeer {
    fn from(v: crate::types::NotifyPeer) -> Self { Self::NotifyPeer(Box::new(v)) }
}
impl From<crate::types::NotifyUsers> for NotifyPeer {
    fn from(_: crate::types::NotifyUsers) -> Self { Self::NotifyUsers }
}
impl From<crate::types::NotifyChats> for NotifyPeer {
    fn from(_: crate::types::NotifyChats) -> Self { Self::NotifyChats }
}
impl From<crate::types::NotifyBroadcasts> for NotifyPeer {
    fn from(_: crate::types::NotifyBroadcasts) -> Self { Self::NotifyBroadcasts }
}
impl From<crate::types::NotifyForumTopic> for NotifyPeer {
    fn from(v: crate::types::NotifyForumTopic) -> Self { Self::NotifyForumTopic(Box::new(v)) }
}
impl From<crate::types::NotifyCommunity> for NotifyPeer {
    fn from(v: crate::types::NotifyCommunity) -> Self { Self::NotifyCommunity(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Null {
    Null,
}
impl crate::Serializable for Null {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Null => 0x56730bccu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for Null {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x56730bcc => Ok(Self::Null),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Null> for Null {
    fn from(_: crate::types::Null) -> Self { Self::Null }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OnrampAvailability {
    OnrampAvailability(Box<crate::types::OnrampAvailability>),
}
impl crate::Serializable for OnrampAvailability {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::OnrampAvailability(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for OnrampAvailability {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf9c84973 => Ok(Self::OnrampAvailability(Box::new(<crate::types::OnrampAvailability>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::OnrampAvailability> for OnrampAvailability {
    fn from(v: crate::types::OnrampAvailability) -> Self { Self::OnrampAvailability(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OnrampLimits {
    OnrampLimits(Box<crate::types::OnrampLimits>),
}
impl crate::Serializable for OnrampLimits {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::OnrampLimits(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for OnrampLimits {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7be2677e => Ok(Self::OnrampLimits(Box::new(<crate::types::OnrampLimits>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::OnrampLimits> for OnrampLimits {
    fn from(v: crate::types::OnrampLimits) -> Self { Self::OnrampLimits(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OnrampMethodAvailability {
    OnrampMethodAvailability(Box<crate::types::OnrampMethodAvailability>),
}
impl crate::Serializable for OnrampMethodAvailability {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::OnrampMethodAvailability(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for OnrampMethodAvailability {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9ec8c6a8 => Ok(Self::OnrampMethodAvailability(Box::new(<crate::types::OnrampMethodAvailability>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::OnrampMethodAvailability> for OnrampMethodAvailability {
    fn from(v: crate::types::OnrampMethodAvailability) -> Self { Self::OnrampMethodAvailability(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OnrampProviderInfo {
    OnrampProviderInfo(Box<crate::types::OnrampProviderInfo>),
}
impl crate::Serializable for OnrampProviderInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::OnrampProviderInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for OnrampProviderInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0dc27582 => Ok(Self::OnrampProviderInfo(Box::new(<crate::types::OnrampProviderInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::OnrampProviderInfo> for OnrampProviderInfo {
    fn from(v: crate::types::OnrampProviderInfo) -> Self { Self::OnrampProviderInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OnrampQuote {
    OnrampQuote(Box<crate::types::OnrampQuote>),
}
impl crate::Serializable for OnrampQuote {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::OnrampQuote(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for OnrampQuote {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7a8011e9 => Ok(Self::OnrampQuote(Box::new(<crate::types::OnrampQuote>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::OnrampQuote> for OnrampQuote {
    fn from(v: crate::types::OnrampQuote) -> Self { Self::OnrampQuote(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OnrampSession {
    OnrampSession(Box<crate::types::OnrampSession>),
}
impl crate::Serializable for OnrampSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::OnrampSession(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for OnrampSession {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd1e42e24 => Ok(Self::OnrampSession(Box::new(<crate::types::OnrampSession>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::OnrampSession> for OnrampSession {
    fn from(v: crate::types::OnrampSession) -> Self { Self::OnrampSession(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OutboxReadDate {
    OutboxReadDate(Box<crate::types::OutboxReadDate>),
}
impl crate::Serializable for OutboxReadDate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::OutboxReadDate(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for OutboxReadDate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3bb842ac => Ok(Self::OutboxReadDate(Box::new(<crate::types::OutboxReadDate>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::OutboxReadDate> for OutboxReadDate {
    fn from(v: crate::types::OutboxReadDate) -> Self { Self::OutboxReadDate(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Page(Box<crate::types::Page>),
}
impl crate::Serializable for Page {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Page(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Page {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x98657f0d => Ok(Self::Page(Box::new(<crate::types::Page>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Page> for Page {
    fn from(v: crate::types::Page) -> Self { Self::Page(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageBlock {
    PageBlockUnsupported,
    PageBlockTitle(Box<crate::types::PageBlockTitle>),
    PageBlockSubtitle(Box<crate::types::PageBlockSubtitle>),
    PageBlockAuthorDate(Box<crate::types::PageBlockAuthorDate>),
    PageBlockHeader(Box<crate::types::PageBlockHeader>),
    PageBlockSubheader(Box<crate::types::PageBlockSubheader>),
    PageBlockParagraph(Box<crate::types::PageBlockParagraph>),
    PageBlockPreformatted(Box<crate::types::PageBlockPreformatted>),
    PageBlockFooter(Box<crate::types::PageBlockFooter>),
    PageBlockDivider,
    PageBlockAnchor(Box<crate::types::PageBlockAnchor>),
    PageBlockList(Box<crate::types::PageBlockList>),
    PageBlockBlockquote(Box<crate::types::PageBlockBlockquote>),
    PageBlockPullquote(Box<crate::types::PageBlockPullquote>),
    PageBlockPhoto(Box<crate::types::PageBlockPhoto>),
    PageBlockVideo(Box<crate::types::PageBlockVideo>),
    PageBlockCover(Box<crate::types::PageBlockCover>),
    PageBlockEmbed(Box<crate::types::PageBlockEmbed>),
    PageBlockEmbedPost(Box<crate::types::PageBlockEmbedPost>),
    PageBlockCollage(Box<crate::types::PageBlockCollage>),
    PageBlockSlideshow(Box<crate::types::PageBlockSlideshow>),
    PageBlockChannel(Box<crate::types::PageBlockChannel>),
    PageBlockAudio(Box<crate::types::PageBlockAudio>),
    PageBlockKicker(Box<crate::types::PageBlockKicker>),
    PageBlockTable(Box<crate::types::PageBlockTable>),
    PageBlockOrderedList(Box<crate::types::PageBlockOrderedList>),
    PageBlockDetails(Box<crate::types::PageBlockDetails>),
    PageBlockRelatedArticles(Box<crate::types::PageBlockRelatedArticles>),
    PageBlockMap(Box<crate::types::PageBlockMap>),
    PageBlockHeading1(Box<crate::types::PageBlockHeading1>),
    PageBlockHeading2(Box<crate::types::PageBlockHeading2>),
    PageBlockHeading3(Box<crate::types::PageBlockHeading3>),
    PageBlockHeading4(Box<crate::types::PageBlockHeading4>),
    PageBlockHeading5(Box<crate::types::PageBlockHeading5>),
    PageBlockHeading6(Box<crate::types::PageBlockHeading6>),
    PageBlockMath(Box<crate::types::PageBlockMath>),
    PageBlockThinking(Box<crate::types::PageBlockThinking>),
    InputPageBlockMap(Box<crate::types::InputPageBlockMap>),
    PageBlockBlockquoteBlocks(Box<crate::types::PageBlockBlockquoteBlocks>),
    PageBlockButtonRow(Box<crate::types::PageBlockButtonRow>),
    PageBlockDocument(Box<crate::types::PageBlockDocument>),
}
impl crate::Serializable for PageBlock {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageBlockUnsupported => 0x13567e8au32.serialize(buf),
            Self::PageBlockTitle(v) => v.serialize(buf),
            Self::PageBlockSubtitle(v) => v.serialize(buf),
            Self::PageBlockAuthorDate(v) => v.serialize(buf),
            Self::PageBlockHeader(v) => v.serialize(buf),
            Self::PageBlockSubheader(v) => v.serialize(buf),
            Self::PageBlockParagraph(v) => v.serialize(buf),
            Self::PageBlockPreformatted(v) => v.serialize(buf),
            Self::PageBlockFooter(v) => v.serialize(buf),
            Self::PageBlockDivider => 0xdb20b188u32.serialize(buf),
            Self::PageBlockAnchor(v) => v.serialize(buf),
            Self::PageBlockList(v) => v.serialize(buf),
            Self::PageBlockBlockquote(v) => v.serialize(buf),
            Self::PageBlockPullquote(v) => v.serialize(buf),
            Self::PageBlockPhoto(v) => v.serialize(buf),
            Self::PageBlockVideo(v) => v.serialize(buf),
            Self::PageBlockCover(v) => v.serialize(buf),
            Self::PageBlockEmbed(v) => v.serialize(buf),
            Self::PageBlockEmbedPost(v) => v.serialize(buf),
            Self::PageBlockCollage(v) => v.serialize(buf),
            Self::PageBlockSlideshow(v) => v.serialize(buf),
            Self::PageBlockChannel(v) => v.serialize(buf),
            Self::PageBlockAudio(v) => v.serialize(buf),
            Self::PageBlockKicker(v) => v.serialize(buf),
            Self::PageBlockTable(v) => v.serialize(buf),
            Self::PageBlockOrderedList(v) => v.serialize(buf),
            Self::PageBlockDetails(v) => v.serialize(buf),
            Self::PageBlockRelatedArticles(v) => v.serialize(buf),
            Self::PageBlockMap(v) => v.serialize(buf),
            Self::PageBlockHeading1(v) => v.serialize(buf),
            Self::PageBlockHeading2(v) => v.serialize(buf),
            Self::PageBlockHeading3(v) => v.serialize(buf),
            Self::PageBlockHeading4(v) => v.serialize(buf),
            Self::PageBlockHeading5(v) => v.serialize(buf),
            Self::PageBlockHeading6(v) => v.serialize(buf),
            Self::PageBlockMath(v) => v.serialize(buf),
            Self::PageBlockThinking(v) => v.serialize(buf),
            Self::InputPageBlockMap(v) => v.serialize(buf),
            Self::PageBlockBlockquoteBlocks(v) => v.serialize(buf),
            Self::PageBlockButtonRow(v) => v.serialize(buf),
            Self::PageBlockDocument(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageBlock {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x13567e8a => Ok(Self::PageBlockUnsupported),
            0x70abc3fd => Ok(Self::PageBlockTitle(Box::new(<crate::types::PageBlockTitle>::deserialize(buf)?))),
            0x8ffa9a1f => Ok(Self::PageBlockSubtitle(Box::new(<crate::types::PageBlockSubtitle>::deserialize(buf)?))),
            0xbaafe5e0 => Ok(Self::PageBlockAuthorDate(Box::new(<crate::types::PageBlockAuthorDate>::deserialize(buf)?))),
            0xbfd064ec => Ok(Self::PageBlockHeader(Box::new(<crate::types::PageBlockHeader>::deserialize(buf)?))),
            0xf12bb6e1 => Ok(Self::PageBlockSubheader(Box::new(<crate::types::PageBlockSubheader>::deserialize(buf)?))),
            0x467a0766 => Ok(Self::PageBlockParagraph(Box::new(<crate::types::PageBlockParagraph>::deserialize(buf)?))),
            0xc070d93e => Ok(Self::PageBlockPreformatted(Box::new(<crate::types::PageBlockPreformatted>::deserialize(buf)?))),
            0x48870999 => Ok(Self::PageBlockFooter(Box::new(<crate::types::PageBlockFooter>::deserialize(buf)?))),
            0xdb20b188 => Ok(Self::PageBlockDivider),
            0xce0d37b0 => Ok(Self::PageBlockAnchor(Box::new(<crate::types::PageBlockAnchor>::deserialize(buf)?))),
            0xe4e88011 => Ok(Self::PageBlockList(Box::new(<crate::types::PageBlockList>::deserialize(buf)?))),
            0x66d1670b => Ok(Self::PageBlockBlockquote(Box::new(<crate::types::PageBlockBlockquote>::deserialize(buf)?))),
            0x4f4456d3 => Ok(Self::PageBlockPullquote(Box::new(<crate::types::PageBlockPullquote>::deserialize(buf)?))),
            0x1759c560 => Ok(Self::PageBlockPhoto(Box::new(<crate::types::PageBlockPhoto>::deserialize(buf)?))),
            0x7c8fe7b6 => Ok(Self::PageBlockVideo(Box::new(<crate::types::PageBlockVideo>::deserialize(buf)?))),
            0x39f23300 => Ok(Self::PageBlockCover(Box::new(<crate::types::PageBlockCover>::deserialize(buf)?))),
            0xa8718dc5 => Ok(Self::PageBlockEmbed(Box::new(<crate::types::PageBlockEmbed>::deserialize(buf)?))),
            0xf259a80b => Ok(Self::PageBlockEmbedPost(Box::new(<crate::types::PageBlockEmbedPost>::deserialize(buf)?))),
            0x65a0fa4d => Ok(Self::PageBlockCollage(Box::new(<crate::types::PageBlockCollage>::deserialize(buf)?))),
            0x031f9590 => Ok(Self::PageBlockSlideshow(Box::new(<crate::types::PageBlockSlideshow>::deserialize(buf)?))),
            0xef1751b5 => Ok(Self::PageBlockChannel(Box::new(<crate::types::PageBlockChannel>::deserialize(buf)?))),
            0x804361ea => Ok(Self::PageBlockAudio(Box::new(<crate::types::PageBlockAudio>::deserialize(buf)?))),
            0x1e148390 => Ok(Self::PageBlockKicker(Box::new(<crate::types::PageBlockKicker>::deserialize(buf)?))),
            0xbf4dea82 => Ok(Self::PageBlockTable(Box::new(<crate::types::PageBlockTable>::deserialize(buf)?))),
            0x1fd6f6c1 => Ok(Self::PageBlockOrderedList(Box::new(<crate::types::PageBlockOrderedList>::deserialize(buf)?))),
            0x76768bed => Ok(Self::PageBlockDetails(Box::new(<crate::types::PageBlockDetails>::deserialize(buf)?))),
            0x16115a96 => Ok(Self::PageBlockRelatedArticles(Box::new(<crate::types::PageBlockRelatedArticles>::deserialize(buf)?))),
            0xa44f3ef6 => Ok(Self::PageBlockMap(Box::new(<crate::types::PageBlockMap>::deserialize(buf)?))),
            0xbaff072f => Ok(Self::PageBlockHeading1(Box::new(<crate::types::PageBlockHeading1>::deserialize(buf)?))),
            0x096b2aec => Ok(Self::PageBlockHeading2(Box::new(<crate::types::PageBlockHeading2>::deserialize(buf)?))),
            0x67e731ad => Ok(Self::PageBlockHeading3(Box::new(<crate::types::PageBlockHeading3>::deserialize(buf)?))),
            0xb532772b => Ok(Self::PageBlockHeading4(Box::new(<crate::types::PageBlockHeading4>::deserialize(buf)?))),
            0xdbbe6c6a => Ok(Self::PageBlockHeading5(Box::new(<crate::types::PageBlockHeading5>::deserialize(buf)?))),
            0x682a41a9 => Ok(Self::PageBlockHeading6(Box::new(<crate::types::PageBlockHeading6>::deserialize(buf)?))),
            0x59080c20 => Ok(Self::PageBlockMath(Box::new(<crate::types::PageBlockMath>::deserialize(buf)?))),
            0x3c29a3e2 => Ok(Self::PageBlockThinking(Box::new(<crate::types::PageBlockThinking>::deserialize(buf)?))),
            0x574b617f => Ok(Self::InputPageBlockMap(Box::new(<crate::types::InputPageBlockMap>::deserialize(buf)?))),
            0x2613f896 => Ok(Self::PageBlockBlockquoteBlocks(Box::new(<crate::types::PageBlockBlockquoteBlocks>::deserialize(buf)?))),
            0x6d640318 => Ok(Self::PageBlockButtonRow(Box::new(<crate::types::PageBlockButtonRow>::deserialize(buf)?))),
            0x38fa3ba3 => Ok(Self::PageBlockDocument(Box::new(<crate::types::PageBlockDocument>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageBlockUnsupported> for PageBlock {
    fn from(_: crate::types::PageBlockUnsupported) -> Self { Self::PageBlockUnsupported }
}
impl From<crate::types::PageBlockTitle> for PageBlock {
    fn from(v: crate::types::PageBlockTitle) -> Self { Self::PageBlockTitle(Box::new(v)) }
}
impl From<crate::types::PageBlockSubtitle> for PageBlock {
    fn from(v: crate::types::PageBlockSubtitle) -> Self { Self::PageBlockSubtitle(Box::new(v)) }
}
impl From<crate::types::PageBlockAuthorDate> for PageBlock {
    fn from(v: crate::types::PageBlockAuthorDate) -> Self { Self::PageBlockAuthorDate(Box::new(v)) }
}
impl From<crate::types::PageBlockHeader> for PageBlock {
    fn from(v: crate::types::PageBlockHeader) -> Self { Self::PageBlockHeader(Box::new(v)) }
}
impl From<crate::types::PageBlockSubheader> for PageBlock {
    fn from(v: crate::types::PageBlockSubheader) -> Self { Self::PageBlockSubheader(Box::new(v)) }
}
impl From<crate::types::PageBlockParagraph> for PageBlock {
    fn from(v: crate::types::PageBlockParagraph) -> Self { Self::PageBlockParagraph(Box::new(v)) }
}
impl From<crate::types::PageBlockPreformatted> for PageBlock {
    fn from(v: crate::types::PageBlockPreformatted) -> Self { Self::PageBlockPreformatted(Box::new(v)) }
}
impl From<crate::types::PageBlockFooter> for PageBlock {
    fn from(v: crate::types::PageBlockFooter) -> Self { Self::PageBlockFooter(Box::new(v)) }
}
impl From<crate::types::PageBlockDivider> for PageBlock {
    fn from(_: crate::types::PageBlockDivider) -> Self { Self::PageBlockDivider }
}
impl From<crate::types::PageBlockAnchor> for PageBlock {
    fn from(v: crate::types::PageBlockAnchor) -> Self { Self::PageBlockAnchor(Box::new(v)) }
}
impl From<crate::types::PageBlockList> for PageBlock {
    fn from(v: crate::types::PageBlockList) -> Self { Self::PageBlockList(Box::new(v)) }
}
impl From<crate::types::PageBlockBlockquote> for PageBlock {
    fn from(v: crate::types::PageBlockBlockquote) -> Self { Self::PageBlockBlockquote(Box::new(v)) }
}
impl From<crate::types::PageBlockPullquote> for PageBlock {
    fn from(v: crate::types::PageBlockPullquote) -> Self { Self::PageBlockPullquote(Box::new(v)) }
}
impl From<crate::types::PageBlockPhoto> for PageBlock {
    fn from(v: crate::types::PageBlockPhoto) -> Self { Self::PageBlockPhoto(Box::new(v)) }
}
impl From<crate::types::PageBlockVideo> for PageBlock {
    fn from(v: crate::types::PageBlockVideo) -> Self { Self::PageBlockVideo(Box::new(v)) }
}
impl From<crate::types::PageBlockCover> for PageBlock {
    fn from(v: crate::types::PageBlockCover) -> Self { Self::PageBlockCover(Box::new(v)) }
}
impl From<crate::types::PageBlockEmbed> for PageBlock {
    fn from(v: crate::types::PageBlockEmbed) -> Self { Self::PageBlockEmbed(Box::new(v)) }
}
impl From<crate::types::PageBlockEmbedPost> for PageBlock {
    fn from(v: crate::types::PageBlockEmbedPost) -> Self { Self::PageBlockEmbedPost(Box::new(v)) }
}
impl From<crate::types::PageBlockCollage> for PageBlock {
    fn from(v: crate::types::PageBlockCollage) -> Self { Self::PageBlockCollage(Box::new(v)) }
}
impl From<crate::types::PageBlockSlideshow> for PageBlock {
    fn from(v: crate::types::PageBlockSlideshow) -> Self { Self::PageBlockSlideshow(Box::new(v)) }
}
impl From<crate::types::PageBlockChannel> for PageBlock {
    fn from(v: crate::types::PageBlockChannel) -> Self { Self::PageBlockChannel(Box::new(v)) }
}
impl From<crate::types::PageBlockAudio> for PageBlock {
    fn from(v: crate::types::PageBlockAudio) -> Self { Self::PageBlockAudio(Box::new(v)) }
}
impl From<crate::types::PageBlockKicker> for PageBlock {
    fn from(v: crate::types::PageBlockKicker) -> Self { Self::PageBlockKicker(Box::new(v)) }
}
impl From<crate::types::PageBlockTable> for PageBlock {
    fn from(v: crate::types::PageBlockTable) -> Self { Self::PageBlockTable(Box::new(v)) }
}
impl From<crate::types::PageBlockOrderedList> for PageBlock {
    fn from(v: crate::types::PageBlockOrderedList) -> Self { Self::PageBlockOrderedList(Box::new(v)) }
}
impl From<crate::types::PageBlockDetails> for PageBlock {
    fn from(v: crate::types::PageBlockDetails) -> Self { Self::PageBlockDetails(Box::new(v)) }
}
impl From<crate::types::PageBlockRelatedArticles> for PageBlock {
    fn from(v: crate::types::PageBlockRelatedArticles) -> Self { Self::PageBlockRelatedArticles(Box::new(v)) }
}
impl From<crate::types::PageBlockMap> for PageBlock {
    fn from(v: crate::types::PageBlockMap) -> Self { Self::PageBlockMap(Box::new(v)) }
}
impl From<crate::types::PageBlockHeading1> for PageBlock {
    fn from(v: crate::types::PageBlockHeading1) -> Self { Self::PageBlockHeading1(Box::new(v)) }
}
impl From<crate::types::PageBlockHeading2> for PageBlock {
    fn from(v: crate::types::PageBlockHeading2) -> Self { Self::PageBlockHeading2(Box::new(v)) }
}
impl From<crate::types::PageBlockHeading3> for PageBlock {
    fn from(v: crate::types::PageBlockHeading3) -> Self { Self::PageBlockHeading3(Box::new(v)) }
}
impl From<crate::types::PageBlockHeading4> for PageBlock {
    fn from(v: crate::types::PageBlockHeading4) -> Self { Self::PageBlockHeading4(Box::new(v)) }
}
impl From<crate::types::PageBlockHeading5> for PageBlock {
    fn from(v: crate::types::PageBlockHeading5) -> Self { Self::PageBlockHeading5(Box::new(v)) }
}
impl From<crate::types::PageBlockHeading6> for PageBlock {
    fn from(v: crate::types::PageBlockHeading6) -> Self { Self::PageBlockHeading6(Box::new(v)) }
}
impl From<crate::types::PageBlockMath> for PageBlock {
    fn from(v: crate::types::PageBlockMath) -> Self { Self::PageBlockMath(Box::new(v)) }
}
impl From<crate::types::PageBlockThinking> for PageBlock {
    fn from(v: crate::types::PageBlockThinking) -> Self { Self::PageBlockThinking(Box::new(v)) }
}
impl From<crate::types::InputPageBlockMap> for PageBlock {
    fn from(v: crate::types::InputPageBlockMap) -> Self { Self::InputPageBlockMap(Box::new(v)) }
}
impl From<crate::types::PageBlockBlockquoteBlocks> for PageBlock {
    fn from(v: crate::types::PageBlockBlockquoteBlocks) -> Self { Self::PageBlockBlockquoteBlocks(Box::new(v)) }
}
impl From<crate::types::PageBlockButtonRow> for PageBlock {
    fn from(v: crate::types::PageBlockButtonRow) -> Self { Self::PageBlockButtonRow(Box::new(v)) }
}
impl From<crate::types::PageBlockDocument> for PageBlock {
    fn from(v: crate::types::PageBlockDocument) -> Self { Self::PageBlockDocument(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageButton {
    PageButton(Box<crate::types::PageButton>),
}
impl crate::Serializable for PageButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageButton(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageButton {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x692a5488 => Ok(Self::PageButton(Box::new(<crate::types::PageButton>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageButton> for PageButton {
    fn from(v: crate::types::PageButton) -> Self { Self::PageButton(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageCaption {
    PageCaption(Box<crate::types::PageCaption>),
}
impl crate::Serializable for PageCaption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageCaption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageCaption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6f747657 => Ok(Self::PageCaption(Box::new(<crate::types::PageCaption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageCaption> for PageCaption {
    fn from(v: crate::types::PageCaption) -> Self { Self::PageCaption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageListItem {
    PageListItemText(Box<crate::types::PageListItemText>),
    PageListItemBlocks(Box<crate::types::PageListItemBlocks>),
}
impl crate::Serializable for PageListItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageListItemText(v) => v.serialize(buf),
            Self::PageListItemBlocks(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageListItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2f58683c => Ok(Self::PageListItemText(Box::new(<crate::types::PageListItemText>::deserialize(buf)?))),
            0x63ca67aa => Ok(Self::PageListItemBlocks(Box::new(<crate::types::PageListItemBlocks>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageListItemText> for PageListItem {
    fn from(v: crate::types::PageListItemText) -> Self { Self::PageListItemText(Box::new(v)) }
}
impl From<crate::types::PageListItemBlocks> for PageListItem {
    fn from(v: crate::types::PageListItemBlocks) -> Self { Self::PageListItemBlocks(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageListOrderedItem {
    PageListOrderedItemText(Box<crate::types::PageListOrderedItemText>),
    PageListOrderedItemBlocks(Box<crate::types::PageListOrderedItemBlocks>),
}
impl crate::Serializable for PageListOrderedItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageListOrderedItemText(v) => v.serialize(buf),
            Self::PageListOrderedItemBlocks(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageListOrderedItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x15031189 => Ok(Self::PageListOrderedItemText(Box::new(<crate::types::PageListOrderedItemText>::deserialize(buf)?))),
            0x8ff2d5f0 => Ok(Self::PageListOrderedItemBlocks(Box::new(<crate::types::PageListOrderedItemBlocks>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageListOrderedItemText> for PageListOrderedItem {
    fn from(v: crate::types::PageListOrderedItemText) -> Self { Self::PageListOrderedItemText(Box::new(v)) }
}
impl From<crate::types::PageListOrderedItemBlocks> for PageListOrderedItem {
    fn from(v: crate::types::PageListOrderedItemBlocks) -> Self { Self::PageListOrderedItemBlocks(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageRelatedArticle {
    PageRelatedArticle(Box<crate::types::PageRelatedArticle>),
}
impl crate::Serializable for PageRelatedArticle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageRelatedArticle(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageRelatedArticle {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb390dc08 => Ok(Self::PageRelatedArticle(Box::new(<crate::types::PageRelatedArticle>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageRelatedArticle> for PageRelatedArticle {
    fn from(v: crate::types::PageRelatedArticle) -> Self { Self::PageRelatedArticle(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageTableCell {
    PageTableCell(Box<crate::types::PageTableCell>),
}
impl crate::Serializable for PageTableCell {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageTableCell(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageTableCell {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x34566b6a => Ok(Self::PageTableCell(Box::new(<crate::types::PageTableCell>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageTableCell> for PageTableCell {
    fn from(v: crate::types::PageTableCell) -> Self { Self::PageTableCell(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PageTableRow {
    PageTableRow(Box<crate::types::PageTableRow>),
}
impl crate::Serializable for PageTableRow {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PageTableRow(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PageTableRow {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe0c0c5e5 => Ok(Self::PageTableRow(Box::new(<crate::types::PageTableRow>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PageTableRow> for PageTableRow {
    fn from(v: crate::types::PageTableRow) -> Self { Self::PageTableRow(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaidReactionPrivacy {
    PaidReactionPrivacyDefault,
    PaidReactionPrivacyAnonymous,
    PaidReactionPrivacyPeer(Box<crate::types::PaidReactionPrivacyPeer>),
}
impl crate::Serializable for PaidReactionPrivacy {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaidReactionPrivacyDefault => 0x206ad49eu32.serialize(buf),
            Self::PaidReactionPrivacyAnonymous => 0x1f0c1ad9u32.serialize(buf),
            Self::PaidReactionPrivacyPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaidReactionPrivacy {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x206ad49e => Ok(Self::PaidReactionPrivacyDefault),
            0x1f0c1ad9 => Ok(Self::PaidReactionPrivacyAnonymous),
            0xdc6cfcf0 => Ok(Self::PaidReactionPrivacyPeer(Box::new(<crate::types::PaidReactionPrivacyPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PaidReactionPrivacyDefault> for PaidReactionPrivacy {
    fn from(_: crate::types::PaidReactionPrivacyDefault) -> Self { Self::PaidReactionPrivacyDefault }
}
impl From<crate::types::PaidReactionPrivacyAnonymous> for PaidReactionPrivacy {
    fn from(_: crate::types::PaidReactionPrivacyAnonymous) -> Self { Self::PaidReactionPrivacyAnonymous }
}
impl From<crate::types::PaidReactionPrivacyPeer> for PaidReactionPrivacy {
    fn from(v: crate::types::PaidReactionPrivacyPeer) -> Self { Self::PaidReactionPrivacyPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Passkey {
    Passkey(Box<crate::types::Passkey>),
}
impl crate::Serializable for Passkey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Passkey(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Passkey {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x98613ebf => Ok(Self::Passkey(Box::new(<crate::types::Passkey>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Passkey> for Passkey {
    fn from(v: crate::types::Passkey) -> Self { Self::Passkey(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PasswordKdfAlgo {
    PasswordKdfAlgoUnknown,
    PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(Box<crate::types::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow>),
}
impl crate::Serializable for PasswordKdfAlgo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PasswordKdfAlgoUnknown => 0xd45ab096u32.serialize(buf),
            Self::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PasswordKdfAlgo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd45ab096 => Ok(Self::PasswordKdfAlgoUnknown),
            0x3a912d4a => Ok(Self::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(Box::new(<crate::types::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PasswordKdfAlgoUnknown> for PasswordKdfAlgo {
    fn from(_: crate::types::PasswordKdfAlgoUnknown) -> Self { Self::PasswordKdfAlgoUnknown }
}
impl From<crate::types::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow> for PasswordKdfAlgo {
    fn from(v: crate::types::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow) -> Self { Self::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentCharge {
    PaymentCharge(Box<crate::types::PaymentCharge>),
}
impl crate::Serializable for PaymentCharge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaymentCharge(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaymentCharge {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xea02c27e => Ok(Self::PaymentCharge(Box::new(<crate::types::PaymentCharge>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PaymentCharge> for PaymentCharge {
    fn from(v: crate::types::PaymentCharge) -> Self { Self::PaymentCharge(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentFormMethod {
    PaymentFormMethod(Box<crate::types::PaymentFormMethod>),
}
impl crate::Serializable for PaymentFormMethod {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaymentFormMethod(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaymentFormMethod {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x88f8f21b => Ok(Self::PaymentFormMethod(Box::new(<crate::types::PaymentFormMethod>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PaymentFormMethod> for PaymentFormMethod {
    fn from(v: crate::types::PaymentFormMethod) -> Self { Self::PaymentFormMethod(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentRequestedInfo {
    PaymentRequestedInfo(Box<crate::types::PaymentRequestedInfo>),
}
impl crate::Serializable for PaymentRequestedInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaymentRequestedInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaymentRequestedInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x909c3f94 => Ok(Self::PaymentRequestedInfo(Box::new(<crate::types::PaymentRequestedInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PaymentRequestedInfo> for PaymentRequestedInfo {
    fn from(v: crate::types::PaymentRequestedInfo) -> Self { Self::PaymentRequestedInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaymentSavedCredentials {
    PaymentSavedCredentialsCard(Box<crate::types::PaymentSavedCredentialsCard>),
}
impl crate::Serializable for PaymentSavedCredentials {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaymentSavedCredentialsCard(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaymentSavedCredentials {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcdc27a1f => Ok(Self::PaymentSavedCredentialsCard(Box::new(<crate::types::PaymentSavedCredentialsCard>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PaymentSavedCredentialsCard> for PaymentSavedCredentials {
    fn from(v: crate::types::PaymentSavedCredentialsCard) -> Self { Self::PaymentSavedCredentialsCard(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Peer {
    PeerUser(Box<crate::types::PeerUser>),
    PeerChat(Box<crate::types::PeerChat>),
    PeerChannel(Box<crate::types::PeerChannel>),
}
impl crate::Serializable for Peer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerUser(v) => v.serialize(buf),
            Self::PeerChat(v) => v.serialize(buf),
            Self::PeerChannel(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Peer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x59511722 => Ok(Self::PeerUser(Box::new(<crate::types::PeerUser>::deserialize(buf)?))),
            0x36c6019a => Ok(Self::PeerChat(Box::new(<crate::types::PeerChat>::deserialize(buf)?))),
            0xa2a5371e => Ok(Self::PeerChannel(Box::new(<crate::types::PeerChannel>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PeerUser> for Peer {
    fn from(v: crate::types::PeerUser) -> Self { Self::PeerUser(Box::new(v)) }
}
impl From<crate::types::PeerChat> for Peer {
    fn from(v: crate::types::PeerChat) -> Self { Self::PeerChat(Box::new(v)) }
}
impl From<crate::types::PeerChannel> for Peer {
    fn from(v: crate::types::PeerChannel) -> Self { Self::PeerChannel(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerBlocked {
    PeerBlocked(Box<crate::types::PeerBlocked>),
}
impl crate::Serializable for PeerBlocked {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerBlocked(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerBlocked {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe8fd8014 => Ok(Self::PeerBlocked(Box::new(<crate::types::PeerBlocked>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PeerBlocked> for PeerBlocked {
    fn from(v: crate::types::PeerBlocked) -> Self { Self::PeerBlocked(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerColor {
    PeerColor(Box<crate::types::PeerColor>),
    PeerColorCollectible(Box<crate::types::PeerColorCollectible>),
    InputPeerColorCollectible(Box<crate::types::InputPeerColorCollectible>),
}
impl crate::Serializable for PeerColor {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerColor(v) => v.serialize(buf),
            Self::PeerColorCollectible(v) => v.serialize(buf),
            Self::InputPeerColorCollectible(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerColor {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb54b5acf => Ok(Self::PeerColor(Box::new(<crate::types::PeerColor>::deserialize(buf)?))),
            0xb9c0639a => Ok(Self::PeerColorCollectible(Box::new(<crate::types::PeerColorCollectible>::deserialize(buf)?))),
            0xb8ea86a9 => Ok(Self::InputPeerColorCollectible(Box::new(<crate::types::InputPeerColorCollectible>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PeerColor> for PeerColor {
    fn from(v: crate::types::PeerColor) -> Self { Self::PeerColor(Box::new(v)) }
}
impl From<crate::types::PeerColorCollectible> for PeerColor {
    fn from(v: crate::types::PeerColorCollectible) -> Self { Self::PeerColorCollectible(Box::new(v)) }
}
impl From<crate::types::InputPeerColorCollectible> for PeerColor {
    fn from(v: crate::types::InputPeerColorCollectible) -> Self { Self::InputPeerColorCollectible(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerLocated {
    PeerLocated(Box<crate::types::PeerLocated>),
    PeerSelfLocated(Box<crate::types::PeerSelfLocated>),
}
impl crate::Serializable for PeerLocated {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerLocated(v) => v.serialize(buf),
            Self::PeerSelfLocated(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerLocated {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xca461b5d => Ok(Self::PeerLocated(Box::new(<crate::types::PeerLocated>::deserialize(buf)?))),
            0xf8ec284b => Ok(Self::PeerSelfLocated(Box::new(<crate::types::PeerSelfLocated>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PeerLocated> for PeerLocated {
    fn from(v: crate::types::PeerLocated) -> Self { Self::PeerLocated(Box::new(v)) }
}
impl From<crate::types::PeerSelfLocated> for PeerLocated {
    fn from(v: crate::types::PeerSelfLocated) -> Self { Self::PeerSelfLocated(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerNotifySettings {
    PeerNotifySettings(Box<crate::types::PeerNotifySettings>),
}
impl crate::Serializable for PeerNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerNotifySettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerNotifySettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x99622c0c => Ok(Self::PeerNotifySettings(Box::new(<crate::types::PeerNotifySettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PeerNotifySettings> for PeerNotifySettings {
    fn from(v: crate::types::PeerNotifySettings) -> Self { Self::PeerNotifySettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerSettings {
    PeerSettings(Box<crate::types::PeerSettings>),
}
impl crate::Serializable for PeerSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2441c84b => Ok(Self::PeerSettings(Box::new(<crate::types::PeerSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PeerSettings> for PeerSettings {
    fn from(v: crate::types::PeerSettings) -> Self { Self::PeerSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerStories {
    PeerStories(Box<crate::types::PeerStories>),
}
impl crate::Serializable for PeerStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerStories(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerStories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9a35e999 => Ok(Self::PeerStories(Box::new(<crate::types::PeerStories>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PeerStories> for PeerStories {
    fn from(v: crate::types::PeerStories) -> Self { Self::PeerStories(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PendingSuggestion {
    PendingSuggestion(Box<crate::types::PendingSuggestion>),
}
impl crate::Serializable for PendingSuggestion {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PendingSuggestion(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PendingSuggestion {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe7e82e12 => Ok(Self::PendingSuggestion(Box::new(<crate::types::PendingSuggestion>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PendingSuggestion> for PendingSuggestion {
    fn from(v: crate::types::PendingSuggestion) -> Self { Self::PendingSuggestion(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhoneCall {
    PhoneCallEmpty(Box<crate::types::PhoneCallEmpty>),
    PhoneCallWaiting(Box<crate::types::PhoneCallWaiting>),
    PhoneCallRequested(Box<crate::types::PhoneCallRequested>),
    PhoneCallAccepted(Box<crate::types::PhoneCallAccepted>),
    PhoneCall(Box<crate::types::PhoneCall>),
    PhoneCallDiscarded(Box<crate::types::PhoneCallDiscarded>),
}
impl crate::Serializable for PhoneCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PhoneCallEmpty(v) => v.serialize(buf),
            Self::PhoneCallWaiting(v) => v.serialize(buf),
            Self::PhoneCallRequested(v) => v.serialize(buf),
            Self::PhoneCallAccepted(v) => v.serialize(buf),
            Self::PhoneCall(v) => v.serialize(buf),
            Self::PhoneCallDiscarded(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PhoneCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5366c915 => Ok(Self::PhoneCallEmpty(Box::new(<crate::types::PhoneCallEmpty>::deserialize(buf)?))),
            0xc5226f17 => Ok(Self::PhoneCallWaiting(Box::new(<crate::types::PhoneCallWaiting>::deserialize(buf)?))),
            0x14b0ed0c => Ok(Self::PhoneCallRequested(Box::new(<crate::types::PhoneCallRequested>::deserialize(buf)?))),
            0x3660c311 => Ok(Self::PhoneCallAccepted(Box::new(<crate::types::PhoneCallAccepted>::deserialize(buf)?))),
            0x30535af5 => Ok(Self::PhoneCall(Box::new(<crate::types::PhoneCall>::deserialize(buf)?))),
            0x50ca4de1 => Ok(Self::PhoneCallDiscarded(Box::new(<crate::types::PhoneCallDiscarded>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PhoneCallEmpty> for PhoneCall {
    fn from(v: crate::types::PhoneCallEmpty) -> Self { Self::PhoneCallEmpty(Box::new(v)) }
}
impl From<crate::types::PhoneCallWaiting> for PhoneCall {
    fn from(v: crate::types::PhoneCallWaiting) -> Self { Self::PhoneCallWaiting(Box::new(v)) }
}
impl From<crate::types::PhoneCallRequested> for PhoneCall {
    fn from(v: crate::types::PhoneCallRequested) -> Self { Self::PhoneCallRequested(Box::new(v)) }
}
impl From<crate::types::PhoneCallAccepted> for PhoneCall {
    fn from(v: crate::types::PhoneCallAccepted) -> Self { Self::PhoneCallAccepted(Box::new(v)) }
}
impl From<crate::types::PhoneCall> for PhoneCall {
    fn from(v: crate::types::PhoneCall) -> Self { Self::PhoneCall(Box::new(v)) }
}
impl From<crate::types::PhoneCallDiscarded> for PhoneCall {
    fn from(v: crate::types::PhoneCallDiscarded) -> Self { Self::PhoneCallDiscarded(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhoneCallDiscardReason {
    PhoneCallDiscardReasonMissed,
    PhoneCallDiscardReasonDisconnect,
    PhoneCallDiscardReasonHangup,
    PhoneCallDiscardReasonBusy,
    PhoneCallDiscardReasonMigrateConferenceCall(Box<crate::types::PhoneCallDiscardReasonMigrateConferenceCall>),
}
impl crate::Serializable for PhoneCallDiscardReason {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PhoneCallDiscardReasonMissed => 0x85e42301u32.serialize(buf),
            Self::PhoneCallDiscardReasonDisconnect => 0xe095c1a0u32.serialize(buf),
            Self::PhoneCallDiscardReasonHangup => 0x57adc690u32.serialize(buf),
            Self::PhoneCallDiscardReasonBusy => 0xfaf7e8c9u32.serialize(buf),
            Self::PhoneCallDiscardReasonMigrateConferenceCall(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PhoneCallDiscardReason {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x85e42301 => Ok(Self::PhoneCallDiscardReasonMissed),
            0xe095c1a0 => Ok(Self::PhoneCallDiscardReasonDisconnect),
            0x57adc690 => Ok(Self::PhoneCallDiscardReasonHangup),
            0xfaf7e8c9 => Ok(Self::PhoneCallDiscardReasonBusy),
            0x9fbbf1f7 => Ok(Self::PhoneCallDiscardReasonMigrateConferenceCall(Box::new(<crate::types::PhoneCallDiscardReasonMigrateConferenceCall>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PhoneCallDiscardReasonMissed> for PhoneCallDiscardReason {
    fn from(_: crate::types::PhoneCallDiscardReasonMissed) -> Self { Self::PhoneCallDiscardReasonMissed }
}
impl From<crate::types::PhoneCallDiscardReasonDisconnect> for PhoneCallDiscardReason {
    fn from(_: crate::types::PhoneCallDiscardReasonDisconnect) -> Self { Self::PhoneCallDiscardReasonDisconnect }
}
impl From<crate::types::PhoneCallDiscardReasonHangup> for PhoneCallDiscardReason {
    fn from(_: crate::types::PhoneCallDiscardReasonHangup) -> Self { Self::PhoneCallDiscardReasonHangup }
}
impl From<crate::types::PhoneCallDiscardReasonBusy> for PhoneCallDiscardReason {
    fn from(_: crate::types::PhoneCallDiscardReasonBusy) -> Self { Self::PhoneCallDiscardReasonBusy }
}
impl From<crate::types::PhoneCallDiscardReasonMigrateConferenceCall> for PhoneCallDiscardReason {
    fn from(v: crate::types::PhoneCallDiscardReasonMigrateConferenceCall) -> Self { Self::PhoneCallDiscardReasonMigrateConferenceCall(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhoneCallProtocol {
    PhoneCallProtocol(Box<crate::types::PhoneCallProtocol>),
}
impl crate::Serializable for PhoneCallProtocol {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PhoneCallProtocol(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PhoneCallProtocol {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfc878fc8 => Ok(Self::PhoneCallProtocol(Box::new(<crate::types::PhoneCallProtocol>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PhoneCallProtocol> for PhoneCallProtocol {
    fn from(v: crate::types::PhoneCallProtocol) -> Self { Self::PhoneCallProtocol(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhoneConnection {
    PhoneConnection(Box<crate::types::PhoneConnection>),
    PhoneConnectionWebrtc(Box<crate::types::PhoneConnectionWebrtc>),
}
impl crate::Serializable for PhoneConnection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PhoneConnection(v) => v.serialize(buf),
            Self::PhoneConnectionWebrtc(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PhoneConnection {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9cc123c7 => Ok(Self::PhoneConnection(Box::new(<crate::types::PhoneConnection>::deserialize(buf)?))),
            0x635fe375 => Ok(Self::PhoneConnectionWebrtc(Box::new(<crate::types::PhoneConnectionWebrtc>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PhoneConnection> for PhoneConnection {
    fn from(v: crate::types::PhoneConnection) -> Self { Self::PhoneConnection(Box::new(v)) }
}
impl From<crate::types::PhoneConnectionWebrtc> for PhoneConnection {
    fn from(v: crate::types::PhoneConnectionWebrtc) -> Self { Self::PhoneConnectionWebrtc(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Photo {
    PhotoEmpty(Box<crate::types::PhotoEmpty>),
    Photo(Box<crate::types::Photo>),
}
impl crate::Serializable for Photo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PhotoEmpty(v) => v.serialize(buf),
            Self::Photo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Photo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2331b22d => Ok(Self::PhotoEmpty(Box::new(<crate::types::PhotoEmpty>::deserialize(buf)?))),
            0xfb197a65 => Ok(Self::Photo(Box::new(<crate::types::Photo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PhotoEmpty> for Photo {
    fn from(v: crate::types::PhotoEmpty) -> Self { Self::PhotoEmpty(Box::new(v)) }
}
impl From<crate::types::Photo> for Photo {
    fn from(v: crate::types::Photo) -> Self { Self::Photo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhotoSize {
    PhotoSizeEmpty(Box<crate::types::PhotoSizeEmpty>),
    PhotoSize(Box<crate::types::PhotoSize>),
    PhotoCachedSize(Box<crate::types::PhotoCachedSize>),
    PhotoStrippedSize(Box<crate::types::PhotoStrippedSize>),
    PhotoSizeProgressive(Box<crate::types::PhotoSizeProgressive>),
    PhotoPathSize(Box<crate::types::PhotoPathSize>),
}
impl crate::Serializable for PhotoSize {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PhotoSizeEmpty(v) => v.serialize(buf),
            Self::PhotoSize(v) => v.serialize(buf),
            Self::PhotoCachedSize(v) => v.serialize(buf),
            Self::PhotoStrippedSize(v) => v.serialize(buf),
            Self::PhotoSizeProgressive(v) => v.serialize(buf),
            Self::PhotoPathSize(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PhotoSize {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0e17e23c => Ok(Self::PhotoSizeEmpty(Box::new(<crate::types::PhotoSizeEmpty>::deserialize(buf)?))),
            0x75c78e60 => Ok(Self::PhotoSize(Box::new(<crate::types::PhotoSize>::deserialize(buf)?))),
            0x021e1ad6 => Ok(Self::PhotoCachedSize(Box::new(<crate::types::PhotoCachedSize>::deserialize(buf)?))),
            0xe0b0bc2e => Ok(Self::PhotoStrippedSize(Box::new(<crate::types::PhotoStrippedSize>::deserialize(buf)?))),
            0xfa3efb95 => Ok(Self::PhotoSizeProgressive(Box::new(<crate::types::PhotoSizeProgressive>::deserialize(buf)?))),
            0xd8214d41 => Ok(Self::PhotoPathSize(Box::new(<crate::types::PhotoPathSize>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PhotoSizeEmpty> for PhotoSize {
    fn from(v: crate::types::PhotoSizeEmpty) -> Self { Self::PhotoSizeEmpty(Box::new(v)) }
}
impl From<crate::types::PhotoSize> for PhotoSize {
    fn from(v: crate::types::PhotoSize) -> Self { Self::PhotoSize(Box::new(v)) }
}
impl From<crate::types::PhotoCachedSize> for PhotoSize {
    fn from(v: crate::types::PhotoCachedSize) -> Self { Self::PhotoCachedSize(Box::new(v)) }
}
impl From<crate::types::PhotoStrippedSize> for PhotoSize {
    fn from(v: crate::types::PhotoStrippedSize) -> Self { Self::PhotoStrippedSize(Box::new(v)) }
}
impl From<crate::types::PhotoSizeProgressive> for PhotoSize {
    fn from(v: crate::types::PhotoSizeProgressive) -> Self { Self::PhotoSizeProgressive(Box::new(v)) }
}
impl From<crate::types::PhotoPathSize> for PhotoSize {
    fn from(v: crate::types::PhotoPathSize) -> Self { Self::PhotoPathSize(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Poll {
    Poll(Box<crate::types::Poll>),
}
impl crate::Serializable for Poll {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Poll(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Poll {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x966e2dbf => Ok(Self::Poll(Box::new(<crate::types::Poll>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Poll> for Poll {
    fn from(v: crate::types::Poll) -> Self { Self::Poll(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PollAnswer {
    PollAnswer(Box<crate::types::PollAnswer>),
    InputPollAnswer(Box<crate::types::InputPollAnswer>),
}
impl crate::Serializable for PollAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PollAnswer(v) => v.serialize(buf),
            Self::InputPollAnswer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PollAnswer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4b7d786a => Ok(Self::PollAnswer(Box::new(<crate::types::PollAnswer>::deserialize(buf)?))),
            0x199fed96 => Ok(Self::InputPollAnswer(Box::new(<crate::types::InputPollAnswer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PollAnswer> for PollAnswer {
    fn from(v: crate::types::PollAnswer) -> Self { Self::PollAnswer(Box::new(v)) }
}
impl From<crate::types::InputPollAnswer> for PollAnswer {
    fn from(v: crate::types::InputPollAnswer) -> Self { Self::InputPollAnswer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PollAnswerVoters {
    PollAnswerVoters(Box<crate::types::PollAnswerVoters>),
}
impl crate::Serializable for PollAnswerVoters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PollAnswerVoters(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PollAnswerVoters {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3645230a => Ok(Self::PollAnswerVoters(Box::new(<crate::types::PollAnswerVoters>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PollAnswerVoters> for PollAnswerVoters {
    fn from(v: crate::types::PollAnswerVoters) -> Self { Self::PollAnswerVoters(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PollResults {
    PollResults(Box<crate::types::PollResults>),
}
impl crate::Serializable for PollResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PollResults(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PollResults {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xba7bb15e => Ok(Self::PollResults(Box::new(<crate::types::PollResults>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PollResults> for PollResults {
    fn from(v: crate::types::PollResults) -> Self { Self::PollResults(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopularContact {
    PopularContact(Box<crate::types::PopularContact>),
}
impl crate::Serializable for PopularContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PopularContact(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PopularContact {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5ce14175 => Ok(Self::PopularContact(Box::new(<crate::types::PopularContact>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PopularContact> for PopularContact {
    fn from(v: crate::types::PopularContact) -> Self { Self::PopularContact(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PostAddress {
    PostAddress(Box<crate::types::PostAddress>),
}
impl crate::Serializable for PostAddress {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PostAddress(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PostAddress {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1e8caaeb => Ok(Self::PostAddress(Box::new(<crate::types::PostAddress>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PostAddress> for PostAddress {
    fn from(v: crate::types::PostAddress) -> Self { Self::PostAddress(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PostInteractionCounters {
    PostInteractionCountersMessage(Box<crate::types::PostInteractionCountersMessage>),
    PostInteractionCountersStory(Box<crate::types::PostInteractionCountersStory>),
}
impl crate::Serializable for PostInteractionCounters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PostInteractionCountersMessage(v) => v.serialize(buf),
            Self::PostInteractionCountersStory(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PostInteractionCounters {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe7058e7f => Ok(Self::PostInteractionCountersMessage(Box::new(<crate::types::PostInteractionCountersMessage>::deserialize(buf)?))),
            0x8a480e27 => Ok(Self::PostInteractionCountersStory(Box::new(<crate::types::PostInteractionCountersStory>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PostInteractionCountersMessage> for PostInteractionCounters {
    fn from(v: crate::types::PostInteractionCountersMessage) -> Self { Self::PostInteractionCountersMessage(Box::new(v)) }
}
impl From<crate::types::PostInteractionCountersStory> for PostInteractionCounters {
    fn from(v: crate::types::PostInteractionCountersStory) -> Self { Self::PostInteractionCountersStory(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PremiumGiftCodeOption {
    PremiumGiftCodeOption(Box<crate::types::PremiumGiftCodeOption>),
}
impl crate::Serializable for PremiumGiftCodeOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PremiumGiftCodeOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PremiumGiftCodeOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x257e962b => Ok(Self::PremiumGiftCodeOption(Box::new(<crate::types::PremiumGiftCodeOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PremiumGiftCodeOption> for PremiumGiftCodeOption {
    fn from(v: crate::types::PremiumGiftCodeOption) -> Self { Self::PremiumGiftCodeOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PremiumSubscriptionOption {
    PremiumSubscriptionOption(Box<crate::types::PremiumSubscriptionOption>),
}
impl crate::Serializable for PremiumSubscriptionOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PremiumSubscriptionOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PremiumSubscriptionOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5f2d1df2 => Ok(Self::PremiumSubscriptionOption(Box::new(<crate::types::PremiumSubscriptionOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PremiumSubscriptionOption> for PremiumSubscriptionOption {
    fn from(v: crate::types::PremiumSubscriptionOption) -> Self { Self::PremiumSubscriptionOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrepaidGiveaway {
    PrepaidGiveaway(Box<crate::types::PrepaidGiveaway>),
    PrepaidStarsGiveaway(Box<crate::types::PrepaidStarsGiveaway>),
}
impl crate::Serializable for PrepaidGiveaway {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PrepaidGiveaway(v) => v.serialize(buf),
            Self::PrepaidStarsGiveaway(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PrepaidGiveaway {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb2539d54 => Ok(Self::PrepaidGiveaway(Box::new(<crate::types::PrepaidGiveaway>::deserialize(buf)?))),
            0x9a9d77e0 => Ok(Self::PrepaidStarsGiveaway(Box::new(<crate::types::PrepaidStarsGiveaway>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PrepaidGiveaway> for PrepaidGiveaway {
    fn from(v: crate::types::PrepaidGiveaway) -> Self { Self::PrepaidGiveaway(Box::new(v)) }
}
impl From<crate::types::PrepaidStarsGiveaway> for PrepaidGiveaway {
    fn from(v: crate::types::PrepaidStarsGiveaway) -> Self { Self::PrepaidStarsGiveaway(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrivacyKey {
    PrivacyKeyStatusTimestamp,
    PrivacyKeyChatInvite,
    PrivacyKeyPhoneCall,
    PrivacyKeyPhoneP2P,
    PrivacyKeyForwards,
    PrivacyKeyProfilePhoto,
    PrivacyKeyPhoneNumber,
    PrivacyKeyAddedByPhone,
    PrivacyKeyVoiceMessages,
    PrivacyKeyAbout,
    PrivacyKeyBirthday,
    PrivacyKeyStarGiftsAutoSave,
    PrivacyKeyNoPaidMessages,
    PrivacyKeySavedMusic,
}
impl crate::Serializable for PrivacyKey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PrivacyKeyStatusTimestamp => 0xbc2eab30u32.serialize(buf),
            Self::PrivacyKeyChatInvite => 0x500e6dfau32.serialize(buf),
            Self::PrivacyKeyPhoneCall => 0x3d662b7bu32.serialize(buf),
            Self::PrivacyKeyPhoneP2P => 0x39491cc8u32.serialize(buf),
            Self::PrivacyKeyForwards => 0x69ec56a3u32.serialize(buf),
            Self::PrivacyKeyProfilePhoto => 0x96151fedu32.serialize(buf),
            Self::PrivacyKeyPhoneNumber => 0xd19ae46du32.serialize(buf),
            Self::PrivacyKeyAddedByPhone => 0x42ffd42bu32.serialize(buf),
            Self::PrivacyKeyVoiceMessages => 0x0697f414u32.serialize(buf),
            Self::PrivacyKeyAbout => 0xa486b761u32.serialize(buf),
            Self::PrivacyKeyBirthday => 0x2000a518u32.serialize(buf),
            Self::PrivacyKeyStarGiftsAutoSave => 0x2ca4fdf8u32.serialize(buf),
            Self::PrivacyKeyNoPaidMessages => 0x17d348d2u32.serialize(buf),
            Self::PrivacyKeySavedMusic => 0xff7a571bu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for PrivacyKey {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbc2eab30 => Ok(Self::PrivacyKeyStatusTimestamp),
            0x500e6dfa => Ok(Self::PrivacyKeyChatInvite),
            0x3d662b7b => Ok(Self::PrivacyKeyPhoneCall),
            0x39491cc8 => Ok(Self::PrivacyKeyPhoneP2P),
            0x69ec56a3 => Ok(Self::PrivacyKeyForwards),
            0x96151fed => Ok(Self::PrivacyKeyProfilePhoto),
            0xd19ae46d => Ok(Self::PrivacyKeyPhoneNumber),
            0x42ffd42b => Ok(Self::PrivacyKeyAddedByPhone),
            0x0697f414 => Ok(Self::PrivacyKeyVoiceMessages),
            0xa486b761 => Ok(Self::PrivacyKeyAbout),
            0x2000a518 => Ok(Self::PrivacyKeyBirthday),
            0x2ca4fdf8 => Ok(Self::PrivacyKeyStarGiftsAutoSave),
            0x17d348d2 => Ok(Self::PrivacyKeyNoPaidMessages),
            0xff7a571b => Ok(Self::PrivacyKeySavedMusic),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PrivacyKeyStatusTimestamp> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyStatusTimestamp) -> Self { Self::PrivacyKeyStatusTimestamp }
}
impl From<crate::types::PrivacyKeyChatInvite> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyChatInvite) -> Self { Self::PrivacyKeyChatInvite }
}
impl From<crate::types::PrivacyKeyPhoneCall> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyPhoneCall) -> Self { Self::PrivacyKeyPhoneCall }
}
impl From<crate::types::PrivacyKeyPhoneP2P> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyPhoneP2P) -> Self { Self::PrivacyKeyPhoneP2P }
}
impl From<crate::types::PrivacyKeyForwards> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyForwards) -> Self { Self::PrivacyKeyForwards }
}
impl From<crate::types::PrivacyKeyProfilePhoto> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyProfilePhoto) -> Self { Self::PrivacyKeyProfilePhoto }
}
impl From<crate::types::PrivacyKeyPhoneNumber> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyPhoneNumber) -> Self { Self::PrivacyKeyPhoneNumber }
}
impl From<crate::types::PrivacyKeyAddedByPhone> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyAddedByPhone) -> Self { Self::PrivacyKeyAddedByPhone }
}
impl From<crate::types::PrivacyKeyVoiceMessages> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyVoiceMessages) -> Self { Self::PrivacyKeyVoiceMessages }
}
impl From<crate::types::PrivacyKeyAbout> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyAbout) -> Self { Self::PrivacyKeyAbout }
}
impl From<crate::types::PrivacyKeyBirthday> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyBirthday) -> Self { Self::PrivacyKeyBirthday }
}
impl From<crate::types::PrivacyKeyStarGiftsAutoSave> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyStarGiftsAutoSave) -> Self { Self::PrivacyKeyStarGiftsAutoSave }
}
impl From<crate::types::PrivacyKeyNoPaidMessages> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeyNoPaidMessages) -> Self { Self::PrivacyKeyNoPaidMessages }
}
impl From<crate::types::PrivacyKeySavedMusic> for PrivacyKey {
    fn from(_: crate::types::PrivacyKeySavedMusic) -> Self { Self::PrivacyKeySavedMusic }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrivacyRule {
    PrivacyValueAllowContacts,
    PrivacyValueAllowAll,
    PrivacyValueAllowUsers(Box<crate::types::PrivacyValueAllowUsers>),
    PrivacyValueDisallowContacts,
    PrivacyValueDisallowAll,
    PrivacyValueDisallowUsers(Box<crate::types::PrivacyValueDisallowUsers>),
    PrivacyValueAllowChatParticipants(Box<crate::types::PrivacyValueAllowChatParticipants>),
    PrivacyValueDisallowChatParticipants(Box<crate::types::PrivacyValueDisallowChatParticipants>),
    PrivacyValueAllowCloseFriends,
    PrivacyValueAllowPremium,
    PrivacyValueAllowBots,
    PrivacyValueDisallowBots,
}
impl crate::Serializable for PrivacyRule {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PrivacyValueAllowContacts => 0xfffe1bacu32.serialize(buf),
            Self::PrivacyValueAllowAll => 0x65427b82u32.serialize(buf),
            Self::PrivacyValueAllowUsers(v) => v.serialize(buf),
            Self::PrivacyValueDisallowContacts => 0xf888fa1au32.serialize(buf),
            Self::PrivacyValueDisallowAll => 0x8b73e763u32.serialize(buf),
            Self::PrivacyValueDisallowUsers(v) => v.serialize(buf),
            Self::PrivacyValueAllowChatParticipants(v) => v.serialize(buf),
            Self::PrivacyValueDisallowChatParticipants(v) => v.serialize(buf),
            Self::PrivacyValueAllowCloseFriends => 0xf7e8d89bu32.serialize(buf),
            Self::PrivacyValueAllowPremium => 0xece9814bu32.serialize(buf),
            Self::PrivacyValueAllowBots => 0x21461b5du32.serialize(buf),
            Self::PrivacyValueDisallowBots => 0xf6a5f82fu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for PrivacyRule {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfffe1bac => Ok(Self::PrivacyValueAllowContacts),
            0x65427b82 => Ok(Self::PrivacyValueAllowAll),
            0xb8905fb2 => Ok(Self::PrivacyValueAllowUsers(Box::new(<crate::types::PrivacyValueAllowUsers>::deserialize(buf)?))),
            0xf888fa1a => Ok(Self::PrivacyValueDisallowContacts),
            0x8b73e763 => Ok(Self::PrivacyValueDisallowAll),
            0xe4621141 => Ok(Self::PrivacyValueDisallowUsers(Box::new(<crate::types::PrivacyValueDisallowUsers>::deserialize(buf)?))),
            0x6b134e8e => Ok(Self::PrivacyValueAllowChatParticipants(Box::new(<crate::types::PrivacyValueAllowChatParticipants>::deserialize(buf)?))),
            0x41c87565 => Ok(Self::PrivacyValueDisallowChatParticipants(Box::new(<crate::types::PrivacyValueDisallowChatParticipants>::deserialize(buf)?))),
            0xf7e8d89b => Ok(Self::PrivacyValueAllowCloseFriends),
            0xece9814b => Ok(Self::PrivacyValueAllowPremium),
            0x21461b5d => Ok(Self::PrivacyValueAllowBots),
            0xf6a5f82f => Ok(Self::PrivacyValueDisallowBots),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PrivacyValueAllowContacts> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueAllowContacts) -> Self { Self::PrivacyValueAllowContacts }
}
impl From<crate::types::PrivacyValueAllowAll> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueAllowAll) -> Self { Self::PrivacyValueAllowAll }
}
impl From<crate::types::PrivacyValueAllowUsers> for PrivacyRule {
    fn from(v: crate::types::PrivacyValueAllowUsers) -> Self { Self::PrivacyValueAllowUsers(Box::new(v)) }
}
impl From<crate::types::PrivacyValueDisallowContacts> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueDisallowContacts) -> Self { Self::PrivacyValueDisallowContacts }
}
impl From<crate::types::PrivacyValueDisallowAll> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueDisallowAll) -> Self { Self::PrivacyValueDisallowAll }
}
impl From<crate::types::PrivacyValueDisallowUsers> for PrivacyRule {
    fn from(v: crate::types::PrivacyValueDisallowUsers) -> Self { Self::PrivacyValueDisallowUsers(Box::new(v)) }
}
impl From<crate::types::PrivacyValueAllowChatParticipants> for PrivacyRule {
    fn from(v: crate::types::PrivacyValueAllowChatParticipants) -> Self { Self::PrivacyValueAllowChatParticipants(Box::new(v)) }
}
impl From<crate::types::PrivacyValueDisallowChatParticipants> for PrivacyRule {
    fn from(v: crate::types::PrivacyValueDisallowChatParticipants) -> Self { Self::PrivacyValueDisallowChatParticipants(Box::new(v)) }
}
impl From<crate::types::PrivacyValueAllowCloseFriends> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueAllowCloseFriends) -> Self { Self::PrivacyValueAllowCloseFriends }
}
impl From<crate::types::PrivacyValueAllowPremium> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueAllowPremium) -> Self { Self::PrivacyValueAllowPremium }
}
impl From<crate::types::PrivacyValueAllowBots> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueAllowBots) -> Self { Self::PrivacyValueAllowBots }
}
impl From<crate::types::PrivacyValueDisallowBots> for PrivacyRule {
    fn from(_: crate::types::PrivacyValueDisallowBots) -> Self { Self::PrivacyValueDisallowBots }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProfileTab {
    ProfileTabPosts,
    ProfileTabGifts,
    ProfileTabMedia,
    ProfileTabFiles,
    ProfileTabMusic,
    ProfileTabVoice,
    ProfileTabLinks,
    ProfileTabGifs,
}
impl crate::Serializable for ProfileTab {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ProfileTabPosts => 0xb98cd696u32.serialize(buf),
            Self::ProfileTabGifts => 0x4d4bd46au32.serialize(buf),
            Self::ProfileTabMedia => 0x72c64955u32.serialize(buf),
            Self::ProfileTabFiles => 0xab339c00u32.serialize(buf),
            Self::ProfileTabMusic => 0x9f27d26eu32.serialize(buf),
            Self::ProfileTabVoice => 0xe477092eu32.serialize(buf),
            Self::ProfileTabLinks => 0xd3656499u32.serialize(buf),
            Self::ProfileTabGifs => 0xa2c0f695u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for ProfileTab {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb98cd696 => Ok(Self::ProfileTabPosts),
            0x4d4bd46a => Ok(Self::ProfileTabGifts),
            0x72c64955 => Ok(Self::ProfileTabMedia),
            0xab339c00 => Ok(Self::ProfileTabFiles),
            0x9f27d26e => Ok(Self::ProfileTabMusic),
            0xe477092e => Ok(Self::ProfileTabVoice),
            0xd3656499 => Ok(Self::ProfileTabLinks),
            0xa2c0f695 => Ok(Self::ProfileTabGifs),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ProfileTabPosts> for ProfileTab {
    fn from(_: crate::types::ProfileTabPosts) -> Self { Self::ProfileTabPosts }
}
impl From<crate::types::ProfileTabGifts> for ProfileTab {
    fn from(_: crate::types::ProfileTabGifts) -> Self { Self::ProfileTabGifts }
}
impl From<crate::types::ProfileTabMedia> for ProfileTab {
    fn from(_: crate::types::ProfileTabMedia) -> Self { Self::ProfileTabMedia }
}
impl From<crate::types::ProfileTabFiles> for ProfileTab {
    fn from(_: crate::types::ProfileTabFiles) -> Self { Self::ProfileTabFiles }
}
impl From<crate::types::ProfileTabMusic> for ProfileTab {
    fn from(_: crate::types::ProfileTabMusic) -> Self { Self::ProfileTabMusic }
}
impl From<crate::types::ProfileTabVoice> for ProfileTab {
    fn from(_: crate::types::ProfileTabVoice) -> Self { Self::ProfileTabVoice }
}
impl From<crate::types::ProfileTabLinks> for ProfileTab {
    fn from(_: crate::types::ProfileTabLinks) -> Self { Self::ProfileTabLinks }
}
impl From<crate::types::ProfileTabGifs> for ProfileTab {
    fn from(_: crate::types::ProfileTabGifs) -> Self { Self::ProfileTabGifs }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PublicForward {
    PublicForwardMessage(Box<crate::types::PublicForwardMessage>),
    PublicForwardStory(Box<crate::types::PublicForwardStory>),
}
impl crate::Serializable for PublicForward {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PublicForwardMessage(v) => v.serialize(buf),
            Self::PublicForwardStory(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PublicForward {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x01f2bf4a => Ok(Self::PublicForwardMessage(Box::new(<crate::types::PublicForwardMessage>::deserialize(buf)?))),
            0xedf3add0 => Ok(Self::PublicForwardStory(Box::new(<crate::types::PublicForwardStory>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::PublicForwardMessage> for PublicForward {
    fn from(v: crate::types::PublicForwardMessage) -> Self { Self::PublicForwardMessage(Box::new(v)) }
}
impl From<crate::types::PublicForwardStory> for PublicForward {
    fn from(v: crate::types::PublicForwardStory) -> Self { Self::PublicForwardStory(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum QuickReply {
    QuickReply(Box<crate::types::QuickReply>),
}
impl crate::Serializable for QuickReply {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::QuickReply(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for QuickReply {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0697102b => Ok(Self::QuickReply(Box::new(<crate::types::QuickReply>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::QuickReply> for QuickReply {
    fn from(v: crate::types::QuickReply) -> Self { Self::QuickReply(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reaction {
    ReactionEmpty,
    ReactionEmoji(Box<crate::types::ReactionEmoji>),
    ReactionCustomEmoji(Box<crate::types::ReactionCustomEmoji>),
    ReactionPaid,
}
impl crate::Serializable for Reaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReactionEmpty => 0x79f5d419u32.serialize(buf),
            Self::ReactionEmoji(v) => v.serialize(buf),
            Self::ReactionCustomEmoji(v) => v.serialize(buf),
            Self::ReactionPaid => 0x523da4ebu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for Reaction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x79f5d419 => Ok(Self::ReactionEmpty),
            0x1b2286b8 => Ok(Self::ReactionEmoji(Box::new(<crate::types::ReactionEmoji>::deserialize(buf)?))),
            0x8935fc73 => Ok(Self::ReactionCustomEmoji(Box::new(<crate::types::ReactionCustomEmoji>::deserialize(buf)?))),
            0x523da4eb => Ok(Self::ReactionPaid),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReactionEmpty> for Reaction {
    fn from(_: crate::types::ReactionEmpty) -> Self { Self::ReactionEmpty }
}
impl From<crate::types::ReactionEmoji> for Reaction {
    fn from(v: crate::types::ReactionEmoji) -> Self { Self::ReactionEmoji(Box::new(v)) }
}
impl From<crate::types::ReactionCustomEmoji> for Reaction {
    fn from(v: crate::types::ReactionCustomEmoji) -> Self { Self::ReactionCustomEmoji(Box::new(v)) }
}
impl From<crate::types::ReactionPaid> for Reaction {
    fn from(_: crate::types::ReactionPaid) -> Self { Self::ReactionPaid }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReactionCount {
    ReactionCount(Box<crate::types::ReactionCount>),
}
impl crate::Serializable for ReactionCount {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReactionCount(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReactionCount {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa3d1cb80 => Ok(Self::ReactionCount(Box::new(<crate::types::ReactionCount>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReactionCount> for ReactionCount {
    fn from(v: crate::types::ReactionCount) -> Self { Self::ReactionCount(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReactionNotificationsFrom {
    ReactionNotificationsFromContacts,
    ReactionNotificationsFromAll,
}
impl crate::Serializable for ReactionNotificationsFrom {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReactionNotificationsFromContacts => 0xbac3a61au32.serialize(buf),
            Self::ReactionNotificationsFromAll => 0x4b9e22a0u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReactionNotificationsFrom {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbac3a61a => Ok(Self::ReactionNotificationsFromContacts),
            0x4b9e22a0 => Ok(Self::ReactionNotificationsFromAll),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReactionNotificationsFromContacts> for ReactionNotificationsFrom {
    fn from(_: crate::types::ReactionNotificationsFromContacts) -> Self { Self::ReactionNotificationsFromContacts }
}
impl From<crate::types::ReactionNotificationsFromAll> for ReactionNotificationsFrom {
    fn from(_: crate::types::ReactionNotificationsFromAll) -> Self { Self::ReactionNotificationsFromAll }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReactionsNotifySettings {
    ReactionsNotifySettings(Box<crate::types::ReactionsNotifySettings>),
}
impl crate::Serializable for ReactionsNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReactionsNotifySettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReactionsNotifySettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x71e4ea58 => Ok(Self::ReactionsNotifySettings(Box::new(<crate::types::ReactionsNotifySettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReactionsNotifySettings> for ReactionsNotifySettings {
    fn from(v: crate::types::ReactionsNotifySettings) -> Self { Self::ReactionsNotifySettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReadParticipantDate {
    ReadParticipantDate(Box<crate::types::ReadParticipantDate>),
}
impl crate::Serializable for ReadParticipantDate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReadParticipantDate(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReadParticipantDate {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4a4ff172 => Ok(Self::ReadParticipantDate(Box::new(<crate::types::ReadParticipantDate>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReadParticipantDate> for ReadParticipantDate {
    fn from(v: crate::types::ReadParticipantDate) -> Self { Self::ReadParticipantDate(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReceivedNotifyMessage {
    ReceivedNotifyMessage(Box<crate::types::ReceivedNotifyMessage>),
}
impl crate::Serializable for ReceivedNotifyMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReceivedNotifyMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReceivedNotifyMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa384b779 => Ok(Self::ReceivedNotifyMessage(Box::new(<crate::types::ReceivedNotifyMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReceivedNotifyMessage> for ReceivedNotifyMessage {
    fn from(v: crate::types::ReceivedNotifyMessage) -> Self { Self::ReceivedNotifyMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecentMeUrl {
    RecentMeUrlUnknown(Box<crate::types::RecentMeUrlUnknown>),
    RecentMeUrlUser(Box<crate::types::RecentMeUrlUser>),
    RecentMeUrlChat(Box<crate::types::RecentMeUrlChat>),
    RecentMeUrlChatInvite(Box<crate::types::RecentMeUrlChatInvite>),
    RecentMeUrlStickerSet(Box<crate::types::RecentMeUrlStickerSet>),
}
impl crate::Serializable for RecentMeUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RecentMeUrlUnknown(v) => v.serialize(buf),
            Self::RecentMeUrlUser(v) => v.serialize(buf),
            Self::RecentMeUrlChat(v) => v.serialize(buf),
            Self::RecentMeUrlChatInvite(v) => v.serialize(buf),
            Self::RecentMeUrlStickerSet(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RecentMeUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x46e1d13d => Ok(Self::RecentMeUrlUnknown(Box::new(<crate::types::RecentMeUrlUnknown>::deserialize(buf)?))),
            0xb92c09e2 => Ok(Self::RecentMeUrlUser(Box::new(<crate::types::RecentMeUrlUser>::deserialize(buf)?))),
            0xb2da71d2 => Ok(Self::RecentMeUrlChat(Box::new(<crate::types::RecentMeUrlChat>::deserialize(buf)?))),
            0xeb49081d => Ok(Self::RecentMeUrlChatInvite(Box::new(<crate::types::RecentMeUrlChatInvite>::deserialize(buf)?))),
            0xbc0a57dc => Ok(Self::RecentMeUrlStickerSet(Box::new(<crate::types::RecentMeUrlStickerSet>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RecentMeUrlUnknown> for RecentMeUrl {
    fn from(v: crate::types::RecentMeUrlUnknown) -> Self { Self::RecentMeUrlUnknown(Box::new(v)) }
}
impl From<crate::types::RecentMeUrlUser> for RecentMeUrl {
    fn from(v: crate::types::RecentMeUrlUser) -> Self { Self::RecentMeUrlUser(Box::new(v)) }
}
impl From<crate::types::RecentMeUrlChat> for RecentMeUrl {
    fn from(v: crate::types::RecentMeUrlChat) -> Self { Self::RecentMeUrlChat(Box::new(v)) }
}
impl From<crate::types::RecentMeUrlChatInvite> for RecentMeUrl {
    fn from(v: crate::types::RecentMeUrlChatInvite) -> Self { Self::RecentMeUrlChatInvite(Box::new(v)) }
}
impl From<crate::types::RecentMeUrlStickerSet> for RecentMeUrl {
    fn from(v: crate::types::RecentMeUrlStickerSet) -> Self { Self::RecentMeUrlStickerSet(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecentStory {
    RecentStory(Box<crate::types::RecentStory>),
}
impl crate::Serializable for RecentStory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RecentStory(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RecentStory {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x711d692d => Ok(Self::RecentStory(Box::new(<crate::types::RecentStory>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RecentStory> for RecentStory {
    fn from(v: crate::types::RecentStory) -> Self { Self::RecentStory(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReplyMarkup {
    ReplyKeyboardHide(Box<crate::types::ReplyKeyboardHide>),
    ReplyKeyboardForceReply(Box<crate::types::ReplyKeyboardForceReply>),
    ReplyKeyboardMarkup(Box<crate::types::ReplyKeyboardMarkup>),
    ReplyInlineMarkup(Box<crate::types::ReplyInlineMarkup>),
}
impl crate::Serializable for ReplyMarkup {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReplyKeyboardHide(v) => v.serialize(buf),
            Self::ReplyKeyboardForceReply(v) => v.serialize(buf),
            Self::ReplyKeyboardMarkup(v) => v.serialize(buf),
            Self::ReplyInlineMarkup(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReplyMarkup {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa03e5b85 => Ok(Self::ReplyKeyboardHide(Box::new(<crate::types::ReplyKeyboardHide>::deserialize(buf)?))),
            0x86b40b08 => Ok(Self::ReplyKeyboardForceReply(Box::new(<crate::types::ReplyKeyboardForceReply>::deserialize(buf)?))),
            0x85dd99d1 => Ok(Self::ReplyKeyboardMarkup(Box::new(<crate::types::ReplyKeyboardMarkup>::deserialize(buf)?))),
            0xb2b15770 => Ok(Self::ReplyInlineMarkup(Box::new(<crate::types::ReplyInlineMarkup>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReplyKeyboardHide> for ReplyMarkup {
    fn from(v: crate::types::ReplyKeyboardHide) -> Self { Self::ReplyKeyboardHide(Box::new(v)) }
}
impl From<crate::types::ReplyKeyboardForceReply> for ReplyMarkup {
    fn from(v: crate::types::ReplyKeyboardForceReply) -> Self { Self::ReplyKeyboardForceReply(Box::new(v)) }
}
impl From<crate::types::ReplyKeyboardMarkup> for ReplyMarkup {
    fn from(v: crate::types::ReplyKeyboardMarkup) -> Self { Self::ReplyKeyboardMarkup(Box::new(v)) }
}
impl From<crate::types::ReplyInlineMarkup> for ReplyMarkup {
    fn from(v: crate::types::ReplyInlineMarkup) -> Self { Self::ReplyInlineMarkup(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReportReason {
    InputReportReasonSpam,
    InputReportReasonViolence,
    InputReportReasonPornography,
    InputReportReasonChildAbuse,
    InputReportReasonOther,
    InputReportReasonCopyright,
    InputReportReasonGeoIrrelevant,
    InputReportReasonFake,
    InputReportReasonIllegalDrugs,
    InputReportReasonPersonalDetails,
}
impl crate::Serializable for ReportReason {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InputReportReasonSpam => 0x58dbcab8u32.serialize(buf),
            Self::InputReportReasonViolence => 0x1e22c78du32.serialize(buf),
            Self::InputReportReasonPornography => 0x2e59d922u32.serialize(buf),
            Self::InputReportReasonChildAbuse => 0xadf44ee3u32.serialize(buf),
            Self::InputReportReasonOther => 0xc1e4a2b1u32.serialize(buf),
            Self::InputReportReasonCopyright => 0x9b89f93au32.serialize(buf),
            Self::InputReportReasonGeoIrrelevant => 0xdbd4feedu32.serialize(buf),
            Self::InputReportReasonFake => 0xf5ddd6e7u32.serialize(buf),
            Self::InputReportReasonIllegalDrugs => 0x0a8eb2beu32.serialize(buf),
            Self::InputReportReasonPersonalDetails => 0x9ec7863du32.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReportReason {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x58dbcab8 => Ok(Self::InputReportReasonSpam),
            0x1e22c78d => Ok(Self::InputReportReasonViolence),
            0x2e59d922 => Ok(Self::InputReportReasonPornography),
            0xadf44ee3 => Ok(Self::InputReportReasonChildAbuse),
            0xc1e4a2b1 => Ok(Self::InputReportReasonOther),
            0x9b89f93a => Ok(Self::InputReportReasonCopyright),
            0xdbd4feed => Ok(Self::InputReportReasonGeoIrrelevant),
            0xf5ddd6e7 => Ok(Self::InputReportReasonFake),
            0x0a8eb2be => Ok(Self::InputReportReasonIllegalDrugs),
            0x9ec7863d => Ok(Self::InputReportReasonPersonalDetails),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::InputReportReasonSpam> for ReportReason {
    fn from(_: crate::types::InputReportReasonSpam) -> Self { Self::InputReportReasonSpam }
}
impl From<crate::types::InputReportReasonViolence> for ReportReason {
    fn from(_: crate::types::InputReportReasonViolence) -> Self { Self::InputReportReasonViolence }
}
impl From<crate::types::InputReportReasonPornography> for ReportReason {
    fn from(_: crate::types::InputReportReasonPornography) -> Self { Self::InputReportReasonPornography }
}
impl From<crate::types::InputReportReasonChildAbuse> for ReportReason {
    fn from(_: crate::types::InputReportReasonChildAbuse) -> Self { Self::InputReportReasonChildAbuse }
}
impl From<crate::types::InputReportReasonOther> for ReportReason {
    fn from(_: crate::types::InputReportReasonOther) -> Self { Self::InputReportReasonOther }
}
impl From<crate::types::InputReportReasonCopyright> for ReportReason {
    fn from(_: crate::types::InputReportReasonCopyright) -> Self { Self::InputReportReasonCopyright }
}
impl From<crate::types::InputReportReasonGeoIrrelevant> for ReportReason {
    fn from(_: crate::types::InputReportReasonGeoIrrelevant) -> Self { Self::InputReportReasonGeoIrrelevant }
}
impl From<crate::types::InputReportReasonFake> for ReportReason {
    fn from(_: crate::types::InputReportReasonFake) -> Self { Self::InputReportReasonFake }
}
impl From<crate::types::InputReportReasonIllegalDrugs> for ReportReason {
    fn from(_: crate::types::InputReportReasonIllegalDrugs) -> Self { Self::InputReportReasonIllegalDrugs }
}
impl From<crate::types::InputReportReasonPersonalDetails> for ReportReason {
    fn from(_: crate::types::InputReportReasonPersonalDetails) -> Self { Self::InputReportReasonPersonalDetails }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReportResult {
    ReportResultChooseOption(Box<crate::types::ReportResultChooseOption>),
    ReportResultAddComment(Box<crate::types::ReportResultAddComment>),
    ReportResultReported,
}
impl crate::Serializable for ReportResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReportResultChooseOption(v) => v.serialize(buf),
            Self::ReportResultAddComment(v) => v.serialize(buf),
            Self::ReportResultReported => 0x8db33c4bu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for ReportResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf0e4e0b6 => Ok(Self::ReportResultChooseOption(Box::new(<crate::types::ReportResultChooseOption>::deserialize(buf)?))),
            0x6f09ac31 => Ok(Self::ReportResultAddComment(Box::new(<crate::types::ReportResultAddComment>::deserialize(buf)?))),
            0x8db33c4b => Ok(Self::ReportResultReported),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ReportResultChooseOption> for ReportResult {
    fn from(v: crate::types::ReportResultChooseOption) -> Self { Self::ReportResultChooseOption(Box::new(v)) }
}
impl From<crate::types::ReportResultAddComment> for ReportResult {
    fn from(v: crate::types::ReportResultAddComment) -> Self { Self::ReportResultAddComment(Box::new(v)) }
}
impl From<crate::types::ReportResultReported> for ReportResult {
    fn from(_: crate::types::ReportResultReported) -> Self { Self::ReportResultReported }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RequestPeerType {
    RequestPeerTypeUser(Box<crate::types::RequestPeerTypeUser>),
    RequestPeerTypeChat(Box<crate::types::RequestPeerTypeChat>),
    RequestPeerTypeBroadcast(Box<crate::types::RequestPeerTypeBroadcast>),
    RequestPeerTypeCreateBot(Box<crate::types::RequestPeerTypeCreateBot>),
}
impl crate::Serializable for RequestPeerType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RequestPeerTypeUser(v) => v.serialize(buf),
            Self::RequestPeerTypeChat(v) => v.serialize(buf),
            Self::RequestPeerTypeBroadcast(v) => v.serialize(buf),
            Self::RequestPeerTypeCreateBot(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RequestPeerType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5f3b8a00 => Ok(Self::RequestPeerTypeUser(Box::new(<crate::types::RequestPeerTypeUser>::deserialize(buf)?))),
            0xc9f06e1b => Ok(Self::RequestPeerTypeChat(Box::new(<crate::types::RequestPeerTypeChat>::deserialize(buf)?))),
            0x339bef6c => Ok(Self::RequestPeerTypeBroadcast(Box::new(<crate::types::RequestPeerTypeBroadcast>::deserialize(buf)?))),
            0x3e81e078 => Ok(Self::RequestPeerTypeCreateBot(Box::new(<crate::types::RequestPeerTypeCreateBot>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RequestPeerTypeUser> for RequestPeerType {
    fn from(v: crate::types::RequestPeerTypeUser) -> Self { Self::RequestPeerTypeUser(Box::new(v)) }
}
impl From<crate::types::RequestPeerTypeChat> for RequestPeerType {
    fn from(v: crate::types::RequestPeerTypeChat) -> Self { Self::RequestPeerTypeChat(Box::new(v)) }
}
impl From<crate::types::RequestPeerTypeBroadcast> for RequestPeerType {
    fn from(v: crate::types::RequestPeerTypeBroadcast) -> Self { Self::RequestPeerTypeBroadcast(Box::new(v)) }
}
impl From<crate::types::RequestPeerTypeCreateBot> for RequestPeerType {
    fn from(v: crate::types::RequestPeerTypeCreateBot) -> Self { Self::RequestPeerTypeCreateBot(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RequestedPeer {
    RequestedPeerUser(Box<crate::types::RequestedPeerUser>),
    RequestedPeerChat(Box<crate::types::RequestedPeerChat>),
    RequestedPeerChannel(Box<crate::types::RequestedPeerChannel>),
}
impl crate::Serializable for RequestedPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RequestedPeerUser(v) => v.serialize(buf),
            Self::RequestedPeerChat(v) => v.serialize(buf),
            Self::RequestedPeerChannel(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RequestedPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd62ff46a => Ok(Self::RequestedPeerUser(Box::new(<crate::types::RequestedPeerUser>::deserialize(buf)?))),
            0x7307544f => Ok(Self::RequestedPeerChat(Box::new(<crate::types::RequestedPeerChat>::deserialize(buf)?))),
            0x8ba403e4 => Ok(Self::RequestedPeerChannel(Box::new(<crate::types::RequestedPeerChannel>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RequestedPeerUser> for RequestedPeer {
    fn from(v: crate::types::RequestedPeerUser) -> Self { Self::RequestedPeerUser(Box::new(v)) }
}
impl From<crate::types::RequestedPeerChat> for RequestedPeer {
    fn from(v: crate::types::RequestedPeerChat) -> Self { Self::RequestedPeerChat(Box::new(v)) }
}
impl From<crate::types::RequestedPeerChannel> for RequestedPeer {
    fn from(v: crate::types::RequestedPeerChannel) -> Self { Self::RequestedPeerChannel(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RequirementToContact {
    RequirementToContactEmpty,
    RequirementToContactPremium,
    RequirementToContactPaidMessages(Box<crate::types::RequirementToContactPaidMessages>),
}
impl crate::Serializable for RequirementToContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RequirementToContactEmpty => 0x050a9839u32.serialize(buf),
            Self::RequirementToContactPremium => 0xe581e4e9u32.serialize(buf),
            Self::RequirementToContactPaidMessages(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RequirementToContact {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x050a9839 => Ok(Self::RequirementToContactEmpty),
            0xe581e4e9 => Ok(Self::RequirementToContactPremium),
            0xb4f67e93 => Ok(Self::RequirementToContactPaidMessages(Box::new(<crate::types::RequirementToContactPaidMessages>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RequirementToContactEmpty> for RequirementToContact {
    fn from(_: crate::types::RequirementToContactEmpty) -> Self { Self::RequirementToContactEmpty }
}
impl From<crate::types::RequirementToContactPremium> for RequirementToContact {
    fn from(_: crate::types::RequirementToContactPremium) -> Self { Self::RequirementToContactPremium }
}
impl From<crate::types::RequirementToContactPaidMessages> for RequirementToContact {
    fn from(v: crate::types::RequirementToContactPaidMessages) -> Self { Self::RequirementToContactPaidMessages(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RestrictionReason {
    RestrictionReason(Box<crate::types::RestrictionReason>),
}
impl crate::Serializable for RestrictionReason {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RestrictionReason(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RestrictionReason {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd072acb4 => Ok(Self::RestrictionReason(Box::new(<crate::types::RestrictionReason>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RestrictionReason> for RestrictionReason {
    fn from(v: crate::types::RestrictionReason) -> Self { Self::RestrictionReason(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RichButtonStyle {
    RichButtonStyle(Box<crate::types::RichButtonStyle>),
}
impl crate::Serializable for RichButtonStyle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RichButtonStyle(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RichButtonStyle {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x03c610bd => Ok(Self::RichButtonStyle(Box::new(<crate::types::RichButtonStyle>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RichButtonStyle> for RichButtonStyle {
    fn from(v: crate::types::RichButtonStyle) -> Self { Self::RichButtonStyle(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RichMessage {
    RichMessage(Box<crate::types::RichMessage>),
}
impl crate::Serializable for RichMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RichMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RichMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbaf39d8b => Ok(Self::RichMessage(Box::new(<crate::types::RichMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::RichMessage> for RichMessage {
    fn from(v: crate::types::RichMessage) -> Self { Self::RichMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RichText {
    TextEmpty,
    TextPlain(Box<crate::types::TextPlain>),
    TextBold(Box<crate::types::TextBold>),
    TextItalic(Box<crate::types::TextItalic>),
    TextUnderline(Box<crate::types::TextUnderline>),
    TextStrike(Box<crate::types::TextStrike>),
    TextFixed(Box<crate::types::TextFixed>),
    TextUrl(Box<crate::types::TextUrl>),
    TextEmail(Box<crate::types::TextEmail>),
    TextConcat(Box<crate::types::TextConcat>),
    TextSubscript(Box<crate::types::TextSubscript>),
    TextSuperscript(Box<crate::types::TextSuperscript>),
    TextMarked(Box<crate::types::TextMarked>),
    TextPhone(Box<crate::types::TextPhone>),
    TextImage(Box<crate::types::TextImage>),
    TextAnchor(Box<crate::types::TextAnchor>),
    TextMath(Box<crate::types::TextMath>),
    TextCustomEmoji(Box<crate::types::TextCustomEmoji>),
    TextSpoiler(Box<crate::types::TextSpoiler>),
    TextMention(Box<crate::types::TextMention>),
    TextHashtag(Box<crate::types::TextHashtag>),
    TextBotCommand(Box<crate::types::TextBotCommand>),
    TextCashtag(Box<crate::types::TextCashtag>),
    TextAutoUrl(Box<crate::types::TextAutoUrl>),
    TextAutoEmail(Box<crate::types::TextAutoEmail>),
    TextAutoPhone(Box<crate::types::TextAutoPhone>),
    TextBankCard(Box<crate::types::TextBankCard>),
    TextMentionName(Box<crate::types::TextMentionName>),
    TextDate(Box<crate::types::TextDate>),
    TextDiff(Box<crate::types::TextDiff>),
    TextButton(Box<crate::types::TextButton>),
    TextTonAddress(Box<crate::types::TextTonAddress>),
}
impl crate::Serializable for RichText {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TextEmpty => 0xdc3d824fu32.serialize(buf),
            Self::TextPlain(v) => v.serialize(buf),
            Self::TextBold(v) => v.serialize(buf),
            Self::TextItalic(v) => v.serialize(buf),
            Self::TextUnderline(v) => v.serialize(buf),
            Self::TextStrike(v) => v.serialize(buf),
            Self::TextFixed(v) => v.serialize(buf),
            Self::TextUrl(v) => v.serialize(buf),
            Self::TextEmail(v) => v.serialize(buf),
            Self::TextConcat(v) => v.serialize(buf),
            Self::TextSubscript(v) => v.serialize(buf),
            Self::TextSuperscript(v) => v.serialize(buf),
            Self::TextMarked(v) => v.serialize(buf),
            Self::TextPhone(v) => v.serialize(buf),
            Self::TextImage(v) => v.serialize(buf),
            Self::TextAnchor(v) => v.serialize(buf),
            Self::TextMath(v) => v.serialize(buf),
            Self::TextCustomEmoji(v) => v.serialize(buf),
            Self::TextSpoiler(v) => v.serialize(buf),
            Self::TextMention(v) => v.serialize(buf),
            Self::TextHashtag(v) => v.serialize(buf),
            Self::TextBotCommand(v) => v.serialize(buf),
            Self::TextCashtag(v) => v.serialize(buf),
            Self::TextAutoUrl(v) => v.serialize(buf),
            Self::TextAutoEmail(v) => v.serialize(buf),
            Self::TextAutoPhone(v) => v.serialize(buf),
            Self::TextBankCard(v) => v.serialize(buf),
            Self::TextMentionName(v) => v.serialize(buf),
            Self::TextDate(v) => v.serialize(buf),
            Self::TextDiff(v) => v.serialize(buf),
            Self::TextButton(v) => v.serialize(buf),
            Self::TextTonAddress(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RichText {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdc3d824f => Ok(Self::TextEmpty),
            0x744694e0 => Ok(Self::TextPlain(Box::new(<crate::types::TextPlain>::deserialize(buf)?))),
            0x6724abc4 => Ok(Self::TextBold(Box::new(<crate::types::TextBold>::deserialize(buf)?))),
            0xd912a59c => Ok(Self::TextItalic(Box::new(<crate::types::TextItalic>::deserialize(buf)?))),
            0xc12622c4 => Ok(Self::TextUnderline(Box::new(<crate::types::TextUnderline>::deserialize(buf)?))),
            0x9bf8bb95 => Ok(Self::TextStrike(Box::new(<crate::types::TextStrike>::deserialize(buf)?))),
            0x6c3f19b9 => Ok(Self::TextFixed(Box::new(<crate::types::TextFixed>::deserialize(buf)?))),
            0x3c2884c1 => Ok(Self::TextUrl(Box::new(<crate::types::TextUrl>::deserialize(buf)?))),
            0xde5a0dd6 => Ok(Self::TextEmail(Box::new(<crate::types::TextEmail>::deserialize(buf)?))),
            0x7e6260d7 => Ok(Self::TextConcat(Box::new(<crate::types::TextConcat>::deserialize(buf)?))),
            0xed6a8504 => Ok(Self::TextSubscript(Box::new(<crate::types::TextSubscript>::deserialize(buf)?))),
            0xc7fb5e01 => Ok(Self::TextSuperscript(Box::new(<crate::types::TextSuperscript>::deserialize(buf)?))),
            0x034b8621 => Ok(Self::TextMarked(Box::new(<crate::types::TextMarked>::deserialize(buf)?))),
            0x1ccb966a => Ok(Self::TextPhone(Box::new(<crate::types::TextPhone>::deserialize(buf)?))),
            0x081ccf4f => Ok(Self::TextImage(Box::new(<crate::types::TextImage>::deserialize(buf)?))),
            0x35553762 => Ok(Self::TextAnchor(Box::new(<crate::types::TextAnchor>::deserialize(buf)?))),
            0x9d2eac97 => Ok(Self::TextMath(Box::new(<crate::types::TextMath>::deserialize(buf)?))),
            0xa26156c0 => Ok(Self::TextCustomEmoji(Box::new(<crate::types::TextCustomEmoji>::deserialize(buf)?))),
            0x4c2a5d62 => Ok(Self::TextSpoiler(Box::new(<crate::types::TextSpoiler>::deserialize(buf)?))),
            0xcd24cf44 => Ok(Self::TextMention(Box::new(<crate::types::TextMention>::deserialize(buf)?))),
            0x519524ea => Ok(Self::TextHashtag(Box::new(<crate::types::TextHashtag>::deserialize(buf)?))),
            0x02ff29d3 => Ok(Self::TextBotCommand(Box::new(<crate::types::TextBotCommand>::deserialize(buf)?))),
            0x7b9e1801 => Ok(Self::TextCashtag(Box::new(<crate::types::TextCashtag>::deserialize(buf)?))),
            0xac6a83aa => Ok(Self::TextAutoUrl(Box::new(<crate::types::TextAutoUrl>::deserialize(buf)?))),
            0xc556a45d => Ok(Self::TextAutoEmail(Box::new(<crate::types::TextAutoEmail>::deserialize(buf)?))),
            0x24c26789 => Ok(Self::TextAutoPhone(Box::new(<crate::types::TextAutoPhone>::deserialize(buf)?))),
            0xb956812d => Ok(Self::TextBankCard(Box::new(<crate::types::TextBankCard>::deserialize(buf)?))),
            0x01a9fbfc => Ok(Self::TextMentionName(Box::new(<crate::types::TextMentionName>::deserialize(buf)?))),
            0xa5b45e2b => Ok(Self::TextDate(Box::new(<crate::types::TextDate>::deserialize(buf)?))),
            0x9686cb50 => Ok(Self::TextDiff(Box::new(<crate::types::TextDiff>::deserialize(buf)?))),
            0xafc79cd6 => Ok(Self::TextButton(Box::new(<crate::types::TextButton>::deserialize(buf)?))),
            0x3cd2a36a => Ok(Self::TextTonAddress(Box::new(<crate::types::TextTonAddress>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TextEmpty> for RichText {
    fn from(_: crate::types::TextEmpty) -> Self { Self::TextEmpty }
}
impl From<crate::types::TextPlain> for RichText {
    fn from(v: crate::types::TextPlain) -> Self { Self::TextPlain(Box::new(v)) }
}
impl From<crate::types::TextBold> for RichText {
    fn from(v: crate::types::TextBold) -> Self { Self::TextBold(Box::new(v)) }
}
impl From<crate::types::TextItalic> for RichText {
    fn from(v: crate::types::TextItalic) -> Self { Self::TextItalic(Box::new(v)) }
}
impl From<crate::types::TextUnderline> for RichText {
    fn from(v: crate::types::TextUnderline) -> Self { Self::TextUnderline(Box::new(v)) }
}
impl From<crate::types::TextStrike> for RichText {
    fn from(v: crate::types::TextStrike) -> Self { Self::TextStrike(Box::new(v)) }
}
impl From<crate::types::TextFixed> for RichText {
    fn from(v: crate::types::TextFixed) -> Self { Self::TextFixed(Box::new(v)) }
}
impl From<crate::types::TextUrl> for RichText {
    fn from(v: crate::types::TextUrl) -> Self { Self::TextUrl(Box::new(v)) }
}
impl From<crate::types::TextEmail> for RichText {
    fn from(v: crate::types::TextEmail) -> Self { Self::TextEmail(Box::new(v)) }
}
impl From<crate::types::TextConcat> for RichText {
    fn from(v: crate::types::TextConcat) -> Self { Self::TextConcat(Box::new(v)) }
}
impl From<crate::types::TextSubscript> for RichText {
    fn from(v: crate::types::TextSubscript) -> Self { Self::TextSubscript(Box::new(v)) }
}
impl From<crate::types::TextSuperscript> for RichText {
    fn from(v: crate::types::TextSuperscript) -> Self { Self::TextSuperscript(Box::new(v)) }
}
impl From<crate::types::TextMarked> for RichText {
    fn from(v: crate::types::TextMarked) -> Self { Self::TextMarked(Box::new(v)) }
}
impl From<crate::types::TextPhone> for RichText {
    fn from(v: crate::types::TextPhone) -> Self { Self::TextPhone(Box::new(v)) }
}
impl From<crate::types::TextImage> for RichText {
    fn from(v: crate::types::TextImage) -> Self { Self::TextImage(Box::new(v)) }
}
impl From<crate::types::TextAnchor> for RichText {
    fn from(v: crate::types::TextAnchor) -> Self { Self::TextAnchor(Box::new(v)) }
}
impl From<crate::types::TextMath> for RichText {
    fn from(v: crate::types::TextMath) -> Self { Self::TextMath(Box::new(v)) }
}
impl From<crate::types::TextCustomEmoji> for RichText {
    fn from(v: crate::types::TextCustomEmoji) -> Self { Self::TextCustomEmoji(Box::new(v)) }
}
impl From<crate::types::TextSpoiler> for RichText {
    fn from(v: crate::types::TextSpoiler) -> Self { Self::TextSpoiler(Box::new(v)) }
}
impl From<crate::types::TextMention> for RichText {
    fn from(v: crate::types::TextMention) -> Self { Self::TextMention(Box::new(v)) }
}
impl From<crate::types::TextHashtag> for RichText {
    fn from(v: crate::types::TextHashtag) -> Self { Self::TextHashtag(Box::new(v)) }
}
impl From<crate::types::TextBotCommand> for RichText {
    fn from(v: crate::types::TextBotCommand) -> Self { Self::TextBotCommand(Box::new(v)) }
}
impl From<crate::types::TextCashtag> for RichText {
    fn from(v: crate::types::TextCashtag) -> Self { Self::TextCashtag(Box::new(v)) }
}
impl From<crate::types::TextAutoUrl> for RichText {
    fn from(v: crate::types::TextAutoUrl) -> Self { Self::TextAutoUrl(Box::new(v)) }
}
impl From<crate::types::TextAutoEmail> for RichText {
    fn from(v: crate::types::TextAutoEmail) -> Self { Self::TextAutoEmail(Box::new(v)) }
}
impl From<crate::types::TextAutoPhone> for RichText {
    fn from(v: crate::types::TextAutoPhone) -> Self { Self::TextAutoPhone(Box::new(v)) }
}
impl From<crate::types::TextBankCard> for RichText {
    fn from(v: crate::types::TextBankCard) -> Self { Self::TextBankCard(Box::new(v)) }
}
impl From<crate::types::TextMentionName> for RichText {
    fn from(v: crate::types::TextMentionName) -> Self { Self::TextMentionName(Box::new(v)) }
}
impl From<crate::types::TextDate> for RichText {
    fn from(v: crate::types::TextDate) -> Self { Self::TextDate(Box::new(v)) }
}
impl From<crate::types::TextDiff> for RichText {
    fn from(v: crate::types::TextDiff) -> Self { Self::TextDiff(Box::new(v)) }
}
impl From<crate::types::TextButton> for RichText {
    fn from(v: crate::types::TextButton) -> Self { Self::TextButton(Box::new(v)) }
}
impl From<crate::types::TextTonAddress> for RichText {
    fn from(v: crate::types::TextTonAddress) -> Self { Self::TextTonAddress(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedContact {
    SavedPhoneContact(Box<crate::types::SavedPhoneContact>),
}
impl crate::Serializable for SavedContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedPhoneContact(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedContact {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1142bd56 => Ok(Self::SavedPhoneContact(Box::new(<crate::types::SavedPhoneContact>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SavedPhoneContact> for SavedContact {
    fn from(v: crate::types::SavedPhoneContact) -> Self { Self::SavedPhoneContact(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedDialog {
    SavedDialog(Box<crate::types::SavedDialog>),
    MonoForumDialog(Box<crate::types::MonoForumDialog>),
}
impl crate::Serializable for SavedDialog {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedDialog(v) => v.serialize(buf),
            Self::MonoForumDialog(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedDialog {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbd87cb6c => Ok(Self::SavedDialog(Box::new(<crate::types::SavedDialog>::deserialize(buf)?))),
            0x64407ea7 => Ok(Self::MonoForumDialog(Box::new(<crate::types::MonoForumDialog>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SavedDialog> for SavedDialog {
    fn from(v: crate::types::SavedDialog) -> Self { Self::SavedDialog(Box::new(v)) }
}
impl From<crate::types::MonoForumDialog> for SavedDialog {
    fn from(v: crate::types::MonoForumDialog) -> Self { Self::MonoForumDialog(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedReactionTag {
    SavedReactionTag(Box<crate::types::SavedReactionTag>),
}
impl crate::Serializable for SavedReactionTag {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedReactionTag(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedReactionTag {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcb6ff828 => Ok(Self::SavedReactionTag(Box::new(<crate::types::SavedReactionTag>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SavedReactionTag> for SavedReactionTag {
    fn from(v: crate::types::SavedReactionTag) -> Self { Self::SavedReactionTag(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedStarGift {
    SavedStarGift(Box<crate::types::SavedStarGift>),
}
impl crate::Serializable for SavedStarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedStarGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedStarGift {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x41df43fc => Ok(Self::SavedStarGift(Box::new(<crate::types::SavedStarGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SavedStarGift> for SavedStarGift {
    fn from(v: crate::types::SavedStarGift) -> Self { Self::SavedStarGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SearchPostsFlood {
    SearchPostsFlood(Box<crate::types::SearchPostsFlood>),
}
impl crate::Serializable for SearchPostsFlood {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SearchPostsFlood(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SearchPostsFlood {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3e0b5b6a => Ok(Self::SearchPostsFlood(Box::new(<crate::types::SearchPostsFlood>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SearchPostsFlood> for SearchPostsFlood {
    fn from(v: crate::types::SearchPostsFlood) -> Self { Self::SearchPostsFlood(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SearchResultsCalendarPeriod {
    SearchResultsCalendarPeriod(Box<crate::types::SearchResultsCalendarPeriod>),
}
impl crate::Serializable for SearchResultsCalendarPeriod {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SearchResultsCalendarPeriod(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SearchResultsCalendarPeriod {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc9b0539f => Ok(Self::SearchResultsCalendarPeriod(Box::new(<crate::types::SearchResultsCalendarPeriod>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SearchResultsCalendarPeriod> for SearchResultsCalendarPeriod {
    fn from(v: crate::types::SearchResultsCalendarPeriod) -> Self { Self::SearchResultsCalendarPeriod(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SearchResultsPosition {
    SearchResultPosition(Box<crate::types::SearchResultPosition>),
}
impl crate::Serializable for SearchResultsPosition {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SearchResultPosition(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SearchResultsPosition {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7f648b67 => Ok(Self::SearchResultPosition(Box::new(<crate::types::SearchResultPosition>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SearchResultPosition> for SearchResultsPosition {
    fn from(v: crate::types::SearchResultPosition) -> Self { Self::SearchResultPosition(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureCredentialsEncrypted {
    SecureCredentialsEncrypted(Box<crate::types::SecureCredentialsEncrypted>),
}
impl crate::Serializable for SecureCredentialsEncrypted {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureCredentialsEncrypted(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureCredentialsEncrypted {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x33f0ea47 => Ok(Self::SecureCredentialsEncrypted(Box::new(<crate::types::SecureCredentialsEncrypted>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureCredentialsEncrypted> for SecureCredentialsEncrypted {
    fn from(v: crate::types::SecureCredentialsEncrypted) -> Self { Self::SecureCredentialsEncrypted(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureData {
    SecureData(Box<crate::types::SecureData>),
}
impl crate::Serializable for SecureData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureData(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8aeabec3 => Ok(Self::SecureData(Box::new(<crate::types::SecureData>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureData> for SecureData {
    fn from(v: crate::types::SecureData) -> Self { Self::SecureData(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureFile {
    SecureFileEmpty,
    SecureFile(Box<crate::types::SecureFile>),
}
impl crate::Serializable for SecureFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureFileEmpty => 0x64199744u32.serialize(buf),
            Self::SecureFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x64199744 => Ok(Self::SecureFileEmpty),
            0x7d09c27e => Ok(Self::SecureFile(Box::new(<crate::types::SecureFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureFileEmpty> for SecureFile {
    fn from(_: crate::types::SecureFileEmpty) -> Self { Self::SecureFileEmpty }
}
impl From<crate::types::SecureFile> for SecureFile {
    fn from(v: crate::types::SecureFile) -> Self { Self::SecureFile(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecurePasswordKdfAlgo {
    SecurePasswordKdfAlgoUnknown,
    SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000(Box<crate::types::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000>),
    SecurePasswordKdfAlgoSHA512(Box<crate::types::SecurePasswordKdfAlgoSHA512>),
}
impl crate::Serializable for SecurePasswordKdfAlgo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecurePasswordKdfAlgoUnknown => 0x004a8537u32.serialize(buf),
            Self::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000(v) => v.serialize(buf),
            Self::SecurePasswordKdfAlgoSHA512(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecurePasswordKdfAlgo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x004a8537 => Ok(Self::SecurePasswordKdfAlgoUnknown),
            0xbbf2dda0 => Ok(Self::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000(Box::new(<crate::types::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000>::deserialize(buf)?))),
            0x86471d92 => Ok(Self::SecurePasswordKdfAlgoSHA512(Box::new(<crate::types::SecurePasswordKdfAlgoSHA512>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecurePasswordKdfAlgoUnknown> for SecurePasswordKdfAlgo {
    fn from(_: crate::types::SecurePasswordKdfAlgoUnknown) -> Self { Self::SecurePasswordKdfAlgoUnknown }
}
impl From<crate::types::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000> for SecurePasswordKdfAlgo {
    fn from(v: crate::types::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000) -> Self { Self::SecurePasswordKdfAlgoPBKDF2HMACSHA512iter100000(Box::new(v)) }
}
impl From<crate::types::SecurePasswordKdfAlgoSHA512> for SecurePasswordKdfAlgo {
    fn from(v: crate::types::SecurePasswordKdfAlgoSHA512) -> Self { Self::SecurePasswordKdfAlgoSHA512(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecurePlainData {
    SecurePlainPhone(Box<crate::types::SecurePlainPhone>),
    SecurePlainEmail(Box<crate::types::SecurePlainEmail>),
}
impl crate::Serializable for SecurePlainData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecurePlainPhone(v) => v.serialize(buf),
            Self::SecurePlainEmail(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecurePlainData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7d6099dd => Ok(Self::SecurePlainPhone(Box::new(<crate::types::SecurePlainPhone>::deserialize(buf)?))),
            0x21ec5a5f => Ok(Self::SecurePlainEmail(Box::new(<crate::types::SecurePlainEmail>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecurePlainPhone> for SecurePlainData {
    fn from(v: crate::types::SecurePlainPhone) -> Self { Self::SecurePlainPhone(Box::new(v)) }
}
impl From<crate::types::SecurePlainEmail> for SecurePlainData {
    fn from(v: crate::types::SecurePlainEmail) -> Self { Self::SecurePlainEmail(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureRequiredType {
    SecureRequiredType(Box<crate::types::SecureRequiredType>),
    SecureRequiredTypeOneOf(Box<crate::types::SecureRequiredTypeOneOf>),
}
impl crate::Serializable for SecureRequiredType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureRequiredType(v) => v.serialize(buf),
            Self::SecureRequiredTypeOneOf(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureRequiredType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x829d99da => Ok(Self::SecureRequiredType(Box::new(<crate::types::SecureRequiredType>::deserialize(buf)?))),
            0x027477b4 => Ok(Self::SecureRequiredTypeOneOf(Box::new(<crate::types::SecureRequiredTypeOneOf>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureRequiredType> for SecureRequiredType {
    fn from(v: crate::types::SecureRequiredType) -> Self { Self::SecureRequiredType(Box::new(v)) }
}
impl From<crate::types::SecureRequiredTypeOneOf> for SecureRequiredType {
    fn from(v: crate::types::SecureRequiredTypeOneOf) -> Self { Self::SecureRequiredTypeOneOf(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureSecretSettings {
    SecureSecretSettings(Box<crate::types::SecureSecretSettings>),
}
impl crate::Serializable for SecureSecretSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureSecretSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureSecretSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1527bcac => Ok(Self::SecureSecretSettings(Box::new(<crate::types::SecureSecretSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureSecretSettings> for SecureSecretSettings {
    fn from(v: crate::types::SecureSecretSettings) -> Self { Self::SecureSecretSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureValue {
    SecureValue(Box<crate::types::SecureValue>),
}
impl crate::Serializable for SecureValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureValue(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureValue {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x187fa0ca => Ok(Self::SecureValue(Box::new(<crate::types::SecureValue>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureValue> for SecureValue {
    fn from(v: crate::types::SecureValue) -> Self { Self::SecureValue(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureValueError {
    SecureValueErrorData(Box<crate::types::SecureValueErrorData>),
    SecureValueErrorFrontSide(Box<crate::types::SecureValueErrorFrontSide>),
    SecureValueErrorReverseSide(Box<crate::types::SecureValueErrorReverseSide>),
    SecureValueErrorSelfie(Box<crate::types::SecureValueErrorSelfie>),
    SecureValueErrorFile(Box<crate::types::SecureValueErrorFile>),
    SecureValueErrorFiles(Box<crate::types::SecureValueErrorFiles>),
    SecureValueError(Box<crate::types::SecureValueError>),
    SecureValueErrorTranslationFile(Box<crate::types::SecureValueErrorTranslationFile>),
    SecureValueErrorTranslationFiles(Box<crate::types::SecureValueErrorTranslationFiles>),
}
impl crate::Serializable for SecureValueError {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureValueErrorData(v) => v.serialize(buf),
            Self::SecureValueErrorFrontSide(v) => v.serialize(buf),
            Self::SecureValueErrorReverseSide(v) => v.serialize(buf),
            Self::SecureValueErrorSelfie(v) => v.serialize(buf),
            Self::SecureValueErrorFile(v) => v.serialize(buf),
            Self::SecureValueErrorFiles(v) => v.serialize(buf),
            Self::SecureValueError(v) => v.serialize(buf),
            Self::SecureValueErrorTranslationFile(v) => v.serialize(buf),
            Self::SecureValueErrorTranslationFiles(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureValueError {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe8a40bd9 => Ok(Self::SecureValueErrorData(Box::new(<crate::types::SecureValueErrorData>::deserialize(buf)?))),
            0x00be3dfa => Ok(Self::SecureValueErrorFrontSide(Box::new(<crate::types::SecureValueErrorFrontSide>::deserialize(buf)?))),
            0x868a2aa5 => Ok(Self::SecureValueErrorReverseSide(Box::new(<crate::types::SecureValueErrorReverseSide>::deserialize(buf)?))),
            0xe537ced6 => Ok(Self::SecureValueErrorSelfie(Box::new(<crate::types::SecureValueErrorSelfie>::deserialize(buf)?))),
            0x7a700873 => Ok(Self::SecureValueErrorFile(Box::new(<crate::types::SecureValueErrorFile>::deserialize(buf)?))),
            0x666220e9 => Ok(Self::SecureValueErrorFiles(Box::new(<crate::types::SecureValueErrorFiles>::deserialize(buf)?))),
            0x869d758f => Ok(Self::SecureValueError(Box::new(<crate::types::SecureValueError>::deserialize(buf)?))),
            0xa1144770 => Ok(Self::SecureValueErrorTranslationFile(Box::new(<crate::types::SecureValueErrorTranslationFile>::deserialize(buf)?))),
            0x34636dd8 => Ok(Self::SecureValueErrorTranslationFiles(Box::new(<crate::types::SecureValueErrorTranslationFiles>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureValueErrorData> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorData) -> Self { Self::SecureValueErrorData(Box::new(v)) }
}
impl From<crate::types::SecureValueErrorFrontSide> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorFrontSide) -> Self { Self::SecureValueErrorFrontSide(Box::new(v)) }
}
impl From<crate::types::SecureValueErrorReverseSide> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorReverseSide) -> Self { Self::SecureValueErrorReverseSide(Box::new(v)) }
}
impl From<crate::types::SecureValueErrorSelfie> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorSelfie) -> Self { Self::SecureValueErrorSelfie(Box::new(v)) }
}
impl From<crate::types::SecureValueErrorFile> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorFile) -> Self { Self::SecureValueErrorFile(Box::new(v)) }
}
impl From<crate::types::SecureValueErrorFiles> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorFiles) -> Self { Self::SecureValueErrorFiles(Box::new(v)) }
}
impl From<crate::types::SecureValueError> for SecureValueError {
    fn from(v: crate::types::SecureValueError) -> Self { Self::SecureValueError(Box::new(v)) }
}
impl From<crate::types::SecureValueErrorTranslationFile> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorTranslationFile) -> Self { Self::SecureValueErrorTranslationFile(Box::new(v)) }
}
impl From<crate::types::SecureValueErrorTranslationFiles> for SecureValueError {
    fn from(v: crate::types::SecureValueErrorTranslationFiles) -> Self { Self::SecureValueErrorTranslationFiles(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureValueHash {
    SecureValueHash(Box<crate::types::SecureValueHash>),
}
impl crate::Serializable for SecureValueHash {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureValueHash(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureValueHash {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xed1ecdb0 => Ok(Self::SecureValueHash(Box::new(<crate::types::SecureValueHash>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureValueHash> for SecureValueHash {
    fn from(v: crate::types::SecureValueHash) -> Self { Self::SecureValueHash(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SecureValueType {
    SecureValueTypePersonalDetails,
    SecureValueTypePassport,
    SecureValueTypeDriverLicense,
    SecureValueTypeIdentityCard,
    SecureValueTypeInternalPassport,
    SecureValueTypeAddress,
    SecureValueTypeUtilityBill,
    SecureValueTypeBankStatement,
    SecureValueTypeRentalAgreement,
    SecureValueTypePassportRegistration,
    SecureValueTypeTemporaryRegistration,
    SecureValueTypePhone,
    SecureValueTypeEmail,
}
impl crate::Serializable for SecureValueType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SecureValueTypePersonalDetails => 0x9d2a81e3u32.serialize(buf),
            Self::SecureValueTypePassport => 0x3dac6a00u32.serialize(buf),
            Self::SecureValueTypeDriverLicense => 0x06e425c4u32.serialize(buf),
            Self::SecureValueTypeIdentityCard => 0xa0d0744bu32.serialize(buf),
            Self::SecureValueTypeInternalPassport => 0x99a48f23u32.serialize(buf),
            Self::SecureValueTypeAddress => 0xcbe31e26u32.serialize(buf),
            Self::SecureValueTypeUtilityBill => 0xfc36954eu32.serialize(buf),
            Self::SecureValueTypeBankStatement => 0x89137c0du32.serialize(buf),
            Self::SecureValueTypeRentalAgreement => 0x8b883488u32.serialize(buf),
            Self::SecureValueTypePassportRegistration => 0x99e3806au32.serialize(buf),
            Self::SecureValueTypeTemporaryRegistration => 0xea02ec33u32.serialize(buf),
            Self::SecureValueTypePhone => 0xb320aadbu32.serialize(buf),
            Self::SecureValueTypeEmail => 0x8e3ca7eeu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for SecureValueType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9d2a81e3 => Ok(Self::SecureValueTypePersonalDetails),
            0x3dac6a00 => Ok(Self::SecureValueTypePassport),
            0x06e425c4 => Ok(Self::SecureValueTypeDriverLicense),
            0xa0d0744b => Ok(Self::SecureValueTypeIdentityCard),
            0x99a48f23 => Ok(Self::SecureValueTypeInternalPassport),
            0xcbe31e26 => Ok(Self::SecureValueTypeAddress),
            0xfc36954e => Ok(Self::SecureValueTypeUtilityBill),
            0x89137c0d => Ok(Self::SecureValueTypeBankStatement),
            0x8b883488 => Ok(Self::SecureValueTypeRentalAgreement),
            0x99e3806a => Ok(Self::SecureValueTypePassportRegistration),
            0xea02ec33 => Ok(Self::SecureValueTypeTemporaryRegistration),
            0xb320aadb => Ok(Self::SecureValueTypePhone),
            0x8e3ca7ee => Ok(Self::SecureValueTypeEmail),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SecureValueTypePersonalDetails> for SecureValueType {
    fn from(_: crate::types::SecureValueTypePersonalDetails) -> Self { Self::SecureValueTypePersonalDetails }
}
impl From<crate::types::SecureValueTypePassport> for SecureValueType {
    fn from(_: crate::types::SecureValueTypePassport) -> Self { Self::SecureValueTypePassport }
}
impl From<crate::types::SecureValueTypeDriverLicense> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeDriverLicense) -> Self { Self::SecureValueTypeDriverLicense }
}
impl From<crate::types::SecureValueTypeIdentityCard> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeIdentityCard) -> Self { Self::SecureValueTypeIdentityCard }
}
impl From<crate::types::SecureValueTypeInternalPassport> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeInternalPassport) -> Self { Self::SecureValueTypeInternalPassport }
}
impl From<crate::types::SecureValueTypeAddress> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeAddress) -> Self { Self::SecureValueTypeAddress }
}
impl From<crate::types::SecureValueTypeUtilityBill> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeUtilityBill) -> Self { Self::SecureValueTypeUtilityBill }
}
impl From<crate::types::SecureValueTypeBankStatement> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeBankStatement) -> Self { Self::SecureValueTypeBankStatement }
}
impl From<crate::types::SecureValueTypeRentalAgreement> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeRentalAgreement) -> Self { Self::SecureValueTypeRentalAgreement }
}
impl From<crate::types::SecureValueTypePassportRegistration> for SecureValueType {
    fn from(_: crate::types::SecureValueTypePassportRegistration) -> Self { Self::SecureValueTypePassportRegistration }
}
impl From<crate::types::SecureValueTypeTemporaryRegistration> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeTemporaryRegistration) -> Self { Self::SecureValueTypeTemporaryRegistration }
}
impl From<crate::types::SecureValueTypePhone> for SecureValueType {
    fn from(_: crate::types::SecureValueTypePhone) -> Self { Self::SecureValueTypePhone }
}
impl From<crate::types::SecureValueTypeEmail> for SecureValueType {
    fn from(_: crate::types::SecureValueTypeEmail) -> Self { Self::SecureValueTypeEmail }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SendAsPeer {
    SendAsPeer(Box<crate::types::SendAsPeer>),
}
impl crate::Serializable for SendAsPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SendAsPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SendAsPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb81c7034 => Ok(Self::SendAsPeer(Box::new(<crate::types::SendAsPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SendAsPeer> for SendAsPeer {
    fn from(v: crate::types::SendAsPeer) -> Self { Self::SendAsPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SendMessageAction {
    SendMessageTypingAction,
    SendMessageCancelAction,
    SendMessageRecordVideoAction,
    SendMessageUploadVideoAction(Box<crate::types::SendMessageUploadVideoAction>),
    SendMessageRecordAudioAction,
    SendMessageUploadAudioAction(Box<crate::types::SendMessageUploadAudioAction>),
    SendMessageUploadPhotoAction(Box<crate::types::SendMessageUploadPhotoAction>),
    SendMessageUploadDocumentAction(Box<crate::types::SendMessageUploadDocumentAction>),
    SendMessageGeoLocationAction,
    SendMessageChooseContactAction,
    SendMessageGamePlayAction,
    SendMessageRecordRoundAction,
    SendMessageUploadRoundAction(Box<crate::types::SendMessageUploadRoundAction>),
    SpeakingInGroupCallAction,
    SendMessageHistoryImportAction(Box<crate::types::SendMessageHistoryImportAction>),
    SendMessageChooseStickerAction,
    SendMessageEmojiInteraction(Box<crate::types::SendMessageEmojiInteraction>),
    SendMessageEmojiInteractionSeen(Box<crate::types::SendMessageEmojiInteractionSeen>),
    SendMessageTextDraftAction(Box<crate::types::SendMessageTextDraftAction>),
    InputSendMessageRichMessageDraftAction(Box<crate::types::InputSendMessageRichMessageDraftAction>),
    SendMessageRichMessageDraftAction(Box<crate::types::SendMessageRichMessageDraftAction>),
    SendMessageStopDraftAction(Box<crate::types::SendMessageStopDraftAction>),
}
impl crate::Serializable for SendMessageAction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SendMessageTypingAction => 0x16bf744eu32.serialize(buf),
            Self::SendMessageCancelAction => 0xfd5ec8f5u32.serialize(buf),
            Self::SendMessageRecordVideoAction => 0xa187d66fu32.serialize(buf),
            Self::SendMessageUploadVideoAction(v) => v.serialize(buf),
            Self::SendMessageRecordAudioAction => 0xd52f73f7u32.serialize(buf),
            Self::SendMessageUploadAudioAction(v) => v.serialize(buf),
            Self::SendMessageUploadPhotoAction(v) => v.serialize(buf),
            Self::SendMessageUploadDocumentAction(v) => v.serialize(buf),
            Self::SendMessageGeoLocationAction => 0x176f8ba1u32.serialize(buf),
            Self::SendMessageChooseContactAction => 0x628cbc6fu32.serialize(buf),
            Self::SendMessageGamePlayAction => 0xdd6a8f48u32.serialize(buf),
            Self::SendMessageRecordRoundAction => 0x88f27fbcu32.serialize(buf),
            Self::SendMessageUploadRoundAction(v) => v.serialize(buf),
            Self::SpeakingInGroupCallAction => 0xd92c2285u32.serialize(buf),
            Self::SendMessageHistoryImportAction(v) => v.serialize(buf),
            Self::SendMessageChooseStickerAction => 0xb05ac6b1u32.serialize(buf),
            Self::SendMessageEmojiInteraction(v) => v.serialize(buf),
            Self::SendMessageEmojiInteractionSeen(v) => v.serialize(buf),
            Self::SendMessageTextDraftAction(v) => v.serialize(buf),
            Self::InputSendMessageRichMessageDraftAction(v) => v.serialize(buf),
            Self::SendMessageRichMessageDraftAction(v) => v.serialize(buf),
            Self::SendMessageStopDraftAction(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SendMessageAction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x16bf744e => Ok(Self::SendMessageTypingAction),
            0xfd5ec8f5 => Ok(Self::SendMessageCancelAction),
            0xa187d66f => Ok(Self::SendMessageRecordVideoAction),
            0xe9763aec => Ok(Self::SendMessageUploadVideoAction(Box::new(<crate::types::SendMessageUploadVideoAction>::deserialize(buf)?))),
            0xd52f73f7 => Ok(Self::SendMessageRecordAudioAction),
            0xf351d7ab => Ok(Self::SendMessageUploadAudioAction(Box::new(<crate::types::SendMessageUploadAudioAction>::deserialize(buf)?))),
            0xd1d34a26 => Ok(Self::SendMessageUploadPhotoAction(Box::new(<crate::types::SendMessageUploadPhotoAction>::deserialize(buf)?))),
            0xaa0cd9e4 => Ok(Self::SendMessageUploadDocumentAction(Box::new(<crate::types::SendMessageUploadDocumentAction>::deserialize(buf)?))),
            0x176f8ba1 => Ok(Self::SendMessageGeoLocationAction),
            0x628cbc6f => Ok(Self::SendMessageChooseContactAction),
            0xdd6a8f48 => Ok(Self::SendMessageGamePlayAction),
            0x88f27fbc => Ok(Self::SendMessageRecordRoundAction),
            0x243e1c66 => Ok(Self::SendMessageUploadRoundAction(Box::new(<crate::types::SendMessageUploadRoundAction>::deserialize(buf)?))),
            0xd92c2285 => Ok(Self::SpeakingInGroupCallAction),
            0xdbda9246 => Ok(Self::SendMessageHistoryImportAction(Box::new(<crate::types::SendMessageHistoryImportAction>::deserialize(buf)?))),
            0xb05ac6b1 => Ok(Self::SendMessageChooseStickerAction),
            0x25972bcb => Ok(Self::SendMessageEmojiInteraction(Box::new(<crate::types::SendMessageEmojiInteraction>::deserialize(buf)?))),
            0xb665902e => Ok(Self::SendMessageEmojiInteractionSeen(Box::new(<crate::types::SendMessageEmojiInteractionSeen>::deserialize(buf)?))),
            0x3630b85a => Ok(Self::SendMessageTextDraftAction(Box::new(<crate::types::SendMessageTextDraftAction>::deserialize(buf)?))),
            0xa937c7be => Ok(Self::InputSendMessageRichMessageDraftAction(Box::new(<crate::types::InputSendMessageRichMessageDraftAction>::deserialize(buf)?))),
            0x52564893 => Ok(Self::SendMessageRichMessageDraftAction(Box::new(<crate::types::SendMessageRichMessageDraftAction>::deserialize(buf)?))),
            0xfbf902b0 => Ok(Self::SendMessageStopDraftAction(Box::new(<crate::types::SendMessageStopDraftAction>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SendMessageTypingAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageTypingAction) -> Self { Self::SendMessageTypingAction }
}
impl From<crate::types::SendMessageCancelAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageCancelAction) -> Self { Self::SendMessageCancelAction }
}
impl From<crate::types::SendMessageRecordVideoAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageRecordVideoAction) -> Self { Self::SendMessageRecordVideoAction }
}
impl From<crate::types::SendMessageUploadVideoAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageUploadVideoAction) -> Self { Self::SendMessageUploadVideoAction(Box::new(v)) }
}
impl From<crate::types::SendMessageRecordAudioAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageRecordAudioAction) -> Self { Self::SendMessageRecordAudioAction }
}
impl From<crate::types::SendMessageUploadAudioAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageUploadAudioAction) -> Self { Self::SendMessageUploadAudioAction(Box::new(v)) }
}
impl From<crate::types::SendMessageUploadPhotoAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageUploadPhotoAction) -> Self { Self::SendMessageUploadPhotoAction(Box::new(v)) }
}
impl From<crate::types::SendMessageUploadDocumentAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageUploadDocumentAction) -> Self { Self::SendMessageUploadDocumentAction(Box::new(v)) }
}
impl From<crate::types::SendMessageGeoLocationAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageGeoLocationAction) -> Self { Self::SendMessageGeoLocationAction }
}
impl From<crate::types::SendMessageChooseContactAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageChooseContactAction) -> Self { Self::SendMessageChooseContactAction }
}
impl From<crate::types::SendMessageGamePlayAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageGamePlayAction) -> Self { Self::SendMessageGamePlayAction }
}
impl From<crate::types::SendMessageRecordRoundAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageRecordRoundAction) -> Self { Self::SendMessageRecordRoundAction }
}
impl From<crate::types::SendMessageUploadRoundAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageUploadRoundAction) -> Self { Self::SendMessageUploadRoundAction(Box::new(v)) }
}
impl From<crate::types::SpeakingInGroupCallAction> for SendMessageAction {
    fn from(_: crate::types::SpeakingInGroupCallAction) -> Self { Self::SpeakingInGroupCallAction }
}
impl From<crate::types::SendMessageHistoryImportAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageHistoryImportAction) -> Self { Self::SendMessageHistoryImportAction(Box::new(v)) }
}
impl From<crate::types::SendMessageChooseStickerAction> for SendMessageAction {
    fn from(_: crate::types::SendMessageChooseStickerAction) -> Self { Self::SendMessageChooseStickerAction }
}
impl From<crate::types::SendMessageEmojiInteraction> for SendMessageAction {
    fn from(v: crate::types::SendMessageEmojiInteraction) -> Self { Self::SendMessageEmojiInteraction(Box::new(v)) }
}
impl From<crate::types::SendMessageEmojiInteractionSeen> for SendMessageAction {
    fn from(v: crate::types::SendMessageEmojiInteractionSeen) -> Self { Self::SendMessageEmojiInteractionSeen(Box::new(v)) }
}
impl From<crate::types::SendMessageTextDraftAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageTextDraftAction) -> Self { Self::SendMessageTextDraftAction(Box::new(v)) }
}
impl From<crate::types::InputSendMessageRichMessageDraftAction> for SendMessageAction {
    fn from(v: crate::types::InputSendMessageRichMessageDraftAction) -> Self { Self::InputSendMessageRichMessageDraftAction(Box::new(v)) }
}
impl From<crate::types::SendMessageRichMessageDraftAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageRichMessageDraftAction) -> Self { Self::SendMessageRichMessageDraftAction(Box::new(v)) }
}
impl From<crate::types::SendMessageStopDraftAction> for SendMessageAction {
    fn from(v: crate::types::SendMessageStopDraftAction) -> Self { Self::SendMessageStopDraftAction(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShareTheme {
    ShareThemeDefault,
    ShareThemeEmojiBackdrop(Box<crate::types::ShareThemeEmojiBackdrop>),
    ShareThemeGift(Box<crate::types::ShareThemeGift>),
    InputShareThemeGift(Box<crate::types::InputShareThemeGift>),
}
impl crate::Serializable for ShareTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ShareThemeDefault => 0x95ace84fu32.serialize(buf),
            Self::ShareThemeEmojiBackdrop(v) => v.serialize(buf),
            Self::ShareThemeGift(v) => v.serialize(buf),
            Self::InputShareThemeGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ShareTheme {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x95ace84f => Ok(Self::ShareThemeDefault),
            0x64b334e1 => Ok(Self::ShareThemeEmojiBackdrop(Box::new(<crate::types::ShareThemeEmojiBackdrop>::deserialize(buf)?))),
            0xebece66d => Ok(Self::ShareThemeGift(Box::new(<crate::types::ShareThemeGift>::deserialize(buf)?))),
            0x3fb92b5b => Ok(Self::InputShareThemeGift(Box::new(<crate::types::InputShareThemeGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ShareThemeDefault> for ShareTheme {
    fn from(_: crate::types::ShareThemeDefault) -> Self { Self::ShareThemeDefault }
}
impl From<crate::types::ShareThemeEmojiBackdrop> for ShareTheme {
    fn from(v: crate::types::ShareThemeEmojiBackdrop) -> Self { Self::ShareThemeEmojiBackdrop(Box::new(v)) }
}
impl From<crate::types::ShareThemeGift> for ShareTheme {
    fn from(v: crate::types::ShareThemeGift) -> Self { Self::ShareThemeGift(Box::new(v)) }
}
impl From<crate::types::InputShareThemeGift> for ShareTheme {
    fn from(v: crate::types::InputShareThemeGift) -> Self { Self::InputShareThemeGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShareThemeBackdropOption {
    ShareThemeBackdropOption(Box<crate::types::ShareThemeBackdropOption>),
}
impl crate::Serializable for ShareThemeBackdropOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ShareThemeBackdropOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ShareThemeBackdropOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x45c1d652 => Ok(Self::ShareThemeBackdropOption(Box::new(<crate::types::ShareThemeBackdropOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ShareThemeBackdropOption> for ShareThemeBackdropOption {
    fn from(v: crate::types::ShareThemeBackdropOption) -> Self { Self::ShareThemeBackdropOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShareThemeBackdrops {
    ShareThemeBackdropsNotModified,
    ShareThemeBackdrops(Box<crate::types::ShareThemeBackdrops>),
}
impl crate::Serializable for ShareThemeBackdrops {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ShareThemeBackdropsNotModified => 0x7a3f6dffu32.serialize(buf),
            Self::ShareThemeBackdrops(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ShareThemeBackdrops {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7a3f6dff => Ok(Self::ShareThemeBackdropsNotModified),
            0xaaeadce0 => Ok(Self::ShareThemeBackdrops(Box::new(<crate::types::ShareThemeBackdrops>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ShareThemeBackdropsNotModified> for ShareThemeBackdrops {
    fn from(_: crate::types::ShareThemeBackdropsNotModified) -> Self { Self::ShareThemeBackdropsNotModified }
}
impl From<crate::types::ShareThemeBackdrops> for ShareThemeBackdrops {
    fn from(v: crate::types::ShareThemeBackdrops) -> Self { Self::ShareThemeBackdrops(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ShippingOption {
    ShippingOption(Box<crate::types::ShippingOption>),
}
impl crate::Serializable for ShippingOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ShippingOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ShippingOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb6213cdf => Ok(Self::ShippingOption(Box::new(<crate::types::ShippingOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ShippingOption> for ShippingOption {
    fn from(v: crate::types::ShippingOption) -> Self { Self::ShippingOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SmsJob {
    SmsJob(Box<crate::types::SmsJob>),
}
impl crate::Serializable for SmsJob {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SmsJob(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SmsJob {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe6a1eeb8 => Ok(Self::SmsJob(Box::new(<crate::types::SmsJob>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SmsJob> for SmsJob {
    fn from(v: crate::types::SmsJob) -> Self { Self::SmsJob(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SponsoredMessage {
    SponsoredMessage(Box<crate::types::SponsoredMessage>),
}
impl crate::Serializable for SponsoredMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SponsoredMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SponsoredMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7dbf8673 => Ok(Self::SponsoredMessage(Box::new(<crate::types::SponsoredMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SponsoredMessage> for SponsoredMessage {
    fn from(v: crate::types::SponsoredMessage) -> Self { Self::SponsoredMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SponsoredMessageReportOption {
    SponsoredMessageReportOption(Box<crate::types::SponsoredMessageReportOption>),
}
impl crate::Serializable for SponsoredMessageReportOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SponsoredMessageReportOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SponsoredMessageReportOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x430d3150 => Ok(Self::SponsoredMessageReportOption(Box::new(<crate::types::SponsoredMessageReportOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SponsoredMessageReportOption> for SponsoredMessageReportOption {
    fn from(v: crate::types::SponsoredMessageReportOption) -> Self { Self::SponsoredMessageReportOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SponsoredPeer {
    SponsoredPeer(Box<crate::types::SponsoredPeer>),
}
impl crate::Serializable for SponsoredPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SponsoredPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SponsoredPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc69708d3 => Ok(Self::SponsoredPeer(Box::new(<crate::types::SponsoredPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SponsoredPeer> for SponsoredPeer {
    fn from(v: crate::types::SponsoredPeer) -> Self { Self::SponsoredPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGift {
    StarGift(Box<crate::types::StarGift>),
    StarGiftUnique(Box<crate::types::StarGiftUnique>),
}
impl crate::Serializable for StarGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGift(v) => v.serialize(buf),
            Self::StarGiftUnique(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGift {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x313a9547 => Ok(Self::StarGift(Box::new(<crate::types::StarGift>::deserialize(buf)?))),
            0x87214192 => Ok(Self::StarGiftUnique(Box::new(<crate::types::StarGiftUnique>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGift> for StarGift {
    fn from(v: crate::types::StarGift) -> Self { Self::StarGift(Box::new(v)) }
}
impl From<crate::types::StarGiftUnique> for StarGift {
    fn from(v: crate::types::StarGiftUnique) -> Self { Self::StarGiftUnique(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftActiveAuctionState {
    StarGiftActiveAuctionState(Box<crate::types::StarGiftActiveAuctionState>),
}
impl crate::Serializable for StarGiftActiveAuctionState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftActiveAuctionState(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftActiveAuctionState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd31bc45d => Ok(Self::StarGiftActiveAuctionState(Box::new(<crate::types::StarGiftActiveAuctionState>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftActiveAuctionState> for StarGiftActiveAuctionState {
    fn from(v: crate::types::StarGiftActiveAuctionState) -> Self { Self::StarGiftActiveAuctionState(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAttribute {
    StarGiftAttributeModel(Box<crate::types::StarGiftAttributeModel>),
    StarGiftAttributePattern(Box<crate::types::StarGiftAttributePattern>),
    StarGiftAttributeBackdrop(Box<crate::types::StarGiftAttributeBackdrop>),
    StarGiftAttributeOriginalDetails(Box<crate::types::StarGiftAttributeOriginalDetails>),
}
impl crate::Serializable for StarGiftAttribute {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAttributeModel(v) => v.serialize(buf),
            Self::StarGiftAttributePattern(v) => v.serialize(buf),
            Self::StarGiftAttributeBackdrop(v) => v.serialize(buf),
            Self::StarGiftAttributeOriginalDetails(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAttribute {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x565251e2 => Ok(Self::StarGiftAttributeModel(Box::new(<crate::types::StarGiftAttributeModel>::deserialize(buf)?))),
            0x4e7085ea => Ok(Self::StarGiftAttributePattern(Box::new(<crate::types::StarGiftAttributePattern>::deserialize(buf)?))),
            0x9f2504e4 => Ok(Self::StarGiftAttributeBackdrop(Box::new(<crate::types::StarGiftAttributeBackdrop>::deserialize(buf)?))),
            0xe0bff26c => Ok(Self::StarGiftAttributeOriginalDetails(Box::new(<crate::types::StarGiftAttributeOriginalDetails>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAttributeModel> for StarGiftAttribute {
    fn from(v: crate::types::StarGiftAttributeModel) -> Self { Self::StarGiftAttributeModel(Box::new(v)) }
}
impl From<crate::types::StarGiftAttributePattern> for StarGiftAttribute {
    fn from(v: crate::types::StarGiftAttributePattern) -> Self { Self::StarGiftAttributePattern(Box::new(v)) }
}
impl From<crate::types::StarGiftAttributeBackdrop> for StarGiftAttribute {
    fn from(v: crate::types::StarGiftAttributeBackdrop) -> Self { Self::StarGiftAttributeBackdrop(Box::new(v)) }
}
impl From<crate::types::StarGiftAttributeOriginalDetails> for StarGiftAttribute {
    fn from(v: crate::types::StarGiftAttributeOriginalDetails) -> Self { Self::StarGiftAttributeOriginalDetails(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAttributeCounter {
    StarGiftAttributeCounter(Box<crate::types::StarGiftAttributeCounter>),
}
impl crate::Serializable for StarGiftAttributeCounter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAttributeCounter(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAttributeCounter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2eb1b658 => Ok(Self::StarGiftAttributeCounter(Box::new(<crate::types::StarGiftAttributeCounter>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAttributeCounter> for StarGiftAttributeCounter {
    fn from(v: crate::types::StarGiftAttributeCounter) -> Self { Self::StarGiftAttributeCounter(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAttributeId {
    StarGiftAttributeIdModel(Box<crate::types::StarGiftAttributeIdModel>),
    StarGiftAttributeIdPattern(Box<crate::types::StarGiftAttributeIdPattern>),
    StarGiftAttributeIdBackdrop(Box<crate::types::StarGiftAttributeIdBackdrop>),
}
impl crate::Serializable for StarGiftAttributeId {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAttributeIdModel(v) => v.serialize(buf),
            Self::StarGiftAttributeIdPattern(v) => v.serialize(buf),
            Self::StarGiftAttributeIdBackdrop(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAttributeId {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x48aaae3c => Ok(Self::StarGiftAttributeIdModel(Box::new(<crate::types::StarGiftAttributeIdModel>::deserialize(buf)?))),
            0x4a162433 => Ok(Self::StarGiftAttributeIdPattern(Box::new(<crate::types::StarGiftAttributeIdPattern>::deserialize(buf)?))),
            0x1f01c757 => Ok(Self::StarGiftAttributeIdBackdrop(Box::new(<crate::types::StarGiftAttributeIdBackdrop>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAttributeIdModel> for StarGiftAttributeId {
    fn from(v: crate::types::StarGiftAttributeIdModel) -> Self { Self::StarGiftAttributeIdModel(Box::new(v)) }
}
impl From<crate::types::StarGiftAttributeIdPattern> for StarGiftAttributeId {
    fn from(v: crate::types::StarGiftAttributeIdPattern) -> Self { Self::StarGiftAttributeIdPattern(Box::new(v)) }
}
impl From<crate::types::StarGiftAttributeIdBackdrop> for StarGiftAttributeId {
    fn from(v: crate::types::StarGiftAttributeIdBackdrop) -> Self { Self::StarGiftAttributeIdBackdrop(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAttributeRarity {
    StarGiftAttributeRarity(Box<crate::types::StarGiftAttributeRarity>),
    StarGiftAttributeRarityUncommon,
    StarGiftAttributeRarityRare,
    StarGiftAttributeRarityEpic,
    StarGiftAttributeRarityLegendary,
}
impl crate::Serializable for StarGiftAttributeRarity {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAttributeRarity(v) => v.serialize(buf),
            Self::StarGiftAttributeRarityUncommon => 0xdbce6389u32.serialize(buf),
            Self::StarGiftAttributeRarityRare => 0xf08d516bu32.serialize(buf),
            Self::StarGiftAttributeRarityEpic => 0x78fbf3a8u32.serialize(buf),
            Self::StarGiftAttributeRarityLegendary => 0xcef7e7a8u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAttributeRarity {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x36437737 => Ok(Self::StarGiftAttributeRarity(Box::new(<crate::types::StarGiftAttributeRarity>::deserialize(buf)?))),
            0xdbce6389 => Ok(Self::StarGiftAttributeRarityUncommon),
            0xf08d516b => Ok(Self::StarGiftAttributeRarityRare),
            0x78fbf3a8 => Ok(Self::StarGiftAttributeRarityEpic),
            0xcef7e7a8 => Ok(Self::StarGiftAttributeRarityLegendary),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAttributeRarity> for StarGiftAttributeRarity {
    fn from(v: crate::types::StarGiftAttributeRarity) -> Self { Self::StarGiftAttributeRarity(Box::new(v)) }
}
impl From<crate::types::StarGiftAttributeRarityUncommon> for StarGiftAttributeRarity {
    fn from(_: crate::types::StarGiftAttributeRarityUncommon) -> Self { Self::StarGiftAttributeRarityUncommon }
}
impl From<crate::types::StarGiftAttributeRarityRare> for StarGiftAttributeRarity {
    fn from(_: crate::types::StarGiftAttributeRarityRare) -> Self { Self::StarGiftAttributeRarityRare }
}
impl From<crate::types::StarGiftAttributeRarityEpic> for StarGiftAttributeRarity {
    fn from(_: crate::types::StarGiftAttributeRarityEpic) -> Self { Self::StarGiftAttributeRarityEpic }
}
impl From<crate::types::StarGiftAttributeRarityLegendary> for StarGiftAttributeRarity {
    fn from(_: crate::types::StarGiftAttributeRarityLegendary) -> Self { Self::StarGiftAttributeRarityLegendary }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAuctionAcquiredGift {
    StarGiftAuctionAcquiredGift(Box<crate::types::StarGiftAuctionAcquiredGift>),
}
impl crate::Serializable for StarGiftAuctionAcquiredGift {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAuctionAcquiredGift(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAuctionAcquiredGift {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x42b00348 => Ok(Self::StarGiftAuctionAcquiredGift(Box::new(<crate::types::StarGiftAuctionAcquiredGift>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAuctionAcquiredGift> for StarGiftAuctionAcquiredGift {
    fn from(v: crate::types::StarGiftAuctionAcquiredGift) -> Self { Self::StarGiftAuctionAcquiredGift(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAuctionRound {
    StarGiftAuctionRound(Box<crate::types::StarGiftAuctionRound>),
    StarGiftAuctionRoundExtendable(Box<crate::types::StarGiftAuctionRoundExtendable>),
}
impl crate::Serializable for StarGiftAuctionRound {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAuctionRound(v) => v.serialize(buf),
            Self::StarGiftAuctionRoundExtendable(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAuctionRound {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3aae0528 => Ok(Self::StarGiftAuctionRound(Box::new(<crate::types::StarGiftAuctionRound>::deserialize(buf)?))),
            0x0aa021e5 => Ok(Self::StarGiftAuctionRoundExtendable(Box::new(<crate::types::StarGiftAuctionRoundExtendable>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAuctionRound> for StarGiftAuctionRound {
    fn from(v: crate::types::StarGiftAuctionRound) -> Self { Self::StarGiftAuctionRound(Box::new(v)) }
}
impl From<crate::types::StarGiftAuctionRoundExtendable> for StarGiftAuctionRound {
    fn from(v: crate::types::StarGiftAuctionRoundExtendable) -> Self { Self::StarGiftAuctionRoundExtendable(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAuctionState {
    StarGiftAuctionStateNotModified,
    StarGiftAuctionState(Box<crate::types::StarGiftAuctionState>),
    StarGiftAuctionStateFinished(Box<crate::types::StarGiftAuctionStateFinished>),
}
impl crate::Serializable for StarGiftAuctionState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAuctionStateNotModified => 0xfe333952u32.serialize(buf),
            Self::StarGiftAuctionState(v) => v.serialize(buf),
            Self::StarGiftAuctionStateFinished(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAuctionState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfe333952 => Ok(Self::StarGiftAuctionStateNotModified),
            0x771a4e66 => Ok(Self::StarGiftAuctionState(Box::new(<crate::types::StarGiftAuctionState>::deserialize(buf)?))),
            0x972dabbf => Ok(Self::StarGiftAuctionStateFinished(Box::new(<crate::types::StarGiftAuctionStateFinished>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAuctionStateNotModified> for StarGiftAuctionState {
    fn from(_: crate::types::StarGiftAuctionStateNotModified) -> Self { Self::StarGiftAuctionStateNotModified }
}
impl From<crate::types::StarGiftAuctionState> for StarGiftAuctionState {
    fn from(v: crate::types::StarGiftAuctionState) -> Self { Self::StarGiftAuctionState(Box::new(v)) }
}
impl From<crate::types::StarGiftAuctionStateFinished> for StarGiftAuctionState {
    fn from(v: crate::types::StarGiftAuctionStateFinished) -> Self { Self::StarGiftAuctionStateFinished(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftAuctionUserState {
    StarGiftAuctionUserState(Box<crate::types::StarGiftAuctionUserState>),
}
impl crate::Serializable for StarGiftAuctionUserState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftAuctionUserState(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftAuctionUserState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2eeed1c4 => Ok(Self::StarGiftAuctionUserState(Box::new(<crate::types::StarGiftAuctionUserState>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftAuctionUserState> for StarGiftAuctionUserState {
    fn from(v: crate::types::StarGiftAuctionUserState) -> Self { Self::StarGiftAuctionUserState(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftBackground {
    StarGiftBackground(Box<crate::types::StarGiftBackground>),
}
impl crate::Serializable for StarGiftBackground {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftBackground(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftBackground {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xaff56398 => Ok(Self::StarGiftBackground(Box::new(<crate::types::StarGiftBackground>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftBackground> for StarGiftBackground {
    fn from(v: crate::types::StarGiftBackground) -> Self { Self::StarGiftBackground(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftCollection {
    StarGiftCollection(Box<crate::types::StarGiftCollection>),
}
impl crate::Serializable for StarGiftCollection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftCollection(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftCollection {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9d6b13b0 => Ok(Self::StarGiftCollection(Box::new(<crate::types::StarGiftCollection>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftCollection> for StarGiftCollection {
    fn from(v: crate::types::StarGiftCollection) -> Self { Self::StarGiftCollection(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarGiftUpgradePrice {
    StarGiftUpgradePrice(Box<crate::types::StarGiftUpgradePrice>),
}
impl crate::Serializable for StarGiftUpgradePrice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarGiftUpgradePrice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarGiftUpgradePrice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x99ea331d => Ok(Self::StarGiftUpgradePrice(Box::new(<crate::types::StarGiftUpgradePrice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarGiftUpgradePrice> for StarGiftUpgradePrice {
    fn from(v: crate::types::StarGiftUpgradePrice) -> Self { Self::StarGiftUpgradePrice(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarRefProgram {
    StarRefProgram(Box<crate::types::StarRefProgram>),
}
impl crate::Serializable for StarRefProgram {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarRefProgram(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarRefProgram {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdd0c66f2 => Ok(Self::StarRefProgram(Box::new(<crate::types::StarRefProgram>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarRefProgram> for StarRefProgram {
    fn from(v: crate::types::StarRefProgram) -> Self { Self::StarRefProgram(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsAmount {
    StarsAmount(Box<crate::types::StarsAmount>),
    StarsTonAmount(Box<crate::types::StarsTonAmount>),
}
impl crate::Serializable for StarsAmount {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsAmount(v) => v.serialize(buf),
            Self::StarsTonAmount(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsAmount {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbbb6b4a3 => Ok(Self::StarsAmount(Box::new(<crate::types::StarsAmount>::deserialize(buf)?))),
            0x74aee3e0 => Ok(Self::StarsTonAmount(Box::new(<crate::types::StarsTonAmount>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsAmount> for StarsAmount {
    fn from(v: crate::types::StarsAmount) -> Self { Self::StarsAmount(Box::new(v)) }
}
impl From<crate::types::StarsTonAmount> for StarsAmount {
    fn from(v: crate::types::StarsTonAmount) -> Self { Self::StarsTonAmount(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsGiftOption {
    StarsGiftOption(Box<crate::types::StarsGiftOption>),
}
impl crate::Serializable for StarsGiftOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsGiftOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsGiftOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5e0589f1 => Ok(Self::StarsGiftOption(Box::new(<crate::types::StarsGiftOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsGiftOption> for StarsGiftOption {
    fn from(v: crate::types::StarsGiftOption) -> Self { Self::StarsGiftOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsGiveawayOption {
    StarsGiveawayOption(Box<crate::types::StarsGiveawayOption>),
}
impl crate::Serializable for StarsGiveawayOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsGiveawayOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsGiveawayOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x94ce852a => Ok(Self::StarsGiveawayOption(Box::new(<crate::types::StarsGiveawayOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsGiveawayOption> for StarsGiveawayOption {
    fn from(v: crate::types::StarsGiveawayOption) -> Self { Self::StarsGiveawayOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsGiveawayWinnersOption {
    StarsGiveawayWinnersOption(Box<crate::types::StarsGiveawayWinnersOption>),
}
impl crate::Serializable for StarsGiveawayWinnersOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsGiveawayWinnersOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsGiveawayWinnersOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x54236209 => Ok(Self::StarsGiveawayWinnersOption(Box::new(<crate::types::StarsGiveawayWinnersOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsGiveawayWinnersOption> for StarsGiveawayWinnersOption {
    fn from(v: crate::types::StarsGiveawayWinnersOption) -> Self { Self::StarsGiveawayWinnersOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsRating {
    StarsRating(Box<crate::types::StarsRating>),
}
impl crate::Serializable for StarsRating {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsRating(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsRating {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1b0e4f07 => Ok(Self::StarsRating(Box::new(<crate::types::StarsRating>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsRating> for StarsRating {
    fn from(v: crate::types::StarsRating) -> Self { Self::StarsRating(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsRevenueStatus {
    StarsRevenueStatus(Box<crate::types::StarsRevenueStatus>),
}
impl crate::Serializable for StarsRevenueStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsRevenueStatus(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsRevenueStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfebe5491 => Ok(Self::StarsRevenueStatus(Box::new(<crate::types::StarsRevenueStatus>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsRevenueStatus> for StarsRevenueStatus {
    fn from(v: crate::types::StarsRevenueStatus) -> Self { Self::StarsRevenueStatus(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsSubscription {
    StarsSubscription(Box<crate::types::StarsSubscription>),
}
impl crate::Serializable for StarsSubscription {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsSubscription(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsSubscription {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2e6eab1a => Ok(Self::StarsSubscription(Box::new(<crate::types::StarsSubscription>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsSubscription> for StarsSubscription {
    fn from(v: crate::types::StarsSubscription) -> Self { Self::StarsSubscription(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsSubscriptionPricing {
    StarsSubscriptionPricing(Box<crate::types::StarsSubscriptionPricing>),
}
impl crate::Serializable for StarsSubscriptionPricing {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsSubscriptionPricing(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsSubscriptionPricing {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x05416d58 => Ok(Self::StarsSubscriptionPricing(Box::new(<crate::types::StarsSubscriptionPricing>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsSubscriptionPricing> for StarsSubscriptionPricing {
    fn from(v: crate::types::StarsSubscriptionPricing) -> Self { Self::StarsSubscriptionPricing(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsTopupOption {
    StarsTopupOption(Box<crate::types::StarsTopupOption>),
}
impl crate::Serializable for StarsTopupOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsTopupOption(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsTopupOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0bd915c0 => Ok(Self::StarsTopupOption(Box::new(<crate::types::StarsTopupOption>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsTopupOption> for StarsTopupOption {
    fn from(v: crate::types::StarsTopupOption) -> Self { Self::StarsTopupOption(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsTransaction {
    StarsTransaction(Box<crate::types::StarsTransaction>),
}
impl crate::Serializable for StarsTransaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsTransaction(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsTransaction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x13659eb0 => Ok(Self::StarsTransaction(Box::new(<crate::types::StarsTransaction>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsTransaction> for StarsTransaction {
    fn from(v: crate::types::StarsTransaction) -> Self { Self::StarsTransaction(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StarsTransactionPeer {
    StarsTransactionPeerUnsupported,
    StarsTransactionPeerAppStore,
    StarsTransactionPeerPlayMarket,
    StarsTransactionPeerPremiumBot,
    StarsTransactionPeerFragment,
    StarsTransactionPeer(Box<crate::types::StarsTransactionPeer>),
    StarsTransactionPeerAds,
    StarsTransactionPeerAPI,
}
impl crate::Serializable for StarsTransactionPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StarsTransactionPeerUnsupported => 0x95f2bfe4u32.serialize(buf),
            Self::StarsTransactionPeerAppStore => 0xb457b375u32.serialize(buf),
            Self::StarsTransactionPeerPlayMarket => 0x7b560a0bu32.serialize(buf),
            Self::StarsTransactionPeerPremiumBot => 0x250dbaf8u32.serialize(buf),
            Self::StarsTransactionPeerFragment => 0xe92fd902u32.serialize(buf),
            Self::StarsTransactionPeer(v) => v.serialize(buf),
            Self::StarsTransactionPeerAds => 0x60682812u32.serialize(buf),
            Self::StarsTransactionPeerAPI => 0xf9677aadu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for StarsTransactionPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x95f2bfe4 => Ok(Self::StarsTransactionPeerUnsupported),
            0xb457b375 => Ok(Self::StarsTransactionPeerAppStore),
            0x7b560a0b => Ok(Self::StarsTransactionPeerPlayMarket),
            0x250dbaf8 => Ok(Self::StarsTransactionPeerPremiumBot),
            0xe92fd902 => Ok(Self::StarsTransactionPeerFragment),
            0xd80da15d => Ok(Self::StarsTransactionPeer(Box::new(<crate::types::StarsTransactionPeer>::deserialize(buf)?))),
            0x60682812 => Ok(Self::StarsTransactionPeerAds),
            0xf9677aad => Ok(Self::StarsTransactionPeerAPI),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StarsTransactionPeerUnsupported> for StarsTransactionPeer {
    fn from(_: crate::types::StarsTransactionPeerUnsupported) -> Self { Self::StarsTransactionPeerUnsupported }
}
impl From<crate::types::StarsTransactionPeerAppStore> for StarsTransactionPeer {
    fn from(_: crate::types::StarsTransactionPeerAppStore) -> Self { Self::StarsTransactionPeerAppStore }
}
impl From<crate::types::StarsTransactionPeerPlayMarket> for StarsTransactionPeer {
    fn from(_: crate::types::StarsTransactionPeerPlayMarket) -> Self { Self::StarsTransactionPeerPlayMarket }
}
impl From<crate::types::StarsTransactionPeerPremiumBot> for StarsTransactionPeer {
    fn from(_: crate::types::StarsTransactionPeerPremiumBot) -> Self { Self::StarsTransactionPeerPremiumBot }
}
impl From<crate::types::StarsTransactionPeerFragment> for StarsTransactionPeer {
    fn from(_: crate::types::StarsTransactionPeerFragment) -> Self { Self::StarsTransactionPeerFragment }
}
impl From<crate::types::StarsTransactionPeer> for StarsTransactionPeer {
    fn from(v: crate::types::StarsTransactionPeer) -> Self { Self::StarsTransactionPeer(Box::new(v)) }
}
impl From<crate::types::StarsTransactionPeerAds> for StarsTransactionPeer {
    fn from(_: crate::types::StarsTransactionPeerAds) -> Self { Self::StarsTransactionPeerAds }
}
impl From<crate::types::StarsTransactionPeerAPI> for StarsTransactionPeer {
    fn from(_: crate::types::StarsTransactionPeerAPI) -> Self { Self::StarsTransactionPeerAPI }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsAbsValueAndPrev {
    StatsAbsValueAndPrev(Box<crate::types::StatsAbsValueAndPrev>),
}
impl crate::Serializable for StatsAbsValueAndPrev {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsAbsValueAndPrev(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsAbsValueAndPrev {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcb43acde => Ok(Self::StatsAbsValueAndPrev(Box::new(<crate::types::StatsAbsValueAndPrev>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsAbsValueAndPrev> for StatsAbsValueAndPrev {
    fn from(v: crate::types::StatsAbsValueAndPrev) -> Self { Self::StatsAbsValueAndPrev(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsDateRangeDays {
    StatsDateRangeDays(Box<crate::types::StatsDateRangeDays>),
}
impl crate::Serializable for StatsDateRangeDays {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsDateRangeDays(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsDateRangeDays {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb637edaf => Ok(Self::StatsDateRangeDays(Box::new(<crate::types::StatsDateRangeDays>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsDateRangeDays> for StatsDateRangeDays {
    fn from(v: crate::types::StatsDateRangeDays) -> Self { Self::StatsDateRangeDays(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsGraph {
    StatsGraphAsync(Box<crate::types::StatsGraphAsync>),
    StatsGraphError(Box<crate::types::StatsGraphError>),
    StatsGraph(Box<crate::types::StatsGraph>),
}
impl crate::Serializable for StatsGraph {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsGraphAsync(v) => v.serialize(buf),
            Self::StatsGraphError(v) => v.serialize(buf),
            Self::StatsGraph(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsGraph {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4a27eb2d => Ok(Self::StatsGraphAsync(Box::new(<crate::types::StatsGraphAsync>::deserialize(buf)?))),
            0xbedc9822 => Ok(Self::StatsGraphError(Box::new(<crate::types::StatsGraphError>::deserialize(buf)?))),
            0x8ea464b6 => Ok(Self::StatsGraph(Box::new(<crate::types::StatsGraph>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsGraphAsync> for StatsGraph {
    fn from(v: crate::types::StatsGraphAsync) -> Self { Self::StatsGraphAsync(Box::new(v)) }
}
impl From<crate::types::StatsGraphError> for StatsGraph {
    fn from(v: crate::types::StatsGraphError) -> Self { Self::StatsGraphError(Box::new(v)) }
}
impl From<crate::types::StatsGraph> for StatsGraph {
    fn from(v: crate::types::StatsGraph) -> Self { Self::StatsGraph(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsGroupTopAdmin {
    StatsGroupTopAdmin(Box<crate::types::StatsGroupTopAdmin>),
}
impl crate::Serializable for StatsGroupTopAdmin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsGroupTopAdmin(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsGroupTopAdmin {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd7584c87 => Ok(Self::StatsGroupTopAdmin(Box::new(<crate::types::StatsGroupTopAdmin>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsGroupTopAdmin> for StatsGroupTopAdmin {
    fn from(v: crate::types::StatsGroupTopAdmin) -> Self { Self::StatsGroupTopAdmin(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsGroupTopInviter {
    StatsGroupTopInviter(Box<crate::types::StatsGroupTopInviter>),
}
impl crate::Serializable for StatsGroupTopInviter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsGroupTopInviter(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsGroupTopInviter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x535f779d => Ok(Self::StatsGroupTopInviter(Box::new(<crate::types::StatsGroupTopInviter>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsGroupTopInviter> for StatsGroupTopInviter {
    fn from(v: crate::types::StatsGroupTopInviter) -> Self { Self::StatsGroupTopInviter(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsGroupTopPoster {
    StatsGroupTopPoster(Box<crate::types::StatsGroupTopPoster>),
}
impl crate::Serializable for StatsGroupTopPoster {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsGroupTopPoster(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsGroupTopPoster {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9d04af9b => Ok(Self::StatsGroupTopPoster(Box::new(<crate::types::StatsGroupTopPoster>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsGroupTopPoster> for StatsGroupTopPoster {
    fn from(v: crate::types::StatsGroupTopPoster) -> Self { Self::StatsGroupTopPoster(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsPercentValue {
    StatsPercentValue(Box<crate::types::StatsPercentValue>),
}
impl crate::Serializable for StatsPercentValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsPercentValue(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsPercentValue {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcbce2fe0 => Ok(Self::StatsPercentValue(Box::new(<crate::types::StatsPercentValue>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsPercentValue> for StatsPercentValue {
    fn from(v: crate::types::StatsPercentValue) -> Self { Self::StatsPercentValue(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatsURL {
    StatsURL(Box<crate::types::StatsURL>),
}
impl crate::Serializable for StatsURL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StatsURL(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StatsURL {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x47a971e0 => Ok(Self::StatsURL(Box::new(<crate::types::StatsURL>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StatsURL> for StatsURL {
    fn from(v: crate::types::StatsURL) -> Self { Self::StatsURL(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StickerKeyword {
    StickerKeyword(Box<crate::types::StickerKeyword>),
}
impl crate::Serializable for StickerKeyword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StickerKeyword(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StickerKeyword {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfcfeb29c => Ok(Self::StickerKeyword(Box::new(<crate::types::StickerKeyword>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StickerKeyword> for StickerKeyword {
    fn from(v: crate::types::StickerKeyword) -> Self { Self::StickerKeyword(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StickerPack {
    StickerPack(Box<crate::types::StickerPack>),
}
impl crate::Serializable for StickerPack {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StickerPack(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StickerPack {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x12b299d4 => Ok(Self::StickerPack(Box::new(<crate::types::StickerPack>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StickerPack> for StickerPack {
    fn from(v: crate::types::StickerPack) -> Self { Self::StickerPack(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StickerSet {
    StickerSet(Box<crate::types::StickerSet>),
}
impl crate::Serializable for StickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StickerSet(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StickerSet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2dd14edc => Ok(Self::StickerSet(Box::new(<crate::types::StickerSet>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StickerSet> for StickerSet {
    fn from(v: crate::types::StickerSet) -> Self { Self::StickerSet(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StickerSetCovered {
    StickerSetCovered(Box<crate::types::StickerSetCovered>),
    StickerSetMultiCovered(Box<crate::types::StickerSetMultiCovered>),
    StickerSetFullCovered(Box<crate::types::StickerSetFullCovered>),
    StickerSetNoCovered(Box<crate::types::StickerSetNoCovered>),
}
impl crate::Serializable for StickerSetCovered {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StickerSetCovered(v) => v.serialize(buf),
            Self::StickerSetMultiCovered(v) => v.serialize(buf),
            Self::StickerSetFullCovered(v) => v.serialize(buf),
            Self::StickerSetNoCovered(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StickerSetCovered {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6410a5d2 => Ok(Self::StickerSetCovered(Box::new(<crate::types::StickerSetCovered>::deserialize(buf)?))),
            0x3407e51b => Ok(Self::StickerSetMultiCovered(Box::new(<crate::types::StickerSetMultiCovered>::deserialize(buf)?))),
            0x40d13c0e => Ok(Self::StickerSetFullCovered(Box::new(<crate::types::StickerSetFullCovered>::deserialize(buf)?))),
            0x77b15d1c => Ok(Self::StickerSetNoCovered(Box::new(<crate::types::StickerSetNoCovered>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StickerSetCovered> for StickerSetCovered {
    fn from(v: crate::types::StickerSetCovered) -> Self { Self::StickerSetCovered(Box::new(v)) }
}
impl From<crate::types::StickerSetMultiCovered> for StickerSetCovered {
    fn from(v: crate::types::StickerSetMultiCovered) -> Self { Self::StickerSetMultiCovered(Box::new(v)) }
}
impl From<crate::types::StickerSetFullCovered> for StickerSetCovered {
    fn from(v: crate::types::StickerSetFullCovered) -> Self { Self::StickerSetFullCovered(Box::new(v)) }
}
impl From<crate::types::StickerSetNoCovered> for StickerSetCovered {
    fn from(v: crate::types::StickerSetNoCovered) -> Self { Self::StickerSetNoCovered(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoriesStealthMode {
    StoriesStealthMode(Box<crate::types::StoriesStealthMode>),
}
impl crate::Serializable for StoriesStealthMode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoriesStealthMode(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoriesStealthMode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x712e27fd => Ok(Self::StoriesStealthMode(Box::new(<crate::types::StoriesStealthMode>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StoriesStealthMode> for StoriesStealthMode {
    fn from(v: crate::types::StoriesStealthMode) -> Self { Self::StoriesStealthMode(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryAlbum {
    StoryAlbum(Box<crate::types::StoryAlbum>),
}
impl crate::Serializable for StoryAlbum {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryAlbum(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryAlbum {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9325705a => Ok(Self::StoryAlbum(Box::new(<crate::types::StoryAlbum>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StoryAlbum> for StoryAlbum {
    fn from(v: crate::types::StoryAlbum) -> Self { Self::StoryAlbum(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryFwdHeader {
    StoryFwdHeader(Box<crate::types::StoryFwdHeader>),
}
impl crate::Serializable for StoryFwdHeader {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryFwdHeader(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryFwdHeader {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb826e150 => Ok(Self::StoryFwdHeader(Box::new(<crate::types::StoryFwdHeader>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StoryFwdHeader> for StoryFwdHeader {
    fn from(v: crate::types::StoryFwdHeader) -> Self { Self::StoryFwdHeader(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryItem {
    StoryItemDeleted(Box<crate::types::StoryItemDeleted>),
    StoryItemSkipped(Box<crate::types::StoryItemSkipped>),
    StoryItem(Box<crate::types::StoryItem>),
}
impl crate::Serializable for StoryItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryItemDeleted(v) => v.serialize(buf),
            Self::StoryItemSkipped(v) => v.serialize(buf),
            Self::StoryItem(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x51e6ee4f => Ok(Self::StoryItemDeleted(Box::new(<crate::types::StoryItemDeleted>::deserialize(buf)?))),
            0xffadc913 => Ok(Self::StoryItemSkipped(Box::new(<crate::types::StoryItemSkipped>::deserialize(buf)?))),
            0x16a4b93c => Ok(Self::StoryItem(Box::new(<crate::types::StoryItem>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StoryItemDeleted> for StoryItem {
    fn from(v: crate::types::StoryItemDeleted) -> Self { Self::StoryItemDeleted(Box::new(v)) }
}
impl From<crate::types::StoryItemSkipped> for StoryItem {
    fn from(v: crate::types::StoryItemSkipped) -> Self { Self::StoryItemSkipped(Box::new(v)) }
}
impl From<crate::types::StoryItem> for StoryItem {
    fn from(v: crate::types::StoryItem) -> Self { Self::StoryItem(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryReaction {
    StoryReaction(Box<crate::types::StoryReaction>),
    StoryReactionPublicForward(Box<crate::types::StoryReactionPublicForward>),
    StoryReactionPublicRepost(Box<crate::types::StoryReactionPublicRepost>),
}
impl crate::Serializable for StoryReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryReaction(v) => v.serialize(buf),
            Self::StoryReactionPublicForward(v) => v.serialize(buf),
            Self::StoryReactionPublicRepost(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryReaction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6090d6d5 => Ok(Self::StoryReaction(Box::new(<crate::types::StoryReaction>::deserialize(buf)?))),
            0xbbab2643 => Ok(Self::StoryReactionPublicForward(Box::new(<crate::types::StoryReactionPublicForward>::deserialize(buf)?))),
            0xcfcd0f13 => Ok(Self::StoryReactionPublicRepost(Box::new(<crate::types::StoryReactionPublicRepost>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StoryReaction> for StoryReaction {
    fn from(v: crate::types::StoryReaction) -> Self { Self::StoryReaction(Box::new(v)) }
}
impl From<crate::types::StoryReactionPublicForward> for StoryReaction {
    fn from(v: crate::types::StoryReactionPublicForward) -> Self { Self::StoryReactionPublicForward(Box::new(v)) }
}
impl From<crate::types::StoryReactionPublicRepost> for StoryReaction {
    fn from(v: crate::types::StoryReactionPublicRepost) -> Self { Self::StoryReactionPublicRepost(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryView {
    StoryView(Box<crate::types::StoryView>),
    StoryViewPublicForward(Box<crate::types::StoryViewPublicForward>),
    StoryViewPublicRepost(Box<crate::types::StoryViewPublicRepost>),
}
impl crate::Serializable for StoryView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryView(v) => v.serialize(buf),
            Self::StoryViewPublicForward(v) => v.serialize(buf),
            Self::StoryViewPublicRepost(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryView {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb0bdeac5 => Ok(Self::StoryView(Box::new(<crate::types::StoryView>::deserialize(buf)?))),
            0x9083670b => Ok(Self::StoryViewPublicForward(Box::new(<crate::types::StoryViewPublicForward>::deserialize(buf)?))),
            0xbd74cf49 => Ok(Self::StoryViewPublicRepost(Box::new(<crate::types::StoryViewPublicRepost>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StoryView> for StoryView {
    fn from(v: crate::types::StoryView) -> Self { Self::StoryView(Box::new(v)) }
}
impl From<crate::types::StoryViewPublicForward> for StoryView {
    fn from(v: crate::types::StoryViewPublicForward) -> Self { Self::StoryViewPublicForward(Box::new(v)) }
}
impl From<crate::types::StoryViewPublicRepost> for StoryView {
    fn from(v: crate::types::StoryViewPublicRepost) -> Self { Self::StoryViewPublicRepost(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryViews {
    StoryViews(Box<crate::types::StoryViews>),
}
impl crate::Serializable for StoryViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryViews(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryViews {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8d595cd6 => Ok(Self::StoryViews(Box::new(<crate::types::StoryViews>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::StoryViews> for StoryViews {
    fn from(v: crate::types::StoryViews) -> Self { Self::StoryViews(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SuggestedPost {
    SuggestedPost(Box<crate::types::SuggestedPost>),
}
impl crate::Serializable for SuggestedPost {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SuggestedPost(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SuggestedPost {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0e8e37e5 => Ok(Self::SuggestedPost(Box::new(<crate::types::SuggestedPost>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::SuggestedPost> for SuggestedPost {
    fn from(v: crate::types::SuggestedPost) -> Self { Self::SuggestedPost(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextWithEntities {
    TextWithEntities(Box<crate::types::TextWithEntities>),
}
impl crate::Serializable for TextWithEntities {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TextWithEntities(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TextWithEntities {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x751f3146 => Ok(Self::TextWithEntities(Box::new(<crate::types::TextWithEntities>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TextWithEntities> for TextWithEntities {
    fn from(v: crate::types::TextWithEntities) -> Self { Self::TextWithEntities(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Theme {
    Theme(Box<crate::types::Theme>),
}
impl crate::Serializable for Theme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Theme(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Theme {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa00e67d6 => Ok(Self::Theme(Box::new(<crate::types::Theme>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Theme> for Theme {
    fn from(v: crate::types::Theme) -> Self { Self::Theme(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ThemeSettings {
    ThemeSettings(Box<crate::types::ThemeSettings>),
}
impl crate::Serializable for ThemeSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ThemeSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ThemeSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfa58b6d4 => Ok(Self::ThemeSettings(Box::new(<crate::types::ThemeSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::ThemeSettings> for ThemeSettings {
    fn from(v: crate::types::ThemeSettings) -> Self { Self::ThemeSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Timezone {
    Timezone(Box<crate::types::Timezone>),
}
impl crate::Serializable for Timezone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Timezone(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Timezone {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xff9289f5 => Ok(Self::Timezone(Box::new(<crate::types::Timezone>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Timezone> for Timezone {
    fn from(v: crate::types::Timezone) -> Self { Self::Timezone(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TodoCompletion {
    TodoCompletion(Box<crate::types::TodoCompletion>),
}
impl crate::Serializable for TodoCompletion {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TodoCompletion(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TodoCompletion {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x221bb5e4 => Ok(Self::TodoCompletion(Box::new(<crate::types::TodoCompletion>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TodoCompletion> for TodoCompletion {
    fn from(v: crate::types::TodoCompletion) -> Self { Self::TodoCompletion(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TodoItem {
    TodoItem(Box<crate::types::TodoItem>),
}
impl crate::Serializable for TodoItem {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TodoItem(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TodoItem {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcba9a52f => Ok(Self::TodoItem(Box::new(<crate::types::TodoItem>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TodoItem> for TodoItem {
    fn from(v: crate::types::TodoItem) -> Self { Self::TodoItem(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TodoList {
    TodoList(Box<crate::types::TodoList>),
}
impl crate::Serializable for TodoList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TodoList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TodoList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x49b92a26 => Ok(Self::TodoList(Box::new(<crate::types::TodoList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TodoList> for TodoList {
    fn from(v: crate::types::TodoList) -> Self { Self::TodoList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TonConnectManifest {
    TonConnectManifest(Box<crate::types::TonConnectManifest>),
}
impl crate::Serializable for TonConnectManifest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonConnectManifest(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TonConnectManifest {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x12229264 => Ok(Self::TonConnectManifest(Box::new(<crate::types::TonConnectManifest>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TonConnectManifest> for TonConnectManifest {
    fn from(v: crate::types::TonConnectManifest) -> Self { Self::TonConnectManifest(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TonConnectNextEventId {
    TonConnectNextEventId(Box<crate::types::TonConnectNextEventId>),
}
impl crate::Serializable for TonConnectNextEventId {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonConnectNextEventId(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TonConnectNextEventId {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x582464e3 => Ok(Self::TonConnectNextEventId(Box::new(<crate::types::TonConnectNextEventId>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TonConnectNextEventId> for TonConnectNextEventId {
    fn from(v: crate::types::TonConnectNextEventId) -> Self { Self::TonConnectNextEventId(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TonConnectRequest {
    TonConnectRequest(Box<crate::types::TonConnectRequest>),
}
impl crate::Serializable for TonConnectRequest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonConnectRequest(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TonConnectRequest {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa15f8513 => Ok(Self::TonConnectRequest(Box::new(<crate::types::TonConnectRequest>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TonConnectRequest> for TonConnectRequest {
    fn from(v: crate::types::TonConnectRequest) -> Self { Self::TonConnectRequest(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TonConnectSession {
    TonConnectSession(Box<crate::types::TonConnectSession>),
}
impl crate::Serializable for TonConnectSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonConnectSession(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TonConnectSession {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x126556c6 => Ok(Self::TonConnectSession(Box::new(<crate::types::TonConnectSession>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TonConnectSession> for TonConnectSession {
    fn from(v: crate::types::TonConnectSession) -> Self { Self::TonConnectSession(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TopPeer {
    TopPeer(Box<crate::types::TopPeer>),
}
impl crate::Serializable for TopPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TopPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TopPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xedcdc05b => Ok(Self::TopPeer(Box::new(<crate::types::TopPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TopPeer> for TopPeer {
    fn from(v: crate::types::TopPeer) -> Self { Self::TopPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TopPeerCategory {
    TopPeerCategoryBotsPM,
    TopPeerCategoryBotsInline,
    TopPeerCategoryCorrespondents,
    TopPeerCategoryGroups,
    TopPeerCategoryChannels,
    TopPeerCategoryPhoneCalls,
    TopPeerCategoryForwardUsers,
    TopPeerCategoryForwardChats,
    TopPeerCategoryBotsApp,
    TopPeerCategoryBotsGuestChat,
}
impl crate::Serializable for TopPeerCategory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TopPeerCategoryBotsPM => 0xab661b5bu32.serialize(buf),
            Self::TopPeerCategoryBotsInline => 0x148677e2u32.serialize(buf),
            Self::TopPeerCategoryCorrespondents => 0x0637b7edu32.serialize(buf),
            Self::TopPeerCategoryGroups => 0xbd17a14au32.serialize(buf),
            Self::TopPeerCategoryChannels => 0x161d9628u32.serialize(buf),
            Self::TopPeerCategoryPhoneCalls => 0x1e76a78cu32.serialize(buf),
            Self::TopPeerCategoryForwardUsers => 0xa8406ca9u32.serialize(buf),
            Self::TopPeerCategoryForwardChats => 0xfbeec0f0u32.serialize(buf),
            Self::TopPeerCategoryBotsApp => 0xfd9e7becu32.serialize(buf),
            Self::TopPeerCategoryBotsGuestChat => 0x6c24f3ddu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for TopPeerCategory {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xab661b5b => Ok(Self::TopPeerCategoryBotsPM),
            0x148677e2 => Ok(Self::TopPeerCategoryBotsInline),
            0x0637b7ed => Ok(Self::TopPeerCategoryCorrespondents),
            0xbd17a14a => Ok(Self::TopPeerCategoryGroups),
            0x161d9628 => Ok(Self::TopPeerCategoryChannels),
            0x1e76a78c => Ok(Self::TopPeerCategoryPhoneCalls),
            0xa8406ca9 => Ok(Self::TopPeerCategoryForwardUsers),
            0xfbeec0f0 => Ok(Self::TopPeerCategoryForwardChats),
            0xfd9e7bec => Ok(Self::TopPeerCategoryBotsApp),
            0x6c24f3dd => Ok(Self::TopPeerCategoryBotsGuestChat),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TopPeerCategoryBotsPM> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryBotsPM) -> Self { Self::TopPeerCategoryBotsPM }
}
impl From<crate::types::TopPeerCategoryBotsInline> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryBotsInline) -> Self { Self::TopPeerCategoryBotsInline }
}
impl From<crate::types::TopPeerCategoryCorrespondents> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryCorrespondents) -> Self { Self::TopPeerCategoryCorrespondents }
}
impl From<crate::types::TopPeerCategoryGroups> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryGroups) -> Self { Self::TopPeerCategoryGroups }
}
impl From<crate::types::TopPeerCategoryChannels> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryChannels) -> Self { Self::TopPeerCategoryChannels }
}
impl From<crate::types::TopPeerCategoryPhoneCalls> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryPhoneCalls) -> Self { Self::TopPeerCategoryPhoneCalls }
}
impl From<crate::types::TopPeerCategoryForwardUsers> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryForwardUsers) -> Self { Self::TopPeerCategoryForwardUsers }
}
impl From<crate::types::TopPeerCategoryForwardChats> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryForwardChats) -> Self { Self::TopPeerCategoryForwardChats }
}
impl From<crate::types::TopPeerCategoryBotsApp> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryBotsApp) -> Self { Self::TopPeerCategoryBotsApp }
}
impl From<crate::types::TopPeerCategoryBotsGuestChat> for TopPeerCategory {
    fn from(_: crate::types::TopPeerCategoryBotsGuestChat) -> Self { Self::TopPeerCategoryBotsGuestChat }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TopPeerCategoryPeers {
    TopPeerCategoryPeers(Box<crate::types::TopPeerCategoryPeers>),
}
impl crate::Serializable for TopPeerCategoryPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TopPeerCategoryPeers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TopPeerCategoryPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfb834291 => Ok(Self::TopPeerCategoryPeers(Box::new(<crate::types::TopPeerCategoryPeers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TopPeerCategoryPeers> for TopPeerCategoryPeers {
    fn from(v: crate::types::TopPeerCategoryPeers) -> Self { Self::TopPeerCategoryPeers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TranscriptionModel {
    TranscriptionModel(Box<crate::types::TranscriptionModel>),
}
impl crate::Serializable for TranscriptionModel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TranscriptionModel(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TranscriptionModel {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x00c16f15 => Ok(Self::TranscriptionModel(Box::new(<crate::types::TranscriptionModel>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::TranscriptionModel> for TranscriptionModel {
    fn from(v: crate::types::TranscriptionModel) -> Self { Self::TranscriptionModel(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    UpdateNewMessage(Box<crate::types::UpdateNewMessage>),
    UpdateMessageID(Box<crate::types::UpdateMessageID>),
    UpdateDeleteMessages(Box<crate::types::UpdateDeleteMessages>),
    UpdateUserTyping(Box<crate::types::UpdateUserTyping>),
    UpdateChatUserTyping(Box<crate::types::UpdateChatUserTyping>),
    UpdateChatParticipants(Box<crate::types::UpdateChatParticipants>),
    UpdateUserStatus(Box<crate::types::UpdateUserStatus>),
    UpdateUserName(Box<crate::types::UpdateUserName>),
    UpdateNewAuthorization(Box<crate::types::UpdateNewAuthorization>),
    UpdateNewEncryptedMessage(Box<crate::types::UpdateNewEncryptedMessage>),
    UpdateEncryptedChatTyping(Box<crate::types::UpdateEncryptedChatTyping>),
    UpdateEncryption(Box<crate::types::UpdateEncryption>),
    UpdateEncryptedMessagesRead(Box<crate::types::UpdateEncryptedMessagesRead>),
    UpdateChatParticipantAdd(Box<crate::types::UpdateChatParticipantAdd>),
    UpdateChatParticipantDelete(Box<crate::types::UpdateChatParticipantDelete>),
    UpdateDcOptions(Box<crate::types::UpdateDcOptions>),
    UpdateNotifySettings(Box<crate::types::UpdateNotifySettings>),
    UpdateServiceNotification(Box<crate::types::UpdateServiceNotification>),
    UpdatePrivacy(Box<crate::types::UpdatePrivacy>),
    UpdateUserPhone(Box<crate::types::UpdateUserPhone>),
    UpdateReadHistoryInbox(Box<crate::types::UpdateReadHistoryInbox>),
    UpdateReadHistoryOutbox(Box<crate::types::UpdateReadHistoryOutbox>),
    UpdateWebPage(Box<crate::types::UpdateWebPage>),
    UpdateReadMessagesContents(Box<crate::types::UpdateReadMessagesContents>),
    UpdateChannelTooLong(Box<crate::types::UpdateChannelTooLong>),
    UpdateChannel(Box<crate::types::UpdateChannel>),
    UpdateNewChannelMessage(Box<crate::types::UpdateNewChannelMessage>),
    UpdateReadChannelInbox(Box<crate::types::UpdateReadChannelInbox>),
    UpdateDeleteChannelMessages(Box<crate::types::UpdateDeleteChannelMessages>),
    UpdateChannelMessageViews(Box<crate::types::UpdateChannelMessageViews>),
    UpdateChatParticipantAdmin(Box<crate::types::UpdateChatParticipantAdmin>),
    UpdateNewStickerSet(Box<crate::types::UpdateNewStickerSet>),
    UpdateStickerSetsOrder(Box<crate::types::UpdateStickerSetsOrder>),
    UpdateStickerSets(Box<crate::types::UpdateStickerSets>),
    UpdateSavedGifs,
    UpdateBotInlineQuery(Box<crate::types::UpdateBotInlineQuery>),
    UpdateBotInlineSend(Box<crate::types::UpdateBotInlineSend>),
    UpdateEditChannelMessage(Box<crate::types::UpdateEditChannelMessage>),
    UpdateBotCallbackQuery(Box<crate::types::UpdateBotCallbackQuery>),
    UpdateEditMessage(Box<crate::types::UpdateEditMessage>),
    UpdateInlineBotCallbackQuery(Box<crate::types::UpdateInlineBotCallbackQuery>),
    UpdateReadChannelOutbox(Box<crate::types::UpdateReadChannelOutbox>),
    UpdateDraftMessage(Box<crate::types::UpdateDraftMessage>),
    UpdateReadFeaturedStickers,
    UpdateRecentStickers,
    UpdateConfig,
    UpdatePtsChanged,
    UpdateChannelWebPage(Box<crate::types::UpdateChannelWebPage>),
    UpdateDialogPinned(Box<crate::types::UpdateDialogPinned>),
    UpdatePinnedDialogs(Box<crate::types::UpdatePinnedDialogs>),
    UpdateBotWebhookJSON(Box<crate::types::UpdateBotWebhookJSON>),
    UpdateBotWebhookJSONQuery(Box<crate::types::UpdateBotWebhookJSONQuery>),
    UpdateBotShippingQuery(Box<crate::types::UpdateBotShippingQuery>),
    UpdateBotPrecheckoutQuery(Box<crate::types::UpdateBotPrecheckoutQuery>),
    UpdatePhoneCall(Box<crate::types::UpdatePhoneCall>),
    UpdateLangPackTooLong(Box<crate::types::UpdateLangPackTooLong>),
    UpdateLangPack(Box<crate::types::UpdateLangPack>),
    UpdateFavedStickers,
    UpdateChannelReadMessagesContents(Box<crate::types::UpdateChannelReadMessagesContents>),
    UpdateContactsReset,
    UpdateChannelAvailableMessages(Box<crate::types::UpdateChannelAvailableMessages>),
    UpdateDialogUnreadMark(Box<crate::types::UpdateDialogUnreadMark>),
    UpdateMessagePoll(Box<crate::types::UpdateMessagePoll>),
    UpdateChatDefaultBannedRights(Box<crate::types::UpdateChatDefaultBannedRights>),
    UpdateFolderPeers(Box<crate::types::UpdateFolderPeers>),
    UpdatePeerSettings(Box<crate::types::UpdatePeerSettings>),
    UpdatePeerLocated(Box<crate::types::UpdatePeerLocated>),
    UpdateNewScheduledMessage(Box<crate::types::UpdateNewScheduledMessage>),
    UpdateDeleteScheduledMessages(Box<crate::types::UpdateDeleteScheduledMessages>),
    UpdateTheme(Box<crate::types::UpdateTheme>),
    UpdateGeoLiveViewed(Box<crate::types::UpdateGeoLiveViewed>),
    UpdateLoginToken,
    UpdateMessagePollVote(Box<crate::types::UpdateMessagePollVote>),
    UpdateDialogFilter(Box<crate::types::UpdateDialogFilter>),
    UpdateDialogFilterOrder(Box<crate::types::UpdateDialogFilterOrder>),
    UpdateDialogFilters,
    UpdatePhoneCallSignalingData(Box<crate::types::UpdatePhoneCallSignalingData>),
    UpdateChannelMessageForwards(Box<crate::types::UpdateChannelMessageForwards>),
    UpdateReadChannelDiscussionInbox(Box<crate::types::UpdateReadChannelDiscussionInbox>),
    UpdateReadChannelDiscussionOutbox(Box<crate::types::UpdateReadChannelDiscussionOutbox>),
    UpdatePeerBlocked(Box<crate::types::UpdatePeerBlocked>),
    UpdateChannelUserTyping(Box<crate::types::UpdateChannelUserTyping>),
    UpdatePinnedMessages(Box<crate::types::UpdatePinnedMessages>),
    UpdatePinnedChannelMessages(Box<crate::types::UpdatePinnedChannelMessages>),
    UpdateChat(Box<crate::types::UpdateChat>),
    UpdateGroupCallParticipants(Box<crate::types::UpdateGroupCallParticipants>),
    UpdateGroupCall(Box<crate::types::UpdateGroupCall>),
    UpdatePeerHistoryTTL(Box<crate::types::UpdatePeerHistoryTTL>),
    UpdateChatParticipant(Box<crate::types::UpdateChatParticipant>),
    UpdateChannelParticipant(Box<crate::types::UpdateChannelParticipant>),
    UpdateBotStopped(Box<crate::types::UpdateBotStopped>),
    UpdateGroupCallConnection(Box<crate::types::UpdateGroupCallConnection>),
    UpdateBotCommands(Box<crate::types::UpdateBotCommands>),
    UpdatePendingJoinRequests(Box<crate::types::UpdatePendingJoinRequests>),
    UpdateBotChatInviteRequester(Box<crate::types::UpdateBotChatInviteRequester>),
    UpdateMessageReactions(Box<crate::types::UpdateMessageReactions>),
    UpdateAttachMenuBots,
    UpdateWebViewResultSent(Box<crate::types::UpdateWebViewResultSent>),
    UpdateBotMenuButton(Box<crate::types::UpdateBotMenuButton>),
    UpdateSavedRingtones,
    UpdateTranscribedAudio(Box<crate::types::UpdateTranscribedAudio>),
    UpdateReadFeaturedEmojiStickers,
    UpdateUserEmojiStatus(Box<crate::types::UpdateUserEmojiStatus>),
    UpdateRecentEmojiStatuses,
    UpdateRecentReactions,
    UpdateMoveStickerSetToTop(Box<crate::types::UpdateMoveStickerSetToTop>),
    UpdateMessageExtendedMedia(Box<crate::types::UpdateMessageExtendedMedia>),
    UpdateUser(Box<crate::types::UpdateUser>),
    UpdateAutoSaveSettings,
    UpdateStory(Box<crate::types::UpdateStory>),
    UpdateReadStories(Box<crate::types::UpdateReadStories>),
    UpdateStoryID(Box<crate::types::UpdateStoryID>),
    UpdateStoriesStealthMode(Box<crate::types::UpdateStoriesStealthMode>),
    UpdateSentStoryReaction(Box<crate::types::UpdateSentStoryReaction>),
    UpdateBotChatBoost(Box<crate::types::UpdateBotChatBoost>),
    UpdateChannelViewForumAsMessages(Box<crate::types::UpdateChannelViewForumAsMessages>),
    UpdatePeerWallpaper(Box<crate::types::UpdatePeerWallpaper>),
    UpdateBotMessageReaction(Box<crate::types::UpdateBotMessageReaction>),
    UpdateBotMessageReactions(Box<crate::types::UpdateBotMessageReactions>),
    UpdateSavedDialogPinned(Box<crate::types::UpdateSavedDialogPinned>),
    UpdatePinnedSavedDialogs(Box<crate::types::UpdatePinnedSavedDialogs>),
    UpdateSavedReactionTags,
    UpdateSmsJob(Box<crate::types::UpdateSmsJob>),
    UpdateQuickReplies(Box<crate::types::UpdateQuickReplies>),
    UpdateNewQuickReply(Box<crate::types::UpdateNewQuickReply>),
    UpdateDeleteQuickReply(Box<crate::types::UpdateDeleteQuickReply>),
    UpdateQuickReplyMessage(Box<crate::types::UpdateQuickReplyMessage>),
    UpdateDeleteQuickReplyMessages(Box<crate::types::UpdateDeleteQuickReplyMessages>),
    UpdateBotBusinessConnect(Box<crate::types::UpdateBotBusinessConnect>),
    UpdateBotNewBusinessMessage(Box<crate::types::UpdateBotNewBusinessMessage>),
    UpdateBotEditBusinessMessage(Box<crate::types::UpdateBotEditBusinessMessage>),
    UpdateBotDeleteBusinessMessage(Box<crate::types::UpdateBotDeleteBusinessMessage>),
    UpdateNewStoryReaction(Box<crate::types::UpdateNewStoryReaction>),
    UpdateStarsBalance(Box<crate::types::UpdateStarsBalance>),
    UpdateBusinessBotCallbackQuery(Box<crate::types::UpdateBusinessBotCallbackQuery>),
    UpdateStarsRevenueStatus(Box<crate::types::UpdateStarsRevenueStatus>),
    UpdateBotPurchasedPaidMedia(Box<crate::types::UpdateBotPurchasedPaidMedia>),
    UpdatePaidReactionPrivacy(Box<crate::types::UpdatePaidReactionPrivacy>),
    UpdateSentPhoneCode(Box<crate::types::UpdateSentPhoneCode>),
    UpdateGroupCallChainBlocks(Box<crate::types::UpdateGroupCallChainBlocks>),
    UpdateReadMonoForumInbox(Box<crate::types::UpdateReadMonoForumInbox>),
    UpdateReadMonoForumOutbox(Box<crate::types::UpdateReadMonoForumOutbox>),
    UpdateMonoForumNoPaidException(Box<crate::types::UpdateMonoForumNoPaidException>),
    UpdateGroupCallMessage(Box<crate::types::UpdateGroupCallMessage>),
    UpdateGroupCallEncryptedMessage(Box<crate::types::UpdateGroupCallEncryptedMessage>),
    UpdatePinnedForumTopic(Box<crate::types::UpdatePinnedForumTopic>),
    UpdatePinnedForumTopics(Box<crate::types::UpdatePinnedForumTopics>),
    UpdateDeleteGroupCallMessages(Box<crate::types::UpdateDeleteGroupCallMessages>),
    UpdateStarGiftAuctionState(Box<crate::types::UpdateStarGiftAuctionState>),
    UpdateStarGiftAuctionUserState(Box<crate::types::UpdateStarGiftAuctionUserState>),
    UpdateEmojiGameInfo(Box<crate::types::UpdateEmojiGameInfo>),
    UpdateStarGiftCraftFail,
    UpdateChatParticipantRank(Box<crate::types::UpdateChatParticipantRank>),
    UpdateManagedBot(Box<crate::types::UpdateManagedBot>),
    UpdateBotGuestChatQuery(Box<crate::types::UpdateBotGuestChatQuery>),
    UpdateAiComposeTones,
    UpdateJoinChatWebViewDecision(Box<crate::types::UpdateJoinChatWebViewDecision>),
    UpdateNewBotConnection(Box<crate::types::UpdateNewBotConnection>),
    UpdateWebBrowserSettings(Box<crate::types::UpdateWebBrowserSettings>),
    UpdateWebBrowserException(Box<crate::types::UpdateWebBrowserException>),
    UpdateNewEphemeralMessage(Box<crate::types::UpdateNewEphemeralMessage>),
    UpdateDeleteEphemeralMessages(Box<crate::types::UpdateDeleteEphemeralMessages>),
    UpdateEditEphemeralMessage(Box<crate::types::UpdateEditEphemeralMessage>),
    UpdateEphemeralBotCallbackQuery(Box<crate::types::UpdateEphemeralBotCallbackQuery>),
    UpdateBotStarsSubscription(Box<crate::types::UpdateBotStarsSubscription>),
    UpdateWalletState(Box<crate::types::UpdateWalletState>),
    UpdateSentWalletTransaction(Box<crate::types::UpdateSentWalletTransaction>),
    UpdateWalletGaslessInfo(Box<crate::types::UpdateWalletGaslessInfo>),
    UpdateWalletTonConnectSession(Box<crate::types::UpdateWalletTonConnectSession>),
    UpdateWalletTonConnectPendingDisconnect(Box<crate::types::UpdateWalletTonConnectPendingDisconnect>),
    UpdateEditForumTopic(Box<crate::types::UpdateEditForumTopic>),
    UpdateBotWidgetQuery(Box<crate::types::UpdateBotWidgetQuery>),
    UpdateInlineBotWidgetQuery(Box<crate::types::UpdateInlineBotWidgetQuery>),
    UpdateBotWidgetCopyQuery(Box<crate::types::UpdateBotWidgetCopyQuery>),
    UpdateMessageWidgetData(Box<crate::types::UpdateMessageWidgetData>),
    UpdateTranscribedAudioFile(Box<crate::types::UpdateTranscribedAudioFile>),
    UpdateBotProfileWidgetQuery(Box<crate::types::UpdateBotProfileWidgetQuery>),
    UpdateBotProfileWidgetData(Box<crate::types::UpdateBotProfileWidgetData>),
    UpdateBotProfileWidget(Box<crate::types::UpdateBotProfileWidget>),
    UpdateReadFeed(Box<crate::types::UpdateReadFeed>),
    UpdateSimBindState(Box<crate::types::UpdateSimBindState>),
    UpdateForYouSettings(Box<crate::types::UpdateForYouSettings>),
}
impl crate::Serializable for Update {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UpdateNewMessage(v) => v.serialize(buf),
            Self::UpdateMessageID(v) => v.serialize(buf),
            Self::UpdateDeleteMessages(v) => v.serialize(buf),
            Self::UpdateUserTyping(v) => v.serialize(buf),
            Self::UpdateChatUserTyping(v) => v.serialize(buf),
            Self::UpdateChatParticipants(v) => v.serialize(buf),
            Self::UpdateUserStatus(v) => v.serialize(buf),
            Self::UpdateUserName(v) => v.serialize(buf),
            Self::UpdateNewAuthorization(v) => v.serialize(buf),
            Self::UpdateNewEncryptedMessage(v) => v.serialize(buf),
            Self::UpdateEncryptedChatTyping(v) => v.serialize(buf),
            Self::UpdateEncryption(v) => v.serialize(buf),
            Self::UpdateEncryptedMessagesRead(v) => v.serialize(buf),
            Self::UpdateChatParticipantAdd(v) => v.serialize(buf),
            Self::UpdateChatParticipantDelete(v) => v.serialize(buf),
            Self::UpdateDcOptions(v) => v.serialize(buf),
            Self::UpdateNotifySettings(v) => v.serialize(buf),
            Self::UpdateServiceNotification(v) => v.serialize(buf),
            Self::UpdatePrivacy(v) => v.serialize(buf),
            Self::UpdateUserPhone(v) => v.serialize(buf),
            Self::UpdateReadHistoryInbox(v) => v.serialize(buf),
            Self::UpdateReadHistoryOutbox(v) => v.serialize(buf),
            Self::UpdateWebPage(v) => v.serialize(buf),
            Self::UpdateReadMessagesContents(v) => v.serialize(buf),
            Self::UpdateChannelTooLong(v) => v.serialize(buf),
            Self::UpdateChannel(v) => v.serialize(buf),
            Self::UpdateNewChannelMessage(v) => v.serialize(buf),
            Self::UpdateReadChannelInbox(v) => v.serialize(buf),
            Self::UpdateDeleteChannelMessages(v) => v.serialize(buf),
            Self::UpdateChannelMessageViews(v) => v.serialize(buf),
            Self::UpdateChatParticipantAdmin(v) => v.serialize(buf),
            Self::UpdateNewStickerSet(v) => v.serialize(buf),
            Self::UpdateStickerSetsOrder(v) => v.serialize(buf),
            Self::UpdateStickerSets(v) => v.serialize(buf),
            Self::UpdateSavedGifs => 0x9375341eu32.serialize(buf),
            Self::UpdateBotInlineQuery(v) => v.serialize(buf),
            Self::UpdateBotInlineSend(v) => v.serialize(buf),
            Self::UpdateEditChannelMessage(v) => v.serialize(buf),
            Self::UpdateBotCallbackQuery(v) => v.serialize(buf),
            Self::UpdateEditMessage(v) => v.serialize(buf),
            Self::UpdateInlineBotCallbackQuery(v) => v.serialize(buf),
            Self::UpdateReadChannelOutbox(v) => v.serialize(buf),
            Self::UpdateDraftMessage(v) => v.serialize(buf),
            Self::UpdateReadFeaturedStickers => 0x571d2742u32.serialize(buf),
            Self::UpdateRecentStickers => 0x9a422c20u32.serialize(buf),
            Self::UpdateConfig => 0xa229dd06u32.serialize(buf),
            Self::UpdatePtsChanged => 0x3354678fu32.serialize(buf),
            Self::UpdateChannelWebPage(v) => v.serialize(buf),
            Self::UpdateDialogPinned(v) => v.serialize(buf),
            Self::UpdatePinnedDialogs(v) => v.serialize(buf),
            Self::UpdateBotWebhookJSON(v) => v.serialize(buf),
            Self::UpdateBotWebhookJSONQuery(v) => v.serialize(buf),
            Self::UpdateBotShippingQuery(v) => v.serialize(buf),
            Self::UpdateBotPrecheckoutQuery(v) => v.serialize(buf),
            Self::UpdatePhoneCall(v) => v.serialize(buf),
            Self::UpdateLangPackTooLong(v) => v.serialize(buf),
            Self::UpdateLangPack(v) => v.serialize(buf),
            Self::UpdateFavedStickers => 0xe511996du32.serialize(buf),
            Self::UpdateChannelReadMessagesContents(v) => v.serialize(buf),
            Self::UpdateContactsReset => 0x7084a7beu32.serialize(buf),
            Self::UpdateChannelAvailableMessages(v) => v.serialize(buf),
            Self::UpdateDialogUnreadMark(v) => v.serialize(buf),
            Self::UpdateMessagePoll(v) => v.serialize(buf),
            Self::UpdateChatDefaultBannedRights(v) => v.serialize(buf),
            Self::UpdateFolderPeers(v) => v.serialize(buf),
            Self::UpdatePeerSettings(v) => v.serialize(buf),
            Self::UpdatePeerLocated(v) => v.serialize(buf),
            Self::UpdateNewScheduledMessage(v) => v.serialize(buf),
            Self::UpdateDeleteScheduledMessages(v) => v.serialize(buf),
            Self::UpdateTheme(v) => v.serialize(buf),
            Self::UpdateGeoLiveViewed(v) => v.serialize(buf),
            Self::UpdateLoginToken => 0x564fe691u32.serialize(buf),
            Self::UpdateMessagePollVote(v) => v.serialize(buf),
            Self::UpdateDialogFilter(v) => v.serialize(buf),
            Self::UpdateDialogFilterOrder(v) => v.serialize(buf),
            Self::UpdateDialogFilters => 0x3504914fu32.serialize(buf),
            Self::UpdatePhoneCallSignalingData(v) => v.serialize(buf),
            Self::UpdateChannelMessageForwards(v) => v.serialize(buf),
            Self::UpdateReadChannelDiscussionInbox(v) => v.serialize(buf),
            Self::UpdateReadChannelDiscussionOutbox(v) => v.serialize(buf),
            Self::UpdatePeerBlocked(v) => v.serialize(buf),
            Self::UpdateChannelUserTyping(v) => v.serialize(buf),
            Self::UpdatePinnedMessages(v) => v.serialize(buf),
            Self::UpdatePinnedChannelMessages(v) => v.serialize(buf),
            Self::UpdateChat(v) => v.serialize(buf),
            Self::UpdateGroupCallParticipants(v) => v.serialize(buf),
            Self::UpdateGroupCall(v) => v.serialize(buf),
            Self::UpdatePeerHistoryTTL(v) => v.serialize(buf),
            Self::UpdateChatParticipant(v) => v.serialize(buf),
            Self::UpdateChannelParticipant(v) => v.serialize(buf),
            Self::UpdateBotStopped(v) => v.serialize(buf),
            Self::UpdateGroupCallConnection(v) => v.serialize(buf),
            Self::UpdateBotCommands(v) => v.serialize(buf),
            Self::UpdatePendingJoinRequests(v) => v.serialize(buf),
            Self::UpdateBotChatInviteRequester(v) => v.serialize(buf),
            Self::UpdateMessageReactions(v) => v.serialize(buf),
            Self::UpdateAttachMenuBots => 0x17b7a20bu32.serialize(buf),
            Self::UpdateWebViewResultSent(v) => v.serialize(buf),
            Self::UpdateBotMenuButton(v) => v.serialize(buf),
            Self::UpdateSavedRingtones => 0x74d8be99u32.serialize(buf),
            Self::UpdateTranscribedAudio(v) => v.serialize(buf),
            Self::UpdateReadFeaturedEmojiStickers => 0xfb4c496cu32.serialize(buf),
            Self::UpdateUserEmojiStatus(v) => v.serialize(buf),
            Self::UpdateRecentEmojiStatuses => 0x30f443dbu32.serialize(buf),
            Self::UpdateRecentReactions => 0x6f7863f4u32.serialize(buf),
            Self::UpdateMoveStickerSetToTop(v) => v.serialize(buf),
            Self::UpdateMessageExtendedMedia(v) => v.serialize(buf),
            Self::UpdateUser(v) => v.serialize(buf),
            Self::UpdateAutoSaveSettings => 0xec05b097u32.serialize(buf),
            Self::UpdateStory(v) => v.serialize(buf),
            Self::UpdateReadStories(v) => v.serialize(buf),
            Self::UpdateStoryID(v) => v.serialize(buf),
            Self::UpdateStoriesStealthMode(v) => v.serialize(buf),
            Self::UpdateSentStoryReaction(v) => v.serialize(buf),
            Self::UpdateBotChatBoost(v) => v.serialize(buf),
            Self::UpdateChannelViewForumAsMessages(v) => v.serialize(buf),
            Self::UpdatePeerWallpaper(v) => v.serialize(buf),
            Self::UpdateBotMessageReaction(v) => v.serialize(buf),
            Self::UpdateBotMessageReactions(v) => v.serialize(buf),
            Self::UpdateSavedDialogPinned(v) => v.serialize(buf),
            Self::UpdatePinnedSavedDialogs(v) => v.serialize(buf),
            Self::UpdateSavedReactionTags => 0x39c67432u32.serialize(buf),
            Self::UpdateSmsJob(v) => v.serialize(buf),
            Self::UpdateQuickReplies(v) => v.serialize(buf),
            Self::UpdateNewQuickReply(v) => v.serialize(buf),
            Self::UpdateDeleteQuickReply(v) => v.serialize(buf),
            Self::UpdateQuickReplyMessage(v) => v.serialize(buf),
            Self::UpdateDeleteQuickReplyMessages(v) => v.serialize(buf),
            Self::UpdateBotBusinessConnect(v) => v.serialize(buf),
            Self::UpdateBotNewBusinessMessage(v) => v.serialize(buf),
            Self::UpdateBotEditBusinessMessage(v) => v.serialize(buf),
            Self::UpdateBotDeleteBusinessMessage(v) => v.serialize(buf),
            Self::UpdateNewStoryReaction(v) => v.serialize(buf),
            Self::UpdateStarsBalance(v) => v.serialize(buf),
            Self::UpdateBusinessBotCallbackQuery(v) => v.serialize(buf),
            Self::UpdateStarsRevenueStatus(v) => v.serialize(buf),
            Self::UpdateBotPurchasedPaidMedia(v) => v.serialize(buf),
            Self::UpdatePaidReactionPrivacy(v) => v.serialize(buf),
            Self::UpdateSentPhoneCode(v) => v.serialize(buf),
            Self::UpdateGroupCallChainBlocks(v) => v.serialize(buf),
            Self::UpdateReadMonoForumInbox(v) => v.serialize(buf),
            Self::UpdateReadMonoForumOutbox(v) => v.serialize(buf),
            Self::UpdateMonoForumNoPaidException(v) => v.serialize(buf),
            Self::UpdateGroupCallMessage(v) => v.serialize(buf),
            Self::UpdateGroupCallEncryptedMessage(v) => v.serialize(buf),
            Self::UpdatePinnedForumTopic(v) => v.serialize(buf),
            Self::UpdatePinnedForumTopics(v) => v.serialize(buf),
            Self::UpdateDeleteGroupCallMessages(v) => v.serialize(buf),
            Self::UpdateStarGiftAuctionState(v) => v.serialize(buf),
            Self::UpdateStarGiftAuctionUserState(v) => v.serialize(buf),
            Self::UpdateEmojiGameInfo(v) => v.serialize(buf),
            Self::UpdateStarGiftCraftFail => 0xac072444u32.serialize(buf),
            Self::UpdateChatParticipantRank(v) => v.serialize(buf),
            Self::UpdateManagedBot(v) => v.serialize(buf),
            Self::UpdateBotGuestChatQuery(v) => v.serialize(buf),
            Self::UpdateAiComposeTones => 0x8c0f91fbu32.serialize(buf),
            Self::UpdateJoinChatWebViewDecision(v) => v.serialize(buf),
            Self::UpdateNewBotConnection(v) => v.serialize(buf),
            Self::UpdateWebBrowserSettings(v) => v.serialize(buf),
            Self::UpdateWebBrowserException(v) => v.serialize(buf),
            Self::UpdateNewEphemeralMessage(v) => v.serialize(buf),
            Self::UpdateDeleteEphemeralMessages(v) => v.serialize(buf),
            Self::UpdateEditEphemeralMessage(v) => v.serialize(buf),
            Self::UpdateEphemeralBotCallbackQuery(v) => v.serialize(buf),
            Self::UpdateBotStarsSubscription(v) => v.serialize(buf),
            Self::UpdateWalletState(v) => v.serialize(buf),
            Self::UpdateSentWalletTransaction(v) => v.serialize(buf),
            Self::UpdateWalletGaslessInfo(v) => v.serialize(buf),
            Self::UpdateWalletTonConnectSession(v) => v.serialize(buf),
            Self::UpdateWalletTonConnectPendingDisconnect(v) => v.serialize(buf),
            Self::UpdateEditForumTopic(v) => v.serialize(buf),
            Self::UpdateBotWidgetQuery(v) => v.serialize(buf),
            Self::UpdateInlineBotWidgetQuery(v) => v.serialize(buf),
            Self::UpdateBotWidgetCopyQuery(v) => v.serialize(buf),
            Self::UpdateMessageWidgetData(v) => v.serialize(buf),
            Self::UpdateTranscribedAudioFile(v) => v.serialize(buf),
            Self::UpdateBotProfileWidgetQuery(v) => v.serialize(buf),
            Self::UpdateBotProfileWidgetData(v) => v.serialize(buf),
            Self::UpdateBotProfileWidget(v) => v.serialize(buf),
            Self::UpdateReadFeed(v) => v.serialize(buf),
            Self::UpdateSimBindState(v) => v.serialize(buf),
            Self::UpdateForYouSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Update {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1f2b0afd => Ok(Self::UpdateNewMessage(Box::new(<crate::types::UpdateNewMessage>::deserialize(buf)?))),
            0x4e90bfd6 => Ok(Self::UpdateMessageID(Box::new(<crate::types::UpdateMessageID>::deserialize(buf)?))),
            0xa20db0e5 => Ok(Self::UpdateDeleteMessages(Box::new(<crate::types::UpdateDeleteMessages>::deserialize(buf)?))),
            0x2a17bf5c => Ok(Self::UpdateUserTyping(Box::new(<crate::types::UpdateUserTyping>::deserialize(buf)?))),
            0x83487af0 => Ok(Self::UpdateChatUserTyping(Box::new(<crate::types::UpdateChatUserTyping>::deserialize(buf)?))),
            0x07761198 => Ok(Self::UpdateChatParticipants(Box::new(<crate::types::UpdateChatParticipants>::deserialize(buf)?))),
            0xe5bdf8de => Ok(Self::UpdateUserStatus(Box::new(<crate::types::UpdateUserStatus>::deserialize(buf)?))),
            0xa7848924 => Ok(Self::UpdateUserName(Box::new(<crate::types::UpdateUserName>::deserialize(buf)?))),
            0x8951abef => Ok(Self::UpdateNewAuthorization(Box::new(<crate::types::UpdateNewAuthorization>::deserialize(buf)?))),
            0x12bcbd9a => Ok(Self::UpdateNewEncryptedMessage(Box::new(<crate::types::UpdateNewEncryptedMessage>::deserialize(buf)?))),
            0x1710f156 => Ok(Self::UpdateEncryptedChatTyping(Box::new(<crate::types::UpdateEncryptedChatTyping>::deserialize(buf)?))),
            0xb4a2e88d => Ok(Self::UpdateEncryption(Box::new(<crate::types::UpdateEncryption>::deserialize(buf)?))),
            0x38fe25b7 => Ok(Self::UpdateEncryptedMessagesRead(Box::new(<crate::types::UpdateEncryptedMessagesRead>::deserialize(buf)?))),
            0x3dda5451 => Ok(Self::UpdateChatParticipantAdd(Box::new(<crate::types::UpdateChatParticipantAdd>::deserialize(buf)?))),
            0xe32f3d77 => Ok(Self::UpdateChatParticipantDelete(Box::new(<crate::types::UpdateChatParticipantDelete>::deserialize(buf)?))),
            0x8e5e9873 => Ok(Self::UpdateDcOptions(Box::new(<crate::types::UpdateDcOptions>::deserialize(buf)?))),
            0xbec268ef => Ok(Self::UpdateNotifySettings(Box::new(<crate::types::UpdateNotifySettings>::deserialize(buf)?))),
            0xebe46819 => Ok(Self::UpdateServiceNotification(Box::new(<crate::types::UpdateServiceNotification>::deserialize(buf)?))),
            0xee3b272a => Ok(Self::UpdatePrivacy(Box::new(<crate::types::UpdatePrivacy>::deserialize(buf)?))),
            0x05492a13 => Ok(Self::UpdateUserPhone(Box::new(<crate::types::UpdateUserPhone>::deserialize(buf)?))),
            0x9e84bc99 => Ok(Self::UpdateReadHistoryInbox(Box::new(<crate::types::UpdateReadHistoryInbox>::deserialize(buf)?))),
            0x2f2f21bf => Ok(Self::UpdateReadHistoryOutbox(Box::new(<crate::types::UpdateReadHistoryOutbox>::deserialize(buf)?))),
            0x7f891213 => Ok(Self::UpdateWebPage(Box::new(<crate::types::UpdateWebPage>::deserialize(buf)?))),
            0xf8227181 => Ok(Self::UpdateReadMessagesContents(Box::new(<crate::types::UpdateReadMessagesContents>::deserialize(buf)?))),
            0x0f4e4e5a => Ok(Self::UpdateChannelTooLong(Box::new(<crate::types::UpdateChannelTooLong>::deserialize(buf)?))),
            0x635b4c09 => Ok(Self::UpdateChannel(Box::new(<crate::types::UpdateChannel>::deserialize(buf)?))),
            0x62ba04d9 => Ok(Self::UpdateNewChannelMessage(Box::new(<crate::types::UpdateNewChannelMessage>::deserialize(buf)?))),
            0x922e6e10 => Ok(Self::UpdateReadChannelInbox(Box::new(<crate::types::UpdateReadChannelInbox>::deserialize(buf)?))),
            0xc32d5b12 => Ok(Self::UpdateDeleteChannelMessages(Box::new(<crate::types::UpdateDeleteChannelMessages>::deserialize(buf)?))),
            0xf226ac08 => Ok(Self::UpdateChannelMessageViews(Box::new(<crate::types::UpdateChannelMessageViews>::deserialize(buf)?))),
            0xd7ca61a2 => Ok(Self::UpdateChatParticipantAdmin(Box::new(<crate::types::UpdateChatParticipantAdmin>::deserialize(buf)?))),
            0x688a30aa => Ok(Self::UpdateNewStickerSet(Box::new(<crate::types::UpdateNewStickerSet>::deserialize(buf)?))),
            0x0bb2d201 => Ok(Self::UpdateStickerSetsOrder(Box::new(<crate::types::UpdateStickerSetsOrder>::deserialize(buf)?))),
            0x31c24808 => Ok(Self::UpdateStickerSets(Box::new(<crate::types::UpdateStickerSets>::deserialize(buf)?))),
            0x9375341e => Ok(Self::UpdateSavedGifs),
            0x496f379c => Ok(Self::UpdateBotInlineQuery(Box::new(<crate::types::UpdateBotInlineQuery>::deserialize(buf)?))),
            0x12f12a07 => Ok(Self::UpdateBotInlineSend(Box::new(<crate::types::UpdateBotInlineSend>::deserialize(buf)?))),
            0x1b3f4df7 => Ok(Self::UpdateEditChannelMessage(Box::new(<crate::types::UpdateEditChannelMessage>::deserialize(buf)?))),
            0xb9cfc48d => Ok(Self::UpdateBotCallbackQuery(Box::new(<crate::types::UpdateBotCallbackQuery>::deserialize(buf)?))),
            0xe40370a3 => Ok(Self::UpdateEditMessage(Box::new(<crate::types::UpdateEditMessage>::deserialize(buf)?))),
            0x691e9052 => Ok(Self::UpdateInlineBotCallbackQuery(Box::new(<crate::types::UpdateInlineBotCallbackQuery>::deserialize(buf)?))),
            0xb75f99a9 => Ok(Self::UpdateReadChannelOutbox(Box::new(<crate::types::UpdateReadChannelOutbox>::deserialize(buf)?))),
            0xedfc111e => Ok(Self::UpdateDraftMessage(Box::new(<crate::types::UpdateDraftMessage>::deserialize(buf)?))),
            0x571d2742 => Ok(Self::UpdateReadFeaturedStickers),
            0x9a422c20 => Ok(Self::UpdateRecentStickers),
            0xa229dd06 => Ok(Self::UpdateConfig),
            0x3354678f => Ok(Self::UpdatePtsChanged),
            0x2f2ba99f => Ok(Self::UpdateChannelWebPage(Box::new(<crate::types::UpdateChannelWebPage>::deserialize(buf)?))),
            0x6e6fe51c => Ok(Self::UpdateDialogPinned(Box::new(<crate::types::UpdateDialogPinned>::deserialize(buf)?))),
            0xfa0f3ca2 => Ok(Self::UpdatePinnedDialogs(Box::new(<crate::types::UpdatePinnedDialogs>::deserialize(buf)?))),
            0x8317c0c3 => Ok(Self::UpdateBotWebhookJSON(Box::new(<crate::types::UpdateBotWebhookJSON>::deserialize(buf)?))),
            0x9b9240a6 => Ok(Self::UpdateBotWebhookJSONQuery(Box::new(<crate::types::UpdateBotWebhookJSONQuery>::deserialize(buf)?))),
            0xb5aefd7d => Ok(Self::UpdateBotShippingQuery(Box::new(<crate::types::UpdateBotShippingQuery>::deserialize(buf)?))),
            0x8caa9a96 => Ok(Self::UpdateBotPrecheckoutQuery(Box::new(<crate::types::UpdateBotPrecheckoutQuery>::deserialize(buf)?))),
            0xab0f6b1e => Ok(Self::UpdatePhoneCall(Box::new(<crate::types::UpdatePhoneCall>::deserialize(buf)?))),
            0x46560264 => Ok(Self::UpdateLangPackTooLong(Box::new(<crate::types::UpdateLangPackTooLong>::deserialize(buf)?))),
            0x56022f4d => Ok(Self::UpdateLangPack(Box::new(<crate::types::UpdateLangPack>::deserialize(buf)?))),
            0xe511996d => Ok(Self::UpdateFavedStickers),
            0x25f324f7 => Ok(Self::UpdateChannelReadMessagesContents(Box::new(<crate::types::UpdateChannelReadMessagesContents>::deserialize(buf)?))),
            0x7084a7be => Ok(Self::UpdateContactsReset),
            0xb23fc698 => Ok(Self::UpdateChannelAvailableMessages(Box::new(<crate::types::UpdateChannelAvailableMessages>::deserialize(buf)?))),
            0xb658f23e => Ok(Self::UpdateDialogUnreadMark(Box::new(<crate::types::UpdateDialogUnreadMark>::deserialize(buf)?))),
            0xd64c522b => Ok(Self::UpdateMessagePoll(Box::new(<crate::types::UpdateMessagePoll>::deserialize(buf)?))),
            0x54c01850 => Ok(Self::UpdateChatDefaultBannedRights(Box::new(<crate::types::UpdateChatDefaultBannedRights>::deserialize(buf)?))),
            0x19360dc0 => Ok(Self::UpdateFolderPeers(Box::new(<crate::types::UpdateFolderPeers>::deserialize(buf)?))),
            0x6a7e7366 => Ok(Self::UpdatePeerSettings(Box::new(<crate::types::UpdatePeerSettings>::deserialize(buf)?))),
            0xb4afcfb0 => Ok(Self::UpdatePeerLocated(Box::new(<crate::types::UpdatePeerLocated>::deserialize(buf)?))),
            0x39a51dfb => Ok(Self::UpdateNewScheduledMessage(Box::new(<crate::types::UpdateNewScheduledMessage>::deserialize(buf)?))),
            0xf2a71983 => Ok(Self::UpdateDeleteScheduledMessages(Box::new(<crate::types::UpdateDeleteScheduledMessages>::deserialize(buf)?))),
            0x8216fba3 => Ok(Self::UpdateTheme(Box::new(<crate::types::UpdateTheme>::deserialize(buf)?))),
            0x871fb939 => Ok(Self::UpdateGeoLiveViewed(Box::new(<crate::types::UpdateGeoLiveViewed>::deserialize(buf)?))),
            0x564fe691 => Ok(Self::UpdateLoginToken),
            0x7699f014 => Ok(Self::UpdateMessagePollVote(Box::new(<crate::types::UpdateMessagePollVote>::deserialize(buf)?))),
            0x26ffde7d => Ok(Self::UpdateDialogFilter(Box::new(<crate::types::UpdateDialogFilter>::deserialize(buf)?))),
            0xa5d72105 => Ok(Self::UpdateDialogFilterOrder(Box::new(<crate::types::UpdateDialogFilterOrder>::deserialize(buf)?))),
            0x3504914f => Ok(Self::UpdateDialogFilters),
            0x2661bf09 => Ok(Self::UpdatePhoneCallSignalingData(Box::new(<crate::types::UpdatePhoneCallSignalingData>::deserialize(buf)?))),
            0xd29a27f4 => Ok(Self::UpdateChannelMessageForwards(Box::new(<crate::types::UpdateChannelMessageForwards>::deserialize(buf)?))),
            0xd6b19546 => Ok(Self::UpdateReadChannelDiscussionInbox(Box::new(<crate::types::UpdateReadChannelDiscussionInbox>::deserialize(buf)?))),
            0x695c9e7c => Ok(Self::UpdateReadChannelDiscussionOutbox(Box::new(<crate::types::UpdateReadChannelDiscussionOutbox>::deserialize(buf)?))),
            0xebe07752 => Ok(Self::UpdatePeerBlocked(Box::new(<crate::types::UpdatePeerBlocked>::deserialize(buf)?))),
            0x8c88c923 => Ok(Self::UpdateChannelUserTyping(Box::new(<crate::types::UpdateChannelUserTyping>::deserialize(buf)?))),
            0xed85eab5 => Ok(Self::UpdatePinnedMessages(Box::new(<crate::types::UpdatePinnedMessages>::deserialize(buf)?))),
            0x5bb98608 => Ok(Self::UpdatePinnedChannelMessages(Box::new(<crate::types::UpdatePinnedChannelMessages>::deserialize(buf)?))),
            0xf89a6a4e => Ok(Self::UpdateChat(Box::new(<crate::types::UpdateChat>::deserialize(buf)?))),
            0xf2ebdb4e => Ok(Self::UpdateGroupCallParticipants(Box::new(<crate::types::UpdateGroupCallParticipants>::deserialize(buf)?))),
            0x9d2216e0 => Ok(Self::UpdateGroupCall(Box::new(<crate::types::UpdateGroupCall>::deserialize(buf)?))),
            0xbb9bb9a5 => Ok(Self::UpdatePeerHistoryTTL(Box::new(<crate::types::UpdatePeerHistoryTTL>::deserialize(buf)?))),
            0xd087663a => Ok(Self::UpdateChatParticipant(Box::new(<crate::types::UpdateChatParticipant>::deserialize(buf)?))),
            0x985d3abb => Ok(Self::UpdateChannelParticipant(Box::new(<crate::types::UpdateChannelParticipant>::deserialize(buf)?))),
            0xc4870a49 => Ok(Self::UpdateBotStopped(Box::new(<crate::types::UpdateBotStopped>::deserialize(buf)?))),
            0x0b783982 => Ok(Self::UpdateGroupCallConnection(Box::new(<crate::types::UpdateGroupCallConnection>::deserialize(buf)?))),
            0x4d712f2e => Ok(Self::UpdateBotCommands(Box::new(<crate::types::UpdateBotCommands>::deserialize(buf)?))),
            0x7063c3db => Ok(Self::UpdatePendingJoinRequests(Box::new(<crate::types::UpdatePendingJoinRequests>::deserialize(buf)?))),
            0x7cb34d79 => Ok(Self::UpdateBotChatInviteRequester(Box::new(<crate::types::UpdateBotChatInviteRequester>::deserialize(buf)?))),
            0x1e297bfa => Ok(Self::UpdateMessageReactions(Box::new(<crate::types::UpdateMessageReactions>::deserialize(buf)?))),
            0x17b7a20b => Ok(Self::UpdateAttachMenuBots),
            0x1592b79d => Ok(Self::UpdateWebViewResultSent(Box::new(<crate::types::UpdateWebViewResultSent>::deserialize(buf)?))),
            0x14b85813 => Ok(Self::UpdateBotMenuButton(Box::new(<crate::types::UpdateBotMenuButton>::deserialize(buf)?))),
            0x74d8be99 => Ok(Self::UpdateSavedRingtones),
            0x0084cd5a => Ok(Self::UpdateTranscribedAudio(Box::new(<crate::types::UpdateTranscribedAudio>::deserialize(buf)?))),
            0xfb4c496c => Ok(Self::UpdateReadFeaturedEmojiStickers),
            0x28373599 => Ok(Self::UpdateUserEmojiStatus(Box::new(<crate::types::UpdateUserEmojiStatus>::deserialize(buf)?))),
            0x30f443db => Ok(Self::UpdateRecentEmojiStatuses),
            0x6f7863f4 => Ok(Self::UpdateRecentReactions),
            0x86fccf85 => Ok(Self::UpdateMoveStickerSetToTop(Box::new(<crate::types::UpdateMoveStickerSetToTop>::deserialize(buf)?))),
            0xd5a41724 => Ok(Self::UpdateMessageExtendedMedia(Box::new(<crate::types::UpdateMessageExtendedMedia>::deserialize(buf)?))),
            0x20529438 => Ok(Self::UpdateUser(Box::new(<crate::types::UpdateUser>::deserialize(buf)?))),
            0xec05b097 => Ok(Self::UpdateAutoSaveSettings),
            0x75b3b798 => Ok(Self::UpdateStory(Box::new(<crate::types::UpdateStory>::deserialize(buf)?))),
            0xf74e932b => Ok(Self::UpdateReadStories(Box::new(<crate::types::UpdateReadStories>::deserialize(buf)?))),
            0x1bf335b9 => Ok(Self::UpdateStoryID(Box::new(<crate::types::UpdateStoryID>::deserialize(buf)?))),
            0x2c084dc1 => Ok(Self::UpdateStoriesStealthMode(Box::new(<crate::types::UpdateStoriesStealthMode>::deserialize(buf)?))),
            0x7d627683 => Ok(Self::UpdateSentStoryReaction(Box::new(<crate::types::UpdateSentStoryReaction>::deserialize(buf)?))),
            0x904dd49c => Ok(Self::UpdateBotChatBoost(Box::new(<crate::types::UpdateBotChatBoost>::deserialize(buf)?))),
            0x07b68920 => Ok(Self::UpdateChannelViewForumAsMessages(Box::new(<crate::types::UpdateChannelViewForumAsMessages>::deserialize(buf)?))),
            0xae3f101d => Ok(Self::UpdatePeerWallpaper(Box::new(<crate::types::UpdatePeerWallpaper>::deserialize(buf)?))),
            0xac21d3ce => Ok(Self::UpdateBotMessageReaction(Box::new(<crate::types::UpdateBotMessageReaction>::deserialize(buf)?))),
            0x09cb7759 => Ok(Self::UpdateBotMessageReactions(Box::new(<crate::types::UpdateBotMessageReactions>::deserialize(buf)?))),
            0xaeaf9e74 => Ok(Self::UpdateSavedDialogPinned(Box::new(<crate::types::UpdateSavedDialogPinned>::deserialize(buf)?))),
            0x686c85a6 => Ok(Self::UpdatePinnedSavedDialogs(Box::new(<crate::types::UpdatePinnedSavedDialogs>::deserialize(buf)?))),
            0x39c67432 => Ok(Self::UpdateSavedReactionTags),
            0xf16269d4 => Ok(Self::UpdateSmsJob(Box::new(<crate::types::UpdateSmsJob>::deserialize(buf)?))),
            0xf9470ab2 => Ok(Self::UpdateQuickReplies(Box::new(<crate::types::UpdateQuickReplies>::deserialize(buf)?))),
            0xf53da717 => Ok(Self::UpdateNewQuickReply(Box::new(<crate::types::UpdateNewQuickReply>::deserialize(buf)?))),
            0x53e6f1ec => Ok(Self::UpdateDeleteQuickReply(Box::new(<crate::types::UpdateDeleteQuickReply>::deserialize(buf)?))),
            0x3e050d0f => Ok(Self::UpdateQuickReplyMessage(Box::new(<crate::types::UpdateQuickReplyMessage>::deserialize(buf)?))),
            0x566fe7cd => Ok(Self::UpdateDeleteQuickReplyMessages(Box::new(<crate::types::UpdateDeleteQuickReplyMessages>::deserialize(buf)?))),
            0x8ae5c97a => Ok(Self::UpdateBotBusinessConnect(Box::new(<crate::types::UpdateBotBusinessConnect>::deserialize(buf)?))),
            0x9ddb347c => Ok(Self::UpdateBotNewBusinessMessage(Box::new(<crate::types::UpdateBotNewBusinessMessage>::deserialize(buf)?))),
            0x07df587c => Ok(Self::UpdateBotEditBusinessMessage(Box::new(<crate::types::UpdateBotEditBusinessMessage>::deserialize(buf)?))),
            0xa02a982e => Ok(Self::UpdateBotDeleteBusinessMessage(Box::new(<crate::types::UpdateBotDeleteBusinessMessage>::deserialize(buf)?))),
            0x1824e40b => Ok(Self::UpdateNewStoryReaction(Box::new(<crate::types::UpdateNewStoryReaction>::deserialize(buf)?))),
            0x4e80a379 => Ok(Self::UpdateStarsBalance(Box::new(<crate::types::UpdateStarsBalance>::deserialize(buf)?))),
            0x1ea2fda7 => Ok(Self::UpdateBusinessBotCallbackQuery(Box::new(<crate::types::UpdateBusinessBotCallbackQuery>::deserialize(buf)?))),
            0xa584b019 => Ok(Self::UpdateStarsRevenueStatus(Box::new(<crate::types::UpdateStarsRevenueStatus>::deserialize(buf)?))),
            0x283bd312 => Ok(Self::UpdateBotPurchasedPaidMedia(Box::new(<crate::types::UpdateBotPurchasedPaidMedia>::deserialize(buf)?))),
            0x8b725fce => Ok(Self::UpdatePaidReactionPrivacy(Box::new(<crate::types::UpdatePaidReactionPrivacy>::deserialize(buf)?))),
            0x504aa18f => Ok(Self::UpdateSentPhoneCode(Box::new(<crate::types::UpdateSentPhoneCode>::deserialize(buf)?))),
            0xa477288f => Ok(Self::UpdateGroupCallChainBlocks(Box::new(<crate::types::UpdateGroupCallChainBlocks>::deserialize(buf)?))),
            0x77b0e372 => Ok(Self::UpdateReadMonoForumInbox(Box::new(<crate::types::UpdateReadMonoForumInbox>::deserialize(buf)?))),
            0xa4a79376 => Ok(Self::UpdateReadMonoForumOutbox(Box::new(<crate::types::UpdateReadMonoForumOutbox>::deserialize(buf)?))),
            0x9f812b08 => Ok(Self::UpdateMonoForumNoPaidException(Box::new(<crate::types::UpdateMonoForumNoPaidException>::deserialize(buf)?))),
            0xd8326f0d => Ok(Self::UpdateGroupCallMessage(Box::new(<crate::types::UpdateGroupCallMessage>::deserialize(buf)?))),
            0xc957a766 => Ok(Self::UpdateGroupCallEncryptedMessage(Box::new(<crate::types::UpdateGroupCallEncryptedMessage>::deserialize(buf)?))),
            0x683b2c52 => Ok(Self::UpdatePinnedForumTopic(Box::new(<crate::types::UpdatePinnedForumTopic>::deserialize(buf)?))),
            0xdef143d0 => Ok(Self::UpdatePinnedForumTopics(Box::new(<crate::types::UpdatePinnedForumTopics>::deserialize(buf)?))),
            0x3e85e92c => Ok(Self::UpdateDeleteGroupCallMessages(Box::new(<crate::types::UpdateDeleteGroupCallMessages>::deserialize(buf)?))),
            0x48e246c2 => Ok(Self::UpdateStarGiftAuctionState(Box::new(<crate::types::UpdateStarGiftAuctionState>::deserialize(buf)?))),
            0xdc58f31e => Ok(Self::UpdateStarGiftAuctionUserState(Box::new(<crate::types::UpdateStarGiftAuctionUserState>::deserialize(buf)?))),
            0xfb9c547a => Ok(Self::UpdateEmojiGameInfo(Box::new(<crate::types::UpdateEmojiGameInfo>::deserialize(buf)?))),
            0xac072444 => Ok(Self::UpdateStarGiftCraftFail),
            0xbd8367b9 => Ok(Self::UpdateChatParticipantRank(Box::new(<crate::types::UpdateChatParticipantRank>::deserialize(buf)?))),
            0x4880ed9a => Ok(Self::UpdateManagedBot(Box::new(<crate::types::UpdateManagedBot>::deserialize(buf)?))),
            0xcdd4093d => Ok(Self::UpdateBotGuestChatQuery(Box::new(<crate::types::UpdateBotGuestChatQuery>::deserialize(buf)?))),
            0x8c0f91fb => Ok(Self::UpdateAiComposeTones),
            0xbdac7e70 => Ok(Self::UpdateJoinChatWebViewDecision(Box::new(<crate::types::UpdateJoinChatWebViewDecision>::deserialize(buf)?))),
            0xb22083a6 => Ok(Self::UpdateNewBotConnection(Box::new(<crate::types::UpdateNewBotConnection>::deserialize(buf)?))),
            0xc39a2ade => Ok(Self::UpdateWebBrowserSettings(Box::new(<crate::types::UpdateWebBrowserSettings>::deserialize(buf)?))),
            0x140502d1 => Ok(Self::UpdateWebBrowserException(Box::new(<crate::types::UpdateWebBrowserException>::deserialize(buf)?))),
            0x20bcbba1 => Ok(Self::UpdateNewEphemeralMessage(Box::new(<crate::types::UpdateNewEphemeralMessage>::deserialize(buf)?))),
            0x56dbfcf8 => Ok(Self::UpdateDeleteEphemeralMessages(Box::new(<crate::types::UpdateDeleteEphemeralMessages>::deserialize(buf)?))),
            0x4bbb8f01 => Ok(Self::UpdateEditEphemeralMessage(Box::new(<crate::types::UpdateEditEphemeralMessage>::deserialize(buf)?))),
            0x7c1079d6 => Ok(Self::UpdateEphemeralBotCallbackQuery(Box::new(<crate::types::UpdateEphemeralBotCallbackQuery>::deserialize(buf)?))),
            0x6c0d8e23 => Ok(Self::UpdateBotStarsSubscription(Box::new(<crate::types::UpdateBotStarsSubscription>::deserialize(buf)?))),
            0x6ac3f2aa => Ok(Self::UpdateWalletState(Box::new(<crate::types::UpdateWalletState>::deserialize(buf)?))),
            0xb1434d4a => Ok(Self::UpdateSentWalletTransaction(Box::new(<crate::types::UpdateSentWalletTransaction>::deserialize(buf)?))),
            0xa8ae1cac => Ok(Self::UpdateWalletGaslessInfo(Box::new(<crate::types::UpdateWalletGaslessInfo>::deserialize(buf)?))),
            0x50a38e0e => Ok(Self::UpdateWalletTonConnectSession(Box::new(<crate::types::UpdateWalletTonConnectSession>::deserialize(buf)?))),
            0xd1ee8199 => Ok(Self::UpdateWalletTonConnectPendingDisconnect(Box::new(<crate::types::UpdateWalletTonConnectPendingDisconnect>::deserialize(buf)?))),
            0x2366665c => Ok(Self::UpdateEditForumTopic(Box::new(<crate::types::UpdateEditForumTopic>::deserialize(buf)?))),
            0xb373fe68 => Ok(Self::UpdateBotWidgetQuery(Box::new(<crate::types::UpdateBotWidgetQuery>::deserialize(buf)?))),
            0xa5f07e08 => Ok(Self::UpdateInlineBotWidgetQuery(Box::new(<crate::types::UpdateInlineBotWidgetQuery>::deserialize(buf)?))),
            0xfa89bef7 => Ok(Self::UpdateBotWidgetCopyQuery(Box::new(<crate::types::UpdateBotWidgetCopyQuery>::deserialize(buf)?))),
            0xbbb078dd => Ok(Self::UpdateMessageWidgetData(Box::new(<crate::types::UpdateMessageWidgetData>::deserialize(buf)?))),
            0x734c2e7b => Ok(Self::UpdateTranscribedAudioFile(Box::new(<crate::types::UpdateTranscribedAudioFile>::deserialize(buf)?))),
            0xa9e0f526 => Ok(Self::UpdateBotProfileWidgetQuery(Box::new(<crate::types::UpdateBotProfileWidgetQuery>::deserialize(buf)?))),
            0xe8c61aa8 => Ok(Self::UpdateBotProfileWidgetData(Box::new(<crate::types::UpdateBotProfileWidgetData>::deserialize(buf)?))),
            0x8ecbfbed => Ok(Self::UpdateBotProfileWidget(Box::new(<crate::types::UpdateBotProfileWidget>::deserialize(buf)?))),
            0x74585fb1 => Ok(Self::UpdateReadFeed(Box::new(<crate::types::UpdateReadFeed>::deserialize(buf)?))),
            0xc5adbac5 => Ok(Self::UpdateSimBindState(Box::new(<crate::types::UpdateSimBindState>::deserialize(buf)?))),
            0xb61725ae => Ok(Self::UpdateForYouSettings(Box::new(<crate::types::UpdateForYouSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UpdateNewMessage> for Update {
    fn from(v: crate::types::UpdateNewMessage) -> Self { Self::UpdateNewMessage(Box::new(v)) }
}
impl From<crate::types::UpdateMessageID> for Update {
    fn from(v: crate::types::UpdateMessageID) -> Self { Self::UpdateMessageID(Box::new(v)) }
}
impl From<crate::types::UpdateDeleteMessages> for Update {
    fn from(v: crate::types::UpdateDeleteMessages) -> Self { Self::UpdateDeleteMessages(Box::new(v)) }
}
impl From<crate::types::UpdateUserTyping> for Update {
    fn from(v: crate::types::UpdateUserTyping) -> Self { Self::UpdateUserTyping(Box::new(v)) }
}
impl From<crate::types::UpdateChatUserTyping> for Update {
    fn from(v: crate::types::UpdateChatUserTyping) -> Self { Self::UpdateChatUserTyping(Box::new(v)) }
}
impl From<crate::types::UpdateChatParticipants> for Update {
    fn from(v: crate::types::UpdateChatParticipants) -> Self { Self::UpdateChatParticipants(Box::new(v)) }
}
impl From<crate::types::UpdateUserStatus> for Update {
    fn from(v: crate::types::UpdateUserStatus) -> Self { Self::UpdateUserStatus(Box::new(v)) }
}
impl From<crate::types::UpdateUserName> for Update {
    fn from(v: crate::types::UpdateUserName) -> Self { Self::UpdateUserName(Box::new(v)) }
}
impl From<crate::types::UpdateNewAuthorization> for Update {
    fn from(v: crate::types::UpdateNewAuthorization) -> Self { Self::UpdateNewAuthorization(Box::new(v)) }
}
impl From<crate::types::UpdateNewEncryptedMessage> for Update {
    fn from(v: crate::types::UpdateNewEncryptedMessage) -> Self { Self::UpdateNewEncryptedMessage(Box::new(v)) }
}
impl From<crate::types::UpdateEncryptedChatTyping> for Update {
    fn from(v: crate::types::UpdateEncryptedChatTyping) -> Self { Self::UpdateEncryptedChatTyping(Box::new(v)) }
}
impl From<crate::types::UpdateEncryption> for Update {
    fn from(v: crate::types::UpdateEncryption) -> Self { Self::UpdateEncryption(Box::new(v)) }
}
impl From<crate::types::UpdateEncryptedMessagesRead> for Update {
    fn from(v: crate::types::UpdateEncryptedMessagesRead) -> Self { Self::UpdateEncryptedMessagesRead(Box::new(v)) }
}
impl From<crate::types::UpdateChatParticipantAdd> for Update {
    fn from(v: crate::types::UpdateChatParticipantAdd) -> Self { Self::UpdateChatParticipantAdd(Box::new(v)) }
}
impl From<crate::types::UpdateChatParticipantDelete> for Update {
    fn from(v: crate::types::UpdateChatParticipantDelete) -> Self { Self::UpdateChatParticipantDelete(Box::new(v)) }
}
impl From<crate::types::UpdateDcOptions> for Update {
    fn from(v: crate::types::UpdateDcOptions) -> Self { Self::UpdateDcOptions(Box::new(v)) }
}
impl From<crate::types::UpdateNotifySettings> for Update {
    fn from(v: crate::types::UpdateNotifySettings) -> Self { Self::UpdateNotifySettings(Box::new(v)) }
}
impl From<crate::types::UpdateServiceNotification> for Update {
    fn from(v: crate::types::UpdateServiceNotification) -> Self { Self::UpdateServiceNotification(Box::new(v)) }
}
impl From<crate::types::UpdatePrivacy> for Update {
    fn from(v: crate::types::UpdatePrivacy) -> Self { Self::UpdatePrivacy(Box::new(v)) }
}
impl From<crate::types::UpdateUserPhone> for Update {
    fn from(v: crate::types::UpdateUserPhone) -> Self { Self::UpdateUserPhone(Box::new(v)) }
}
impl From<crate::types::UpdateReadHistoryInbox> for Update {
    fn from(v: crate::types::UpdateReadHistoryInbox) -> Self { Self::UpdateReadHistoryInbox(Box::new(v)) }
}
impl From<crate::types::UpdateReadHistoryOutbox> for Update {
    fn from(v: crate::types::UpdateReadHistoryOutbox) -> Self { Self::UpdateReadHistoryOutbox(Box::new(v)) }
}
impl From<crate::types::UpdateWebPage> for Update {
    fn from(v: crate::types::UpdateWebPage) -> Self { Self::UpdateWebPage(Box::new(v)) }
}
impl From<crate::types::UpdateReadMessagesContents> for Update {
    fn from(v: crate::types::UpdateReadMessagesContents) -> Self { Self::UpdateReadMessagesContents(Box::new(v)) }
}
impl From<crate::types::UpdateChannelTooLong> for Update {
    fn from(v: crate::types::UpdateChannelTooLong) -> Self { Self::UpdateChannelTooLong(Box::new(v)) }
}
impl From<crate::types::UpdateChannel> for Update {
    fn from(v: crate::types::UpdateChannel) -> Self { Self::UpdateChannel(Box::new(v)) }
}
impl From<crate::types::UpdateNewChannelMessage> for Update {
    fn from(v: crate::types::UpdateNewChannelMessage) -> Self { Self::UpdateNewChannelMessage(Box::new(v)) }
}
impl From<crate::types::UpdateReadChannelInbox> for Update {
    fn from(v: crate::types::UpdateReadChannelInbox) -> Self { Self::UpdateReadChannelInbox(Box::new(v)) }
}
impl From<crate::types::UpdateDeleteChannelMessages> for Update {
    fn from(v: crate::types::UpdateDeleteChannelMessages) -> Self { Self::UpdateDeleteChannelMessages(Box::new(v)) }
}
impl From<crate::types::UpdateChannelMessageViews> for Update {
    fn from(v: crate::types::UpdateChannelMessageViews) -> Self { Self::UpdateChannelMessageViews(Box::new(v)) }
}
impl From<crate::types::UpdateChatParticipantAdmin> for Update {
    fn from(v: crate::types::UpdateChatParticipantAdmin) -> Self { Self::UpdateChatParticipantAdmin(Box::new(v)) }
}
impl From<crate::types::UpdateNewStickerSet> for Update {
    fn from(v: crate::types::UpdateNewStickerSet) -> Self { Self::UpdateNewStickerSet(Box::new(v)) }
}
impl From<crate::types::UpdateStickerSetsOrder> for Update {
    fn from(v: crate::types::UpdateStickerSetsOrder) -> Self { Self::UpdateStickerSetsOrder(Box::new(v)) }
}
impl From<crate::types::UpdateStickerSets> for Update {
    fn from(v: crate::types::UpdateStickerSets) -> Self { Self::UpdateStickerSets(Box::new(v)) }
}
impl From<crate::types::UpdateSavedGifs> for Update {
    fn from(_: crate::types::UpdateSavedGifs) -> Self { Self::UpdateSavedGifs }
}
impl From<crate::types::UpdateBotInlineQuery> for Update {
    fn from(v: crate::types::UpdateBotInlineQuery) -> Self { Self::UpdateBotInlineQuery(Box::new(v)) }
}
impl From<crate::types::UpdateBotInlineSend> for Update {
    fn from(v: crate::types::UpdateBotInlineSend) -> Self { Self::UpdateBotInlineSend(Box::new(v)) }
}
impl From<crate::types::UpdateEditChannelMessage> for Update {
    fn from(v: crate::types::UpdateEditChannelMessage) -> Self { Self::UpdateEditChannelMessage(Box::new(v)) }
}
impl From<crate::types::UpdateBotCallbackQuery> for Update {
    fn from(v: crate::types::UpdateBotCallbackQuery) -> Self { Self::UpdateBotCallbackQuery(Box::new(v)) }
}
impl From<crate::types::UpdateEditMessage> for Update {
    fn from(v: crate::types::UpdateEditMessage) -> Self { Self::UpdateEditMessage(Box::new(v)) }
}
impl From<crate::types::UpdateInlineBotCallbackQuery> for Update {
    fn from(v: crate::types::UpdateInlineBotCallbackQuery) -> Self { Self::UpdateInlineBotCallbackQuery(Box::new(v)) }
}
impl From<crate::types::UpdateReadChannelOutbox> for Update {
    fn from(v: crate::types::UpdateReadChannelOutbox) -> Self { Self::UpdateReadChannelOutbox(Box::new(v)) }
}
impl From<crate::types::UpdateDraftMessage> for Update {
    fn from(v: crate::types::UpdateDraftMessage) -> Self { Self::UpdateDraftMessage(Box::new(v)) }
}
impl From<crate::types::UpdateReadFeaturedStickers> for Update {
    fn from(_: crate::types::UpdateReadFeaturedStickers) -> Self { Self::UpdateReadFeaturedStickers }
}
impl From<crate::types::UpdateRecentStickers> for Update {
    fn from(_: crate::types::UpdateRecentStickers) -> Self { Self::UpdateRecentStickers }
}
impl From<crate::types::UpdateConfig> for Update {
    fn from(_: crate::types::UpdateConfig) -> Self { Self::UpdateConfig }
}
impl From<crate::types::UpdatePtsChanged> for Update {
    fn from(_: crate::types::UpdatePtsChanged) -> Self { Self::UpdatePtsChanged }
}
impl From<crate::types::UpdateChannelWebPage> for Update {
    fn from(v: crate::types::UpdateChannelWebPage) -> Self { Self::UpdateChannelWebPage(Box::new(v)) }
}
impl From<crate::types::UpdateDialogPinned> for Update {
    fn from(v: crate::types::UpdateDialogPinned) -> Self { Self::UpdateDialogPinned(Box::new(v)) }
}
impl From<crate::types::UpdatePinnedDialogs> for Update {
    fn from(v: crate::types::UpdatePinnedDialogs) -> Self { Self::UpdatePinnedDialogs(Box::new(v)) }
}
impl From<crate::types::UpdateBotWebhookJSON> for Update {
    fn from(v: crate::types::UpdateBotWebhookJSON) -> Self { Self::UpdateBotWebhookJSON(Box::new(v)) }
}
impl From<crate::types::UpdateBotWebhookJSONQuery> for Update {
    fn from(v: crate::types::UpdateBotWebhookJSONQuery) -> Self { Self::UpdateBotWebhookJSONQuery(Box::new(v)) }
}
impl From<crate::types::UpdateBotShippingQuery> for Update {
    fn from(v: crate::types::UpdateBotShippingQuery) -> Self { Self::UpdateBotShippingQuery(Box::new(v)) }
}
impl From<crate::types::UpdateBotPrecheckoutQuery> for Update {
    fn from(v: crate::types::UpdateBotPrecheckoutQuery) -> Self { Self::UpdateBotPrecheckoutQuery(Box::new(v)) }
}
impl From<crate::types::UpdatePhoneCall> for Update {
    fn from(v: crate::types::UpdatePhoneCall) -> Self { Self::UpdatePhoneCall(Box::new(v)) }
}
impl From<crate::types::UpdateLangPackTooLong> for Update {
    fn from(v: crate::types::UpdateLangPackTooLong) -> Self { Self::UpdateLangPackTooLong(Box::new(v)) }
}
impl From<crate::types::UpdateLangPack> for Update {
    fn from(v: crate::types::UpdateLangPack) -> Self { Self::UpdateLangPack(Box::new(v)) }
}
impl From<crate::types::UpdateFavedStickers> for Update {
    fn from(_: crate::types::UpdateFavedStickers) -> Self { Self::UpdateFavedStickers }
}
impl From<crate::types::UpdateChannelReadMessagesContents> for Update {
    fn from(v: crate::types::UpdateChannelReadMessagesContents) -> Self { Self::UpdateChannelReadMessagesContents(Box::new(v)) }
}
impl From<crate::types::UpdateContactsReset> for Update {
    fn from(_: crate::types::UpdateContactsReset) -> Self { Self::UpdateContactsReset }
}
impl From<crate::types::UpdateChannelAvailableMessages> for Update {
    fn from(v: crate::types::UpdateChannelAvailableMessages) -> Self { Self::UpdateChannelAvailableMessages(Box::new(v)) }
}
impl From<crate::types::UpdateDialogUnreadMark> for Update {
    fn from(v: crate::types::UpdateDialogUnreadMark) -> Self { Self::UpdateDialogUnreadMark(Box::new(v)) }
}
impl From<crate::types::UpdateMessagePoll> for Update {
    fn from(v: crate::types::UpdateMessagePoll) -> Self { Self::UpdateMessagePoll(Box::new(v)) }
}
impl From<crate::types::UpdateChatDefaultBannedRights> for Update {
    fn from(v: crate::types::UpdateChatDefaultBannedRights) -> Self { Self::UpdateChatDefaultBannedRights(Box::new(v)) }
}
impl From<crate::types::UpdateFolderPeers> for Update {
    fn from(v: crate::types::UpdateFolderPeers) -> Self { Self::UpdateFolderPeers(Box::new(v)) }
}
impl From<crate::types::UpdatePeerSettings> for Update {
    fn from(v: crate::types::UpdatePeerSettings) -> Self { Self::UpdatePeerSettings(Box::new(v)) }
}
impl From<crate::types::UpdatePeerLocated> for Update {
    fn from(v: crate::types::UpdatePeerLocated) -> Self { Self::UpdatePeerLocated(Box::new(v)) }
}
impl From<crate::types::UpdateNewScheduledMessage> for Update {
    fn from(v: crate::types::UpdateNewScheduledMessage) -> Self { Self::UpdateNewScheduledMessage(Box::new(v)) }
}
impl From<crate::types::UpdateDeleteScheduledMessages> for Update {
    fn from(v: crate::types::UpdateDeleteScheduledMessages) -> Self { Self::UpdateDeleteScheduledMessages(Box::new(v)) }
}
impl From<crate::types::UpdateTheme> for Update {
    fn from(v: crate::types::UpdateTheme) -> Self { Self::UpdateTheme(Box::new(v)) }
}
impl From<crate::types::UpdateGeoLiveViewed> for Update {
    fn from(v: crate::types::UpdateGeoLiveViewed) -> Self { Self::UpdateGeoLiveViewed(Box::new(v)) }
}
impl From<crate::types::UpdateLoginToken> for Update {
    fn from(_: crate::types::UpdateLoginToken) -> Self { Self::UpdateLoginToken }
}
impl From<crate::types::UpdateMessagePollVote> for Update {
    fn from(v: crate::types::UpdateMessagePollVote) -> Self { Self::UpdateMessagePollVote(Box::new(v)) }
}
impl From<crate::types::UpdateDialogFilter> for Update {
    fn from(v: crate::types::UpdateDialogFilter) -> Self { Self::UpdateDialogFilter(Box::new(v)) }
}
impl From<crate::types::UpdateDialogFilterOrder> for Update {
    fn from(v: crate::types::UpdateDialogFilterOrder) -> Self { Self::UpdateDialogFilterOrder(Box::new(v)) }
}
impl From<crate::types::UpdateDialogFilters> for Update {
    fn from(_: crate::types::UpdateDialogFilters) -> Self { Self::UpdateDialogFilters }
}
impl From<crate::types::UpdatePhoneCallSignalingData> for Update {
    fn from(v: crate::types::UpdatePhoneCallSignalingData) -> Self { Self::UpdatePhoneCallSignalingData(Box::new(v)) }
}
impl From<crate::types::UpdateChannelMessageForwards> for Update {
    fn from(v: crate::types::UpdateChannelMessageForwards) -> Self { Self::UpdateChannelMessageForwards(Box::new(v)) }
}
impl From<crate::types::UpdateReadChannelDiscussionInbox> for Update {
    fn from(v: crate::types::UpdateReadChannelDiscussionInbox) -> Self { Self::UpdateReadChannelDiscussionInbox(Box::new(v)) }
}
impl From<crate::types::UpdateReadChannelDiscussionOutbox> for Update {
    fn from(v: crate::types::UpdateReadChannelDiscussionOutbox) -> Self { Self::UpdateReadChannelDiscussionOutbox(Box::new(v)) }
}
impl From<crate::types::UpdatePeerBlocked> for Update {
    fn from(v: crate::types::UpdatePeerBlocked) -> Self { Self::UpdatePeerBlocked(Box::new(v)) }
}
impl From<crate::types::UpdateChannelUserTyping> for Update {
    fn from(v: crate::types::UpdateChannelUserTyping) -> Self { Self::UpdateChannelUserTyping(Box::new(v)) }
}
impl From<crate::types::UpdatePinnedMessages> for Update {
    fn from(v: crate::types::UpdatePinnedMessages) -> Self { Self::UpdatePinnedMessages(Box::new(v)) }
}
impl From<crate::types::UpdatePinnedChannelMessages> for Update {
    fn from(v: crate::types::UpdatePinnedChannelMessages) -> Self { Self::UpdatePinnedChannelMessages(Box::new(v)) }
}
impl From<crate::types::UpdateChat> for Update {
    fn from(v: crate::types::UpdateChat) -> Self { Self::UpdateChat(Box::new(v)) }
}
impl From<crate::types::UpdateGroupCallParticipants> for Update {
    fn from(v: crate::types::UpdateGroupCallParticipants) -> Self { Self::UpdateGroupCallParticipants(Box::new(v)) }
}
impl From<crate::types::UpdateGroupCall> for Update {
    fn from(v: crate::types::UpdateGroupCall) -> Self { Self::UpdateGroupCall(Box::new(v)) }
}
impl From<crate::types::UpdatePeerHistoryTTL> for Update {
    fn from(v: crate::types::UpdatePeerHistoryTTL) -> Self { Self::UpdatePeerHistoryTTL(Box::new(v)) }
}
impl From<crate::types::UpdateChatParticipant> for Update {
    fn from(v: crate::types::UpdateChatParticipant) -> Self { Self::UpdateChatParticipant(Box::new(v)) }
}
impl From<crate::types::UpdateChannelParticipant> for Update {
    fn from(v: crate::types::UpdateChannelParticipant) -> Self { Self::UpdateChannelParticipant(Box::new(v)) }
}
impl From<crate::types::UpdateBotStopped> for Update {
    fn from(v: crate::types::UpdateBotStopped) -> Self { Self::UpdateBotStopped(Box::new(v)) }
}
impl From<crate::types::UpdateGroupCallConnection> for Update {
    fn from(v: crate::types::UpdateGroupCallConnection) -> Self { Self::UpdateGroupCallConnection(Box::new(v)) }
}
impl From<crate::types::UpdateBotCommands> for Update {
    fn from(v: crate::types::UpdateBotCommands) -> Self { Self::UpdateBotCommands(Box::new(v)) }
}
impl From<crate::types::UpdatePendingJoinRequests> for Update {
    fn from(v: crate::types::UpdatePendingJoinRequests) -> Self { Self::UpdatePendingJoinRequests(Box::new(v)) }
}
impl From<crate::types::UpdateBotChatInviteRequester> for Update {
    fn from(v: crate::types::UpdateBotChatInviteRequester) -> Self { Self::UpdateBotChatInviteRequester(Box::new(v)) }
}
impl From<crate::types::UpdateMessageReactions> for Update {
    fn from(v: crate::types::UpdateMessageReactions) -> Self { Self::UpdateMessageReactions(Box::new(v)) }
}
impl From<crate::types::UpdateAttachMenuBots> for Update {
    fn from(_: crate::types::UpdateAttachMenuBots) -> Self { Self::UpdateAttachMenuBots }
}
impl From<crate::types::UpdateWebViewResultSent> for Update {
    fn from(v: crate::types::UpdateWebViewResultSent) -> Self { Self::UpdateWebViewResultSent(Box::new(v)) }
}
impl From<crate::types::UpdateBotMenuButton> for Update {
    fn from(v: crate::types::UpdateBotMenuButton) -> Self { Self::UpdateBotMenuButton(Box::new(v)) }
}
impl From<crate::types::UpdateSavedRingtones> for Update {
    fn from(_: crate::types::UpdateSavedRingtones) -> Self { Self::UpdateSavedRingtones }
}
impl From<crate::types::UpdateTranscribedAudio> for Update {
    fn from(v: crate::types::UpdateTranscribedAudio) -> Self { Self::UpdateTranscribedAudio(Box::new(v)) }
}
impl From<crate::types::UpdateReadFeaturedEmojiStickers> for Update {
    fn from(_: crate::types::UpdateReadFeaturedEmojiStickers) -> Self { Self::UpdateReadFeaturedEmojiStickers }
}
impl From<crate::types::UpdateUserEmojiStatus> for Update {
    fn from(v: crate::types::UpdateUserEmojiStatus) -> Self { Self::UpdateUserEmojiStatus(Box::new(v)) }
}
impl From<crate::types::UpdateRecentEmojiStatuses> for Update {
    fn from(_: crate::types::UpdateRecentEmojiStatuses) -> Self { Self::UpdateRecentEmojiStatuses }
}
impl From<crate::types::UpdateRecentReactions> for Update {
    fn from(_: crate::types::UpdateRecentReactions) -> Self { Self::UpdateRecentReactions }
}
impl From<crate::types::UpdateMoveStickerSetToTop> for Update {
    fn from(v: crate::types::UpdateMoveStickerSetToTop) -> Self { Self::UpdateMoveStickerSetToTop(Box::new(v)) }
}
impl From<crate::types::UpdateMessageExtendedMedia> for Update {
    fn from(v: crate::types::UpdateMessageExtendedMedia) -> Self { Self::UpdateMessageExtendedMedia(Box::new(v)) }
}
impl From<crate::types::UpdateUser> for Update {
    fn from(v: crate::types::UpdateUser) -> Self { Self::UpdateUser(Box::new(v)) }
}
impl From<crate::types::UpdateAutoSaveSettings> for Update {
    fn from(_: crate::types::UpdateAutoSaveSettings) -> Self { Self::UpdateAutoSaveSettings }
}
impl From<crate::types::UpdateStory> for Update {
    fn from(v: crate::types::UpdateStory) -> Self { Self::UpdateStory(Box::new(v)) }
}
impl From<crate::types::UpdateReadStories> for Update {
    fn from(v: crate::types::UpdateReadStories) -> Self { Self::UpdateReadStories(Box::new(v)) }
}
impl From<crate::types::UpdateStoryID> for Update {
    fn from(v: crate::types::UpdateStoryID) -> Self { Self::UpdateStoryID(Box::new(v)) }
}
impl From<crate::types::UpdateStoriesStealthMode> for Update {
    fn from(v: crate::types::UpdateStoriesStealthMode) -> Self { Self::UpdateStoriesStealthMode(Box::new(v)) }
}
impl From<crate::types::UpdateSentStoryReaction> for Update {
    fn from(v: crate::types::UpdateSentStoryReaction) -> Self { Self::UpdateSentStoryReaction(Box::new(v)) }
}
impl From<crate::types::UpdateBotChatBoost> for Update {
    fn from(v: crate::types::UpdateBotChatBoost) -> Self { Self::UpdateBotChatBoost(Box::new(v)) }
}
impl From<crate::types::UpdateChannelViewForumAsMessages> for Update {
    fn from(v: crate::types::UpdateChannelViewForumAsMessages) -> Self { Self::UpdateChannelViewForumAsMessages(Box::new(v)) }
}
impl From<crate::types::UpdatePeerWallpaper> for Update {
    fn from(v: crate::types::UpdatePeerWallpaper) -> Self { Self::UpdatePeerWallpaper(Box::new(v)) }
}
impl From<crate::types::UpdateBotMessageReaction> for Update {
    fn from(v: crate::types::UpdateBotMessageReaction) -> Self { Self::UpdateBotMessageReaction(Box::new(v)) }
}
impl From<crate::types::UpdateBotMessageReactions> for Update {
    fn from(v: crate::types::UpdateBotMessageReactions) -> Self { Self::UpdateBotMessageReactions(Box::new(v)) }
}
impl From<crate::types::UpdateSavedDialogPinned> for Update {
    fn from(v: crate::types::UpdateSavedDialogPinned) -> Self { Self::UpdateSavedDialogPinned(Box::new(v)) }
}
impl From<crate::types::UpdatePinnedSavedDialogs> for Update {
    fn from(v: crate::types::UpdatePinnedSavedDialogs) -> Self { Self::UpdatePinnedSavedDialogs(Box::new(v)) }
}
impl From<crate::types::UpdateSavedReactionTags> for Update {
    fn from(_: crate::types::UpdateSavedReactionTags) -> Self { Self::UpdateSavedReactionTags }
}
impl From<crate::types::UpdateSmsJob> for Update {
    fn from(v: crate::types::UpdateSmsJob) -> Self { Self::UpdateSmsJob(Box::new(v)) }
}
impl From<crate::types::UpdateQuickReplies> for Update {
    fn from(v: crate::types::UpdateQuickReplies) -> Self { Self::UpdateQuickReplies(Box::new(v)) }
}
impl From<crate::types::UpdateNewQuickReply> for Update {
    fn from(v: crate::types::UpdateNewQuickReply) -> Self { Self::UpdateNewQuickReply(Box::new(v)) }
}
impl From<crate::types::UpdateDeleteQuickReply> for Update {
    fn from(v: crate::types::UpdateDeleteQuickReply) -> Self { Self::UpdateDeleteQuickReply(Box::new(v)) }
}
impl From<crate::types::UpdateQuickReplyMessage> for Update {
    fn from(v: crate::types::UpdateQuickReplyMessage) -> Self { Self::UpdateQuickReplyMessage(Box::new(v)) }
}
impl From<crate::types::UpdateDeleteQuickReplyMessages> for Update {
    fn from(v: crate::types::UpdateDeleteQuickReplyMessages) -> Self { Self::UpdateDeleteQuickReplyMessages(Box::new(v)) }
}
impl From<crate::types::UpdateBotBusinessConnect> for Update {
    fn from(v: crate::types::UpdateBotBusinessConnect) -> Self { Self::UpdateBotBusinessConnect(Box::new(v)) }
}
impl From<crate::types::UpdateBotNewBusinessMessage> for Update {
    fn from(v: crate::types::UpdateBotNewBusinessMessage) -> Self { Self::UpdateBotNewBusinessMessage(Box::new(v)) }
}
impl From<crate::types::UpdateBotEditBusinessMessage> for Update {
    fn from(v: crate::types::UpdateBotEditBusinessMessage) -> Self { Self::UpdateBotEditBusinessMessage(Box::new(v)) }
}
impl From<crate::types::UpdateBotDeleteBusinessMessage> for Update {
    fn from(v: crate::types::UpdateBotDeleteBusinessMessage) -> Self { Self::UpdateBotDeleteBusinessMessage(Box::new(v)) }
}
impl From<crate::types::UpdateNewStoryReaction> for Update {
    fn from(v: crate::types::UpdateNewStoryReaction) -> Self { Self::UpdateNewStoryReaction(Box::new(v)) }
}
impl From<crate::types::UpdateStarsBalance> for Update {
    fn from(v: crate::types::UpdateStarsBalance) -> Self { Self::UpdateStarsBalance(Box::new(v)) }
}
impl From<crate::types::UpdateBusinessBotCallbackQuery> for Update {
    fn from(v: crate::types::UpdateBusinessBotCallbackQuery) -> Self { Self::UpdateBusinessBotCallbackQuery(Box::new(v)) }
}
impl From<crate::types::UpdateStarsRevenueStatus> for Update {
    fn from(v: crate::types::UpdateStarsRevenueStatus) -> Self { Self::UpdateStarsRevenueStatus(Box::new(v)) }
}
impl From<crate::types::UpdateBotPurchasedPaidMedia> for Update {
    fn from(v: crate::types::UpdateBotPurchasedPaidMedia) -> Self { Self::UpdateBotPurchasedPaidMedia(Box::new(v)) }
}
impl From<crate::types::UpdatePaidReactionPrivacy> for Update {
    fn from(v: crate::types::UpdatePaidReactionPrivacy) -> Self { Self::UpdatePaidReactionPrivacy(Box::new(v)) }
}
impl From<crate::types::UpdateSentPhoneCode> for Update {
    fn from(v: crate::types::UpdateSentPhoneCode) -> Self { Self::UpdateSentPhoneCode(Box::new(v)) }
}
impl From<crate::types::UpdateGroupCallChainBlocks> for Update {
    fn from(v: crate::types::UpdateGroupCallChainBlocks) -> Self { Self::UpdateGroupCallChainBlocks(Box::new(v)) }
}
impl From<crate::types::UpdateReadMonoForumInbox> for Update {
    fn from(v: crate::types::UpdateReadMonoForumInbox) -> Self { Self::UpdateReadMonoForumInbox(Box::new(v)) }
}
impl From<crate::types::UpdateReadMonoForumOutbox> for Update {
    fn from(v: crate::types::UpdateReadMonoForumOutbox) -> Self { Self::UpdateReadMonoForumOutbox(Box::new(v)) }
}
impl From<crate::types::UpdateMonoForumNoPaidException> for Update {
    fn from(v: crate::types::UpdateMonoForumNoPaidException) -> Self { Self::UpdateMonoForumNoPaidException(Box::new(v)) }
}
impl From<crate::types::UpdateGroupCallMessage> for Update {
    fn from(v: crate::types::UpdateGroupCallMessage) -> Self { Self::UpdateGroupCallMessage(Box::new(v)) }
}
impl From<crate::types::UpdateGroupCallEncryptedMessage> for Update {
    fn from(v: crate::types::UpdateGroupCallEncryptedMessage) -> Self { Self::UpdateGroupCallEncryptedMessage(Box::new(v)) }
}
impl From<crate::types::UpdatePinnedForumTopic> for Update {
    fn from(v: crate::types::UpdatePinnedForumTopic) -> Self { Self::UpdatePinnedForumTopic(Box::new(v)) }
}
impl From<crate::types::UpdatePinnedForumTopics> for Update {
    fn from(v: crate::types::UpdatePinnedForumTopics) -> Self { Self::UpdatePinnedForumTopics(Box::new(v)) }
}
impl From<crate::types::UpdateDeleteGroupCallMessages> for Update {
    fn from(v: crate::types::UpdateDeleteGroupCallMessages) -> Self { Self::UpdateDeleteGroupCallMessages(Box::new(v)) }
}
impl From<crate::types::UpdateStarGiftAuctionState> for Update {
    fn from(v: crate::types::UpdateStarGiftAuctionState) -> Self { Self::UpdateStarGiftAuctionState(Box::new(v)) }
}
impl From<crate::types::UpdateStarGiftAuctionUserState> for Update {
    fn from(v: crate::types::UpdateStarGiftAuctionUserState) -> Self { Self::UpdateStarGiftAuctionUserState(Box::new(v)) }
}
impl From<crate::types::UpdateEmojiGameInfo> for Update {
    fn from(v: crate::types::UpdateEmojiGameInfo) -> Self { Self::UpdateEmojiGameInfo(Box::new(v)) }
}
impl From<crate::types::UpdateStarGiftCraftFail> for Update {
    fn from(_: crate::types::UpdateStarGiftCraftFail) -> Self { Self::UpdateStarGiftCraftFail }
}
impl From<crate::types::UpdateChatParticipantRank> for Update {
    fn from(v: crate::types::UpdateChatParticipantRank) -> Self { Self::UpdateChatParticipantRank(Box::new(v)) }
}
impl From<crate::types::UpdateManagedBot> for Update {
    fn from(v: crate::types::UpdateManagedBot) -> Self { Self::UpdateManagedBot(Box::new(v)) }
}
impl From<crate::types::UpdateBotGuestChatQuery> for Update {
    fn from(v: crate::types::UpdateBotGuestChatQuery) -> Self { Self::UpdateBotGuestChatQuery(Box::new(v)) }
}
impl From<crate::types::UpdateAiComposeTones> for Update {
    fn from(_: crate::types::UpdateAiComposeTones) -> Self { Self::UpdateAiComposeTones }
}
impl From<crate::types::UpdateJoinChatWebViewDecision> for Update {
    fn from(v: crate::types::UpdateJoinChatWebViewDecision) -> Self { Self::UpdateJoinChatWebViewDecision(Box::new(v)) }
}
impl From<crate::types::UpdateNewBotConnection> for Update {
    fn from(v: crate::types::UpdateNewBotConnection) -> Self { Self::UpdateNewBotConnection(Box::new(v)) }
}
impl From<crate::types::UpdateWebBrowserSettings> for Update {
    fn from(v: crate::types::UpdateWebBrowserSettings) -> Self { Self::UpdateWebBrowserSettings(Box::new(v)) }
}
impl From<crate::types::UpdateWebBrowserException> for Update {
    fn from(v: crate::types::UpdateWebBrowserException) -> Self { Self::UpdateWebBrowserException(Box::new(v)) }
}
impl From<crate::types::UpdateNewEphemeralMessage> for Update {
    fn from(v: crate::types::UpdateNewEphemeralMessage) -> Self { Self::UpdateNewEphemeralMessage(Box::new(v)) }
}
impl From<crate::types::UpdateDeleteEphemeralMessages> for Update {
    fn from(v: crate::types::UpdateDeleteEphemeralMessages) -> Self { Self::UpdateDeleteEphemeralMessages(Box::new(v)) }
}
impl From<crate::types::UpdateEditEphemeralMessage> for Update {
    fn from(v: crate::types::UpdateEditEphemeralMessage) -> Self { Self::UpdateEditEphemeralMessage(Box::new(v)) }
}
impl From<crate::types::UpdateEphemeralBotCallbackQuery> for Update {
    fn from(v: crate::types::UpdateEphemeralBotCallbackQuery) -> Self { Self::UpdateEphemeralBotCallbackQuery(Box::new(v)) }
}
impl From<crate::types::UpdateBotStarsSubscription> for Update {
    fn from(v: crate::types::UpdateBotStarsSubscription) -> Self { Self::UpdateBotStarsSubscription(Box::new(v)) }
}
impl From<crate::types::UpdateWalletState> for Update {
    fn from(v: crate::types::UpdateWalletState) -> Self { Self::UpdateWalletState(Box::new(v)) }
}
impl From<crate::types::UpdateSentWalletTransaction> for Update {
    fn from(v: crate::types::UpdateSentWalletTransaction) -> Self { Self::UpdateSentWalletTransaction(Box::new(v)) }
}
impl From<crate::types::UpdateWalletGaslessInfo> for Update {
    fn from(v: crate::types::UpdateWalletGaslessInfo) -> Self { Self::UpdateWalletGaslessInfo(Box::new(v)) }
}
impl From<crate::types::UpdateWalletTonConnectSession> for Update {
    fn from(v: crate::types::UpdateWalletTonConnectSession) -> Self { Self::UpdateWalletTonConnectSession(Box::new(v)) }
}
impl From<crate::types::UpdateWalletTonConnectPendingDisconnect> for Update {
    fn from(v: crate::types::UpdateWalletTonConnectPendingDisconnect) -> Self { Self::UpdateWalletTonConnectPendingDisconnect(Box::new(v)) }
}
impl From<crate::types::UpdateEditForumTopic> for Update {
    fn from(v: crate::types::UpdateEditForumTopic) -> Self { Self::UpdateEditForumTopic(Box::new(v)) }
}
impl From<crate::types::UpdateBotWidgetQuery> for Update {
    fn from(v: crate::types::UpdateBotWidgetQuery) -> Self { Self::UpdateBotWidgetQuery(Box::new(v)) }
}
impl From<crate::types::UpdateInlineBotWidgetQuery> for Update {
    fn from(v: crate::types::UpdateInlineBotWidgetQuery) -> Self { Self::UpdateInlineBotWidgetQuery(Box::new(v)) }
}
impl From<crate::types::UpdateBotWidgetCopyQuery> for Update {
    fn from(v: crate::types::UpdateBotWidgetCopyQuery) -> Self { Self::UpdateBotWidgetCopyQuery(Box::new(v)) }
}
impl From<crate::types::UpdateMessageWidgetData> for Update {
    fn from(v: crate::types::UpdateMessageWidgetData) -> Self { Self::UpdateMessageWidgetData(Box::new(v)) }
}
impl From<crate::types::UpdateTranscribedAudioFile> for Update {
    fn from(v: crate::types::UpdateTranscribedAudioFile) -> Self { Self::UpdateTranscribedAudioFile(Box::new(v)) }
}
impl From<crate::types::UpdateBotProfileWidgetQuery> for Update {
    fn from(v: crate::types::UpdateBotProfileWidgetQuery) -> Self { Self::UpdateBotProfileWidgetQuery(Box::new(v)) }
}
impl From<crate::types::UpdateBotProfileWidgetData> for Update {
    fn from(v: crate::types::UpdateBotProfileWidgetData) -> Self { Self::UpdateBotProfileWidgetData(Box::new(v)) }
}
impl From<crate::types::UpdateBotProfileWidget> for Update {
    fn from(v: crate::types::UpdateBotProfileWidget) -> Self { Self::UpdateBotProfileWidget(Box::new(v)) }
}
impl From<crate::types::UpdateReadFeed> for Update {
    fn from(v: crate::types::UpdateReadFeed) -> Self { Self::UpdateReadFeed(Box::new(v)) }
}
impl From<crate::types::UpdateSimBindState> for Update {
    fn from(v: crate::types::UpdateSimBindState) -> Self { Self::UpdateSimBindState(Box::new(v)) }
}
impl From<crate::types::UpdateForYouSettings> for Update {
    fn from(v: crate::types::UpdateForYouSettings) -> Self { Self::UpdateForYouSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Updates {
    UpdatesTooLong,
    UpdateShortMessage(Box<crate::types::UpdateShortMessage>),
    UpdateShortChatMessage(Box<crate::types::UpdateShortChatMessage>),
    UpdateShort(Box<crate::types::UpdateShort>),
    UpdatesCombined(Box<crate::types::UpdatesCombined>),
    Updates(Box<crate::types::Updates>),
    UpdateShortSentMessage(Box<crate::types::UpdateShortSentMessage>),
}
impl crate::Serializable for Updates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UpdatesTooLong => 0xe317af7eu32.serialize(buf),
            Self::UpdateShortMessage(v) => v.serialize(buf),
            Self::UpdateShortChatMessage(v) => v.serialize(buf),
            Self::UpdateShort(v) => v.serialize(buf),
            Self::UpdatesCombined(v) => v.serialize(buf),
            Self::Updates(v) => v.serialize(buf),
            Self::UpdateShortSentMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Updates {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe317af7e => Ok(Self::UpdatesTooLong),
            0x313bc7f8 => Ok(Self::UpdateShortMessage(Box::new(<crate::types::UpdateShortMessage>::deserialize(buf)?))),
            0x4d6deea5 => Ok(Self::UpdateShortChatMessage(Box::new(<crate::types::UpdateShortChatMessage>::deserialize(buf)?))),
            0x78d4dec1 => Ok(Self::UpdateShort(Box::new(<crate::types::UpdateShort>::deserialize(buf)?))),
            0x725b04c3 => Ok(Self::UpdatesCombined(Box::new(<crate::types::UpdatesCombined>::deserialize(buf)?))),
            0x74ae4240 => Ok(Self::Updates(Box::new(<crate::types::Updates>::deserialize(buf)?))),
            0x9015e101 => Ok(Self::UpdateShortSentMessage(Box::new(<crate::types::UpdateShortSentMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UpdatesTooLong> for Updates {
    fn from(_: crate::types::UpdatesTooLong) -> Self { Self::UpdatesTooLong }
}
impl From<crate::types::UpdateShortMessage> for Updates {
    fn from(v: crate::types::UpdateShortMessage) -> Self { Self::UpdateShortMessage(Box::new(v)) }
}
impl From<crate::types::UpdateShortChatMessage> for Updates {
    fn from(v: crate::types::UpdateShortChatMessage) -> Self { Self::UpdateShortChatMessage(Box::new(v)) }
}
impl From<crate::types::UpdateShort> for Updates {
    fn from(v: crate::types::UpdateShort) -> Self { Self::UpdateShort(Box::new(v)) }
}
impl From<crate::types::UpdatesCombined> for Updates {
    fn from(v: crate::types::UpdatesCombined) -> Self { Self::UpdatesCombined(Box::new(v)) }
}
impl From<crate::types::Updates> for Updates {
    fn from(v: crate::types::Updates) -> Self { Self::Updates(Box::new(v)) }
}
impl From<crate::types::UpdateShortSentMessage> for Updates {
    fn from(v: crate::types::UpdateShortSentMessage) -> Self { Self::UpdateShortSentMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UrlAuthResult {
    UrlAuthResultRequest(Box<crate::types::UrlAuthResultRequest>),
    UrlAuthResultAccepted(Box<crate::types::UrlAuthResultAccepted>),
    UrlAuthResultDefault,
}
impl crate::Serializable for UrlAuthResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UrlAuthResultRequest(v) => v.serialize(buf),
            Self::UrlAuthResultAccepted(v) => v.serialize(buf),
            Self::UrlAuthResultDefault => 0xa9d6db1fu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for UrlAuthResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbdca6167 => Ok(Self::UrlAuthResultRequest(Box::new(<crate::types::UrlAuthResultRequest>::deserialize(buf)?))),
            0x623a8fa0 => Ok(Self::UrlAuthResultAccepted(Box::new(<crate::types::UrlAuthResultAccepted>::deserialize(buf)?))),
            0xa9d6db1f => Ok(Self::UrlAuthResultDefault),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UrlAuthResultRequest> for UrlAuthResult {
    fn from(v: crate::types::UrlAuthResultRequest) -> Self { Self::UrlAuthResultRequest(Box::new(v)) }
}
impl From<crate::types::UrlAuthResultAccepted> for UrlAuthResult {
    fn from(v: crate::types::UrlAuthResultAccepted) -> Self { Self::UrlAuthResultAccepted(Box::new(v)) }
}
impl From<crate::types::UrlAuthResultDefault> for UrlAuthResult {
    fn from(_: crate::types::UrlAuthResultDefault) -> Self { Self::UrlAuthResultDefault }
}

#[derive(Clone, Debug, PartialEq)]
pub enum User {
    UserEmpty(Box<crate::types::UserEmpty>),
    User(Box<crate::types::User>),
}
impl crate::Serializable for User {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserEmpty(v) => v.serialize(buf),
            Self::User(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for User {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd3bc4b7a => Ok(Self::UserEmpty(Box::new(<crate::types::UserEmpty>::deserialize(buf)?))),
            0xb1b8cc83 => Ok(Self::User(Box::new(<crate::types::User>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UserEmpty> for User {
    fn from(v: crate::types::UserEmpty) -> Self { Self::UserEmpty(Box::new(v)) }
}
impl From<crate::types::User> for User {
    fn from(v: crate::types::User) -> Self { Self::User(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserFull {
    UserFull(Box<crate::types::UserFull>),
}
impl crate::Serializable for UserFull {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserFull(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UserFull {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x12c774ad => Ok(Self::UserFull(Box::new(<crate::types::UserFull>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UserFull> for UserFull {
    fn from(v: crate::types::UserFull) -> Self { Self::UserFull(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserProfilePhoto {
    UserProfilePhotoEmpty,
    UserProfilePhoto(Box<crate::types::UserProfilePhoto>),
}
impl crate::Serializable for UserProfilePhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserProfilePhotoEmpty => 0x4f11bae1u32.serialize(buf),
            Self::UserProfilePhoto(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UserProfilePhoto {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4f11bae1 => Ok(Self::UserProfilePhotoEmpty),
            0x82d1f706 => Ok(Self::UserProfilePhoto(Box::new(<crate::types::UserProfilePhoto>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UserProfilePhotoEmpty> for UserProfilePhoto {
    fn from(_: crate::types::UserProfilePhotoEmpty) -> Self { Self::UserProfilePhotoEmpty }
}
impl From<crate::types::UserProfilePhoto> for UserProfilePhoto {
    fn from(v: crate::types::UserProfilePhoto) -> Self { Self::UserProfilePhoto(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserStatus {
    UserStatusEmpty,
    UserStatusOnline(Box<crate::types::UserStatusOnline>),
    UserStatusOffline(Box<crate::types::UserStatusOffline>),
    UserStatusRecently(Box<crate::types::UserStatusRecently>),
    UserStatusLastWeek(Box<crate::types::UserStatusLastWeek>),
    UserStatusLastMonth(Box<crate::types::UserStatusLastMonth>),
}
impl crate::Serializable for UserStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserStatusEmpty => 0x09d05049u32.serialize(buf),
            Self::UserStatusOnline(v) => v.serialize(buf),
            Self::UserStatusOffline(v) => v.serialize(buf),
            Self::UserStatusRecently(v) => v.serialize(buf),
            Self::UserStatusLastWeek(v) => v.serialize(buf),
            Self::UserStatusLastMonth(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UserStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x09d05049 => Ok(Self::UserStatusEmpty),
            0xedb93949 => Ok(Self::UserStatusOnline(Box::new(<crate::types::UserStatusOnline>::deserialize(buf)?))),
            0x008c703f => Ok(Self::UserStatusOffline(Box::new(<crate::types::UserStatusOffline>::deserialize(buf)?))),
            0x7b197dc8 => Ok(Self::UserStatusRecently(Box::new(<crate::types::UserStatusRecently>::deserialize(buf)?))),
            0x541a1d1a => Ok(Self::UserStatusLastWeek(Box::new(<crate::types::UserStatusLastWeek>::deserialize(buf)?))),
            0x65899777 => Ok(Self::UserStatusLastMonth(Box::new(<crate::types::UserStatusLastMonth>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UserStatusEmpty> for UserStatus {
    fn from(_: crate::types::UserStatusEmpty) -> Self { Self::UserStatusEmpty }
}
impl From<crate::types::UserStatusOnline> for UserStatus {
    fn from(v: crate::types::UserStatusOnline) -> Self { Self::UserStatusOnline(Box::new(v)) }
}
impl From<crate::types::UserStatusOffline> for UserStatus {
    fn from(v: crate::types::UserStatusOffline) -> Self { Self::UserStatusOffline(Box::new(v)) }
}
impl From<crate::types::UserStatusRecently> for UserStatus {
    fn from(v: crate::types::UserStatusRecently) -> Self { Self::UserStatusRecently(Box::new(v)) }
}
impl From<crate::types::UserStatusLastWeek> for UserStatus {
    fn from(v: crate::types::UserStatusLastWeek) -> Self { Self::UserStatusLastWeek(Box::new(v)) }
}
impl From<crate::types::UserStatusLastMonth> for UserStatus {
    fn from(v: crate::types::UserStatusLastMonth) -> Self { Self::UserStatusLastMonth(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserWallet {
    UserWallet(Box<crate::types::UserWallet>),
}
impl crate::Serializable for UserWallet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserWallet(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UserWallet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x454d2737 => Ok(Self::UserWallet(Box::new(<crate::types::UserWallet>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::UserWallet> for UserWallet {
    fn from(v: crate::types::UserWallet) -> Self { Self::UserWallet(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Username {
    Username(Box<crate::types::Username>),
}
impl crate::Serializable for Username {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Username(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Username {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb4073647 => Ok(Self::Username(Box::new(<crate::types::Username>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::Username> for Username {
    fn from(v: crate::types::Username) -> Self { Self::Username(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum VideoSize {
    VideoSize(Box<crate::types::VideoSize>),
    VideoSizeEmojiMarkup(Box<crate::types::VideoSizeEmojiMarkup>),
    VideoSizeStickerMarkup(Box<crate::types::VideoSizeStickerMarkup>),
}
impl crate::Serializable for VideoSize {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::VideoSize(v) => v.serialize(buf),
            Self::VideoSizeEmojiMarkup(v) => v.serialize(buf),
            Self::VideoSizeStickerMarkup(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for VideoSize {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xde33b094 => Ok(Self::VideoSize(Box::new(<crate::types::VideoSize>::deserialize(buf)?))),
            0xf85c413c => Ok(Self::VideoSizeEmojiMarkup(Box::new(<crate::types::VideoSizeEmojiMarkup>::deserialize(buf)?))),
            0x0da082fe => Ok(Self::VideoSizeStickerMarkup(Box::new(<crate::types::VideoSizeStickerMarkup>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::VideoSize> for VideoSize {
    fn from(v: crate::types::VideoSize) -> Self { Self::VideoSize(Box::new(v)) }
}
impl From<crate::types::VideoSizeEmojiMarkup> for VideoSize {
    fn from(v: crate::types::VideoSizeEmojiMarkup) -> Self { Self::VideoSizeEmojiMarkup(Box::new(v)) }
}
impl From<crate::types::VideoSizeStickerMarkup> for VideoSize {
    fn from(v: crate::types::VideoSizeStickerMarkup) -> Self { Self::VideoSizeStickerMarkup(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum VoipModel {
    VoipModel(Box<crate::types::VoipModel>),
}
impl crate::Serializable for VoipModel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::VoipModel(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for VoipModel {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1736aece => Ok(Self::VoipModel(Box::new(<crate::types::VoipModel>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::VoipModel> for VoipModel {
    fn from(v: crate::types::VoipModel) -> Self { Self::VoipModel(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WallPaper {
    WallPaper(Box<crate::types::WallPaper>),
    WallPaperNoFile(Box<crate::types::WallPaperNoFile>),
}
impl crate::Serializable for WallPaper {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WallPaper(v) => v.serialize(buf),
            Self::WallPaperNoFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WallPaper {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa437c3ed => Ok(Self::WallPaper(Box::new(<crate::types::WallPaper>::deserialize(buf)?))),
            0xe0804116 => Ok(Self::WallPaperNoFile(Box::new(<crate::types::WallPaperNoFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WallPaper> for WallPaper {
    fn from(v: crate::types::WallPaper) -> Self { Self::WallPaper(Box::new(v)) }
}
impl From<crate::types::WallPaperNoFile> for WallPaper {
    fn from(v: crate::types::WallPaperNoFile) -> Self { Self::WallPaperNoFile(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WallPaperSettings {
    WallPaperSettings(Box<crate::types::WallPaperSettings>),
}
impl crate::Serializable for WallPaperSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WallPaperSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WallPaperSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x372efcd0 => Ok(Self::WallPaperSettings(Box::new(<crate::types::WallPaperSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WallPaperSettings> for WallPaperSettings {
    fn from(v: crate::types::WallPaperSettings) -> Self { Self::WallPaperSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletOnchainGiftAction {
    WalletOnchainGiftActionBuy,
    WalletOnchainGiftActionDelist,
    WalletOnchainGiftActionChangePrice(Box<crate::types::WalletOnchainGiftActionChangePrice>),
    WalletOnchainGiftActionOfferCreate(Box<crate::types::WalletOnchainGiftActionOfferCreate>),
    WalletOnchainGiftActionOfferAccept(Box<crate::types::WalletOnchainGiftActionOfferAccept>),
    WalletOnchainGiftActionOfferCancel(Box<crate::types::WalletOnchainGiftActionOfferCancel>),
    WalletOnchainGiftActionOfferDecline(Box<crate::types::WalletOnchainGiftActionOfferDecline>),
    WalletOnchainGiftActionOfferExpire(Box<crate::types::WalletOnchainGiftActionOfferExpire>),
}
impl crate::Serializable for WalletOnchainGiftAction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletOnchainGiftActionBuy => 0xf932b52du32.serialize(buf),
            Self::WalletOnchainGiftActionDelist => 0x9a082f8eu32.serialize(buf),
            Self::WalletOnchainGiftActionChangePrice(v) => v.serialize(buf),
            Self::WalletOnchainGiftActionOfferCreate(v) => v.serialize(buf),
            Self::WalletOnchainGiftActionOfferAccept(v) => v.serialize(buf),
            Self::WalletOnchainGiftActionOfferCancel(v) => v.serialize(buf),
            Self::WalletOnchainGiftActionOfferDecline(v) => v.serialize(buf),
            Self::WalletOnchainGiftActionOfferExpire(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WalletOnchainGiftAction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf932b52d => Ok(Self::WalletOnchainGiftActionBuy),
            0x9a082f8e => Ok(Self::WalletOnchainGiftActionDelist),
            0x480a59bd => Ok(Self::WalletOnchainGiftActionChangePrice(Box::new(<crate::types::WalletOnchainGiftActionChangePrice>::deserialize(buf)?))),
            0xe50fd20e => Ok(Self::WalletOnchainGiftActionOfferCreate(Box::new(<crate::types::WalletOnchainGiftActionOfferCreate>::deserialize(buf)?))),
            0xf4d60e48 => Ok(Self::WalletOnchainGiftActionOfferAccept(Box::new(<crate::types::WalletOnchainGiftActionOfferAccept>::deserialize(buf)?))),
            0x65c8b78d => Ok(Self::WalletOnchainGiftActionOfferCancel(Box::new(<crate::types::WalletOnchainGiftActionOfferCancel>::deserialize(buf)?))),
            0xc5a854ec => Ok(Self::WalletOnchainGiftActionOfferDecline(Box::new(<crate::types::WalletOnchainGiftActionOfferDecline>::deserialize(buf)?))),
            0xda858ed0 => Ok(Self::WalletOnchainGiftActionOfferExpire(Box::new(<crate::types::WalletOnchainGiftActionOfferExpire>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletOnchainGiftActionBuy> for WalletOnchainGiftAction {
    fn from(_: crate::types::WalletOnchainGiftActionBuy) -> Self { Self::WalletOnchainGiftActionBuy }
}
impl From<crate::types::WalletOnchainGiftActionDelist> for WalletOnchainGiftAction {
    fn from(_: crate::types::WalletOnchainGiftActionDelist) -> Self { Self::WalletOnchainGiftActionDelist }
}
impl From<crate::types::WalletOnchainGiftActionChangePrice> for WalletOnchainGiftAction {
    fn from(v: crate::types::WalletOnchainGiftActionChangePrice) -> Self { Self::WalletOnchainGiftActionChangePrice(Box::new(v)) }
}
impl From<crate::types::WalletOnchainGiftActionOfferCreate> for WalletOnchainGiftAction {
    fn from(v: crate::types::WalletOnchainGiftActionOfferCreate) -> Self { Self::WalletOnchainGiftActionOfferCreate(Box::new(v)) }
}
impl From<crate::types::WalletOnchainGiftActionOfferAccept> for WalletOnchainGiftAction {
    fn from(v: crate::types::WalletOnchainGiftActionOfferAccept) -> Self { Self::WalletOnchainGiftActionOfferAccept(Box::new(v)) }
}
impl From<crate::types::WalletOnchainGiftActionOfferCancel> for WalletOnchainGiftAction {
    fn from(v: crate::types::WalletOnchainGiftActionOfferCancel) -> Self { Self::WalletOnchainGiftActionOfferCancel(Box::new(v)) }
}
impl From<crate::types::WalletOnchainGiftActionOfferDecline> for WalletOnchainGiftAction {
    fn from(v: crate::types::WalletOnchainGiftActionOfferDecline) -> Self { Self::WalletOnchainGiftActionOfferDecline(Box::new(v)) }
}
impl From<crate::types::WalletOnchainGiftActionOfferExpire> for WalletOnchainGiftAction {
    fn from(v: crate::types::WalletOnchainGiftActionOfferExpire) -> Self { Self::WalletOnchainGiftActionOfferExpire(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletOwnershipProof {
    WalletOwnershipProof(Box<crate::types::WalletOwnershipProof>),
}
impl crate::Serializable for WalletOwnershipProof {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletOwnershipProof(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WalletOwnershipProof {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x60bccb0d => Ok(Self::WalletOwnershipProof(Box::new(<crate::types::WalletOwnershipProof>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletOwnershipProof> for WalletOwnershipProof {
    fn from(v: crate::types::WalletOwnershipProof) -> Self { Self::WalletOwnershipProof(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletStakingAction {
    WalletStakingActionDeposit,
    WalletStakingActionWithdraw,
    WalletStakingActionWithdrawPending,
}
impl crate::Serializable for WalletStakingAction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletStakingActionDeposit => 0x55b9ed3bu32.serialize(buf),
            Self::WalletStakingActionWithdraw => 0x0f18bd73u32.serialize(buf),
            Self::WalletStakingActionWithdrawPending => 0x34e46ca8u32.serialize(buf),
        }
    }
}
impl crate::Deserializable for WalletStakingAction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x55b9ed3b => Ok(Self::WalletStakingActionDeposit),
            0x0f18bd73 => Ok(Self::WalletStakingActionWithdraw),
            0x34e46ca8 => Ok(Self::WalletStakingActionWithdrawPending),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletStakingActionDeposit> for WalletStakingAction {
    fn from(_: crate::types::WalletStakingActionDeposit) -> Self { Self::WalletStakingActionDeposit }
}
impl From<crate::types::WalletStakingActionWithdraw> for WalletStakingAction {
    fn from(_: crate::types::WalletStakingActionWithdraw) -> Self { Self::WalletStakingActionWithdraw }
}
impl From<crate::types::WalletStakingActionWithdrawPending> for WalletStakingAction {
    fn from(_: crate::types::WalletStakingActionWithdrawPending) -> Self { Self::WalletStakingActionWithdrawPending }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletState {
    WalletStateEmpty(Box<crate::types::WalletStateEmpty>),
    WalletState(Box<crate::types::WalletState>),
}
impl crate::Serializable for WalletState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletStateEmpty(v) => v.serialize(buf),
            Self::WalletState(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WalletState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9cb9b2ec => Ok(Self::WalletStateEmpty(Box::new(<crate::types::WalletStateEmpty>::deserialize(buf)?))),
            0x95c5346b => Ok(Self::WalletState(Box::new(<crate::types::WalletState>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletStateEmpty> for WalletState {
    fn from(v: crate::types::WalletStateEmpty) -> Self { Self::WalletStateEmpty(Box::new(v)) }
}
impl From<crate::types::WalletState> for WalletState {
    fn from(v: crate::types::WalletState) -> Self { Self::WalletState(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletTransaction {
    WalletTransaction(Box<crate::types::WalletTransaction>),
}
impl crate::Serializable for WalletTransaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletTransaction(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WalletTransaction {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x952dc143 => Ok(Self::WalletTransaction(Box::new(<crate::types::WalletTransaction>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletTransaction> for WalletTransaction {
    fn from(v: crate::types::WalletTransaction) -> Self { Self::WalletTransaction(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletTransactionPeer {
    WalletTransactionPeerUser(Box<crate::types::WalletTransactionPeerUser>),
    WalletTransactionPeerAddress(Box<crate::types::WalletTransactionPeerAddress>),
    WalletTransactionPeerOnramp(Box<crate::types::WalletTransactionPeerOnramp>),
    WalletTransactionPeerUnsupported,
    WalletTransactionPeerChannel(Box<crate::types::WalletTransactionPeerChannel>),
    WalletTransactionPeerTelegramGift(Box<crate::types::WalletTransactionPeerTelegramGift>),
    WalletTransactionPeerOnchainGift(Box<crate::types::WalletTransactionPeerOnchainGift>),
    WalletTransactionPeerStaking(Box<crate::types::WalletTransactionPeerStaking>),
}
impl crate::Serializable for WalletTransactionPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletTransactionPeerUser(v) => v.serialize(buf),
            Self::WalletTransactionPeerAddress(v) => v.serialize(buf),
            Self::WalletTransactionPeerOnramp(v) => v.serialize(buf),
            Self::WalletTransactionPeerUnsupported => 0x728bed5au32.serialize(buf),
            Self::WalletTransactionPeerChannel(v) => v.serialize(buf),
            Self::WalletTransactionPeerTelegramGift(v) => v.serialize(buf),
            Self::WalletTransactionPeerOnchainGift(v) => v.serialize(buf),
            Self::WalletTransactionPeerStaking(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WalletTransactionPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd4ea706d => Ok(Self::WalletTransactionPeerUser(Box::new(<crate::types::WalletTransactionPeerUser>::deserialize(buf)?))),
            0x062cc1bc => Ok(Self::WalletTransactionPeerAddress(Box::new(<crate::types::WalletTransactionPeerAddress>::deserialize(buf)?))),
            0xe595186e => Ok(Self::WalletTransactionPeerOnramp(Box::new(<crate::types::WalletTransactionPeerOnramp>::deserialize(buf)?))),
            0x728bed5a => Ok(Self::WalletTransactionPeerUnsupported),
            0x54e70c31 => Ok(Self::WalletTransactionPeerChannel(Box::new(<crate::types::WalletTransactionPeerChannel>::deserialize(buf)?))),
            0xf4729499 => Ok(Self::WalletTransactionPeerTelegramGift(Box::new(<crate::types::WalletTransactionPeerTelegramGift>::deserialize(buf)?))),
            0x4af4aff8 => Ok(Self::WalletTransactionPeerOnchainGift(Box::new(<crate::types::WalletTransactionPeerOnchainGift>::deserialize(buf)?))),
            0x9f7783f7 => Ok(Self::WalletTransactionPeerStaking(Box::new(<crate::types::WalletTransactionPeerStaking>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletTransactionPeerUser> for WalletTransactionPeer {
    fn from(v: crate::types::WalletTransactionPeerUser) -> Self { Self::WalletTransactionPeerUser(Box::new(v)) }
}
impl From<crate::types::WalletTransactionPeerAddress> for WalletTransactionPeer {
    fn from(v: crate::types::WalletTransactionPeerAddress) -> Self { Self::WalletTransactionPeerAddress(Box::new(v)) }
}
impl From<crate::types::WalletTransactionPeerOnramp> for WalletTransactionPeer {
    fn from(v: crate::types::WalletTransactionPeerOnramp) -> Self { Self::WalletTransactionPeerOnramp(Box::new(v)) }
}
impl From<crate::types::WalletTransactionPeerUnsupported> for WalletTransactionPeer {
    fn from(_: crate::types::WalletTransactionPeerUnsupported) -> Self { Self::WalletTransactionPeerUnsupported }
}
impl From<crate::types::WalletTransactionPeerChannel> for WalletTransactionPeer {
    fn from(v: crate::types::WalletTransactionPeerChannel) -> Self { Self::WalletTransactionPeerChannel(Box::new(v)) }
}
impl From<crate::types::WalletTransactionPeerTelegramGift> for WalletTransactionPeer {
    fn from(v: crate::types::WalletTransactionPeerTelegramGift) -> Self { Self::WalletTransactionPeerTelegramGift(Box::new(v)) }
}
impl From<crate::types::WalletTransactionPeerOnchainGift> for WalletTransactionPeer {
    fn from(v: crate::types::WalletTransactionPeerOnchainGift) -> Self { Self::WalletTransactionPeerOnchainGift(Box::new(v)) }
}
impl From<crate::types::WalletTransactionPeerStaking> for WalletTransactionPeer {
    fn from(v: crate::types::WalletTransactionPeerStaking) -> Self { Self::WalletTransactionPeerStaking(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WalletUserAddress {
    WalletUserAddress(Box<crate::types::WalletUserAddress>),
}
impl crate::Serializable for WalletUserAddress {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WalletUserAddress(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WalletUserAddress {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfe78eecc => Ok(Self::WalletUserAddress(Box::new(<crate::types::WalletUserAddress>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WalletUserAddress> for WalletUserAddress {
    fn from(v: crate::types::WalletUserAddress) -> Self { Self::WalletUserAddress(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebAuthorization {
    WebAuthorization(Box<crate::types::WebAuthorization>),
}
impl crate::Serializable for WebAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebAuthorization(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebAuthorization {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa6f8f452 => Ok(Self::WebAuthorization(Box::new(<crate::types::WebAuthorization>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WebAuthorization> for WebAuthorization {
    fn from(v: crate::types::WebAuthorization) -> Self { Self::WebAuthorization(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebDocument {
    WebDocument(Box<crate::types::WebDocument>),
    WebDocumentNoProxy(Box<crate::types::WebDocumentNoProxy>),
}
impl crate::Serializable for WebDocument {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebDocument(v) => v.serialize(buf),
            Self::WebDocumentNoProxy(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebDocument {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1c570ed1 => Ok(Self::WebDocument(Box::new(<crate::types::WebDocument>::deserialize(buf)?))),
            0xf9c8bcc6 => Ok(Self::WebDocumentNoProxy(Box::new(<crate::types::WebDocumentNoProxy>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WebDocument> for WebDocument {
    fn from(v: crate::types::WebDocument) -> Self { Self::WebDocument(Box::new(v)) }
}
impl From<crate::types::WebDocumentNoProxy> for WebDocument {
    fn from(v: crate::types::WebDocumentNoProxy) -> Self { Self::WebDocumentNoProxy(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebDomainException {
    WebDomainException(Box<crate::types::WebDomainException>),
}
impl crate::Serializable for WebDomainException {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebDomainException(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebDomainException {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x933ca597 => Ok(Self::WebDomainException(Box::new(<crate::types::WebDomainException>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WebDomainException> for WebDomainException {
    fn from(v: crate::types::WebDomainException) -> Self { Self::WebDomainException(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebPage {
    WebPageEmpty(Box<crate::types::WebPageEmpty>),
    WebPagePending(Box<crate::types::WebPagePending>),
    WebPage(Box<crate::types::WebPage>),
    WebPageNotModified(Box<crate::types::WebPageNotModified>),
}
impl crate::Serializable for WebPage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebPageEmpty(v) => v.serialize(buf),
            Self::WebPagePending(v) => v.serialize(buf),
            Self::WebPage(v) => v.serialize(buf),
            Self::WebPageNotModified(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebPage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x211a1788 => Ok(Self::WebPageEmpty(Box::new(<crate::types::WebPageEmpty>::deserialize(buf)?))),
            0xb0d13e47 => Ok(Self::WebPagePending(Box::new(<crate::types::WebPagePending>::deserialize(buf)?))),
            0xe89c45b2 => Ok(Self::WebPage(Box::new(<crate::types::WebPage>::deserialize(buf)?))),
            0x7311ca11 => Ok(Self::WebPageNotModified(Box::new(<crate::types::WebPageNotModified>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WebPageEmpty> for WebPage {
    fn from(v: crate::types::WebPageEmpty) -> Self { Self::WebPageEmpty(Box::new(v)) }
}
impl From<crate::types::WebPagePending> for WebPage {
    fn from(v: crate::types::WebPagePending) -> Self { Self::WebPagePending(Box::new(v)) }
}
impl From<crate::types::WebPage> for WebPage {
    fn from(v: crate::types::WebPage) -> Self { Self::WebPage(Box::new(v)) }
}
impl From<crate::types::WebPageNotModified> for WebPage {
    fn from(v: crate::types::WebPageNotModified) -> Self { Self::WebPageNotModified(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebPageAttribute {
    WebPageAttributeTheme(Box<crate::types::WebPageAttributeTheme>),
    WebPageAttributeStory(Box<crate::types::WebPageAttributeStory>),
    WebPageAttributeStickerSet(Box<crate::types::WebPageAttributeStickerSet>),
    WebPageAttributeUniqueStarGift(Box<crate::types::WebPageAttributeUniqueStarGift>),
    WebPageAttributeStarGiftCollection(Box<crate::types::WebPageAttributeStarGiftCollection>),
    WebPageAttributeStarGiftAuction(Box<crate::types::WebPageAttributeStarGiftAuction>),
    WebPageAttributeAiComposeTone(Box<crate::types::WebPageAttributeAiComposeTone>),
}
impl crate::Serializable for WebPageAttribute {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebPageAttributeTheme(v) => v.serialize(buf),
            Self::WebPageAttributeStory(v) => v.serialize(buf),
            Self::WebPageAttributeStickerSet(v) => v.serialize(buf),
            Self::WebPageAttributeUniqueStarGift(v) => v.serialize(buf),
            Self::WebPageAttributeStarGiftCollection(v) => v.serialize(buf),
            Self::WebPageAttributeStarGiftAuction(v) => v.serialize(buf),
            Self::WebPageAttributeAiComposeTone(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebPageAttribute {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x54b56617 => Ok(Self::WebPageAttributeTheme(Box::new(<crate::types::WebPageAttributeTheme>::deserialize(buf)?))),
            0x2e94c3e7 => Ok(Self::WebPageAttributeStory(Box::new(<crate::types::WebPageAttributeStory>::deserialize(buf)?))),
            0x50cc03d3 => Ok(Self::WebPageAttributeStickerSet(Box::new(<crate::types::WebPageAttributeStickerSet>::deserialize(buf)?))),
            0xcf6f6db8 => Ok(Self::WebPageAttributeUniqueStarGift(Box::new(<crate::types::WebPageAttributeUniqueStarGift>::deserialize(buf)?))),
            0x31cad303 => Ok(Self::WebPageAttributeStarGiftCollection(Box::new(<crate::types::WebPageAttributeStarGiftCollection>::deserialize(buf)?))),
            0x01c641c2 => Ok(Self::WebPageAttributeStarGiftAuction(Box::new(<crate::types::WebPageAttributeStarGiftAuction>::deserialize(buf)?))),
            0x7781fe18 => Ok(Self::WebPageAttributeAiComposeTone(Box::new(<crate::types::WebPageAttributeAiComposeTone>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WebPageAttributeTheme> for WebPageAttribute {
    fn from(v: crate::types::WebPageAttributeTheme) -> Self { Self::WebPageAttributeTheme(Box::new(v)) }
}
impl From<crate::types::WebPageAttributeStory> for WebPageAttribute {
    fn from(v: crate::types::WebPageAttributeStory) -> Self { Self::WebPageAttributeStory(Box::new(v)) }
}
impl From<crate::types::WebPageAttributeStickerSet> for WebPageAttribute {
    fn from(v: crate::types::WebPageAttributeStickerSet) -> Self { Self::WebPageAttributeStickerSet(Box::new(v)) }
}
impl From<crate::types::WebPageAttributeUniqueStarGift> for WebPageAttribute {
    fn from(v: crate::types::WebPageAttributeUniqueStarGift) -> Self { Self::WebPageAttributeUniqueStarGift(Box::new(v)) }
}
impl From<crate::types::WebPageAttributeStarGiftCollection> for WebPageAttribute {
    fn from(v: crate::types::WebPageAttributeStarGiftCollection) -> Self { Self::WebPageAttributeStarGiftCollection(Box::new(v)) }
}
impl From<crate::types::WebPageAttributeStarGiftAuction> for WebPageAttribute {
    fn from(v: crate::types::WebPageAttributeStarGiftAuction) -> Self { Self::WebPageAttributeStarGiftAuction(Box::new(v)) }
}
impl From<crate::types::WebPageAttributeAiComposeTone> for WebPageAttribute {
    fn from(v: crate::types::WebPageAttributeAiComposeTone) -> Self { Self::WebPageAttributeAiComposeTone(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebViewMessageSent {
    WebViewMessageSent(Box<crate::types::WebViewMessageSent>),
}
impl crate::Serializable for WebViewMessageSent {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebViewMessageSent(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebViewMessageSent {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0c94511c => Ok(Self::WebViewMessageSent(Box::new(<crate::types::WebViewMessageSent>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WebViewMessageSent> for WebViewMessageSent {
    fn from(v: crate::types::WebViewMessageSent) -> Self { Self::WebViewMessageSent(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebViewResult {
    WebViewResultUrl(Box<crate::types::WebViewResultUrl>),
}
impl crate::Serializable for WebViewResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebViewResultUrl(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebViewResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4d22ff98 => Ok(Self::WebViewResultUrl(Box::new(<crate::types::WebViewResultUrl>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WebViewResultUrl> for WebViewResult {
    fn from(v: crate::types::WebViewResultUrl) -> Self { Self::WebViewResultUrl(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WidgetQueryType {
    WidgetQueryTypeData(Box<crate::types::WidgetQueryTypeData>),
    WidgetQueryTypeSignData(Box<crate::types::WidgetQueryTypeSignData>),
    WidgetQueryTypeSentTransaction(Box<crate::types::WidgetQueryTypeSentTransaction>),
}
impl crate::Serializable for WidgetQueryType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WidgetQueryTypeData(v) => v.serialize(buf),
            Self::WidgetQueryTypeSignData(v) => v.serialize(buf),
            Self::WidgetQueryTypeSentTransaction(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WidgetQueryType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x16d8cf0b => Ok(Self::WidgetQueryTypeData(Box::new(<crate::types::WidgetQueryTypeData>::deserialize(buf)?))),
            0x192047dc => Ok(Self::WidgetQueryTypeSignData(Box::new(<crate::types::WidgetQueryTypeSignData>::deserialize(buf)?))),
            0xff3b33b4 => Ok(Self::WidgetQueryTypeSentTransaction(Box::new(<crate::types::WidgetQueryTypeSentTransaction>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::WidgetQueryTypeData> for WidgetQueryType {
    fn from(v: crate::types::WidgetQueryTypeData) -> Self { Self::WidgetQueryTypeData(Box::new(v)) }
}
impl From<crate::types::WidgetQueryTypeSignData> for WidgetQueryType {
    fn from(v: crate::types::WidgetQueryTypeSignData) -> Self { Self::WidgetQueryTypeSignData(Box::new(v)) }
}
impl From<crate::types::WidgetQueryTypeSentTransaction> for WidgetQueryType {
    fn from(v: crate::types::WidgetQueryTypeSentTransaction) -> Self { Self::WidgetQueryTypeSentTransaction(Box::new(v)) }
}

