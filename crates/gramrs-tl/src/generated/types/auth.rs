#[derive(Clone, Debug, PartialEq)]
pub struct SentCode {
    pub r#type: crate::enums::auth::SentCodeType,
    pub phone_code_hash: String,
    pub next_type: Option<crate::enums::auth::CodeType>,
    pub timeout: Option<i32>,
}
impl crate::Identifiable for SentCode {
    const CONSTRUCTOR_ID: u32 = 0x5e002502;
}
impl crate::Serializable for SentCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_type.is_some() { _flag_flags |= 1 << 1; }
        if self.timeout.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.r#type.serialize(buf);
        self.phone_code_hash.serialize(buf);
        if let Some(ref v) = self.next_type { v.serialize(buf); }
        if let Some(ref v) = self.timeout { v.serialize(buf); }
    }
}
impl crate::Deserializable for SentCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let r#type = <crate::enums::auth::SentCodeType>::deserialize(buf)?;
        let phone_code_hash = <String>::deserialize(buf)?;
        let next_type = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::auth::CodeType>::deserialize(buf)?) } else { None };
        let timeout = if (_flag_flags & (1 << 2)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            r#type,
            phone_code_hash,
            next_type,
            timeout,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeSuccess {
    pub authorization: crate::enums::auth::Authorization,
}
impl crate::Identifiable for SentCodeSuccess {
    const CONSTRUCTOR_ID: u32 = 0x2390fe44;
}
impl crate::Serializable for SentCodeSuccess {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.authorization.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeSuccess {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let authorization = <crate::enums::auth::Authorization>::deserialize(buf)?;
        Ok(Self {
            authorization,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodePaymentRequired {
    pub store_product: String,
    pub phone_code_hash: String,
    pub support_email_address: String,
    pub support_email_subject: String,
    pub premium_days: i32,
    pub currency: String,
    pub amount: i64,
}
impl crate::Identifiable for SentCodePaymentRequired {
    const CONSTRUCTOR_ID: u32 = 0xf8827ebf;
}
impl crate::Serializable for SentCodePaymentRequired {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.store_product.serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.support_email_address.serialize(buf);
        self.support_email_subject.serialize(buf);
        self.premium_days.serialize(buf);
        self.currency.serialize(buf);
        self.amount.serialize(buf);
    }
}
impl crate::Deserializable for SentCodePaymentRequired {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let store_product = <String>::deserialize(buf)?;
        let phone_code_hash = <String>::deserialize(buf)?;
        let support_email_address = <String>::deserialize(buf)?;
        let support_email_subject = <String>::deserialize(buf)?;
        let premium_days = <i32>::deserialize(buf)?;
        let currency = <String>::deserialize(buf)?;
        let amount = <i64>::deserialize(buf)?;
        Ok(Self {
            store_product,
            phone_code_hash,
            support_email_address,
            support_email_subject,
            premium_days,
            currency,
            amount,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Authorization {
    pub setup_password_required: bool,
    pub otherwise_relogin_days: Option<i32>,
    pub tmp_sessions: Option<i32>,
    pub future_auth_token: Option<Vec<u8>>,
    pub user: crate::enums::User,
}
impl crate::Identifiable for Authorization {
    const CONSTRUCTOR_ID: u32 = 0x2ea2c0d4;
}
impl crate::Serializable for Authorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.setup_password_required { _flag_flags |= 1 << 1; }
        if self.otherwise_relogin_days.is_some() { _flag_flags |= 1 << 1; }
        if self.tmp_sessions.is_some() { _flag_flags |= 1 << 0; }
        if self.future_auth_token.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.otherwise_relogin_days { v.serialize(buf); }
        if let Some(ref v) = self.tmp_sessions { v.serialize(buf); }
        if let Some(ref v) = self.future_auth_token { v.serialize(buf); }
        self.user.serialize(buf);
    }
}
impl crate::Deserializable for Authorization {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let setup_password_required = (_flag_flags & (1 << 1)) != 0;
        let otherwise_relogin_days = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let tmp_sessions = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let future_auth_token = if (_flag_flags & (1 << 2)) != 0 { Some(<Vec<u8>>::deserialize(buf)?) } else { None };
        let user = <crate::enums::User>::deserialize(buf)?;
        Ok(Self {
            setup_password_required,
            otherwise_relogin_days,
            tmp_sessions,
            future_auth_token,
            user,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AuthorizationSignUpRequired {
    pub terms_of_service: Option<crate::enums::help::TermsOfService>,
}
impl crate::Identifiable for AuthorizationSignUpRequired {
    const CONSTRUCTOR_ID: u32 = 0x44747e9a;
}
impl crate::Serializable for AuthorizationSignUpRequired {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.terms_of_service.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.terms_of_service { v.serialize(buf); }
    }
}
impl crate::Deserializable for AuthorizationSignUpRequired {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let terms_of_service = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::help::TermsOfService>::deserialize(buf)?) } else { None };
        Ok(Self {
            terms_of_service,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedAuthorization {
    pub id: i64,
    pub bytes: Vec<u8>,
}
impl crate::Identifiable for ExportedAuthorization {
    const CONSTRUCTOR_ID: u32 = 0xb434e2b8;
}
impl crate::Serializable for ExportedAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.bytes.serialize(buf);
    }
}
impl crate::Deserializable for ExportedAuthorization {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = <i64>::deserialize(buf)?;
        let bytes = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            id,
            bytes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PasswordRecovery {
    pub email_pattern: String,
}
impl crate::Identifiable for PasswordRecovery {
    const CONSTRUCTOR_ID: u32 = 0x137948a5;
}
impl crate::Serializable for PasswordRecovery {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.email_pattern.serialize(buf);
    }
}
impl crate::Deserializable for PasswordRecovery {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let email_pattern = <String>::deserialize(buf)?;
        Ok(Self {
            email_pattern,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodeTypeSms {}
impl crate::Identifiable for CodeTypeSms {
    const CONSTRUCTOR_ID: u32 = 0x72a3158c;
}
impl crate::Serializable for CodeTypeSms {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for CodeTypeSms {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodeTypeCall {}
impl crate::Identifiable for CodeTypeCall {
    const CONSTRUCTOR_ID: u32 = 0x741cd3e3;
}
impl crate::Serializable for CodeTypeCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for CodeTypeCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodeTypeFlashCall {}
impl crate::Identifiable for CodeTypeFlashCall {
    const CONSTRUCTOR_ID: u32 = 0x226ccefb;
}
impl crate::Serializable for CodeTypeFlashCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for CodeTypeFlashCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodeTypeMissedCall {}
impl crate::Identifiable for CodeTypeMissedCall {
    const CONSTRUCTOR_ID: u32 = 0xd61ad6ee;
}
impl crate::Serializable for CodeTypeMissedCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for CodeTypeMissedCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodeTypeFragmentSms {}
impl crate::Identifiable for CodeTypeFragmentSms {
    const CONSTRUCTOR_ID: u32 = 0x06ed998c;
}
impl crate::Serializable for CodeTypeFragmentSms {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for CodeTypeFragmentSms {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeApp {
    pub length: i32,
}
impl crate::Identifiable for SentCodeTypeApp {
    const CONSTRUCTOR_ID: u32 = 0x3dbb5986;
}
impl crate::Serializable for SentCodeTypeApp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.length.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeApp {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let length = <i32>::deserialize(buf)?;
        Ok(Self {
            length,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeSms {
    pub length: i32,
}
impl crate::Identifiable for SentCodeTypeSms {
    const CONSTRUCTOR_ID: u32 = 0xc000bba2;
}
impl crate::Serializable for SentCodeTypeSms {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.length.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeSms {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let length = <i32>::deserialize(buf)?;
        Ok(Self {
            length,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeCall {
    pub length: i32,
}
impl crate::Identifiable for SentCodeTypeCall {
    const CONSTRUCTOR_ID: u32 = 0x5353e5a7;
}
impl crate::Serializable for SentCodeTypeCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.length.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let length = <i32>::deserialize(buf)?;
        Ok(Self {
            length,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeFlashCall {
    pub pattern: String,
}
impl crate::Identifiable for SentCodeTypeFlashCall {
    const CONSTRUCTOR_ID: u32 = 0xab03c6d9;
}
impl crate::Serializable for SentCodeTypeFlashCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.pattern.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeFlashCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let pattern = <String>::deserialize(buf)?;
        Ok(Self {
            pattern,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeMissedCall {
    pub prefix: String,
    pub length: i32,
}
impl crate::Identifiable for SentCodeTypeMissedCall {
    const CONSTRUCTOR_ID: u32 = 0x82006484;
}
impl crate::Serializable for SentCodeTypeMissedCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.prefix.serialize(buf);
        self.length.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeMissedCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let prefix = <String>::deserialize(buf)?;
        let length = <i32>::deserialize(buf)?;
        Ok(Self {
            prefix,
            length,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeEmailCode {
    pub apple_signin_allowed: bool,
    pub google_signin_allowed: bool,
    pub email_pattern: String,
    pub length: i32,
    pub reset_available_period: Option<i32>,
    pub reset_pending_date: Option<i32>,
}
impl crate::Identifiable for SentCodeTypeEmailCode {
    const CONSTRUCTOR_ID: u32 = 0xf450f59b;
}
impl crate::Serializable for SentCodeTypeEmailCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.apple_signin_allowed { _flag_flags |= 1 << 0; }
        if self.google_signin_allowed { _flag_flags |= 1 << 1; }
        if self.reset_available_period.is_some() { _flag_flags |= 1 << 3; }
        if self.reset_pending_date.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.email_pattern.serialize(buf);
        self.length.serialize(buf);
        if let Some(ref v) = self.reset_available_period { v.serialize(buf); }
        if let Some(ref v) = self.reset_pending_date { v.serialize(buf); }
    }
}
impl crate::Deserializable for SentCodeTypeEmailCode {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let apple_signin_allowed = (_flag_flags & (1 << 0)) != 0;
        let google_signin_allowed = (_flag_flags & (1 << 1)) != 0;
        let email_pattern = <String>::deserialize(buf)?;
        let length = <i32>::deserialize(buf)?;
        let reset_available_period = if (_flag_flags & (1 << 3)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let reset_pending_date = if (_flag_flags & (1 << 4)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            apple_signin_allowed,
            google_signin_allowed,
            email_pattern,
            length,
            reset_available_period,
            reset_pending_date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeSetUpEmailRequired {
    pub apple_signin_allowed: bool,
    pub google_signin_allowed: bool,
}
impl crate::Identifiable for SentCodeTypeSetUpEmailRequired {
    const CONSTRUCTOR_ID: u32 = 0xa5491dea;
}
impl crate::Serializable for SentCodeTypeSetUpEmailRequired {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.apple_signin_allowed { _flag_flags |= 1 << 0; }
        if self.google_signin_allowed { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeSetUpEmailRequired {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let apple_signin_allowed = (_flag_flags & (1 << 0)) != 0;
        let google_signin_allowed = (_flag_flags & (1 << 1)) != 0;
        Ok(Self {
            apple_signin_allowed,
            google_signin_allowed,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeFragmentSms {
    pub url: String,
    pub length: i32,
}
impl crate::Identifiable for SentCodeTypeFragmentSms {
    const CONSTRUCTOR_ID: u32 = 0xd9565c39;
}
impl crate::Serializable for SentCodeTypeFragmentSms {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
        self.length.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeFragmentSms {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        let length = <i32>::deserialize(buf)?;
        Ok(Self {
            url,
            length,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeFirebaseSms {
    pub nonce: Option<Vec<u8>>,
    pub play_integrity_project_id: Option<i64>,
    pub play_integrity_nonce: Option<Vec<u8>>,
    pub receipt: Option<String>,
    pub push_timeout: Option<i32>,
    pub length: i32,
}
impl crate::Identifiable for SentCodeTypeFirebaseSms {
    const CONSTRUCTOR_ID: u32 = 0x009fd736;
}
impl crate::Serializable for SentCodeTypeFirebaseSms {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.nonce.is_some() { _flag_flags |= 1 << 0; }
        if self.play_integrity_project_id.is_some() { _flag_flags |= 1 << 2; }
        if self.play_integrity_nonce.is_some() { _flag_flags |= 1 << 2; }
        if self.receipt.is_some() { _flag_flags |= 1 << 1; }
        if self.push_timeout.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.nonce { v.serialize(buf); }
        if let Some(ref v) = self.play_integrity_project_id { v.serialize(buf); }
        if let Some(ref v) = self.play_integrity_nonce { v.serialize(buf); }
        if let Some(ref v) = self.receipt { v.serialize(buf); }
        if let Some(ref v) = self.push_timeout { v.serialize(buf); }
        self.length.serialize(buf);
    }
}
impl crate::Deserializable for SentCodeTypeFirebaseSms {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let nonce = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<u8>>::deserialize(buf)?) } else { None };
        let play_integrity_project_id = if (_flag_flags & (1 << 2)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        let play_integrity_nonce = if (_flag_flags & (1 << 2)) != 0 { Some(<Vec<u8>>::deserialize(buf)?) } else { None };
        let receipt = if (_flag_flags & (1 << 1)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let push_timeout = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let length = <i32>::deserialize(buf)?;
        Ok(Self {
            nonce,
            play_integrity_project_id,
            play_integrity_nonce,
            receipt,
            push_timeout,
            length,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeSmsWord {
    pub beginning: Option<String>,
}
impl crate::Identifiable for SentCodeTypeSmsWord {
    const CONSTRUCTOR_ID: u32 = 0xa416ac81;
}
impl crate::Serializable for SentCodeTypeSmsWord {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.beginning.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.beginning { v.serialize(buf); }
    }
}
impl crate::Deserializable for SentCodeTypeSmsWord {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let beginning = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            beginning,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentCodeTypeSmsPhrase {
    pub beginning: Option<String>,
}
impl crate::Identifiable for SentCodeTypeSmsPhrase {
    const CONSTRUCTOR_ID: u32 = 0xb37794af;
}
impl crate::Serializable for SentCodeTypeSmsPhrase {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.beginning.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.beginning { v.serialize(buf); }
    }
}
impl crate::Deserializable for SentCodeTypeSmsPhrase {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let beginning = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            beginning,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoginToken {
    pub expires: i32,
    pub token: Vec<u8>,
}
impl crate::Identifiable for LoginToken {
    const CONSTRUCTOR_ID: u32 = 0x629f1980;
}
impl crate::Serializable for LoginToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.expires.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::Deserializable for LoginToken {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let expires = <i32>::deserialize(buf)?;
        let token = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            expires,
            token,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoginTokenMigrateTo {
    pub dc_id: i32,
    pub token: Vec<u8>,
}
impl crate::Identifiable for LoginTokenMigrateTo {
    const CONSTRUCTOR_ID: u32 = 0x068e9916;
}
impl crate::Serializable for LoginTokenMigrateTo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.dc_id.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::Deserializable for LoginTokenMigrateTo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let dc_id = <i32>::deserialize(buf)?;
        let token = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            dc_id,
            token,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoginTokenSuccess {
    pub authorization: crate::enums::auth::Authorization,
}
impl crate::Identifiable for LoginTokenSuccess {
    const CONSTRUCTOR_ID: u32 = 0x390d5c5e;
}
impl crate::Serializable for LoginTokenSuccess {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.authorization.serialize(buf);
    }
}
impl crate::Deserializable for LoginTokenSuccess {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let authorization = <crate::enums::auth::Authorization>::deserialize(buf)?;
        Ok(Self {
            authorization,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoggedOut {
    pub future_auth_token: Option<Vec<u8>>,
}
impl crate::Identifiable for LoggedOut {
    const CONSTRUCTOR_ID: u32 = 0xc3a2835f;
}
impl crate::Serializable for LoggedOut {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.future_auth_token.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.future_auth_token { v.serialize(buf); }
    }
}
impl crate::Deserializable for LoggedOut {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let future_auth_token = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<u8>>::deserialize(buf)?) } else { None };
        Ok(Self {
            future_auth_token,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PasskeyLoginOptions {
    pub options: crate::enums::DataJSON,
}
impl crate::Identifiable for PasskeyLoginOptions {
    const CONSTRUCTOR_ID: u32 = 0xe2037789;
}
impl crate::Serializable for PasskeyLoginOptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.options.serialize(buf);
    }
}
impl crate::Deserializable for PasskeyLoginOptions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let options = <crate::enums::DataJSON>::deserialize(buf)?;
        Ok(Self {
            options,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FirebasePnvIntent {
    pub nonce: String,
    pub digital_credential_payload: String,
}
impl crate::Identifiable for FirebasePnvIntent {
    const CONSTRUCTOR_ID: u32 = 0xdf5ac00c;
}
impl crate::Serializable for FirebasePnvIntent {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.nonce.serialize(buf);
        self.digital_credential_payload.serialize(buf);
    }
}
impl crate::Deserializable for FirebasePnvIntent {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let nonce = <String>::deserialize(buf)?;
        let digital_credential_payload = <String>::deserialize(buf)?;
        Ok(Self {
            nonce,
            digital_credential_payload,
        })
    }
}

