#[derive(Clone, Debug, PartialEq)]
pub enum AuthorizationForm {
    AuthorizationForm(Box<crate::types::account::AuthorizationForm>),
}
impl crate::Serializable for AuthorizationForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AuthorizationForm(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AuthorizationForm {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xad2e1cd8 => Ok(Self::AuthorizationForm(Box::new(<crate::types::account::AuthorizationForm>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::AuthorizationForm> for AuthorizationForm {
    fn from(v: crate::types::account::AuthorizationForm) -> Self { Self::AuthorizationForm(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Authorizations {
    Authorizations(Box<crate::types::account::Authorizations>),
}
impl crate::Serializable for Authorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Authorizations(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Authorizations {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4bff8ea0 => Ok(Self::Authorizations(Box::new(<crate::types::account::Authorizations>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::Authorizations> for Authorizations {
    fn from(v: crate::types::account::Authorizations) -> Self { Self::Authorizations(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AutoDownloadSettings {
    AutoDownloadSettings(Box<crate::types::account::AutoDownloadSettings>),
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
            0x63cacf26 => Ok(Self::AutoDownloadSettings(Box::new(<crate::types::account::AutoDownloadSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::AutoDownloadSettings> for AutoDownloadSettings {
    fn from(v: crate::types::account::AutoDownloadSettings) -> Self { Self::AutoDownloadSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AutoSaveSettings {
    AutoSaveSettings(Box<crate::types::account::AutoSaveSettings>),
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
            0x4c3e069d => Ok(Self::AutoSaveSettings(Box::new(<crate::types::account::AutoSaveSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::AutoSaveSettings> for AutoSaveSettings {
    fn from(v: crate::types::account::AutoSaveSettings) -> Self { Self::AutoSaveSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BusinessChatLinks {
    BusinessChatLinks(Box<crate::types::account::BusinessChatLinks>),
}
impl crate::Serializable for BusinessChatLinks {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BusinessChatLinks(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BusinessChatLinks {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xec43a2d1 => Ok(Self::BusinessChatLinks(Box::new(<crate::types::account::BusinessChatLinks>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::BusinessChatLinks> for BusinessChatLinks {
    fn from(v: crate::types::account::BusinessChatLinks) -> Self { Self::BusinessChatLinks(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatThemes {
    ChatThemesNotModified,
    ChatThemes(Box<crate::types::account::ChatThemes>),
}
impl crate::Serializable for ChatThemes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatThemesNotModified => 0xe011e1c4u32.serialize(buf),
            Self::ChatThemes(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatThemes {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe011e1c4 => Ok(Self::ChatThemesNotModified),
            0xbe098173 => Ok(Self::ChatThemes(Box::new(<crate::types::account::ChatThemes>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::ChatThemesNotModified> for ChatThemes {
    fn from(_: crate::types::account::ChatThemesNotModified) -> Self { Self::ChatThemesNotModified }
}
impl From<crate::types::account::ChatThemes> for ChatThemes {
    fn from(v: crate::types::account::ChatThemes) -> Self { Self::ChatThemes(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConnectedBots {
    ConnectedBots(Box<crate::types::account::ConnectedBots>),
}
impl crate::Serializable for ConnectedBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ConnectedBots(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ConnectedBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x17d7f87b => Ok(Self::ConnectedBots(Box::new(<crate::types::account::ConnectedBots>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::ConnectedBots> for ConnectedBots {
    fn from(v: crate::types::account::ConnectedBots) -> Self { Self::ConnectedBots(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContentSettings {
    ContentSettings(Box<crate::types::account::ContentSettings>),
}
impl crate::Serializable for ContentSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ContentSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ContentSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x57e28221 => Ok(Self::ContentSettings(Box::new(<crate::types::account::ContentSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::ContentSettings> for ContentSettings {
    fn from(v: crate::types::account::ContentSettings) -> Self { Self::ContentSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmailVerified {
    EmailVerified(Box<crate::types::account::EmailVerified>),
    EmailVerifiedLogin(Box<crate::types::account::EmailVerifiedLogin>),
}
impl crate::Serializable for EmailVerified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmailVerified(v) => v.serialize(buf),
            Self::EmailVerifiedLogin(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmailVerified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2b96cd1b => Ok(Self::EmailVerified(Box::new(<crate::types::account::EmailVerified>::deserialize(buf)?))),
            0xe1bb0d61 => Ok(Self::EmailVerifiedLogin(Box::new(<crate::types::account::EmailVerifiedLogin>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::EmailVerified> for EmailVerified {
    fn from(v: crate::types::account::EmailVerified) -> Self { Self::EmailVerified(Box::new(v)) }
}
impl From<crate::types::account::EmailVerifiedLogin> for EmailVerified {
    fn from(v: crate::types::account::EmailVerifiedLogin) -> Self { Self::EmailVerifiedLogin(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiStatuses {
    EmojiStatusesNotModified,
    EmojiStatuses(Box<crate::types::account::EmojiStatuses>),
}
impl crate::Serializable for EmojiStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::EmojiStatusesNotModified => 0xd08ce645u32.serialize(buf),
            Self::EmojiStatuses(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for EmojiStatuses {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd08ce645 => Ok(Self::EmojiStatusesNotModified),
            0x90c467d1 => Ok(Self::EmojiStatuses(Box::new(<crate::types::account::EmojiStatuses>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::EmojiStatusesNotModified> for EmojiStatuses {
    fn from(_: crate::types::account::EmojiStatusesNotModified) -> Self { Self::EmojiStatusesNotModified }
}
impl From<crate::types::account::EmojiStatuses> for EmojiStatuses {
    fn from(v: crate::types::account::EmojiStatuses) -> Self { Self::EmojiStatuses(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaidMessagesRevenue {
    PaidMessagesRevenue(Box<crate::types::account::PaidMessagesRevenue>),
}
impl crate::Serializable for PaidMessagesRevenue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PaidMessagesRevenue(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PaidMessagesRevenue {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1e109708 => Ok(Self::PaidMessagesRevenue(Box::new(<crate::types::account::PaidMessagesRevenue>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::PaidMessagesRevenue> for PaidMessagesRevenue {
    fn from(v: crate::types::account::PaidMessagesRevenue) -> Self { Self::PaidMessagesRevenue(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PasskeyRegistrationOptions {
    PasskeyRegistrationOptions(Box<crate::types::account::PasskeyRegistrationOptions>),
}
impl crate::Serializable for PasskeyRegistrationOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PasskeyRegistrationOptions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PasskeyRegistrationOptions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe16b5ce1 => Ok(Self::PasskeyRegistrationOptions(Box::new(<crate::types::account::PasskeyRegistrationOptions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::PasskeyRegistrationOptions> for PasskeyRegistrationOptions {
    fn from(v: crate::types::account::PasskeyRegistrationOptions) -> Self { Self::PasskeyRegistrationOptions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Passkeys {
    Passkeys(Box<crate::types::account::Passkeys>),
}
impl crate::Serializable for Passkeys {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Passkeys(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Passkeys {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf8e0aa1c => Ok(Self::Passkeys(Box::new(<crate::types::account::Passkeys>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::Passkeys> for Passkeys {
    fn from(v: crate::types::account::Passkeys) -> Self { Self::Passkeys(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Password {
    Password(Box<crate::types::account::Password>),
}
impl crate::Serializable for Password {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Password(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Password {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x957b50fb => Ok(Self::Password(Box::new(<crate::types::account::Password>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::Password> for Password {
    fn from(v: crate::types::account::Password) -> Self { Self::Password(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PasswordInputSettings {
    PasswordInputSettings(Box<crate::types::account::PasswordInputSettings>),
}
impl crate::Serializable for PasswordInputSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PasswordInputSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PasswordInputSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc23727c9 => Ok(Self::PasswordInputSettings(Box::new(<crate::types::account::PasswordInputSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::PasswordInputSettings> for PasswordInputSettings {
    fn from(v: crate::types::account::PasswordInputSettings) -> Self { Self::PasswordInputSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PasswordSettings {
    PasswordSettings(Box<crate::types::account::PasswordSettings>),
}
impl crate::Serializable for PasswordSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PasswordSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PasswordSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9a5c33e5 => Ok(Self::PasswordSettings(Box::new(<crate::types::account::PasswordSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::PasswordSettings> for PasswordSettings {
    fn from(v: crate::types::account::PasswordSettings) -> Self { Self::PasswordSettings(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrivacyRules {
    PrivacyRules(Box<crate::types::account::PrivacyRules>),
}
impl crate::Serializable for PrivacyRules {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PrivacyRules(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PrivacyRules {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x50a04e45 => Ok(Self::PrivacyRules(Box::new(<crate::types::account::PrivacyRules>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::PrivacyRules> for PrivacyRules {
    fn from(v: crate::types::account::PrivacyRules) -> Self { Self::PrivacyRules(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResetPasswordResult {
    ResetPasswordFailedWait(Box<crate::types::account::ResetPasswordFailedWait>),
    ResetPasswordRequestedWait(Box<crate::types::account::ResetPasswordRequestedWait>),
    ResetPasswordOk,
}
impl crate::Serializable for ResetPasswordResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ResetPasswordFailedWait(v) => v.serialize(buf),
            Self::ResetPasswordRequestedWait(v) => v.serialize(buf),
            Self::ResetPasswordOk => 0xe926d63eu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for ResetPasswordResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe3779861 => Ok(Self::ResetPasswordFailedWait(Box::new(<crate::types::account::ResetPasswordFailedWait>::deserialize(buf)?))),
            0xe9effc7d => Ok(Self::ResetPasswordRequestedWait(Box::new(<crate::types::account::ResetPasswordRequestedWait>::deserialize(buf)?))),
            0xe926d63e => Ok(Self::ResetPasswordOk),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::ResetPasswordFailedWait> for ResetPasswordResult {
    fn from(v: crate::types::account::ResetPasswordFailedWait) -> Self { Self::ResetPasswordFailedWait(Box::new(v)) }
}
impl From<crate::types::account::ResetPasswordRequestedWait> for ResetPasswordResult {
    fn from(v: crate::types::account::ResetPasswordRequestedWait) -> Self { Self::ResetPasswordRequestedWait(Box::new(v)) }
}
impl From<crate::types::account::ResetPasswordOk> for ResetPasswordResult {
    fn from(_: crate::types::account::ResetPasswordOk) -> Self { Self::ResetPasswordOk }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResolvedBusinessChatLinks {
    ResolvedBusinessChatLinks(Box<crate::types::account::ResolvedBusinessChatLinks>),
}
impl crate::Serializable for ResolvedBusinessChatLinks {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ResolvedBusinessChatLinks(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ResolvedBusinessChatLinks {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9a23af21 => Ok(Self::ResolvedBusinessChatLinks(Box::new(<crate::types::account::ResolvedBusinessChatLinks>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::ResolvedBusinessChatLinks> for ResolvedBusinessChatLinks {
    fn from(v: crate::types::account::ResolvedBusinessChatLinks) -> Self { Self::ResolvedBusinessChatLinks(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedMusicIds {
    SavedMusicIdsNotModified,
    SavedMusicIds(Box<crate::types::account::SavedMusicIds>),
}
impl crate::Serializable for SavedMusicIds {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedMusicIdsNotModified => 0x4fc81d6eu32.serialize(buf),
            Self::SavedMusicIds(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedMusicIds {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4fc81d6e => Ok(Self::SavedMusicIdsNotModified),
            0x998d6636 => Ok(Self::SavedMusicIds(Box::new(<crate::types::account::SavedMusicIds>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::SavedMusicIdsNotModified> for SavedMusicIds {
    fn from(_: crate::types::account::SavedMusicIdsNotModified) -> Self { Self::SavedMusicIdsNotModified }
}
impl From<crate::types::account::SavedMusicIds> for SavedMusicIds {
    fn from(v: crate::types::account::SavedMusicIds) -> Self { Self::SavedMusicIds(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedRingtone {
    SavedRingtone,
    SavedRingtoneConverted(Box<crate::types::account::SavedRingtoneConverted>),
}
impl crate::Serializable for SavedRingtone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedRingtone => 0xb7263f6du32.serialize(buf),
            Self::SavedRingtoneConverted(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedRingtone {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb7263f6d => Ok(Self::SavedRingtone),
            0x1f307eb7 => Ok(Self::SavedRingtoneConverted(Box::new(<crate::types::account::SavedRingtoneConverted>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::SavedRingtone> for SavedRingtone {
    fn from(_: crate::types::account::SavedRingtone) -> Self { Self::SavedRingtone }
}
impl From<crate::types::account::SavedRingtoneConverted> for SavedRingtone {
    fn from(v: crate::types::account::SavedRingtoneConverted) -> Self { Self::SavedRingtoneConverted(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SavedRingtones {
    SavedRingtonesNotModified,
    SavedRingtones(Box<crate::types::account::SavedRingtones>),
}
impl crate::Serializable for SavedRingtones {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedRingtonesNotModified => 0xfbf6e8b1u32.serialize(buf),
            Self::SavedRingtones(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedRingtones {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfbf6e8b1 => Ok(Self::SavedRingtonesNotModified),
            0xc1e92cc5 => Ok(Self::SavedRingtones(Box::new(<crate::types::account::SavedRingtones>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::SavedRingtonesNotModified> for SavedRingtones {
    fn from(_: crate::types::account::SavedRingtonesNotModified) -> Self { Self::SavedRingtonesNotModified }
}
impl From<crate::types::account::SavedRingtones> for SavedRingtones {
    fn from(v: crate::types::account::SavedRingtones) -> Self { Self::SavedRingtones(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SentEmailCode {
    SentEmailCode(Box<crate::types::account::SentEmailCode>),
}
impl crate::Serializable for SentEmailCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SentEmailCode(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SentEmailCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x811f854f => Ok(Self::SentEmailCode(Box::new(<crate::types::account::SentEmailCode>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::SentEmailCode> for SentEmailCode {
    fn from(v: crate::types::account::SentEmailCode) -> Self { Self::SentEmailCode(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SimBindChallenge {
    SimBindChallenge(Box<crate::types::account::SimBindChallenge>),
}
impl crate::Serializable for SimBindChallenge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SimBindChallenge(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SimBindChallenge {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7a0a14f5 => Ok(Self::SimBindChallenge(Box::new(<crate::types::account::SimBindChallenge>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::SimBindChallenge> for SimBindChallenge {
    fn from(v: crate::types::account::SimBindChallenge) -> Self { Self::SimBindChallenge(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SimBindState {
    SimBindState(Box<crate::types::account::SimBindState>),
}
impl crate::Serializable for SimBindState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SimBindState(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SimBindState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0ea80490 => Ok(Self::SimBindState(Box::new(<crate::types::account::SimBindState>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::SimBindState> for SimBindState {
    fn from(v: crate::types::account::SimBindState) -> Self { Self::SimBindState(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Takeout {
    Takeout(Box<crate::types::account::Takeout>),
}
impl crate::Serializable for Takeout {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Takeout(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Takeout {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x4dba4501 => Ok(Self::Takeout(Box::new(<crate::types::account::Takeout>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::Takeout> for Takeout {
    fn from(v: crate::types::account::Takeout) -> Self { Self::Takeout(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Themes {
    ThemesNotModified,
    Themes(Box<crate::types::account::Themes>),
}
impl crate::Serializable for Themes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ThemesNotModified => 0xf41eb622u32.serialize(buf),
            Self::Themes(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Themes {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf41eb622 => Ok(Self::ThemesNotModified),
            0x9a3d8c6d => Ok(Self::Themes(Box::new(<crate::types::account::Themes>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::ThemesNotModified> for Themes {
    fn from(_: crate::types::account::ThemesNotModified) -> Self { Self::ThemesNotModified }
}
impl From<crate::types::account::Themes> for Themes {
    fn from(v: crate::types::account::Themes) -> Self { Self::Themes(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TmpPassword {
    TmpPassword(Box<crate::types::account::TmpPassword>),
}
impl crate::Serializable for TmpPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TmpPassword(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for TmpPassword {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdb64fd34 => Ok(Self::TmpPassword(Box::new(<crate::types::account::TmpPassword>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::TmpPassword> for TmpPassword {
    fn from(v: crate::types::account::TmpPassword) -> Self { Self::TmpPassword(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WallPapers {
    WallPapersNotModified,
    WallPapers(Box<crate::types::account::WallPapers>),
}
impl crate::Serializable for WallPapers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WallPapersNotModified => 0x1c199183u32.serialize(buf),
            Self::WallPapers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WallPapers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1c199183 => Ok(Self::WallPapersNotModified),
            0xcdc3858c => Ok(Self::WallPapers(Box::new(<crate::types::account::WallPapers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::WallPapersNotModified> for WallPapers {
    fn from(_: crate::types::account::WallPapersNotModified) -> Self { Self::WallPapersNotModified }
}
impl From<crate::types::account::WallPapers> for WallPapers {
    fn from(v: crate::types::account::WallPapers) -> Self { Self::WallPapers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebAuthorizations {
    WebAuthorizations(Box<crate::types::account::WebAuthorizations>),
}
impl crate::Serializable for WebAuthorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebAuthorizations(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebAuthorizations {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xed56c9fc => Ok(Self::WebAuthorizations(Box::new(<crate::types::account::WebAuthorizations>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::WebAuthorizations> for WebAuthorizations {
    fn from(v: crate::types::account::WebAuthorizations) -> Self { Self::WebAuthorizations(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebBrowserSettings {
    WebBrowserSettingsNotModified,
    WebBrowserSettings(Box<crate::types::account::WebBrowserSettings>),
}
impl crate::Serializable for WebBrowserSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebBrowserSettingsNotModified => 0xc31c8f4eu32.serialize(buf),
            Self::WebBrowserSettings(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebBrowserSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc31c8f4e => Ok(Self::WebBrowserSettingsNotModified),
            0x79eb8cb3 => Ok(Self::WebBrowserSettings(Box::new(<crate::types::account::WebBrowserSettings>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::account::WebBrowserSettingsNotModified> for WebBrowserSettings {
    fn from(_: crate::types::account::WebBrowserSettingsNotModified) -> Self { Self::WebBrowserSettingsNotModified }
}
impl From<crate::types::account::WebBrowserSettings> for WebBrowserSettings {
    fn from(v: crate::types::account::WebBrowserSettings) -> Self { Self::WebBrowserSettings(Box::new(v)) }
}

