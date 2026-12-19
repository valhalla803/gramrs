#[derive(Clone, Debug, PartialEq)]
pub struct PrivacyRules {
    pub rules: Vec<crate::enums::PrivacyRule>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PrivacyRules {
    const CONSTRUCTOR_ID: u32 = 0x50a04e45;
}
impl crate::Serializable for PrivacyRules {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.rules.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PrivacyRules {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let rules = <Vec<crate::enums::PrivacyRule>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            rules,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Authorizations {
    pub authorization_ttl_days: i32,
    pub authorizations: Vec<crate::enums::Authorization>,
}
impl crate::Identifiable for Authorizations {
    const CONSTRUCTOR_ID: u32 = 0x4bff8ea0;
}
impl crate::Serializable for Authorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.authorization_ttl_days.serialize(buf);
        self.authorizations.serialize(buf);
    }
}
impl crate::Deserializable for Authorizations {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let authorization_ttl_days = <i32>::deserialize(buf)?;
        let authorizations = <Vec<crate::enums::Authorization>>::deserialize(buf)?;
        Ok(Self {
            authorization_ttl_days,
            authorizations,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Password {
    pub has_recovery: bool,
    pub has_secure_values: bool,
    pub has_password: bool,
    pub current_algo: Option<crate::enums::PasswordKdfAlgo>,
    pub srp_B: Option<Vec<u8>>,
    pub srp_id: Option<i64>,
    pub hint: Option<String>,
    pub email_unconfirmed_pattern: Option<String>,
    pub new_algo: crate::enums::PasswordKdfAlgo,
    pub new_secure_algo: crate::enums::SecurePasswordKdfAlgo,
    pub secure_random: Vec<u8>,
    pub pending_reset_date: Option<i32>,
    pub login_email_pattern: Option<String>,
}
impl crate::Identifiable for Password {
    const CONSTRUCTOR_ID: u32 = 0x957b50fb;
}
impl crate::Serializable for Password {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.has_recovery { _flag_flags |= 1 << 0; }
        if self.has_secure_values { _flag_flags |= 1 << 1; }
        if self.has_password { _flag_flags |= 1 << 2; }
        if self.current_algo.is_some() { _flag_flags |= 1 << 2; }
        if self.srp_B.is_some() { _flag_flags |= 1 << 2; }
        if self.srp_id.is_some() { _flag_flags |= 1 << 2; }
        if self.hint.is_some() { _flag_flags |= 1 << 3; }
        if self.email_unconfirmed_pattern.is_some() { _flag_flags |= 1 << 4; }
        if self.pending_reset_date.is_some() { _flag_flags |= 1 << 5; }
        if self.login_email_pattern.is_some() { _flag_flags |= 1 << 6; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.current_algo { v.serialize(buf); }
        if let Some(ref v) = self.srp_B { v.serialize(buf); }
        if let Some(ref v) = self.srp_id { v.serialize(buf); }
        if let Some(ref v) = self.hint { v.serialize(buf); }
        if let Some(ref v) = self.email_unconfirmed_pattern { v.serialize(buf); }
        self.new_algo.serialize(buf);
        self.new_secure_algo.serialize(buf);
        self.secure_random.serialize(buf);
        if let Some(ref v) = self.pending_reset_date { v.serialize(buf); }
        if let Some(ref v) = self.login_email_pattern { v.serialize(buf); }
    }
}
impl crate::Deserializable for Password {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let has_recovery = (_flag_flags & (1 << 0)) != 0;
        let has_secure_values = (_flag_flags & (1 << 1)) != 0;
        let has_password = (_flag_flags & (1 << 2)) != 0;
        let current_algo = if (_flag_flags & (1 << 2)) != 0 { Some(<crate::enums::PasswordKdfAlgo>::deserialize(buf)?) } else { None };
        let srp_B = if (_flag_flags & (1 << 2)) != 0 { Some(<Vec<u8>>::deserialize(buf)?) } else { None };
        let srp_id = if (_flag_flags & (1 << 2)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let hint = if (_flag_flags & (1 << 3)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let email_unconfirmed_pattern = if (_flag_flags & (1 << 4)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let new_algo = <crate::enums::PasswordKdfAlgo>::deserialize(buf)?;
        let new_secure_algo = <crate::enums::SecurePasswordKdfAlgo>::deserialize(buf)?;
        let secure_random = <Vec<u8>>::deserialize(buf)?;
        let pending_reset_date = if (_flag_flags & (1 << 5)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let login_email_pattern = if (_flag_flags & (1 << 6)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            has_recovery,
            has_secure_values,
            has_password,
            current_algo,
            srp_B,
            srp_id,
            hint,
            email_unconfirmed_pattern,
            new_algo,
            new_secure_algo,
            secure_random,
            pending_reset_date,
            login_email_pattern,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PasswordSettings {
    pub email: Option<String>,
    pub secure_settings: Option<crate::enums::SecureSecretSettings>,
}
impl crate::Identifiable for PasswordSettings {
    const CONSTRUCTOR_ID: u32 = 0x9a5c33e5;
}
impl crate::Serializable for PasswordSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.email.is_some() { _flag_flags |= 1 << 0; }
        if self.secure_settings.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.email { v.serialize(buf); }
        if let Some(ref v) = self.secure_settings { v.serialize(buf); }
    }
}
impl crate::Deserializable for PasswordSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let email = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let secure_settings = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::SecureSecretSettings>::deserialize(buf)?) } else { None };
        Ok(Self {
            email,
            secure_settings,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PasswordInputSettings {
    pub new_algo: Option<crate::enums::PasswordKdfAlgo>,
    pub new_password_hash: Option<Vec<u8>>,
    pub hint: Option<String>,
    pub email: Option<String>,
    pub new_secure_settings: Option<crate::enums::SecureSecretSettings>,
}
impl crate::Identifiable for PasswordInputSettings {
    const CONSTRUCTOR_ID: u32 = 0xc23727c9;
}
impl crate::Serializable for PasswordInputSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.new_algo.is_some() { _flag_flags |= 1 << 0; }
        if self.new_password_hash.is_some() { _flag_flags |= 1 << 0; }
        if self.hint.is_some() { _flag_flags |= 1 << 0; }
        if self.email.is_some() { _flag_flags |= 1 << 1; }
        if self.new_secure_settings.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.new_algo { v.serialize(buf); }
        if let Some(ref v) = self.new_password_hash { v.serialize(buf); }
        if let Some(ref v) = self.hint { v.serialize(buf); }
        if let Some(ref v) = self.email { v.serialize(buf); }
        if let Some(ref v) = self.new_secure_settings { v.serialize(buf); }
    }
}
impl crate::Deserializable for PasswordInputSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let new_algo = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::PasswordKdfAlgo>::deserialize(buf)?) } else { None };
        let new_password_hash = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<u8>>::deserialize(buf)?) } else { None };
        let hint = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let email = if (_flag_flags & (1 << 1)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let new_secure_settings = if (_flag_flags & (1 << 2)) != 0 { Some(<crate::enums::SecureSecretSettings>::deserialize(buf)?) } else { None };
        Ok(Self {
            new_algo,
            new_password_hash,
            hint,
            email,
            new_secure_settings,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TmpPassword {
    pub tmp_password: Vec<u8>,
    pub valid_until: i32,
}
impl crate::Identifiable for TmpPassword {
    const CONSTRUCTOR_ID: u32 = 0xdb64fd34;
}
impl crate::Serializable for TmpPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.tmp_password.serialize(buf);
        self.valid_until.serialize(buf);
    }
}
impl crate::Deserializable for TmpPassword {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let tmp_password = <Vec<u8>>::deserialize(buf)?;
        let valid_until = <i32>::deserialize(buf)?;
        Ok(Self {
            tmp_password,
            valid_until,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WebAuthorizations {
    pub authorizations: Vec<crate::enums::WebAuthorization>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for WebAuthorizations {
    const CONSTRUCTOR_ID: u32 = 0xed56c9fc;
}
impl crate::Serializable for WebAuthorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.authorizations.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for WebAuthorizations {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let authorizations = <Vec<crate::enums::WebAuthorization>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            authorizations,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AuthorizationForm {
    pub required_types: Vec<crate::enums::SecureRequiredType>,
    pub values: Vec<crate::enums::SecureValue>,
    pub errors: Vec<crate::enums::SecureValueError>,
    pub users: Vec<crate::enums::User>,
    pub privacy_policy_url: Option<String>,
}
impl crate::Identifiable for AuthorizationForm {
    const CONSTRUCTOR_ID: u32 = 0xad2e1cd8;
}
impl crate::Serializable for AuthorizationForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.privacy_policy_url.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.required_types.serialize(buf);
        self.values.serialize(buf);
        self.errors.serialize(buf);
        self.users.serialize(buf);
        if let Some(ref v) = self.privacy_policy_url { v.serialize(buf); }
    }
}
impl crate::Deserializable for AuthorizationForm {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let required_types = <Vec<crate::enums::SecureRequiredType>>::deserialize(buf)?;
        let values = <Vec<crate::enums::SecureValue>>::deserialize(buf)?;
        let errors = <Vec<crate::enums::SecureValueError>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let privacy_policy_url = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            required_types,
            values,
            errors,
            users,
            privacy_policy_url,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentEmailCode {
    pub email_pattern: String,
    pub length: i32,
}
impl crate::Identifiable for SentEmailCode {
    const CONSTRUCTOR_ID: u32 = 0x811f854f;
}
impl crate::Serializable for SentEmailCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.email_pattern.serialize(buf);
        self.length.serialize(buf);
    }
}
impl crate::Deserializable for SentEmailCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let email_pattern = <String>::deserialize(buf)?;
        let length = <i32>::deserialize(buf)?;
        Ok(Self {
            email_pattern,
            length,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Takeout {
    pub id: i64,
}
impl crate::Identifiable for Takeout {
    const CONSTRUCTOR_ID: u32 = 0x4dba4501;
}
impl crate::Serializable for Takeout {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::Deserializable for Takeout {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = <i64>::deserialize(buf)?;
        Ok(Self {
            id,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WallPapersNotModified {}
impl crate::Identifiable for WallPapersNotModified {
    const CONSTRUCTOR_ID: u32 = 0x1c199183;
}
impl crate::Serializable for WallPapersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for WallPapersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WallPapers {
    pub hash: i64,
    pub wallpapers: Vec<crate::enums::WallPaper>,
}
impl crate::Identifiable for WallPapers {
    const CONSTRUCTOR_ID: u32 = 0xcdc3858c;
}
impl crate::Serializable for WallPapers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.wallpapers.serialize(buf);
    }
}
impl crate::Deserializable for WallPapers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let wallpapers = <Vec<crate::enums::WallPaper>>::deserialize(buf)?;
        Ok(Self {
            hash,
            wallpapers,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AutoDownloadSettings {
    pub low: crate::enums::AutoDownloadSettings,
    pub medium: crate::enums::AutoDownloadSettings,
    pub high: crate::enums::AutoDownloadSettings,
}
impl crate::Identifiable for AutoDownloadSettings {
    const CONSTRUCTOR_ID: u32 = 0x63cacf26;
}
impl crate::Serializable for AutoDownloadSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.low.serialize(buf);
        self.medium.serialize(buf);
        self.high.serialize(buf);
    }
}
impl crate::Deserializable for AutoDownloadSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let low = <crate::enums::AutoDownloadSettings>::deserialize(buf)?;
        let medium = <crate::enums::AutoDownloadSettings>::deserialize(buf)?;
        let high = <crate::enums::AutoDownloadSettings>::deserialize(buf)?;
        Ok(Self {
            low,
            medium,
            high,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemesNotModified {}
impl crate::Identifiable for ThemesNotModified {
    const CONSTRUCTOR_ID: u32 = 0xf41eb622;
}
impl crate::Serializable for ThemesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for ThemesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Themes {
    pub hash: i64,
    pub themes: Vec<crate::enums::Theme>,
}
impl crate::Identifiable for Themes {
    const CONSTRUCTOR_ID: u32 = 0x9a3d8c6d;
}
impl crate::Serializable for Themes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.themes.serialize(buf);
    }
}
impl crate::Deserializable for Themes {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let themes = <Vec<crate::enums::Theme>>::deserialize(buf)?;
        Ok(Self {
            hash,
            themes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ContentSettings {
    pub sensitive_enabled: bool,
    pub sensitive_can_change: bool,
}
impl crate::Identifiable for ContentSettings {
    const CONSTRUCTOR_ID: u32 = 0x57e28221;
}
impl crate::Serializable for ContentSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.sensitive_enabled { _flag_flags |= 1 << 0; }
        if self.sensitive_can_change { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::Deserializable for ContentSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let sensitive_enabled = (_flag_flags & (1 << 0)) != 0;
        let sensitive_can_change = (_flag_flags & (1 << 1)) != 0;
        Ok(Self {
            sensitive_enabled,
            sensitive_can_change,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetPasswordFailedWait {
    pub retry_date: i32,
}
impl crate::Identifiable for ResetPasswordFailedWait {
    const CONSTRUCTOR_ID: u32 = 0xe3779861;
}
impl crate::Serializable for ResetPasswordFailedWait {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.retry_date.serialize(buf);
    }
}
impl crate::Deserializable for ResetPasswordFailedWait {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let retry_date = <i32>::deserialize(buf)?;
        Ok(Self {
            retry_date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetPasswordRequestedWait {
    pub until_date: i32,
}
impl crate::Identifiable for ResetPasswordRequestedWait {
    const CONSTRUCTOR_ID: u32 = 0xe9effc7d;
}
impl crate::Serializable for ResetPasswordRequestedWait {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.until_date.serialize(buf);
    }
}
impl crate::Deserializable for ResetPasswordRequestedWait {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let until_date = <i32>::deserialize(buf)?;
        Ok(Self {
            until_date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetPasswordOk {}
impl crate::Identifiable for ResetPasswordOk {
    const CONSTRUCTOR_ID: u32 = 0xe926d63e;
}
impl crate::Serializable for ResetPasswordOk {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for ResetPasswordOk {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatThemesNotModified {}
impl crate::Identifiable for ChatThemesNotModified {
    const CONSTRUCTOR_ID: u32 = 0xe011e1c4;
}
impl crate::Serializable for ChatThemesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for ChatThemesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatThemes {
    pub hash: i64,
    pub themes: Vec<crate::enums::ChatTheme>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub next_offset: Option<String>,
}
impl crate::Identifiable for ChatThemes {
    const CONSTRUCTOR_ID: u32 = 0xbe098173;
}
impl crate::Serializable for ChatThemes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.hash.serialize(buf);
        self.themes.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
    }
}
impl crate::Deserializable for ChatThemes {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let hash = <i64>::deserialize(buf)?;
        let themes = <Vec<crate::enums::ChatTheme>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            hash,
            themes,
            chats,
            users,
            next_offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedRingtonesNotModified {}
impl crate::Identifiable for SavedRingtonesNotModified {
    const CONSTRUCTOR_ID: u32 = 0xfbf6e8b1;
}
impl crate::Serializable for SavedRingtonesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SavedRingtonesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedRingtones {
    pub hash: i64,
    pub ringtones: Vec<crate::enums::Document>,
}
impl crate::Identifiable for SavedRingtones {
    const CONSTRUCTOR_ID: u32 = 0xc1e92cc5;
}
impl crate::Serializable for SavedRingtones {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.ringtones.serialize(buf);
    }
}
impl crate::Deserializable for SavedRingtones {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let ringtones = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            hash,
            ringtones,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedRingtone {}
impl crate::Identifiable for SavedRingtone {
    const CONSTRUCTOR_ID: u32 = 0xb7263f6d;
}
impl crate::Serializable for SavedRingtone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SavedRingtone {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedRingtoneConverted {
    pub document: crate::enums::Document,
}
impl crate::Identifiable for SavedRingtoneConverted {
    const CONSTRUCTOR_ID: u32 = 0x1f307eb7;
}
impl crate::Serializable for SavedRingtoneConverted {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.document.serialize(buf);
    }
}
impl crate::Deserializable for SavedRingtoneConverted {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let document = <crate::enums::Document>::deserialize(buf)?;
        Ok(Self {
            document,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmojiStatusesNotModified {}
impl crate::Identifiable for EmojiStatusesNotModified {
    const CONSTRUCTOR_ID: u32 = 0xd08ce645;
}
impl crate::Serializable for EmojiStatusesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for EmojiStatusesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmojiStatuses {
    pub hash: i64,
    pub statuses: Vec<crate::enums::EmojiStatus>,
}
impl crate::Identifiable for EmojiStatuses {
    const CONSTRUCTOR_ID: u32 = 0x90c467d1;
}
impl crate::Serializable for EmojiStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.statuses.serialize(buf);
    }
}
impl crate::Deserializable for EmojiStatuses {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let statuses = <Vec<crate::enums::EmojiStatus>>::deserialize(buf)?;
        Ok(Self {
            hash,
            statuses,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmailVerified {
    pub email: String,
}
impl crate::Identifiable for EmailVerified {
    const CONSTRUCTOR_ID: u32 = 0x2b96cd1b;
}
impl crate::Serializable for EmailVerified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.email.serialize(buf);
    }
}
impl crate::Deserializable for EmailVerified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let email = <String>::deserialize(buf)?;
        Ok(Self {
            email,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmailVerifiedLogin {
    pub email: String,
    pub sent_code: crate::enums::auth::SentCode,
}
impl crate::Identifiable for EmailVerifiedLogin {
    const CONSTRUCTOR_ID: u32 = 0xe1bb0d61;
}
impl crate::Serializable for EmailVerifiedLogin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.email.serialize(buf);
        self.sent_code.serialize(buf);
    }
}
impl crate::Deserializable for EmailVerifiedLogin {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let email = <String>::deserialize(buf)?;
        let sent_code = <crate::enums::auth::SentCode>::deserialize(buf)?;
        Ok(Self {
            email,
            sent_code,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AutoSaveSettings {
    pub users_settings: crate::enums::AutoSaveSettings,
    pub chats_settings: crate::enums::AutoSaveSettings,
    pub broadcasts_settings: crate::enums::AutoSaveSettings,
    pub exceptions: Vec<crate::enums::AutoSaveException>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for AutoSaveSettings {
    const CONSTRUCTOR_ID: u32 = 0x4c3e069d;
}
impl crate::Serializable for AutoSaveSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.users_settings.serialize(buf);
        self.chats_settings.serialize(buf);
        self.broadcasts_settings.serialize(buf);
        self.exceptions.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for AutoSaveSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let users_settings = <crate::enums::AutoSaveSettings>::deserialize(buf)?;
        let chats_settings = <crate::enums::AutoSaveSettings>::deserialize(buf)?;
        let broadcasts_settings = <crate::enums::AutoSaveSettings>::deserialize(buf)?;
        let exceptions = <Vec<crate::enums::AutoSaveException>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            users_settings,
            chats_settings,
            broadcasts_settings,
            exceptions,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConnectedBots {
    pub connected_bots: Vec<crate::enums::ConnectedBot>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ConnectedBots {
    const CONSTRUCTOR_ID: u32 = 0x17d7f87b;
}
impl crate::Serializable for ConnectedBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.connected_bots.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ConnectedBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let connected_bots = <Vec<crate::enums::ConnectedBot>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            connected_bots,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BusinessChatLinks {
    pub links: Vec<crate::enums::BusinessChatLink>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for BusinessChatLinks {
    const CONSTRUCTOR_ID: u32 = 0xec43a2d1;
}
impl crate::Serializable for BusinessChatLinks {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.links.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for BusinessChatLinks {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let links = <Vec<crate::enums::BusinessChatLink>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            links,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedBusinessChatLinks {
    pub peer: crate::enums::Peer,
    pub message: String,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ResolvedBusinessChatLinks {
    const CONSTRUCTOR_ID: u32 = 0x9a23af21;
}
impl crate::Serializable for ResolvedBusinessChatLinks {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.entities.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.message.serialize(buf);
        if let Some(ref v) = self.entities { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ResolvedBusinessChatLinks {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let peer = <crate::enums::Peer>::deserialize(buf)?;
        let message = <String>::deserialize(buf)?;
        let entities = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::MessageEntity>>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            peer,
            message,
            entities,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaidMessagesRevenue {
    pub stars_amount: i64,
}
impl crate::Identifiable for PaidMessagesRevenue {
    const CONSTRUCTOR_ID: u32 = 0x1e109708;
}
impl crate::Serializable for PaidMessagesRevenue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stars_amount.serialize(buf);
    }
}
impl crate::Deserializable for PaidMessagesRevenue {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let stars_amount = <i64>::deserialize(buf)?;
        Ok(Self {
            stars_amount,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedMusicIdsNotModified {}
impl crate::Identifiable for SavedMusicIdsNotModified {
    const CONSTRUCTOR_ID: u32 = 0x4fc81d6e;
}
impl crate::Serializable for SavedMusicIdsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SavedMusicIdsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedMusicIds {
    pub ids: Vec<i64>,
}
impl crate::Identifiable for SavedMusicIds {
    const CONSTRUCTOR_ID: u32 = 0x998d6636;
}
impl crate::Serializable for SavedMusicIds {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.ids.serialize(buf);
    }
}
impl crate::Deserializable for SavedMusicIds {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let ids = <Vec<i64>>::deserialize(buf)?;
        Ok(Self {
            ids,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Passkeys {
    pub passkeys: Vec<crate::enums::Passkey>,
}
impl crate::Identifiable for Passkeys {
    const CONSTRUCTOR_ID: u32 = 0xf8e0aa1c;
}
impl crate::Serializable for Passkeys {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.passkeys.serialize(buf);
    }
}
impl crate::Deserializable for Passkeys {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let passkeys = <Vec<crate::enums::Passkey>>::deserialize(buf)?;
        Ok(Self {
            passkeys,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PasskeyRegistrationOptions {
    pub options: crate::enums::DataJSON,
}
impl crate::Identifiable for PasskeyRegistrationOptions {
    const CONSTRUCTOR_ID: u32 = 0xe16b5ce1;
}
impl crate::Serializable for PasskeyRegistrationOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.options.serialize(buf);
    }
}
impl crate::Deserializable for PasskeyRegistrationOptions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let options = <crate::enums::DataJSON>::deserialize(buf)?;
        Ok(Self {
            options,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WebBrowserSettingsNotModified {}
impl crate::Identifiable for WebBrowserSettingsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xc31c8f4e;
}
impl crate::Serializable for WebBrowserSettingsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for WebBrowserSettingsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WebBrowserSettings {
    pub open_external_browser: bool,
    pub display_close_button: bool,
    pub external_exceptions: Vec<crate::enums::WebDomainException>,
    pub inapp_exceptions: Vec<crate::enums::WebDomainException>,
    pub hash: i64,
}
impl crate::Identifiable for WebBrowserSettings {
    const CONSTRUCTOR_ID: u32 = 0x79eb8cb3;
}
impl crate::Serializable for WebBrowserSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.open_external_browser { _flag_flags |= 1 << 0; }
        if self.display_close_button { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.external_exceptions.serialize(buf);
        self.inapp_exceptions.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::Deserializable for WebBrowserSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let open_external_browser = (_flag_flags & (1 << 0)) != 0;
        let display_close_button = (_flag_flags & (1 << 1)) != 0;
        let external_exceptions = <Vec<crate::enums::WebDomainException>>::deserialize(buf)?;
        let inapp_exceptions = <Vec<crate::enums::WebDomainException>>::deserialize(buf)?;
        let hash = <i64>::deserialize(buf)?;
        Ok(Self {
            open_external_browser,
            display_close_button,
            external_exceptions,
            inapp_exceptions,
            hash,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimBindState {
    pub bound: bool,
    pub primary: bool,
    pub weak: bool,
    pub required: bool,
    pub restricted: bool,
    pub until_date: Option<i32>,
}
impl crate::Identifiable for SimBindState {
    const CONSTRUCTOR_ID: u32 = 0x0ea80490;
}
impl crate::Serializable for SimBindState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.bound { _flag_flags |= 1 << 0; }
        if self.primary { _flag_flags |= 1 << 1; }
        if self.weak { _flag_flags |= 1 << 2; }
        if self.required { _flag_flags |= 1 << 4; }
        if self.restricted { _flag_flags |= 1 << 5; }
        if self.until_date.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.until_date { v.serialize(buf); }
    }
}
impl crate::Deserializable for SimBindState {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let bound = (_flag_flags & (1 << 0)) != 0;
        let primary = (_flag_flags & (1 << 1)) != 0;
        let weak = (_flag_flags & (1 << 2)) != 0;
        let required = (_flag_flags & (1 << 4)) != 0;
        let restricted = (_flag_flags & (1 << 5)) != 0;
        let until_date = if (_flag_flags & (1 << 3)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            bound,
            primary,
            weak,
            required,
            restricted,
            until_date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimBindChallenge {
    pub token: String,
    pub expires: i32,
    pub numbers: Vec<String>,
}
impl crate::Identifiable for SimBindChallenge {
    const CONSTRUCTOR_ID: u32 = 0x7a0a14f5;
}
impl crate::Serializable for SimBindChallenge {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
        self.expires.serialize(buf);
        self.numbers.serialize(buf);
    }
}
impl crate::Deserializable for SimBindChallenge {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let token = <String>::deserialize(buf)?;
        let expires = <i32>::deserialize(buf)?;
        let numbers = <Vec<String>>::deserialize(buf)?;
        Ok(Self {
            token,
            expires,
            numbers,
        })
    }
}

