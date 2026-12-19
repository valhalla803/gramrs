#[derive(Clone, Debug, PartialEq)]
pub enum Authorization {
    Authorization(Box<crate::types::auth::Authorization>),
    AuthorizationSignUpRequired(Box<crate::types::auth::AuthorizationSignUpRequired>),
}
impl crate::Serializable for Authorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Authorization(v) => v.serialize(buf),
            Self::AuthorizationSignUpRequired(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Authorization {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2ea2c0d4 => Ok(Self::Authorization(Box::new(<crate::types::auth::Authorization>::deserialize(buf)?))),
            0x44747e9a => Ok(Self::AuthorizationSignUpRequired(Box::new(<crate::types::auth::AuthorizationSignUpRequired>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::Authorization> for Authorization {
    fn from(v: crate::types::auth::Authorization) -> Self { Self::Authorization(Box::new(v)) }
}
impl From<crate::types::auth::AuthorizationSignUpRequired> for Authorization {
    fn from(v: crate::types::auth::AuthorizationSignUpRequired) -> Self { Self::AuthorizationSignUpRequired(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CodeType {
    CodeTypeSms,
    CodeTypeCall,
    CodeTypeFlashCall,
    CodeTypeMissedCall,
    CodeTypeFragmentSms,
}
impl crate::Serializable for CodeType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CodeTypeSms => 0x72a3158cu32.serialize(buf),
            Self::CodeTypeCall => 0x741cd3e3u32.serialize(buf),
            Self::CodeTypeFlashCall => 0x226ccefbu32.serialize(buf),
            Self::CodeTypeMissedCall => 0xd61ad6eeu32.serialize(buf),
            Self::CodeTypeFragmentSms => 0x06ed998cu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for CodeType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x72a3158c => Ok(Self::CodeTypeSms),
            0x741cd3e3 => Ok(Self::CodeTypeCall),
            0x226ccefb => Ok(Self::CodeTypeFlashCall),
            0xd61ad6ee => Ok(Self::CodeTypeMissedCall),
            0x06ed998c => Ok(Self::CodeTypeFragmentSms),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::CodeTypeSms> for CodeType {
    fn from(_: crate::types::auth::CodeTypeSms) -> Self { Self::CodeTypeSms }
}
impl From<crate::types::auth::CodeTypeCall> for CodeType {
    fn from(_: crate::types::auth::CodeTypeCall) -> Self { Self::CodeTypeCall }
}
impl From<crate::types::auth::CodeTypeFlashCall> for CodeType {
    fn from(_: crate::types::auth::CodeTypeFlashCall) -> Self { Self::CodeTypeFlashCall }
}
impl From<crate::types::auth::CodeTypeMissedCall> for CodeType {
    fn from(_: crate::types::auth::CodeTypeMissedCall) -> Self { Self::CodeTypeMissedCall }
}
impl From<crate::types::auth::CodeTypeFragmentSms> for CodeType {
    fn from(_: crate::types::auth::CodeTypeFragmentSms) -> Self { Self::CodeTypeFragmentSms }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedAuthorization {
    ExportedAuthorization(Box<crate::types::auth::ExportedAuthorization>),
}
impl crate::Serializable for ExportedAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedAuthorization(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedAuthorization {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb434e2b8 => Ok(Self::ExportedAuthorization(Box::new(<crate::types::auth::ExportedAuthorization>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::ExportedAuthorization> for ExportedAuthorization {
    fn from(v: crate::types::auth::ExportedAuthorization) -> Self { Self::ExportedAuthorization(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FirebasePnvIntent {
    FirebasePnvIntent(Box<crate::types::auth::FirebasePnvIntent>),
}
impl crate::Serializable for FirebasePnvIntent {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FirebasePnvIntent(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FirebasePnvIntent {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xdf5ac00c => Ok(Self::FirebasePnvIntent(Box::new(<crate::types::auth::FirebasePnvIntent>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::FirebasePnvIntent> for FirebasePnvIntent {
    fn from(v: crate::types::auth::FirebasePnvIntent) -> Self { Self::FirebasePnvIntent(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LoggedOut {
    LoggedOut(Box<crate::types::auth::LoggedOut>),
}
impl crate::Serializable for LoggedOut {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::LoggedOut(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for LoggedOut {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc3a2835f => Ok(Self::LoggedOut(Box::new(<crate::types::auth::LoggedOut>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::LoggedOut> for LoggedOut {
    fn from(v: crate::types::auth::LoggedOut) -> Self { Self::LoggedOut(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LoginToken {
    LoginToken(Box<crate::types::auth::LoginToken>),
    LoginTokenMigrateTo(Box<crate::types::auth::LoginTokenMigrateTo>),
    LoginTokenSuccess(Box<crate::types::auth::LoginTokenSuccess>),
}
impl crate::Serializable for LoginToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::LoginToken(v) => v.serialize(buf),
            Self::LoginTokenMigrateTo(v) => v.serialize(buf),
            Self::LoginTokenSuccess(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for LoginToken {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x629f1980 => Ok(Self::LoginToken(Box::new(<crate::types::auth::LoginToken>::deserialize(buf)?))),
            0x068e9916 => Ok(Self::LoginTokenMigrateTo(Box::new(<crate::types::auth::LoginTokenMigrateTo>::deserialize(buf)?))),
            0x390d5c5e => Ok(Self::LoginTokenSuccess(Box::new(<crate::types::auth::LoginTokenSuccess>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::LoginToken> for LoginToken {
    fn from(v: crate::types::auth::LoginToken) -> Self { Self::LoginToken(Box::new(v)) }
}
impl From<crate::types::auth::LoginTokenMigrateTo> for LoginToken {
    fn from(v: crate::types::auth::LoginTokenMigrateTo) -> Self { Self::LoginTokenMigrateTo(Box::new(v)) }
}
impl From<crate::types::auth::LoginTokenSuccess> for LoginToken {
    fn from(v: crate::types::auth::LoginTokenSuccess) -> Self { Self::LoginTokenSuccess(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PasskeyLoginOptions {
    PasskeyLoginOptions(Box<crate::types::auth::PasskeyLoginOptions>),
}
impl crate::Serializable for PasskeyLoginOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PasskeyLoginOptions(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PasskeyLoginOptions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe2037789 => Ok(Self::PasskeyLoginOptions(Box::new(<crate::types::auth::PasskeyLoginOptions>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::PasskeyLoginOptions> for PasskeyLoginOptions {
    fn from(v: crate::types::auth::PasskeyLoginOptions) -> Self { Self::PasskeyLoginOptions(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PasswordRecovery {
    PasswordRecovery(Box<crate::types::auth::PasswordRecovery>),
}
impl crate::Serializable for PasswordRecovery {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PasswordRecovery(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PasswordRecovery {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x137948a5 => Ok(Self::PasswordRecovery(Box::new(<crate::types::auth::PasswordRecovery>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::PasswordRecovery> for PasswordRecovery {
    fn from(v: crate::types::auth::PasswordRecovery) -> Self { Self::PasswordRecovery(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SentCode {
    SentCode(Box<crate::types::auth::SentCode>),
    SentCodeSuccess(Box<crate::types::auth::SentCodeSuccess>),
    SentCodePaymentRequired(Box<crate::types::auth::SentCodePaymentRequired>),
}
impl crate::Serializable for SentCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SentCode(v) => v.serialize(buf),
            Self::SentCodeSuccess(v) => v.serialize(buf),
            Self::SentCodePaymentRequired(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SentCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x5e002502 => Ok(Self::SentCode(Box::new(<crate::types::auth::SentCode>::deserialize(buf)?))),
            0x2390fe44 => Ok(Self::SentCodeSuccess(Box::new(<crate::types::auth::SentCodeSuccess>::deserialize(buf)?))),
            0xf8827ebf => Ok(Self::SentCodePaymentRequired(Box::new(<crate::types::auth::SentCodePaymentRequired>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::SentCode> for SentCode {
    fn from(v: crate::types::auth::SentCode) -> Self { Self::SentCode(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeSuccess> for SentCode {
    fn from(v: crate::types::auth::SentCodeSuccess) -> Self { Self::SentCodeSuccess(Box::new(v)) }
}
impl From<crate::types::auth::SentCodePaymentRequired> for SentCode {
    fn from(v: crate::types::auth::SentCodePaymentRequired) -> Self { Self::SentCodePaymentRequired(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SentCodeType {
    SentCodeTypeApp(Box<crate::types::auth::SentCodeTypeApp>),
    SentCodeTypeSms(Box<crate::types::auth::SentCodeTypeSms>),
    SentCodeTypeCall(Box<crate::types::auth::SentCodeTypeCall>),
    SentCodeTypeFlashCall(Box<crate::types::auth::SentCodeTypeFlashCall>),
    SentCodeTypeMissedCall(Box<crate::types::auth::SentCodeTypeMissedCall>),
    SentCodeTypeEmailCode(Box<crate::types::auth::SentCodeTypeEmailCode>),
    SentCodeTypeSetUpEmailRequired(Box<crate::types::auth::SentCodeTypeSetUpEmailRequired>),
    SentCodeTypeFragmentSms(Box<crate::types::auth::SentCodeTypeFragmentSms>),
    SentCodeTypeFirebaseSms(Box<crate::types::auth::SentCodeTypeFirebaseSms>),
    SentCodeTypeSmsWord(Box<crate::types::auth::SentCodeTypeSmsWord>),
    SentCodeTypeSmsPhrase(Box<crate::types::auth::SentCodeTypeSmsPhrase>),
}
impl crate::Serializable for SentCodeType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SentCodeTypeApp(v) => v.serialize(buf),
            Self::SentCodeTypeSms(v) => v.serialize(buf),
            Self::SentCodeTypeCall(v) => v.serialize(buf),
            Self::SentCodeTypeFlashCall(v) => v.serialize(buf),
            Self::SentCodeTypeMissedCall(v) => v.serialize(buf),
            Self::SentCodeTypeEmailCode(v) => v.serialize(buf),
            Self::SentCodeTypeSetUpEmailRequired(v) => v.serialize(buf),
            Self::SentCodeTypeFragmentSms(v) => v.serialize(buf),
            Self::SentCodeTypeFirebaseSms(v) => v.serialize(buf),
            Self::SentCodeTypeSmsWord(v) => v.serialize(buf),
            Self::SentCodeTypeSmsPhrase(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SentCodeType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3dbb5986 => Ok(Self::SentCodeTypeApp(Box::new(<crate::types::auth::SentCodeTypeApp>::deserialize(buf)?))),
            0xc000bba2 => Ok(Self::SentCodeTypeSms(Box::new(<crate::types::auth::SentCodeTypeSms>::deserialize(buf)?))),
            0x5353e5a7 => Ok(Self::SentCodeTypeCall(Box::new(<crate::types::auth::SentCodeTypeCall>::deserialize(buf)?))),
            0xab03c6d9 => Ok(Self::SentCodeTypeFlashCall(Box::new(<crate::types::auth::SentCodeTypeFlashCall>::deserialize(buf)?))),
            0x82006484 => Ok(Self::SentCodeTypeMissedCall(Box::new(<crate::types::auth::SentCodeTypeMissedCall>::deserialize(buf)?))),
            0xf450f59b => Ok(Self::SentCodeTypeEmailCode(Box::new(<crate::types::auth::SentCodeTypeEmailCode>::deserialize(buf)?))),
            0xa5491dea => Ok(Self::SentCodeTypeSetUpEmailRequired(Box::new(<crate::types::auth::SentCodeTypeSetUpEmailRequired>::deserialize(buf)?))),
            0xd9565c39 => Ok(Self::SentCodeTypeFragmentSms(Box::new(<crate::types::auth::SentCodeTypeFragmentSms>::deserialize(buf)?))),
            0x009fd736 => Ok(Self::SentCodeTypeFirebaseSms(Box::new(<crate::types::auth::SentCodeTypeFirebaseSms>::deserialize(buf)?))),
            0xa416ac81 => Ok(Self::SentCodeTypeSmsWord(Box::new(<crate::types::auth::SentCodeTypeSmsWord>::deserialize(buf)?))),
            0xb37794af => Ok(Self::SentCodeTypeSmsPhrase(Box::new(<crate::types::auth::SentCodeTypeSmsPhrase>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::auth::SentCodeTypeApp> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeApp) -> Self { Self::SentCodeTypeApp(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeSms> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeSms) -> Self { Self::SentCodeTypeSms(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeCall> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeCall) -> Self { Self::SentCodeTypeCall(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeFlashCall> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeFlashCall) -> Self { Self::SentCodeTypeFlashCall(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeMissedCall> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeMissedCall) -> Self { Self::SentCodeTypeMissedCall(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeEmailCode> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeEmailCode) -> Self { Self::SentCodeTypeEmailCode(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeSetUpEmailRequired> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeSetUpEmailRequired) -> Self { Self::SentCodeTypeSetUpEmailRequired(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeFragmentSms> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeFragmentSms) -> Self { Self::SentCodeTypeFragmentSms(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeFirebaseSms> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeFirebaseSms) -> Self { Self::SentCodeTypeFirebaseSms(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeSmsWord> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeSmsWord) -> Self { Self::SentCodeTypeSmsWord(Box::new(v)) }
}
impl From<crate::types::auth::SentCodeTypeSmsPhrase> for SentCodeType {
    fn from(v: crate::types::auth::SentCodeTypeSmsPhrase) -> Self { Self::SentCodeTypeSmsPhrase(Box::new(v)) }
}

