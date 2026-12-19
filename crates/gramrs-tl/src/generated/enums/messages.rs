#[derive(Clone, Debug, PartialEq)]
pub enum AffectedFoundMessages {
    AffectedFoundMessages(Box<crate::types::messages::AffectedFoundMessages>),
}
impl crate::Serializable for AffectedFoundMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AffectedFoundMessages(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AffectedFoundMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xef8d3e6c => Ok(Self::AffectedFoundMessages(Box::new(<crate::types::messages::AffectedFoundMessages>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::AffectedFoundMessages> for AffectedFoundMessages {
    fn from(v: crate::types::messages::AffectedFoundMessages) -> Self { Self::AffectedFoundMessages(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AffectedHistory {
    AffectedHistory(Box<crate::types::messages::AffectedHistory>),
}
impl crate::Serializable for AffectedHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AffectedHistory(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AffectedHistory {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb45c69d1 => Ok(Self::AffectedHistory(Box::new(<crate::types::messages::AffectedHistory>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::AffectedHistory> for AffectedHistory {
    fn from(v: crate::types::messages::AffectedHistory) -> Self { Self::AffectedHistory(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AffectedMessages {
    AffectedMessages(Box<crate::types::messages::AffectedMessages>),
}
impl crate::Serializable for AffectedMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AffectedMessages(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AffectedMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x84d19185 => Ok(Self::AffectedMessages(Box::new(<crate::types::messages::AffectedMessages>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::AffectedMessages> for AffectedMessages {
    fn from(v: crate::types::messages::AffectedMessages) -> Self { Self::AffectedMessages(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AllStickers {
    AllStickersNotModified,
    AllStickers(Box<crate::types::messages::AllStickers>),
}
impl crate::Serializable for AllStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AllStickersNotModified => 0xe86602c3u32.serialize(buf),
            Self::AllStickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AllStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe86602c3 => Ok(Self::AllStickersNotModified),
            0xcdbbcebb => Ok(Self::AllStickers(Box::new(<crate::types::messages::AllStickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::AllStickersNotModified> for AllStickers {
    fn from(_: crate::types::messages::AllStickersNotModified) -> Self { Self::AllStickersNotModified }
}
impl From<crate::types::messages::AllStickers> for AllStickers {
    fn from(v: crate::types::messages::AllStickers) -> Self { Self::AllStickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArchivedStickers {
    ArchivedStickers(Box<crate::types::messages::ArchivedStickers>),
}
impl crate::Serializable for ArchivedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ArchivedStickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ArchivedStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4fcba9c8 => Ok(Self::ArchivedStickers(Box::new(<crate::types::messages::ArchivedStickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ArchivedStickers> for ArchivedStickers {
    fn from(v: crate::types::messages::ArchivedStickers) -> Self { Self::ArchivedStickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AvailableEffects {
    AvailableEffectsNotModified,
    AvailableEffects(Box<crate::types::messages::AvailableEffects>),
}
impl crate::Serializable for AvailableEffects {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AvailableEffectsNotModified => 0xd1ed9a5bu32.serialize(buf),
            Self::AvailableEffects(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AvailableEffects {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd1ed9a5b => Ok(Self::AvailableEffectsNotModified),
            0xbddb616e => Ok(Self::AvailableEffects(Box::new(<crate::types::messages::AvailableEffects>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::AvailableEffectsNotModified> for AvailableEffects {
    fn from(_: crate::types::messages::AvailableEffectsNotModified) -> Self { Self::AvailableEffectsNotModified }
}
impl From<crate::types::messages::AvailableEffects> for AvailableEffects {
    fn from(v: crate::types::messages::AvailableEffects) -> Self { Self::AvailableEffects(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AvailableReactions {
    AvailableReactionsNotModified,
    AvailableReactions(Box<crate::types::messages::AvailableReactions>),
}
impl crate::Serializable for AvailableReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AvailableReactionsNotModified => 0x9f071957u32.serialize(buf),
            Self::AvailableReactions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AvailableReactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9f071957 => Ok(Self::AvailableReactionsNotModified),
            0x768e3aad => Ok(Self::AvailableReactions(Box::new(<crate::types::messages::AvailableReactions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::AvailableReactionsNotModified> for AvailableReactions {
    fn from(_: crate::types::messages::AvailableReactionsNotModified) -> Self { Self::AvailableReactionsNotModified }
}
impl From<crate::types::messages::AvailableReactions> for AvailableReactions {
    fn from(v: crate::types::messages::AvailableReactions) -> Self { Self::AvailableReactions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotApp {
    BotApp(Box<crate::types::messages::BotApp>),
}
impl crate::Serializable for BotApp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotApp(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotApp {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xeb50adf5 => Ok(Self::BotApp(Box::new(<crate::types::messages::BotApp>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::BotApp> for BotApp {
    fn from(v: crate::types::messages::BotApp) -> Self { Self::BotApp(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotCallbackAnswer {
    BotCallbackAnswer(Box<crate::types::messages::BotCallbackAnswer>),
}
impl crate::Serializable for BotCallbackAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotCallbackAnswer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotCallbackAnswer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x36585ea4 => Ok(Self::BotCallbackAnswer(Box::new(<crate::types::messages::BotCallbackAnswer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::BotCallbackAnswer> for BotCallbackAnswer {
    fn from(v: crate::types::messages::BotCallbackAnswer) -> Self { Self::BotCallbackAnswer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotPreparedInlineMessage {
    BotPreparedInlineMessage(Box<crate::types::messages::BotPreparedInlineMessage>),
}
impl crate::Serializable for BotPreparedInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotPreparedInlineMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotPreparedInlineMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8ecf0511 => Ok(Self::BotPreparedInlineMessage(Box::new(<crate::types::messages::BotPreparedInlineMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::BotPreparedInlineMessage> for BotPreparedInlineMessage {
    fn from(v: crate::types::messages::BotPreparedInlineMessage) -> Self { Self::BotPreparedInlineMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotResults {
    BotResults(Box<crate::types::messages::BotResults>),
}
impl crate::Serializable for BotResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotResults(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotResults {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe021f2f6 => Ok(Self::BotResults(Box::new(<crate::types::messages::BotResults>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::BotResults> for BotResults {
    fn from(v: crate::types::messages::BotResults) -> Self { Self::BotResults(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BotWidgetQueryAnswer {
    BotWidgetQueryAnswer(Box<crate::types::messages::BotWidgetQueryAnswer>),
}
impl crate::Serializable for BotWidgetQueryAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotWidgetQueryAnswer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotWidgetQueryAnswer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x95b73023 => Ok(Self::BotWidgetQueryAnswer(Box::new(<crate::types::messages::BotWidgetQueryAnswer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::BotWidgetQueryAnswer> for BotWidgetQueryAnswer {
    fn from(v: crate::types::messages::BotWidgetQueryAnswer) -> Self { Self::BotWidgetQueryAnswer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatAdminsWithInvites {
    ChatAdminsWithInvites(Box<crate::types::messages::ChatAdminsWithInvites>),
}
impl crate::Serializable for ChatAdminsWithInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatAdminsWithInvites(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatAdminsWithInvites {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb69b72d7 => Ok(Self::ChatAdminsWithInvites(Box::new(<crate::types::messages::ChatAdminsWithInvites>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ChatAdminsWithInvites> for ChatAdminsWithInvites {
    fn from(v: crate::types::messages::ChatAdminsWithInvites) -> Self { Self::ChatAdminsWithInvites(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatFull {
    ChatFull(Box<crate::types::messages::ChatFull>),
}
impl crate::Serializable for ChatFull {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatFull(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatFull {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe5d7d19c => Ok(Self::ChatFull(Box::new(<crate::types::messages::ChatFull>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ChatFull> for ChatFull {
    fn from(v: crate::types::messages::ChatFull) -> Self { Self::ChatFull(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatInviteImporters {
    ChatInviteImporters(Box<crate::types::messages::ChatInviteImporters>),
}
impl crate::Serializable for ChatInviteImporters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatInviteImporters(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatInviteImporters {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x81b6b00a => Ok(Self::ChatInviteImporters(Box::new(<crate::types::messages::ChatInviteImporters>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ChatInviteImporters> for ChatInviteImporters {
    fn from(v: crate::types::messages::ChatInviteImporters) -> Self { Self::ChatInviteImporters(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatInviteJoinResult {
    ChatInviteJoinResultOk(Box<crate::types::messages::ChatInviteJoinResultOk>),
    ChatInviteJoinResultWebView(Box<crate::types::messages::ChatInviteJoinResultWebView>),
}
impl crate::Serializable for ChatInviteJoinResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatInviteJoinResultOk(v) => v.serialize(buf),
            Self::ChatInviteJoinResultWebView(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatInviteJoinResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x445663a7 => Ok(Self::ChatInviteJoinResultOk(Box::new(<crate::types::messages::ChatInviteJoinResultOk>::deserialize(buf)?))),
            0x61ca29d3 => Ok(Self::ChatInviteJoinResultWebView(Box::new(<crate::types::messages::ChatInviteJoinResultWebView>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ChatInviteJoinResultOk> for ChatInviteJoinResult {
    fn from(v: crate::types::messages::ChatInviteJoinResultOk) -> Self { Self::ChatInviteJoinResultOk(Box::new(v)) }
}
impl From<crate::types::messages::ChatInviteJoinResultWebView> for ChatInviteJoinResult {
    fn from(v: crate::types::messages::ChatInviteJoinResultWebView) -> Self { Self::ChatInviteJoinResultWebView(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Chats {
    Chats(Box<crate::types::messages::Chats>),
    ChatsSlice(Box<crate::types::messages::ChatsSlice>),
}
impl crate::Serializable for Chats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Chats(v) => v.serialize(buf),
            Self::ChatsSlice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Chats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x64ff9fd5 => Ok(Self::Chats(Box::new(<crate::types::messages::Chats>::deserialize(buf)?))),
            0x9cd81144 => Ok(Self::ChatsSlice(Box::new(<crate::types::messages::ChatsSlice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::Chats> for Chats {
    fn from(v: crate::types::messages::Chats) -> Self { Self::Chats(Box::new(v)) }
}
impl From<crate::types::messages::ChatsSlice> for Chats {
    fn from(v: crate::types::messages::ChatsSlice) -> Self { Self::ChatsSlice(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CheckedHistoryImportPeer {
    CheckedHistoryImportPeer(Box<crate::types::messages::CheckedHistoryImportPeer>),
}
impl crate::Serializable for CheckedHistoryImportPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CheckedHistoryImportPeer(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CheckedHistoryImportPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa24de717 => Ok(Self::CheckedHistoryImportPeer(Box::new(<crate::types::messages::CheckedHistoryImportPeer>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::CheckedHistoryImportPeer> for CheckedHistoryImportPeer {
    fn from(v: crate::types::messages::CheckedHistoryImportPeer) -> Self { Self::CheckedHistoryImportPeer(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ComposedMessageWithAI {
    ComposedMessageWithAI(Box<crate::types::messages::ComposedMessageWithAI>),
}
impl crate::Serializable for ComposedMessageWithAI {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ComposedMessageWithAI(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ComposedMessageWithAI {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x90d7adfa => Ok(Self::ComposedMessageWithAI(Box::new(<crate::types::messages::ComposedMessageWithAI>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ComposedMessageWithAI> for ComposedMessageWithAI {
    fn from(v: crate::types::messages::ComposedMessageWithAI) -> Self { Self::ComposedMessageWithAI(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ComposedRichMessageWithAI {
    ComposedRichMessageWithAI(Box<crate::types::messages::ComposedRichMessageWithAI>),
}
impl crate::Serializable for ComposedRichMessageWithAI {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ComposedRichMessageWithAI(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ComposedRichMessageWithAI {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4c4537c8 => Ok(Self::ComposedRichMessageWithAI(Box::new(<crate::types::messages::ComposedRichMessageWithAI>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ComposedRichMessageWithAI> for ComposedRichMessageWithAI {
    fn from(v: crate::types::messages::ComposedRichMessageWithAI) -> Self { Self::ComposedRichMessageWithAI(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DhConfig {
    DhConfigNotModified(Box<crate::types::messages::DhConfigNotModified>),
    DhConfig(Box<crate::types::messages::DhConfig>),
}
impl crate::Serializable for DhConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DhConfigNotModified(v) => v.serialize(buf),
            Self::DhConfig(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DhConfig {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc0e24635 => Ok(Self::DhConfigNotModified(Box::new(<crate::types::messages::DhConfigNotModified>::deserialize(buf)?))),
            0x2c221edd => Ok(Self::DhConfig(Box::new(<crate::types::messages::DhConfig>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::DhConfigNotModified> for DhConfig {
    fn from(v: crate::types::messages::DhConfigNotModified) -> Self { Self::DhConfigNotModified(Box::new(v)) }
}
impl From<crate::types::messages::DhConfig> for DhConfig {
    fn from(v: crate::types::messages::DhConfig) -> Self { Self::DhConfig(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DialogFilters {
    DialogFilters(Box<crate::types::messages::DialogFilters>),
}
impl crate::Serializable for DialogFilters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DialogFilters(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DialogFilters {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2ad93719 => Ok(Self::DialogFilters(Box::new(<crate::types::messages::DialogFilters>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::DialogFilters> for DialogFilters {
    fn from(v: crate::types::messages::DialogFilters) -> Self { Self::DialogFilters(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dialogs {
    Dialogs(Box<crate::types::messages::Dialogs>),
    DialogsSlice(Box<crate::types::messages::DialogsSlice>),
    DialogsNotModified(Box<crate::types::messages::DialogsNotModified>),
}
impl crate::Serializable for Dialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Dialogs(v) => v.serialize(buf),
            Self::DialogsSlice(v) => v.serialize(buf),
            Self::DialogsNotModified(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Dialogs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2dfdd993 => Ok(Self::Dialogs(Box::new(<crate::types::messages::Dialogs>::deserialize(buf)?))),
            0xd1747044 => Ok(Self::DialogsSlice(Box::new(<crate::types::messages::DialogsSlice>::deserialize(buf)?))),
            0xf0e3e596 => Ok(Self::DialogsNotModified(Box::new(<crate::types::messages::DialogsNotModified>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::Dialogs> for Dialogs {
    fn from(v: crate::types::messages::Dialogs) -> Self { Self::Dialogs(Box::new(v)) }
}
impl From<crate::types::messages::DialogsSlice> for Dialogs {
    fn from(v: crate::types::messages::DialogsSlice) -> Self { Self::DialogsSlice(Box::new(v)) }
}
impl From<crate::types::messages::DialogsNotModified> for Dialogs {
    fn from(v: crate::types::messages::DialogsNotModified) -> Self { Self::DialogsNotModified(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DiscussionMessage {
    DiscussionMessage(Box<crate::types::messages::DiscussionMessage>),
}
impl crate::Serializable for DiscussionMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::DiscussionMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for DiscussionMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa6341782 => Ok(Self::DiscussionMessage(Box::new(<crate::types::messages::DiscussionMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::DiscussionMessage> for DiscussionMessage {
    fn from(v: crate::types::messages::DiscussionMessage) -> Self { Self::DiscussionMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiGameInfo {
    EmojiGameUnavailable,
    EmojiGameDiceInfo(Box<crate::types::messages::EmojiGameDiceInfo>),
}
impl crate::Serializable for EmojiGameInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiGameUnavailable => 0x59e65335u32.serialize(buf),
            Self::EmojiGameDiceInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiGameInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x59e65335 => Ok(Self::EmojiGameUnavailable),
            0x44e56023 => Ok(Self::EmojiGameDiceInfo(Box::new(<crate::types::messages::EmojiGameDiceInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::EmojiGameUnavailable> for EmojiGameInfo {
    fn from(_: crate::types::messages::EmojiGameUnavailable) -> Self { Self::EmojiGameUnavailable }
}
impl From<crate::types::messages::EmojiGameDiceInfo> for EmojiGameInfo {
    fn from(v: crate::types::messages::EmojiGameDiceInfo) -> Self { Self::EmojiGameDiceInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiGameOutcome {
    EmojiGameOutcome(Box<crate::types::messages::EmojiGameOutcome>),
}
impl crate::Serializable for EmojiGameOutcome {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiGameOutcome(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiGameOutcome {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xda2ad647 => Ok(Self::EmojiGameOutcome(Box::new(<crate::types::messages::EmojiGameOutcome>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::EmojiGameOutcome> for EmojiGameOutcome {
    fn from(v: crate::types::messages::EmojiGameOutcome) -> Self { Self::EmojiGameOutcome(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiGroups {
    EmojiGroupsNotModified,
    EmojiGroups(Box<crate::types::messages::EmojiGroups>),
}
impl crate::Serializable for EmojiGroups {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiGroupsNotModified => 0x6fb4ad87u32.serialize(buf),
            Self::EmojiGroups(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiGroups {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6fb4ad87 => Ok(Self::EmojiGroupsNotModified),
            0x881fb94b => Ok(Self::EmojiGroups(Box::new(<crate::types::messages::EmojiGroups>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::EmojiGroupsNotModified> for EmojiGroups {
    fn from(_: crate::types::messages::EmojiGroupsNotModified) -> Self { Self::EmojiGroupsNotModified }
}
impl From<crate::types::messages::EmojiGroups> for EmojiGroups {
    fn from(v: crate::types::messages::EmojiGroups) -> Self { Self::EmojiGroups(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedChatInvite {
    ExportedChatInvite(Box<crate::types::messages::ExportedChatInvite>),
    ExportedChatInviteReplaced(Box<crate::types::messages::ExportedChatInviteReplaced>),
}
impl crate::Serializable for ExportedChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedChatInvite(v) => v.serialize(buf),
            Self::ExportedChatInviteReplaced(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedChatInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1871be50 => Ok(Self::ExportedChatInvite(Box::new(<crate::types::messages::ExportedChatInvite>::deserialize(buf)?))),
            0x222600ef => Ok(Self::ExportedChatInviteReplaced(Box::new(<crate::types::messages::ExportedChatInviteReplaced>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ExportedChatInvite> for ExportedChatInvite {
    fn from(v: crate::types::messages::ExportedChatInvite) -> Self { Self::ExportedChatInvite(Box::new(v)) }
}
impl From<crate::types::messages::ExportedChatInviteReplaced> for ExportedChatInvite {
    fn from(v: crate::types::messages::ExportedChatInviteReplaced) -> Self { Self::ExportedChatInviteReplaced(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedChatInvites {
    ExportedChatInvites(Box<crate::types::messages::ExportedChatInvites>),
}
impl crate::Serializable for ExportedChatInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedChatInvites(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedChatInvites {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbdc62dcc => Ok(Self::ExportedChatInvites(Box::new(<crate::types::messages::ExportedChatInvites>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ExportedChatInvites> for ExportedChatInvites {
    fn from(v: crate::types::messages::ExportedChatInvites) -> Self { Self::ExportedChatInvites(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FavedStickers {
    FavedStickersNotModified,
    FavedStickers(Box<crate::types::messages::FavedStickers>),
}
impl crate::Serializable for FavedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FavedStickersNotModified => 0x9e8fa6d3u32.serialize(buf),
            Self::FavedStickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FavedStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9e8fa6d3 => Ok(Self::FavedStickersNotModified),
            0x2cb51097 => Ok(Self::FavedStickers(Box::new(<crate::types::messages::FavedStickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::FavedStickersNotModified> for FavedStickers {
    fn from(_: crate::types::messages::FavedStickersNotModified) -> Self { Self::FavedStickersNotModified }
}
impl From<crate::types::messages::FavedStickers> for FavedStickers {
    fn from(v: crate::types::messages::FavedStickers) -> Self { Self::FavedStickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeaturedStickers {
    FeaturedStickersNotModified(Box<crate::types::messages::FeaturedStickersNotModified>),
    FeaturedStickers(Box<crate::types::messages::FeaturedStickers>),
}
impl crate::Serializable for FeaturedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FeaturedStickersNotModified(v) => v.serialize(buf),
            Self::FeaturedStickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FeaturedStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc6dc0c66 => Ok(Self::FeaturedStickersNotModified(Box::new(<crate::types::messages::FeaturedStickersNotModified>::deserialize(buf)?))),
            0xbe382906 => Ok(Self::FeaturedStickers(Box::new(<crate::types::messages::FeaturedStickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::FeaturedStickersNotModified> for FeaturedStickers {
    fn from(v: crate::types::messages::FeaturedStickersNotModified) -> Self { Self::FeaturedStickersNotModified(Box::new(v)) }
}
impl From<crate::types::messages::FeaturedStickers> for FeaturedStickers {
    fn from(v: crate::types::messages::FeaturedStickers) -> Self { Self::FeaturedStickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ForumTopics {
    ForumTopics(Box<crate::types::messages::ForumTopics>),
}
impl crate::Serializable for ForumTopics {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ForumTopics(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ForumTopics {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa9ce6e95 => Ok(Self::ForumTopics(Box::new(<crate::types::messages::ForumTopics>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ForumTopics> for ForumTopics {
    fn from(v: crate::types::messages::ForumTopics) -> Self { Self::ForumTopics(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FoundStickerSets {
    FoundStickerSetsNotModified,
    FoundStickerSets(Box<crate::types::messages::FoundStickerSets>),
}
impl crate::Serializable for FoundStickerSets {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FoundStickerSetsNotModified => 0x0d54b65du32.serialize(buf),
            Self::FoundStickerSets(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FoundStickerSets {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0d54b65d => Ok(Self::FoundStickerSetsNotModified),
            0x8af09dd2 => Ok(Self::FoundStickerSets(Box::new(<crate::types::messages::FoundStickerSets>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::FoundStickerSetsNotModified> for FoundStickerSets {
    fn from(_: crate::types::messages::FoundStickerSetsNotModified) -> Self { Self::FoundStickerSetsNotModified }
}
impl From<crate::types::messages::FoundStickerSets> for FoundStickerSets {
    fn from(v: crate::types::messages::FoundStickerSets) -> Self { Self::FoundStickerSets(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FoundStickers {
    FoundStickersNotModified(Box<crate::types::messages::FoundStickersNotModified>),
    FoundStickers(Box<crate::types::messages::FoundStickers>),
}
impl crate::Serializable for FoundStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FoundStickersNotModified(v) => v.serialize(buf),
            Self::FoundStickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FoundStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6010c534 => Ok(Self::FoundStickersNotModified(Box::new(<crate::types::messages::FoundStickersNotModified>::deserialize(buf)?))),
            0x82c9e290 => Ok(Self::FoundStickers(Box::new(<crate::types::messages::FoundStickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::FoundStickersNotModified> for FoundStickers {
    fn from(v: crate::types::messages::FoundStickersNotModified) -> Self { Self::FoundStickersNotModified(Box::new(v)) }
}
impl From<crate::types::messages::FoundStickers> for FoundStickers {
    fn from(v: crate::types::messages::FoundStickers) -> Self { Self::FoundStickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HighScores {
    HighScores(Box<crate::types::messages::HighScores>),
}
impl crate::Serializable for HighScores {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::HighScores(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for HighScores {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9a3bfd99 => Ok(Self::HighScores(Box::new(<crate::types::messages::HighScores>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::HighScores> for HighScores {
    fn from(v: crate::types::messages::HighScores) -> Self { Self::HighScores(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HistoryImport {
    HistoryImport(Box<crate::types::messages::HistoryImport>),
}
impl crate::Serializable for HistoryImport {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::HistoryImport(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for HistoryImport {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1662af0b => Ok(Self::HistoryImport(Box::new(<crate::types::messages::HistoryImport>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::HistoryImport> for HistoryImport {
    fn from(v: crate::types::messages::HistoryImport) -> Self { Self::HistoryImport(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HistoryImportParsed {
    HistoryImportParsed(Box<crate::types::messages::HistoryImportParsed>),
}
impl crate::Serializable for HistoryImportParsed {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::HistoryImportParsed(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for HistoryImportParsed {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5e0fb7b9 => Ok(Self::HistoryImportParsed(Box::new(<crate::types::messages::HistoryImportParsed>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::HistoryImportParsed> for HistoryImportParsed {
    fn from(v: crate::types::messages::HistoryImportParsed) -> Self { Self::HistoryImportParsed(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InactiveChats {
    InactiveChats(Box<crate::types::messages::InactiveChats>),
}
impl crate::Serializable for InactiveChats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InactiveChats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InactiveChats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa927fec5 => Ok(Self::InactiveChats(Box::new(<crate::types::messages::InactiveChats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::InactiveChats> for InactiveChats {
    fn from(v: crate::types::messages::InactiveChats) -> Self { Self::InactiveChats(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InvitedUsers {
    InvitedUsers(Box<crate::types::messages::InvitedUsers>),
}
impl crate::Serializable for InvitedUsers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InvitedUsers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InvitedUsers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7f5defa6 => Ok(Self::InvitedUsers(Box::new(<crate::types::messages::InvitedUsers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::InvitedUsers> for InvitedUsers {
    fn from(v: crate::types::messages::InvitedUsers) -> Self { Self::InvitedUsers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageEditData {
    MessageEditData(Box<crate::types::messages::MessageEditData>),
}
impl crate::Serializable for MessageEditData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageEditData(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageEditData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x26b5dde6 => Ok(Self::MessageEditData(Box::new(<crate::types::messages::MessageEditData>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::MessageEditData> for MessageEditData {
    fn from(v: crate::types::messages::MessageEditData) -> Self { Self::MessageEditData(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageReactionsList {
    MessageReactionsList(Box<crate::types::messages::MessageReactionsList>),
}
impl crate::Serializable for MessageReactionsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageReactionsList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageReactionsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x31bd492d => Ok(Self::MessageReactionsList(Box::new(<crate::types::messages::MessageReactionsList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::MessageReactionsList> for MessageReactionsList {
    fn from(v: crate::types::messages::MessageReactionsList) -> Self { Self::MessageReactionsList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageViews {
    MessageViews(Box<crate::types::messages::MessageViews>),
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
            0xb6c4f543 => Ok(Self::MessageViews(Box::new(<crate::types::messages::MessageViews>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::MessageViews> for MessageViews {
    fn from(v: crate::types::messages::MessageViews) -> Self { Self::MessageViews(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Messages {
    Messages(Box<crate::types::messages::Messages>),
    MessagesSlice(Box<crate::types::messages::MessagesSlice>),
    ChannelMessages(Box<crate::types::messages::ChannelMessages>),
    MessagesNotModified(Box<crate::types::messages::MessagesNotModified>),
}
impl crate::Serializable for Messages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Messages(v) => v.serialize(buf),
            Self::MessagesSlice(v) => v.serialize(buf),
            Self::ChannelMessages(v) => v.serialize(buf),
            Self::MessagesNotModified(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Messages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1d73e7ea => Ok(Self::Messages(Box::new(<crate::types::messages::Messages>::deserialize(buf)?))),
            0x5f206716 => Ok(Self::MessagesSlice(Box::new(<crate::types::messages::MessagesSlice>::deserialize(buf)?))),
            0xc776ba4e => Ok(Self::ChannelMessages(Box::new(<crate::types::messages::ChannelMessages>::deserialize(buf)?))),
            0x74535f21 => Ok(Self::MessagesNotModified(Box::new(<crate::types::messages::MessagesNotModified>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::Messages> for Messages {
    fn from(v: crate::types::messages::Messages) -> Self { Self::Messages(Box::new(v)) }
}
impl From<crate::types::messages::MessagesSlice> for Messages {
    fn from(v: crate::types::messages::MessagesSlice) -> Self { Self::MessagesSlice(Box::new(v)) }
}
impl From<crate::types::messages::ChannelMessages> for Messages {
    fn from(v: crate::types::messages::ChannelMessages) -> Self { Self::ChannelMessages(Box::new(v)) }
}
impl From<crate::types::messages::MessagesNotModified> for Messages {
    fn from(v: crate::types::messages::MessagesNotModified) -> Self { Self::MessagesNotModified(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MyStickers {
    MyStickers(Box<crate::types::messages::MyStickers>),
}
impl crate::Serializable for MyStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MyStickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MyStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfaff629d => Ok(Self::MyStickers(Box::new(<crate::types::messages::MyStickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::MyStickers> for MyStickers {
    fn from(v: crate::types::messages::MyStickers) -> Self { Self::MyStickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerDialogs {
    PeerDialogs(Box<crate::types::messages::PeerDialogs>),
}
impl crate::Serializable for PeerDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerDialogs(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerDialogs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xa749f3e5 => Ok(Self::PeerDialogs(Box::new(<crate::types::messages::PeerDialogs>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::PeerDialogs> for PeerDialogs {
    fn from(v: crate::types::messages::PeerDialogs) -> Self { Self::PeerDialogs(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerSettings {
    PeerSettings(Box<crate::types::messages::PeerSettings>),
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
            0x6880b94d => Ok(Self::PeerSettings(Box::new(<crate::types::messages::PeerSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::PeerSettings> for PeerSettings {
    fn from(v: crate::types::messages::PeerSettings) -> Self { Self::PeerSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PreparedInlineMessage {
    PreparedInlineMessage(Box<crate::types::messages::PreparedInlineMessage>),
}
impl crate::Serializable for PreparedInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PreparedInlineMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PreparedInlineMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xff57708d => Ok(Self::PreparedInlineMessage(Box::new(<crate::types::messages::PreparedInlineMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::PreparedInlineMessage> for PreparedInlineMessage {
    fn from(v: crate::types::messages::PreparedInlineMessage) -> Self { Self::PreparedInlineMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum QuickReplies {
    QuickReplies(Box<crate::types::messages::QuickReplies>),
    QuickRepliesNotModified,
}
impl crate::Serializable for QuickReplies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::QuickReplies(v) => v.serialize(buf),
            Self::QuickRepliesNotModified => 0x5f91eb5bu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for QuickReplies {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc68d6695 => Ok(Self::QuickReplies(Box::new(<crate::types::messages::QuickReplies>::deserialize(buf)?))),
            0x5f91eb5b => Ok(Self::QuickRepliesNotModified),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::QuickReplies> for QuickReplies {
    fn from(v: crate::types::messages::QuickReplies) -> Self { Self::QuickReplies(Box::new(v)) }
}
impl From<crate::types::messages::QuickRepliesNotModified> for QuickReplies {
    fn from(_: crate::types::messages::QuickRepliesNotModified) -> Self { Self::QuickRepliesNotModified }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reactions {
    ReactionsNotModified,
    Reactions(Box<crate::types::messages::Reactions>),
}
impl crate::Serializable for Reactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ReactionsNotModified => 0xb06fdbdfu32.serialize(buf),
            Self::Reactions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Reactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb06fdbdf => Ok(Self::ReactionsNotModified),
            0xeafdf716 => Ok(Self::Reactions(Box::new(<crate::types::messages::Reactions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::ReactionsNotModified> for Reactions {
    fn from(_: crate::types::messages::ReactionsNotModified) -> Self { Self::ReactionsNotModified }
}
impl From<crate::types::messages::Reactions> for Reactions {
    fn from(v: crate::types::messages::Reactions) -> Self { Self::Reactions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecentStickers {
    RecentStickersNotModified,
    RecentStickers(Box<crate::types::messages::RecentStickers>),
}
impl crate::Serializable for RecentStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::RecentStickersNotModified => 0x0b17f890u32.serialize(buf),
            Self::RecentStickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for RecentStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0b17f890 => Ok(Self::RecentStickersNotModified),
            0x88d37c56 => Ok(Self::RecentStickers(Box::new(<crate::types::messages::RecentStickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::RecentStickersNotModified> for RecentStickers {
    fn from(_: crate::types::messages::RecentStickersNotModified) -> Self { Self::RecentStickersNotModified }
}
impl From<crate::types::messages::RecentStickers> for RecentStickers {
    fn from(v: crate::types::messages::RecentStickers) -> Self { Self::RecentStickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedDialogs {
    SavedDialogs(Box<crate::types::messages::SavedDialogs>),
    SavedDialogsSlice(Box<crate::types::messages::SavedDialogsSlice>),
    SavedDialogsNotModified(Box<crate::types::messages::SavedDialogsNotModified>),
}
impl crate::Serializable for SavedDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedDialogs(v) => v.serialize(buf),
            Self::SavedDialogsSlice(v) => v.serialize(buf),
            Self::SavedDialogsNotModified(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedDialogs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf83ae221 => Ok(Self::SavedDialogs(Box::new(<crate::types::messages::SavedDialogs>::deserialize(buf)?))),
            0x44ba9dd9 => Ok(Self::SavedDialogsSlice(Box::new(<crate::types::messages::SavedDialogsSlice>::deserialize(buf)?))),
            0xc01f6fe8 => Ok(Self::SavedDialogsNotModified(Box::new(<crate::types::messages::SavedDialogsNotModified>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SavedDialogs> for SavedDialogs {
    fn from(v: crate::types::messages::SavedDialogs) -> Self { Self::SavedDialogs(Box::new(v)) }
}
impl From<crate::types::messages::SavedDialogsSlice> for SavedDialogs {
    fn from(v: crate::types::messages::SavedDialogsSlice) -> Self { Self::SavedDialogsSlice(Box::new(v)) }
}
impl From<crate::types::messages::SavedDialogsNotModified> for SavedDialogs {
    fn from(v: crate::types::messages::SavedDialogsNotModified) -> Self { Self::SavedDialogsNotModified(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedGifs {
    SavedGifsNotModified,
    SavedGifs(Box<crate::types::messages::SavedGifs>),
}
impl crate::Serializable for SavedGifs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedGifsNotModified => 0xe8025ca2u32.serialize(buf),
            Self::SavedGifs(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedGifs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe8025ca2 => Ok(Self::SavedGifsNotModified),
            0x84a02a0d => Ok(Self::SavedGifs(Box::new(<crate::types::messages::SavedGifs>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SavedGifsNotModified> for SavedGifs {
    fn from(_: crate::types::messages::SavedGifsNotModified) -> Self { Self::SavedGifsNotModified }
}
impl From<crate::types::messages::SavedGifs> for SavedGifs {
    fn from(v: crate::types::messages::SavedGifs) -> Self { Self::SavedGifs(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedReactionTags {
    SavedReactionTagsNotModified,
    SavedReactionTags(Box<crate::types::messages::SavedReactionTags>),
}
impl crate::Serializable for SavedReactionTags {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedReactionTagsNotModified => 0x889b59efu32.serialize(buf),
            Self::SavedReactionTags(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedReactionTags {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x889b59ef => Ok(Self::SavedReactionTagsNotModified),
            0x3259950a => Ok(Self::SavedReactionTags(Box::new(<crate::types::messages::SavedReactionTags>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SavedReactionTagsNotModified> for SavedReactionTags {
    fn from(_: crate::types::messages::SavedReactionTagsNotModified) -> Self { Self::SavedReactionTagsNotModified }
}
impl From<crate::types::messages::SavedReactionTags> for SavedReactionTags {
    fn from(v: crate::types::messages::SavedReactionTags) -> Self { Self::SavedReactionTags(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SearchCounter {
    SearchCounter(Box<crate::types::messages::SearchCounter>),
}
impl crate::Serializable for SearchCounter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SearchCounter(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SearchCounter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe844ebff => Ok(Self::SearchCounter(Box::new(<crate::types::messages::SearchCounter>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SearchCounter> for SearchCounter {
    fn from(v: crate::types::messages::SearchCounter) -> Self { Self::SearchCounter(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SearchResultsCalendar {
    SearchResultsCalendar(Box<crate::types::messages::SearchResultsCalendar>),
}
impl crate::Serializable for SearchResultsCalendar {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SearchResultsCalendar(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SearchResultsCalendar {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x147ee23c => Ok(Self::SearchResultsCalendar(Box::new(<crate::types::messages::SearchResultsCalendar>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SearchResultsCalendar> for SearchResultsCalendar {
    fn from(v: crate::types::messages::SearchResultsCalendar) -> Self { Self::SearchResultsCalendar(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SearchResultsPositions {
    SearchResultsPositions(Box<crate::types::messages::SearchResultsPositions>),
}
impl crate::Serializable for SearchResultsPositions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SearchResultsPositions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SearchResultsPositions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x53b22baf => Ok(Self::SearchResultsPositions(Box::new(<crate::types::messages::SearchResultsPositions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SearchResultsPositions> for SearchResultsPositions {
    fn from(v: crate::types::messages::SearchResultsPositions) -> Self { Self::SearchResultsPositions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SentEncryptedMessage {
    SentEncryptedMessage(Box<crate::types::messages::SentEncryptedMessage>),
    SentEncryptedFile(Box<crate::types::messages::SentEncryptedFile>),
}
impl crate::Serializable for SentEncryptedMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SentEncryptedMessage(v) => v.serialize(buf),
            Self::SentEncryptedFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SentEncryptedMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x560f8935 => Ok(Self::SentEncryptedMessage(Box::new(<crate::types::messages::SentEncryptedMessage>::deserialize(buf)?))),
            0x9493ff32 => Ok(Self::SentEncryptedFile(Box::new(<crate::types::messages::SentEncryptedFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SentEncryptedMessage> for SentEncryptedMessage {
    fn from(v: crate::types::messages::SentEncryptedMessage) -> Self { Self::SentEncryptedMessage(Box::new(v)) }
}
impl From<crate::types::messages::SentEncryptedFile> for SentEncryptedMessage {
    fn from(v: crate::types::messages::SentEncryptedFile) -> Self { Self::SentEncryptedFile(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SponsoredMessages {
    SponsoredMessages(Box<crate::types::messages::SponsoredMessages>),
    SponsoredMessagesEmpty,
}
impl crate::Serializable for SponsoredMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SponsoredMessages(v) => v.serialize(buf),
            Self::SponsoredMessagesEmpty => 0x1839490fu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for SponsoredMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9aa4ce9f => Ok(Self::SponsoredMessages(Box::new(<crate::types::messages::SponsoredMessages>::deserialize(buf)?))),
            0x1839490f => Ok(Self::SponsoredMessagesEmpty),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::SponsoredMessages> for SponsoredMessages {
    fn from(v: crate::types::messages::SponsoredMessages) -> Self { Self::SponsoredMessages(Box::new(v)) }
}
impl From<crate::types::messages::SponsoredMessagesEmpty> for SponsoredMessages {
    fn from(_: crate::types::messages::SponsoredMessagesEmpty) -> Self { Self::SponsoredMessagesEmpty }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StickerSet {
    StickerSet(Box<crate::types::messages::StickerSet>),
    StickerSetNotModified,
}
impl crate::Serializable for StickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StickerSet(v) => v.serialize(buf),
            Self::StickerSetNotModified => 0xd3f924ebu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for StickerSet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6e153f16 => Ok(Self::StickerSet(Box::new(<crate::types::messages::StickerSet>::deserialize(buf)?))),
            0xd3f924eb => Ok(Self::StickerSetNotModified),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::StickerSet> for StickerSet {
    fn from(v: crate::types::messages::StickerSet) -> Self { Self::StickerSet(Box::new(v)) }
}
impl From<crate::types::messages::StickerSetNotModified> for StickerSet {
    fn from(_: crate::types::messages::StickerSetNotModified) -> Self { Self::StickerSetNotModified }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StickerSetInstallResult {
    StickerSetInstallResultSuccess,
    StickerSetInstallResultArchive(Box<crate::types::messages::StickerSetInstallResultArchive>),
}
impl crate::Serializable for StickerSetInstallResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StickerSetInstallResultSuccess => 0x38641628u32.serialize(buf),
            Self::StickerSetInstallResultArchive(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StickerSetInstallResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x38641628 => Ok(Self::StickerSetInstallResultSuccess),
            0x35e410a8 => Ok(Self::StickerSetInstallResultArchive(Box::new(<crate::types::messages::StickerSetInstallResultArchive>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::StickerSetInstallResultSuccess> for StickerSetInstallResult {
    fn from(_: crate::types::messages::StickerSetInstallResultSuccess) -> Self { Self::StickerSetInstallResultSuccess }
}
impl From<crate::types::messages::StickerSetInstallResultArchive> for StickerSetInstallResult {
    fn from(v: crate::types::messages::StickerSetInstallResultArchive) -> Self { Self::StickerSetInstallResultArchive(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stickers {
    StickersNotModified,
    Stickers(Box<crate::types::messages::Stickers>),
}
impl crate::Serializable for Stickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StickersNotModified => 0xf1749a22u32.serialize(buf),
            Self::Stickers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Stickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf1749a22 => Ok(Self::StickersNotModified),
            0x30a6ec7e => Ok(Self::Stickers(Box::new(<crate::types::messages::Stickers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::StickersNotModified> for Stickers {
    fn from(_: crate::types::messages::StickersNotModified) -> Self { Self::StickersNotModified }
}
impl From<crate::types::messages::Stickers> for Stickers {
    fn from(v: crate::types::messages::Stickers) -> Self { Self::Stickers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TranscribedAudio {
    TranscribedAudio(Box<crate::types::messages::TranscribedAudio>),
}
impl crate::Serializable for TranscribedAudio {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TranscribedAudio(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TranscribedAudio {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcfb9d957 => Ok(Self::TranscribedAudio(Box::new(<crate::types::messages::TranscribedAudio>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::TranscribedAudio> for TranscribedAudio {
    fn from(v: crate::types::messages::TranscribedAudio) -> Self { Self::TranscribedAudio(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TranslatedRichMessage {
    TranslatedRichMessage(Box<crate::types::messages::TranslatedRichMessage>),
}
impl crate::Serializable for TranslatedRichMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TranslatedRichMessage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TranslatedRichMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4203998f => Ok(Self::TranslatedRichMessage(Box::new(<crate::types::messages::TranslatedRichMessage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::TranslatedRichMessage> for TranslatedRichMessage {
    fn from(v: crate::types::messages::TranslatedRichMessage) -> Self { Self::TranslatedRichMessage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TranslatedText {
    TranslateResult(Box<crate::types::messages::TranslateResult>),
}
impl crate::Serializable for TranslatedText {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TranslateResult(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TranslatedText {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x33db32f8 => Ok(Self::TranslateResult(Box::new(<crate::types::messages::TranslateResult>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::TranslateResult> for TranslatedText {
    fn from(v: crate::types::messages::TranslateResult) -> Self { Self::TranslateResult(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum VotesList {
    VotesList(Box<crate::types::messages::VotesList>),
}
impl crate::Serializable for VotesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::VotesList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for VotesList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4899484e => Ok(Self::VotesList(Box::new(<crate::types::messages::VotesList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::VotesList> for VotesList {
    fn from(v: crate::types::messages::VotesList) -> Self { Self::VotesList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebPage {
    WebPage(Box<crate::types::messages::WebPage>),
}
impl crate::Serializable for WebPage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebPage(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebPage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfd5e12bd => Ok(Self::WebPage(Box::new(<crate::types::messages::WebPage>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::WebPage> for WebPage {
    fn from(v: crate::types::messages::WebPage) -> Self { Self::WebPage(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebPagePreview {
    WebPagePreview(Box<crate::types::messages::WebPagePreview>),
}
impl crate::Serializable for WebPagePreview {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebPagePreview(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebPagePreview {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8c9a88ac => Ok(Self::WebPagePreview(Box::new(<crate::types::messages::WebPagePreview>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::WebPagePreview> for WebPagePreview {
    fn from(v: crate::types::messages::WebPagePreview) -> Self { Self::WebPagePreview(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WidgetPublicData {
    WidgetPublicDataNotModified(Box<crate::types::messages::WidgetPublicDataNotModified>),
    WidgetPublicData(Box<crate::types::messages::WidgetPublicData>),
}
impl crate::Serializable for WidgetPublicData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WidgetPublicDataNotModified(v) => v.serialize(buf),
            Self::WidgetPublicData(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WidgetPublicData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb9196e57 => Ok(Self::WidgetPublicDataNotModified(Box::new(<crate::types::messages::WidgetPublicDataNotModified>::deserialize(buf)?))),
            0x04493bff => Ok(Self::WidgetPublicData(Box::new(<crate::types::messages::WidgetPublicData>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::messages::WidgetPublicDataNotModified> for WidgetPublicData {
    fn from(v: crate::types::messages::WidgetPublicDataNotModified) -> Self { Self::WidgetPublicDataNotModified(Box::new(v)) }
}
impl From<crate::types::messages::WidgetPublicData> for WidgetPublicData {
    fn from(v: crate::types::messages::WidgetPublicData) -> Self { Self::WidgetPublicData(Box::new(v)) }
}

