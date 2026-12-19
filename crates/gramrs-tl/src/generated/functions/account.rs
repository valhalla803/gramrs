#[derive(Clone, Debug, PartialEq)]
pub struct RegisterDevice {
    pub no_muted: bool,
    pub token_type: i32,
    pub token: String,
    pub app_sandbox: bool,
    pub secret: Vec<u8>,
    pub other_uids: Vec<i64>,
}
impl crate::Identifiable for RegisterDevice {
    const CONSTRUCTOR_ID: u32 = 0xec86017a;
}
impl crate::Serializable for RegisterDevice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.no_muted { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.token_type.serialize(buf);
        self.token.serialize(buf);
        self.app_sandbox.serialize(buf);
        self.secret.serialize(buf);
        self.other_uids.serialize(buf);
    }
}
impl crate::RemoteCall for RegisterDevice {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnregisterDevice {
    pub token_type: i32,
    pub token: String,
    pub other_uids: Vec<i64>,
}
impl crate::Identifiable for UnregisterDevice {
    const CONSTRUCTOR_ID: u32 = 0x6a0d3206;
}
impl crate::Serializable for UnregisterDevice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token_type.serialize(buf);
        self.token.serialize(buf);
        self.other_uids.serialize(buf);
    }
}
impl crate::RemoteCall for UnregisterDevice {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateNotifySettings {
    pub peer: crate::enums::InputNotifyPeer,
    pub settings: crate::enums::InputPeerNotifySettings,
}
impl crate::Identifiable for UpdateNotifySettings {
    const CONSTRUCTOR_ID: u32 = 0x84be5b93;
}
impl crate::Serializable for UpdateNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateNotifySettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetNotifySettings {
    pub peer: crate::enums::InputNotifyPeer,
}
impl crate::Identifiable for GetNotifySettings {
    const CONSTRUCTOR_ID: u32 = 0x12b3ad31;
}
impl crate::Serializable for GetNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetNotifySettings {
    type Return = crate::enums::PeerNotifySettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetNotifySettings {}
impl crate::Identifiable for ResetNotifySettings {
    const CONSTRUCTOR_ID: u32 = 0xdb7e1747;
}
impl crate::Serializable for ResetNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ResetNotifySettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateProfile {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub about: Option<String>,
}
impl crate::Identifiable for UpdateProfile {
    const CONSTRUCTOR_ID: u32 = 0x78515775;
}
impl crate::Serializable for UpdateProfile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.first_name.is_some() { _flag_flags |= 1 << 0; }
        if self.last_name.is_some() { _flag_flags |= 1 << 1; }
        if self.about.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.first_name { v.serialize(buf); }
        if let Some(ref v) = self.last_name { v.serialize(buf); }
        if let Some(ref v) = self.about { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateProfile {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateStatus {
    pub offline: bool,
}
impl crate::Identifiable for UpdateStatus {
    const CONSTRUCTOR_ID: u32 = 0x6628562c;
}
impl crate::Serializable for UpdateStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offline.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateStatus {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWallPapers {
    pub hash: i64,
}
impl crate::Identifiable for GetWallPapers {
    const CONSTRUCTOR_ID: u32 = 0x07967d36;
}
impl crate::Serializable for GetWallPapers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetWallPapers {
    type Return = crate::enums::account::WallPapers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportPeer {
    pub peer: crate::enums::InputPeer,
    pub reason: crate::enums::ReportReason,
    pub message: String,
}
impl crate::Identifiable for ReportPeer {
    const CONSTRUCTOR_ID: u32 = 0xc5ba3d86;
}
impl crate::Serializable for ReportPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.reason.serialize(buf);
        self.message.serialize(buf);
    }
}
impl crate::RemoteCall for ReportPeer {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckUsername {
    pub username: String,
}
impl crate::Identifiable for CheckUsername {
    const CONSTRUCTOR_ID: u32 = 0x2714d86c;
}
impl crate::Serializable for CheckUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.username.serialize(buf);
    }
}
impl crate::RemoteCall for CheckUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateUsername {
    pub username: String,
}
impl crate::Identifiable for UpdateUsername {
    const CONSTRUCTOR_ID: u32 = 0x3e0bdd7c;
}
impl crate::Serializable for UpdateUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.username.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateUsername {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPrivacy {
    pub key: crate::enums::InputPrivacyKey,
}
impl crate::Identifiable for GetPrivacy {
    const CONSTRUCTOR_ID: u32 = 0xdadbc950;
}
impl crate::Serializable for GetPrivacy {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.key.serialize(buf);
    }
}
impl crate::RemoteCall for GetPrivacy {
    type Return = crate::enums::account::PrivacyRules;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetPrivacy {
    pub key: crate::enums::InputPrivacyKey,
    pub rules: Vec<crate::enums::InputPrivacyRule>,
}
impl crate::Identifiable for SetPrivacy {
    const CONSTRUCTOR_ID: u32 = 0xc9f81ce8;
}
impl crate::Serializable for SetPrivacy {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.key.serialize(buf);
        self.rules.serialize(buf);
    }
}
impl crate::RemoteCall for SetPrivacy {
    type Return = crate::enums::account::PrivacyRules;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteAccount {
    pub reason: String,
    pub password: Option<crate::enums::InputCheckPasswordSRP>,
}
impl crate::Identifiable for DeleteAccount {
    const CONSTRUCTOR_ID: u32 = 0xa2c0cf74;
}
impl crate::Serializable for DeleteAccount {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.password.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.reason.serialize(buf);
        if let Some(ref v) = self.password { v.serialize(buf); }
    }
}
impl crate::RemoteCall for DeleteAccount {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAccountTTL {}
impl crate::Identifiable for GetAccountTTL {
    const CONSTRUCTOR_ID: u32 = 0x08fc711d;
}
impl crate::Serializable for GetAccountTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAccountTTL {
    type Return = crate::enums::AccountDaysTTL;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetAccountTTL {
    pub ttl: crate::enums::AccountDaysTTL,
}
impl crate::Identifiable for SetAccountTTL {
    const CONSTRUCTOR_ID: u32 = 0x2442485e;
}
impl crate::Serializable for SetAccountTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.ttl.serialize(buf);
    }
}
impl crate::RemoteCall for SetAccountTTL {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendChangePhoneCode {
    pub phone_number: String,
    pub settings: crate::enums::CodeSettings,
}
impl crate::Identifiable for SendChangePhoneCode {
    const CONSTRUCTOR_ID: u32 = 0x82574ae5;
}
impl crate::Serializable for SendChangePhoneCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SendChangePhoneCode {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangePhone {
    pub phone_number: String,
    pub phone_code_hash: String,
    pub phone_code: String,
}
impl crate::Identifiable for ChangePhone {
    const CONSTRUCTOR_ID: u32 = 0x70c32edb;
}
impl crate::Serializable for ChangePhone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.phone_code.serialize(buf);
    }
}
impl crate::RemoteCall for ChangePhone {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateDeviceLocked {
    pub period: i32,
}
impl crate::Identifiable for UpdateDeviceLocked {
    const CONSTRUCTOR_ID: u32 = 0x38df3532;
}
impl crate::Serializable for UpdateDeviceLocked {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.period.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateDeviceLocked {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAuthorizations {}
impl crate::Identifiable for GetAuthorizations {
    const CONSTRUCTOR_ID: u32 = 0xe320c158;
}
impl crate::Serializable for GetAuthorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAuthorizations {
    type Return = crate::enums::account::Authorizations;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetAuthorization {
    pub hash: i64,
}
impl crate::Identifiable for ResetAuthorization {
    const CONSTRUCTOR_ID: u32 = 0xdf77f3bc;
}
impl crate::Serializable for ResetAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for ResetAuthorization {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPassword {}
impl crate::Identifiable for GetPassword {
    const CONSTRUCTOR_ID: u32 = 0x548a30f5;
}
impl crate::Serializable for GetPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetPassword {
    type Return = crate::enums::account::Password;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPasswordSettings {
    pub password: crate::enums::InputCheckPasswordSRP,
}
impl crate::Identifiable for GetPasswordSettings {
    const CONSTRUCTOR_ID: u32 = 0x9cd4eaf9;
}
impl crate::Serializable for GetPasswordSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.password.serialize(buf);
    }
}
impl crate::RemoteCall for GetPasswordSettings {
    type Return = crate::enums::account::PasswordSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdatePasswordSettings {
    pub password: crate::enums::InputCheckPasswordSRP,
    pub new_settings: crate::enums::account::PasswordInputSettings,
}
impl crate::Identifiable for UpdatePasswordSettings {
    const CONSTRUCTOR_ID: u32 = 0xa59b102f;
}
impl crate::Serializable for UpdatePasswordSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.password.serialize(buf);
        self.new_settings.serialize(buf);
    }
}
impl crate::RemoteCall for UpdatePasswordSettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendConfirmPhoneCode {
    pub hash: String,
    pub settings: crate::enums::CodeSettings,
}
impl crate::Identifiable for SendConfirmPhoneCode {
    const CONSTRUCTOR_ID: u32 = 0x1b3faa88;
}
impl crate::Serializable for SendConfirmPhoneCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SendConfirmPhoneCode {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmPhone {
    pub phone_code_hash: String,
    pub phone_code: String,
}
impl crate::Identifiable for ConfirmPhone {
    const CONSTRUCTOR_ID: u32 = 0x5f2178c3;
}
impl crate::Serializable for ConfirmPhone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.phone_code.serialize(buf);
    }
}
impl crate::RemoteCall for ConfirmPhone {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTmpPassword {
    pub password: crate::enums::InputCheckPasswordSRP,
    pub period: i32,
}
impl crate::Identifiable for GetTmpPassword {
    const CONSTRUCTOR_ID: u32 = 0x449e0b51;
}
impl crate::Serializable for GetTmpPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.password.serialize(buf);
        self.period.serialize(buf);
    }
}
impl crate::RemoteCall for GetTmpPassword {
    type Return = crate::enums::account::TmpPassword;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWebAuthorizations {}
impl crate::Identifiable for GetWebAuthorizations {
    const CONSTRUCTOR_ID: u32 = 0x182e6d6f;
}
impl crate::Serializable for GetWebAuthorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetWebAuthorizations {
    type Return = crate::enums::account::WebAuthorizations;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetWebAuthorization {
    pub hash: i64,
}
impl crate::Identifiable for ResetWebAuthorization {
    const CONSTRUCTOR_ID: u32 = 0x2d01b9ef;
}
impl crate::Serializable for ResetWebAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for ResetWebAuthorization {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetWebAuthorizations {}
impl crate::Identifiable for ResetWebAuthorizations {
    const CONSTRUCTOR_ID: u32 = 0x682d2594;
}
impl crate::Serializable for ResetWebAuthorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ResetWebAuthorizations {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAllSecureValues {}
impl crate::Identifiable for GetAllSecureValues {
    const CONSTRUCTOR_ID: u32 = 0xb288bc7d;
}
impl crate::Serializable for GetAllSecureValues {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAllSecureValues {
    type Return = Vec<crate::enums::SecureValue>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSecureValue {
    pub types: Vec<crate::enums::SecureValueType>,
}
impl crate::Identifiable for GetSecureValue {
    const CONSTRUCTOR_ID: u32 = 0x73665bc2;
}
impl crate::Serializable for GetSecureValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.types.serialize(buf);
    }
}
impl crate::RemoteCall for GetSecureValue {
    type Return = Vec<crate::enums::SecureValue>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveSecureValue {
    pub value: crate::enums::InputSecureValue,
    pub secure_secret_id: i64,
}
impl crate::Identifiable for SaveSecureValue {
    const CONSTRUCTOR_ID: u32 = 0x899fe31d;
}
impl crate::Serializable for SaveSecureValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.value.serialize(buf);
        self.secure_secret_id.serialize(buf);
    }
}
impl crate::RemoteCall for SaveSecureValue {
    type Return = crate::enums::SecureValue;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteSecureValue {
    pub types: Vec<crate::enums::SecureValueType>,
}
impl crate::Identifiable for DeleteSecureValue {
    const CONSTRUCTOR_ID: u32 = 0xb880bc4b;
}
impl crate::Serializable for DeleteSecureValue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.types.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteSecureValue {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAuthorizationForm {
    pub bot_id: i64,
    pub scope: String,
    pub public_key: String,
}
impl crate::Identifiable for GetAuthorizationForm {
    const CONSTRUCTOR_ID: u32 = 0xa929597a;
}
impl crate::Serializable for GetAuthorizationForm {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot_id.serialize(buf);
        self.scope.serialize(buf);
        self.public_key.serialize(buf);
    }
}
impl crate::RemoteCall for GetAuthorizationForm {
    type Return = crate::enums::account::AuthorizationForm;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptAuthorization {
    pub bot_id: i64,
    pub scope: String,
    pub public_key: String,
    pub value_hashes: Vec<crate::enums::SecureValueHash>,
    pub credentials: crate::enums::SecureCredentialsEncrypted,
}
impl crate::Identifiable for AcceptAuthorization {
    const CONSTRUCTOR_ID: u32 = 0xf3ed4c73;
}
impl crate::Serializable for AcceptAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot_id.serialize(buf);
        self.scope.serialize(buf);
        self.public_key.serialize(buf);
        self.value_hashes.serialize(buf);
        self.credentials.serialize(buf);
    }
}
impl crate::RemoteCall for AcceptAuthorization {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendVerifyPhoneCode {
    pub phone_number: String,
    pub settings: crate::enums::CodeSettings,
}
impl crate::Identifiable for SendVerifyPhoneCode {
    const CONSTRUCTOR_ID: u32 = 0xa5a356f9;
}
impl crate::Serializable for SendVerifyPhoneCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SendVerifyPhoneCode {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct VerifyPhone {
    pub phone_number: String,
    pub phone_code_hash: String,
    pub phone_code: String,
}
impl crate::Identifiable for VerifyPhone {
    const CONSTRUCTOR_ID: u32 = 0x4dd3a7f6;
}
impl crate::Serializable for VerifyPhone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.phone_code.serialize(buf);
    }
}
impl crate::RemoteCall for VerifyPhone {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendVerifyEmailCode {
    pub purpose: crate::enums::EmailVerifyPurpose,
    pub email: String,
}
impl crate::Identifiable for SendVerifyEmailCode {
    const CONSTRUCTOR_ID: u32 = 0x98e037bb;
}
impl crate::Serializable for SendVerifyEmailCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.purpose.serialize(buf);
        self.email.serialize(buf);
    }
}
impl crate::RemoteCall for SendVerifyEmailCode {
    type Return = crate::enums::account::SentEmailCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct VerifyEmail {
    pub purpose: crate::enums::EmailVerifyPurpose,
    pub verification: crate::enums::EmailVerification,
}
impl crate::Identifiable for VerifyEmail {
    const CONSTRUCTOR_ID: u32 = 0x032da4cf;
}
impl crate::Serializable for VerifyEmail {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.purpose.serialize(buf);
        self.verification.serialize(buf);
    }
}
impl crate::RemoteCall for VerifyEmail {
    type Return = crate::enums::account::EmailVerified;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InitTakeoutSession {
    pub contacts: bool,
    pub message_users: bool,
    pub message_chats: bool,
    pub message_megagroups: bool,
    pub message_channels: bool,
    pub files: bool,
    pub file_max_size: Option<i64>,
}
impl crate::Identifiable for InitTakeoutSession {
    const CONSTRUCTOR_ID: u32 = 0x8ef3eab0;
}
impl crate::Serializable for InitTakeoutSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.contacts { _flag_flags |= 1 << 0; }
        if self.message_users { _flag_flags |= 1 << 1; }
        if self.message_chats { _flag_flags |= 1 << 2; }
        if self.message_megagroups { _flag_flags |= 1 << 3; }
        if self.message_channels { _flag_flags |= 1 << 4; }
        if self.files { _flag_flags |= 1 << 5; }
        if self.file_max_size.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.file_max_size { v.serialize(buf); }
    }
}
impl crate::RemoteCall for InitTakeoutSession {
    type Return = crate::enums::account::Takeout;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinishTakeoutSession {
    pub success: bool,
}
impl crate::Identifiable for FinishTakeoutSession {
    const CONSTRUCTOR_ID: u32 = 0x1d2652ee;
}
impl crate::Serializable for FinishTakeoutSession {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.success { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for FinishTakeoutSession {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmPasswordEmail {
    pub code: String,
}
impl crate::Identifiable for ConfirmPasswordEmail {
    const CONSTRUCTOR_ID: u32 = 0x8fdf1920;
}
impl crate::Serializable for ConfirmPasswordEmail {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.code.serialize(buf);
    }
}
impl crate::RemoteCall for ConfirmPasswordEmail {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResendPasswordEmail {}
impl crate::Identifiable for ResendPasswordEmail {
    const CONSTRUCTOR_ID: u32 = 0x7a7f2a15;
}
impl crate::Serializable for ResendPasswordEmail {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ResendPasswordEmail {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CancelPasswordEmail {}
impl crate::Identifiable for CancelPasswordEmail {
    const CONSTRUCTOR_ID: u32 = 0xc1cbd5b6;
}
impl crate::Serializable for CancelPasswordEmail {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for CancelPasswordEmail {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetContactSignUpNotification {}
impl crate::Identifiable for GetContactSignUpNotification {
    const CONSTRUCTOR_ID: u32 = 0x9f07c728;
}
impl crate::Serializable for GetContactSignUpNotification {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetContactSignUpNotification {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetContactSignUpNotification {
    pub silent: bool,
}
impl crate::Identifiable for SetContactSignUpNotification {
    const CONSTRUCTOR_ID: u32 = 0xcff43f61;
}
impl crate::Serializable for SetContactSignUpNotification {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.silent.serialize(buf);
    }
}
impl crate::RemoteCall for SetContactSignUpNotification {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetNotifyExceptions {
    pub compare_sound: bool,
    pub compare_stories: bool,
    pub peer: Option<crate::enums::InputNotifyPeer>,
}
impl crate::Identifiable for GetNotifyExceptions {
    const CONSTRUCTOR_ID: u32 = 0x53577479;
}
impl crate::Serializable for GetNotifyExceptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.compare_sound { _flag_flags |= 1 << 1; }
        if self.compare_stories { _flag_flags |= 1 << 2; }
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetNotifyExceptions {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWallPaper {
    pub wallpaper: crate::enums::InputWallPaper,
}
impl crate::Identifiable for GetWallPaper {
    const CONSTRUCTOR_ID: u32 = 0xfc8ddbea;
}
impl crate::Serializable for GetWallPaper {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.wallpaper.serialize(buf);
    }
}
impl crate::RemoteCall for GetWallPaper {
    type Return = crate::enums::WallPaper;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadWallPaper {
    pub for_chat: bool,
    pub file: crate::enums::InputFile,
    pub mime_type: String,
    pub settings: crate::enums::WallPaperSettings,
}
impl crate::Identifiable for UploadWallPaper {
    const CONSTRUCTOR_ID: u32 = 0xe39a8f03;
}
impl crate::Serializable for UploadWallPaper {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_chat { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.file.serialize(buf);
        self.mime_type.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for UploadWallPaper {
    type Return = crate::enums::WallPaper;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveWallPaper {
    pub wallpaper: crate::enums::InputWallPaper,
    pub unsave: bool,
    pub settings: crate::enums::WallPaperSettings,
}
impl crate::Identifiable for SaveWallPaper {
    const CONSTRUCTOR_ID: u32 = 0x6c5a5b37;
}
impl crate::Serializable for SaveWallPaper {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.wallpaper.serialize(buf);
        self.unsave.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SaveWallPaper {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstallWallPaper {
    pub wallpaper: crate::enums::InputWallPaper,
    pub settings: crate::enums::WallPaperSettings,
}
impl crate::Identifiable for InstallWallPaper {
    const CONSTRUCTOR_ID: u32 = 0xfeed5769;
}
impl crate::Serializable for InstallWallPaper {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.wallpaper.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for InstallWallPaper {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetWallPapers {}
impl crate::Identifiable for ResetWallPapers {
    const CONSTRUCTOR_ID: u32 = 0xbb3b9804;
}
impl crate::Serializable for ResetWallPapers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ResetWallPapers {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAutoDownloadSettings {}
impl crate::Identifiable for GetAutoDownloadSettings {
    const CONSTRUCTOR_ID: u32 = 0x56da0b3f;
}
impl crate::Serializable for GetAutoDownloadSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAutoDownloadSettings {
    type Return = crate::enums::account::AutoDownloadSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveAutoDownloadSettings {
    pub low: bool,
    pub high: bool,
    pub settings: crate::enums::AutoDownloadSettings,
}
impl crate::Identifiable for SaveAutoDownloadSettings {
    const CONSTRUCTOR_ID: u32 = 0x76f36233;
}
impl crate::Serializable for SaveAutoDownloadSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.low { _flag_flags |= 1 << 0; }
        if self.high { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SaveAutoDownloadSettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadTheme {
    pub file: crate::enums::InputFile,
    pub thumb: Option<crate::enums::InputFile>,
    pub file_name: String,
    pub mime_type: String,
}
impl crate::Identifiable for UploadTheme {
    const CONSTRUCTOR_ID: u32 = 0x1c3db333;
}
impl crate::Serializable for UploadTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.thumb.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.file.serialize(buf);
        if let Some(ref v) = self.thumb { v.serialize(buf); }
        self.file_name.serialize(buf);
        self.mime_type.serialize(buf);
    }
}
impl crate::RemoteCall for UploadTheme {
    type Return = crate::enums::Document;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateTheme {
    pub slug: String,
    pub title: String,
    pub document: Option<crate::enums::InputDocument>,
    pub settings: Option<Vec<crate::enums::InputThemeSettings>>,
}
impl crate::Identifiable for CreateTheme {
    const CONSTRUCTOR_ID: u32 = 0x652e4400;
}
impl crate::Serializable for CreateTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.document.is_some() { _flag_flags |= 1 << 2; }
        if self.settings.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.slug.serialize(buf);
        self.title.serialize(buf);
        if let Some(ref v) = self.document { v.serialize(buf); }
        if let Some(ref v) = self.settings { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateTheme {
    type Return = crate::enums::Theme;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateTheme {
    pub format: String,
    pub theme: crate::enums::InputTheme,
    pub slug: Option<String>,
    pub title: Option<String>,
    pub document: Option<crate::enums::InputDocument>,
    pub settings: Option<Vec<crate::enums::InputThemeSettings>>,
}
impl crate::Identifiable for UpdateTheme {
    const CONSTRUCTOR_ID: u32 = 0x2bf40ccc;
}
impl crate::Serializable for UpdateTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.slug.is_some() { _flag_flags |= 1 << 0; }
        if self.title.is_some() { _flag_flags |= 1 << 1; }
        if self.document.is_some() { _flag_flags |= 1 << 2; }
        if self.settings.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.format.serialize(buf);
        self.theme.serialize(buf);
        if let Some(ref v) = self.slug { v.serialize(buf); }
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.document { v.serialize(buf); }
        if let Some(ref v) = self.settings { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateTheme {
    type Return = crate::enums::Theme;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveTheme {
    pub theme: crate::enums::InputTheme,
    pub unsave: bool,
}
impl crate::Identifiable for SaveTheme {
    const CONSTRUCTOR_ID: u32 = 0xf257106c;
}
impl crate::Serializable for SaveTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.theme.serialize(buf);
        self.unsave.serialize(buf);
    }
}
impl crate::RemoteCall for SaveTheme {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstallTheme {
    pub dark: bool,
    pub theme: Option<crate::enums::InputTheme>,
    pub format: Option<String>,
    pub base_theme: Option<crate::enums::BaseTheme>,
}
impl crate::Identifiable for InstallTheme {
    const CONSTRUCTOR_ID: u32 = 0xc727bb3b;
}
impl crate::Serializable for InstallTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.dark { _flag_flags |= 1 << 0; }
        if self.theme.is_some() { _flag_flags |= 1 << 1; }
        if self.format.is_some() { _flag_flags |= 1 << 2; }
        if self.base_theme.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.theme { v.serialize(buf); }
        if let Some(ref v) = self.format { v.serialize(buf); }
        if let Some(ref v) = self.base_theme { v.serialize(buf); }
    }
}
impl crate::RemoteCall for InstallTheme {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTheme {
    pub format: String,
    pub theme: crate::enums::InputTheme,
}
impl crate::Identifiable for GetTheme {
    const CONSTRUCTOR_ID: u32 = 0x3a5869ec;
}
impl crate::Serializable for GetTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.format.serialize(buf);
        self.theme.serialize(buf);
    }
}
impl crate::RemoteCall for GetTheme {
    type Return = crate::enums::Theme;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetThemes {
    pub format: String,
    pub hash: i64,
}
impl crate::Identifiable for GetThemes {
    const CONSTRUCTOR_ID: u32 = 0x7206e458;
}
impl crate::Serializable for GetThemes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.format.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetThemes {
    type Return = crate::enums::account::Themes;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetContentSettings {
    pub sensitive_enabled: bool,
}
impl crate::Identifiable for SetContentSettings {
    const CONSTRUCTOR_ID: u32 = 0xb574b16b;
}
impl crate::Serializable for SetContentSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.sensitive_enabled { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for SetContentSettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetContentSettings {}
impl crate::Identifiable for GetContentSettings {
    const CONSTRUCTOR_ID: u32 = 0x8b9b4dae;
}
impl crate::Serializable for GetContentSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetContentSettings {
    type Return = crate::enums::account::ContentSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMultiWallPapers {
    pub wallpapers: Vec<crate::enums::InputWallPaper>,
}
impl crate::Identifiable for GetMultiWallPapers {
    const CONSTRUCTOR_ID: u32 = 0x65ad71dc;
}
impl crate::Serializable for GetMultiWallPapers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.wallpapers.serialize(buf);
    }
}
impl crate::RemoteCall for GetMultiWallPapers {
    type Return = Vec<crate::enums::WallPaper>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGlobalPrivacySettings {}
impl crate::Identifiable for GetGlobalPrivacySettings {
    const CONSTRUCTOR_ID: u32 = 0xeb2b4cf6;
}
impl crate::Serializable for GetGlobalPrivacySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetGlobalPrivacySettings {
    type Return = crate::enums::GlobalPrivacySettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetGlobalPrivacySettings {
    pub settings: crate::enums::GlobalPrivacySettings,
}
impl crate::Identifiable for SetGlobalPrivacySettings {
    const CONSTRUCTOR_ID: u32 = 0x1edaaac2;
}
impl crate::Serializable for SetGlobalPrivacySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SetGlobalPrivacySettings {
    type Return = crate::enums::GlobalPrivacySettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportProfilePhoto {
    pub peer: crate::enums::InputPeer,
    pub photo_id: crate::enums::InputPhoto,
    pub reason: crate::enums::ReportReason,
    pub message: String,
}
impl crate::Identifiable for ReportProfilePhoto {
    const CONSTRUCTOR_ID: u32 = 0xfa8cc6f5;
}
impl crate::Serializable for ReportProfilePhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.photo_id.serialize(buf);
        self.reason.serialize(buf);
        self.message.serialize(buf);
    }
}
impl crate::RemoteCall for ReportProfilePhoto {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetPassword {}
impl crate::Identifiable for ResetPassword {
    const CONSTRUCTOR_ID: u32 = 0x9308ce1b;
}
impl crate::Serializable for ResetPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ResetPassword {
    type Return = crate::enums::account::ResetPasswordResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeclinePasswordReset {}
impl crate::Identifiable for DeclinePasswordReset {
    const CONSTRUCTOR_ID: u32 = 0x4c9409f6;
}
impl crate::Serializable for DeclinePasswordReset {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for DeclinePasswordReset {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChatThemes {
    pub hash: i64,
}
impl crate::Identifiable for GetChatThemes {
    const CONSTRUCTOR_ID: u32 = 0xd638de89;
}
impl crate::Serializable for GetChatThemes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetChatThemes {
    type Return = crate::enums::account::Themes;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetAuthorizationTTL {
    pub authorization_ttl_days: i32,
}
impl crate::Identifiable for SetAuthorizationTTL {
    const CONSTRUCTOR_ID: u32 = 0xbf899aa0;
}
impl crate::Serializable for SetAuthorizationTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.authorization_ttl_days.serialize(buf);
    }
}
impl crate::RemoteCall for SetAuthorizationTTL {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangeAuthorizationSettings {
    pub confirmed: bool,
    pub hash: i64,
    pub encrypted_requests_disabled: Option<bool>,
    pub call_requests_disabled: Option<bool>,
}
impl crate::Identifiable for ChangeAuthorizationSettings {
    const CONSTRUCTOR_ID: u32 = 0x40f48462;
}
impl crate::Serializable for ChangeAuthorizationSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.confirmed { _flag_flags |= 1 << 3; }
        if self.encrypted_requests_disabled.is_some() { _flag_flags |= 1 << 0; }
        if self.call_requests_disabled.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.hash.serialize(buf);
        if let Some(ref v) = self.encrypted_requests_disabled { v.serialize(buf); }
        if let Some(ref v) = self.call_requests_disabled { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ChangeAuthorizationSettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedRingtones {
    pub hash: i64,
}
impl crate::Identifiable for GetSavedRingtones {
    const CONSTRUCTOR_ID: u32 = 0xe1902288;
}
impl crate::Serializable for GetSavedRingtones {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedRingtones {
    type Return = crate::enums::account::SavedRingtones;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveRingtone {
    pub id: crate::enums::InputDocument,
    pub unsave: bool,
}
impl crate::Identifiable for SaveRingtone {
    const CONSTRUCTOR_ID: u32 = 0x3dea5b03;
}
impl crate::Serializable for SaveRingtone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.unsave.serialize(buf);
    }
}
impl crate::RemoteCall for SaveRingtone {
    type Return = crate::enums::account::SavedRingtone;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadRingtone {
    pub file: crate::enums::InputFile,
    pub file_name: String,
    pub mime_type: String,
}
impl crate::Identifiable for UploadRingtone {
    const CONSTRUCTOR_ID: u32 = 0x831a83a2;
}
impl crate::Serializable for UploadRingtone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.file.serialize(buf);
        self.file_name.serialize(buf);
        self.mime_type.serialize(buf);
    }
}
impl crate::RemoteCall for UploadRingtone {
    type Return = crate::enums::Document;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateEmojiStatus {
    pub emoji_status: crate::enums::EmojiStatus,
}
impl crate::Identifiable for UpdateEmojiStatus {
    const CONSTRUCTOR_ID: u32 = 0xfbd3de6b;
}
impl crate::Serializable for UpdateEmojiStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.emoji_status.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateEmojiStatus {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDefaultEmojiStatuses {
    pub hash: i64,
}
impl crate::Identifiable for GetDefaultEmojiStatuses {
    const CONSTRUCTOR_ID: u32 = 0xd6753386;
}
impl crate::Serializable for GetDefaultEmojiStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetDefaultEmojiStatuses {
    type Return = crate::enums::account::EmojiStatuses;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRecentEmojiStatuses {
    pub hash: i64,
}
impl crate::Identifiable for GetRecentEmojiStatuses {
    const CONSTRUCTOR_ID: u32 = 0x0f578105;
}
impl crate::Serializable for GetRecentEmojiStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetRecentEmojiStatuses {
    type Return = crate::enums::account::EmojiStatuses;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearRecentEmojiStatuses {}
impl crate::Identifiable for ClearRecentEmojiStatuses {
    const CONSTRUCTOR_ID: u32 = 0x18201aae;
}
impl crate::Serializable for ClearRecentEmojiStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ClearRecentEmojiStatuses {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderUsernames {
    pub order: Vec<String>,
}
impl crate::Identifiable for ReorderUsernames {
    const CONSTRUCTOR_ID: u32 = 0xef500eab;
}
impl crate::Serializable for ReorderUsernames {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderUsernames {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleUsername {
    pub username: String,
    pub active: bool,
}
impl crate::Identifiable for ToggleUsername {
    const CONSTRUCTOR_ID: u32 = 0x58d6b376;
}
impl crate::Serializable for ToggleUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.username.serialize(buf);
        self.active.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDefaultProfilePhotoEmojis {
    pub hash: i64,
}
impl crate::Identifiable for GetDefaultProfilePhotoEmojis {
    const CONSTRUCTOR_ID: u32 = 0xe2750328;
}
impl crate::Serializable for GetDefaultProfilePhotoEmojis {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetDefaultProfilePhotoEmojis {
    type Return = crate::enums::EmojiList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDefaultGroupPhotoEmojis {
    pub hash: i64,
}
impl crate::Identifiable for GetDefaultGroupPhotoEmojis {
    const CONSTRUCTOR_ID: u32 = 0x915860ae;
}
impl crate::Serializable for GetDefaultGroupPhotoEmojis {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetDefaultGroupPhotoEmojis {
    type Return = crate::enums::EmojiList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAutoSaveSettings {}
impl crate::Identifiable for GetAutoSaveSettings {
    const CONSTRUCTOR_ID: u32 = 0xadcbbcda;
}
impl crate::Serializable for GetAutoSaveSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAutoSaveSettings {
    type Return = crate::enums::account::AutoSaveSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveAutoSaveSettings {
    pub users: bool,
    pub chats: bool,
    pub broadcasts: bool,
    pub peer: Option<crate::enums::InputPeer>,
    pub settings: crate::enums::AutoSaveSettings,
}
impl crate::Identifiable for SaveAutoSaveSettings {
    const CONSTRUCTOR_ID: u32 = 0xd69b8361;
}
impl crate::Serializable for SaveAutoSaveSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.users { _flag_flags |= 1 << 0; }
        if self.chats { _flag_flags |= 1 << 1; }
        if self.broadcasts { _flag_flags |= 1 << 2; }
        if self.peer.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SaveAutoSaveSettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteAutoSaveExceptions {}
impl crate::Identifiable for DeleteAutoSaveExceptions {
    const CONSTRUCTOR_ID: u32 = 0x53bc0020;
}
impl crate::Serializable for DeleteAutoSaveExceptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteAutoSaveExceptions {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvalidateSignInCodes {
    pub codes: Vec<String>,
}
impl crate::Identifiable for InvalidateSignInCodes {
    const CONSTRUCTOR_ID: u32 = 0xca8ae8ba;
}
impl crate::Serializable for InvalidateSignInCodes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.codes.serialize(buf);
    }
}
impl crate::RemoteCall for InvalidateSignInCodes {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateColor {
    pub for_profile: bool,
    pub color: Option<crate::enums::PeerColor>,
}
impl crate::Identifiable for UpdateColor {
    const CONSTRUCTOR_ID: u32 = 0x684d214e;
}
impl crate::Serializable for UpdateColor {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_profile { _flag_flags |= 1 << 1; }
        if self.color.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.color { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateColor {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDefaultBackgroundEmojis {
    pub hash: i64,
}
impl crate::Identifiable for GetDefaultBackgroundEmojis {
    const CONSTRUCTOR_ID: u32 = 0xa60ab9ce;
}
impl crate::Serializable for GetDefaultBackgroundEmojis {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetDefaultBackgroundEmojis {
    type Return = crate::enums::EmojiList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChannelDefaultEmojiStatuses {
    pub hash: i64,
}
impl crate::Identifiable for GetChannelDefaultEmojiStatuses {
    const CONSTRUCTOR_ID: u32 = 0x7727a7d5;
}
impl crate::Serializable for GetChannelDefaultEmojiStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetChannelDefaultEmojiStatuses {
    type Return = crate::enums::account::EmojiStatuses;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChannelRestrictedStatusEmojis {
    pub hash: i64,
}
impl crate::Identifiable for GetChannelRestrictedStatusEmojis {
    const CONSTRUCTOR_ID: u32 = 0x35a9e0d5;
}
impl crate::Serializable for GetChannelRestrictedStatusEmojis {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetChannelRestrictedStatusEmojis {
    type Return = crate::enums::EmojiList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateBusinessWorkHours {
    pub business_work_hours: Option<crate::enums::BusinessWorkHours>,
}
impl crate::Identifiable for UpdateBusinessWorkHours {
    const CONSTRUCTOR_ID: u32 = 0x4b00e066;
}
impl crate::Serializable for UpdateBusinessWorkHours {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.business_work_hours.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.business_work_hours { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateBusinessWorkHours {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateBusinessLocation {
    pub geo_point: Option<crate::enums::InputGeoPoint>,
    pub address: Option<String>,
}
impl crate::Identifiable for UpdateBusinessLocation {
    const CONSTRUCTOR_ID: u32 = 0x9e6b131a;
}
impl crate::Serializable for UpdateBusinessLocation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.geo_point.is_some() { _flag_flags |= 1 << 1; }
        if self.address.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.geo_point { v.serialize(buf); }
        if let Some(ref v) = self.address { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateBusinessLocation {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateBusinessGreetingMessage {
    pub message: Option<crate::enums::InputBusinessGreetingMessage>,
}
impl crate::Identifiable for UpdateBusinessGreetingMessage {
    const CONSTRUCTOR_ID: u32 = 0x66cdafc4;
}
impl crate::Serializable for UpdateBusinessGreetingMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.message.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateBusinessGreetingMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateBusinessAwayMessage {
    pub message: Option<crate::enums::InputBusinessAwayMessage>,
}
impl crate::Identifiable for UpdateBusinessAwayMessage {
    const CONSTRUCTOR_ID: u32 = 0xa26a7fa5;
}
impl crate::Serializable for UpdateBusinessAwayMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.message.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateBusinessAwayMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateConnectedBot {
    pub deleted: bool,
    pub rights: Option<crate::enums::BusinessBotRights>,
    pub bot: crate::enums::InputUser,
    pub recipients: crate::enums::InputBusinessBotRecipients,
}
impl crate::Identifiable for UpdateConnectedBot {
    const CONSTRUCTOR_ID: u32 = 0x66a08c7e;
}
impl crate::Serializable for UpdateConnectedBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.deleted { _flag_flags |= 1 << 1; }
        if self.rights.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.rights { v.serialize(buf); }
        self.bot.serialize(buf);
        self.recipients.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateConnectedBot {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetConnectedBots {}
impl crate::Identifiable for GetConnectedBots {
    const CONSTRUCTOR_ID: u32 = 0x4ea4c80f;
}
impl crate::Serializable for GetConnectedBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetConnectedBots {
    type Return = crate::enums::account::ConnectedBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotBusinessConnection {
    pub connection_id: String,
}
impl crate::Identifiable for GetBotBusinessConnection {
    const CONSTRUCTOR_ID: u32 = 0x76a86270;
}
impl crate::Serializable for GetBotBusinessConnection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.connection_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetBotBusinessConnection {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateBusinessIntro {
    pub intro: Option<crate::enums::InputBusinessIntro>,
}
impl crate::Identifiable for UpdateBusinessIntro {
    const CONSTRUCTOR_ID: u32 = 0xa614d034;
}
impl crate::Serializable for UpdateBusinessIntro {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.intro.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.intro { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateBusinessIntro {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleConnectedBotPaused {
    pub peer: crate::enums::InputPeer,
    pub paused: bool,
}
impl crate::Identifiable for ToggleConnectedBotPaused {
    const CONSTRUCTOR_ID: u32 = 0x646e1097;
}
impl crate::Serializable for ToggleConnectedBotPaused {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.paused.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleConnectedBotPaused {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DisablePeerConnectedBot {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for DisablePeerConnectedBot {
    const CONSTRUCTOR_ID: u32 = 0x5e437ed9;
}
impl crate::Serializable for DisablePeerConnectedBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for DisablePeerConnectedBot {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateBirthday {
    pub birthday: Option<crate::enums::Birthday>,
}
impl crate::Identifiable for UpdateBirthday {
    const CONSTRUCTOR_ID: u32 = 0xcc6e0c11;
}
impl crate::Serializable for UpdateBirthday {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.birthday.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.birthday { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateBirthday {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateBusinessChatLink {
    pub link: crate::enums::InputBusinessChatLink,
}
impl crate::Identifiable for CreateBusinessChatLink {
    const CONSTRUCTOR_ID: u32 = 0x8851e68e;
}
impl crate::Serializable for CreateBusinessChatLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.link.serialize(buf);
    }
}
impl crate::RemoteCall for CreateBusinessChatLink {
    type Return = crate::enums::BusinessChatLink;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditBusinessChatLink {
    pub slug: String,
    pub link: crate::enums::InputBusinessChatLink,
}
impl crate::Identifiable for EditBusinessChatLink {
    const CONSTRUCTOR_ID: u32 = 0x8c3410af;
}
impl crate::Serializable for EditBusinessChatLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
        self.link.serialize(buf);
    }
}
impl crate::RemoteCall for EditBusinessChatLink {
    type Return = crate::enums::BusinessChatLink;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteBusinessChatLink {
    pub slug: String,
}
impl crate::Identifiable for DeleteBusinessChatLink {
    const CONSTRUCTOR_ID: u32 = 0x60073674;
}
impl crate::Serializable for DeleteBusinessChatLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteBusinessChatLink {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBusinessChatLinks {}
impl crate::Identifiable for GetBusinessChatLinks {
    const CONSTRUCTOR_ID: u32 = 0x6f70dde1;
}
impl crate::Serializable for GetBusinessChatLinks {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetBusinessChatLinks {
    type Return = crate::enums::account::BusinessChatLinks;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolveBusinessChatLink {
    pub slug: String,
}
impl crate::Identifiable for ResolveBusinessChatLink {
    const CONSTRUCTOR_ID: u32 = 0x5492e5ee;
}
impl crate::Serializable for ResolveBusinessChatLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for ResolveBusinessChatLink {
    type Return = crate::enums::account::ResolvedBusinessChatLinks;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdatePersonalChannel {
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for UpdatePersonalChannel {
    const CONSTRUCTOR_ID: u32 = 0xd94305e0;
}
impl crate::Serializable for UpdatePersonalChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for UpdatePersonalChannel {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleSponsoredMessages {
    pub enabled: bool,
}
impl crate::Identifiable for ToggleSponsoredMessages {
    const CONSTRUCTOR_ID: u32 = 0xb9d9a38d;
}
impl crate::Serializable for ToggleSponsoredMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleSponsoredMessages {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetReactionsNotifySettings {}
impl crate::Identifiable for GetReactionsNotifySettings {
    const CONSTRUCTOR_ID: u32 = 0x06dd654c;
}
impl crate::Serializable for GetReactionsNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetReactionsNotifySettings {
    type Return = crate::enums::ReactionsNotifySettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetReactionsNotifySettings {
    pub settings: crate::enums::ReactionsNotifySettings,
}
impl crate::Identifiable for SetReactionsNotifySettings {
    const CONSTRUCTOR_ID: u32 = 0x316ce548;
}
impl crate::Serializable for SetReactionsNotifySettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SetReactionsNotifySettings {
    type Return = crate::enums::ReactionsNotifySettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCollectibleEmojiStatuses {
    pub hash: i64,
}
impl crate::Identifiable for GetCollectibleEmojiStatuses {
    const CONSTRUCTOR_ID: u32 = 0x2e7b4543;
}
impl crate::Serializable for GetCollectibleEmojiStatuses {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetCollectibleEmojiStatuses {
    type Return = crate::enums::account::EmojiStatuses;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPaidMessagesRevenue {
    pub parent_peer: Option<crate::enums::InputPeer>,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for GetPaidMessagesRevenue {
    const CONSTRUCTOR_ID: u32 = 0x19ba4a67;
}
impl crate::Serializable for GetPaidMessagesRevenue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.parent_peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetPaidMessagesRevenue {
    type Return = crate::enums::account::PaidMessagesRevenue;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleNoPaidMessagesException {
    pub refund_charged: bool,
    pub require_payment: bool,
    pub parent_peer: Option<crate::enums::InputPeer>,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for ToggleNoPaidMessagesException {
    const CONSTRUCTOR_ID: u32 = 0xfe2eda76;
}
impl crate::Serializable for ToggleNoPaidMessagesException {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.refund_charged { _flag_flags |= 1 << 0; }
        if self.require_payment { _flag_flags |= 1 << 2; }
        if self.parent_peer.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleNoPaidMessagesException {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetMainProfileTab {
    pub tab: crate::enums::ProfileTab,
}
impl crate::Identifiable for SetMainProfileTab {
    const CONSTRUCTOR_ID: u32 = 0x5dee78b0;
}
impl crate::Serializable for SetMainProfileTab {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.tab.serialize(buf);
    }
}
impl crate::RemoteCall for SetMainProfileTab {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveMusic {
    pub unsave: bool,
    pub id: crate::enums::InputDocument,
    pub after_id: Option<crate::enums::InputDocument>,
}
impl crate::Identifiable for SaveMusic {
    const CONSTRUCTOR_ID: u32 = 0xb26732a9;
}
impl crate::Serializable for SaveMusic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.unsave { _flag_flags |= 1 << 0; }
        if self.after_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.after_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SaveMusic {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedMusicIds {
    pub hash: i64,
}
impl crate::Identifiable for GetSavedMusicIds {
    const CONSTRUCTOR_ID: u32 = 0xe09d5faf;
}
impl crate::Serializable for GetSavedMusicIds {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedMusicIds {
    type Return = crate::enums::account::SavedMusicIds;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUniqueGiftChatThemes {
    pub offset: String,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetUniqueGiftChatThemes {
    const CONSTRUCTOR_ID: u32 = 0xe42ce9c9;
}
impl crate::Serializable for GetUniqueGiftChatThemes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetUniqueGiftChatThemes {
    type Return = crate::enums::account::ChatThemes;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InitPasskeyRegistration {}
impl crate::Identifiable for InitPasskeyRegistration {
    const CONSTRUCTOR_ID: u32 = 0x429547e8;
}
impl crate::Serializable for InitPasskeyRegistration {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for InitPasskeyRegistration {
    type Return = crate::enums::account::PasskeyRegistrationOptions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegisterPasskey {
    pub credential: crate::enums::InputPasskeyCredential,
}
impl crate::Identifiable for RegisterPasskey {
    const CONSTRUCTOR_ID: u32 = 0x55b41fd6;
}
impl crate::Serializable for RegisterPasskey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.credential.serialize(buf);
    }
}
impl crate::RemoteCall for RegisterPasskey {
    type Return = crate::enums::Passkey;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPasskeys {}
impl crate::Identifiable for GetPasskeys {
    const CONSTRUCTOR_ID: u32 = 0xea1f0c52;
}
impl crate::Serializable for GetPasskeys {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetPasskeys {
    type Return = crate::enums::account::Passkeys;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeletePasskey {
    pub id: String,
}
impl crate::Identifiable for DeletePasskey {
    const CONSTRUCTOR_ID: u32 = 0xf5b5563f;
}
impl crate::Serializable for DeletePasskey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeletePasskey {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmBotConnection {
    pub bot_id: crate::enums::InputUser,
}
impl crate::Identifiable for ConfirmBotConnection {
    const CONSTRUCTOR_ID: u32 = 0x67ed1f68;
}
impl crate::Serializable for ConfirmBotConnection {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot_id.serialize(buf);
    }
}
impl crate::RemoteCall for ConfirmBotConnection {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWebBrowserSettings {
    pub hash: i64,
}
impl crate::Identifiable for GetWebBrowserSettings {
    const CONSTRUCTOR_ID: u32 = 0x56655768;
}
impl crate::Serializable for GetWebBrowserSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetWebBrowserSettings {
    type Return = crate::enums::account::WebBrowserSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateWebBrowserSettings {
    pub open_external_browser: bool,
    pub display_close_button: bool,
}
impl crate::Identifiable for UpdateWebBrowserSettings {
    const CONSTRUCTOR_ID: u32 = 0x9adf82fe;
}
impl crate::Serializable for UpdateWebBrowserSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.open_external_browser { _flag_flags |= 1 << 0; }
        if self.display_close_button { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for UpdateWebBrowserSettings {
    type Return = crate::enums::account::WebBrowserSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleWebBrowserSettingsException {
    pub delete: bool,
    pub open_external_browser: Option<bool>,
    pub url: String,
}
impl crate::Identifiable for ToggleWebBrowserSettingsException {
    const CONSTRUCTOR_ID: u32 = 0x60ed4229;
}
impl crate::Serializable for ToggleWebBrowserSettingsException {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.delete { _flag_flags |= 1 << 1; }
        if self.open_external_browser.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.open_external_browser { v.serialize(buf); }
        self.url.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleWebBrowserSettingsException {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteWebBrowserSettingsExceptions {}
impl crate::Identifiable for DeleteWebBrowserSettingsExceptions {
    const CONSTRUCTOR_ID: u32 = 0x86a0765d;
}
impl crate::Serializable for DeleteWebBrowserSettingsExceptions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteWebBrowserSettingsExceptions {
    type Return = crate::enums::account::WebBrowserSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestSimBind {
    pub settings: crate::enums::CodeSettings,
}
impl crate::Identifiable for RequestSimBind {
    const CONSTRUCTOR_ID: u32 = 0x8fc93f87;
}
impl crate::Serializable for RequestSimBind {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for RequestSimBind {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmSimBind {
    pub phone_code_hash: String,
    pub phone_code: String,
    pub sim: Option<crate::enums::InputSimInfo>,
}
impl crate::Identifiable for ConfirmSimBind {
    const CONSTRUCTOR_ID: u32 = 0x6dbb3e3e;
}
impl crate::Serializable for ConfirmSimBind {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.sim.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.phone_code.serialize(buf);
        if let Some(ref v) = self.sim { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ConfirmSimBind {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestSimBindOutbound {}
impl crate::Identifiable for RequestSimBindOutbound {
    const CONSTRUCTOR_ID: u32 = 0xe4c9dede;
}
impl crate::Serializable for RequestSimBindOutbound {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for RequestSimBindOutbound {
    type Return = crate::enums::account::SimBindChallenge;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmSimBindOutbound {
    pub token: String,
}
impl crate::Identifiable for ConfirmSimBindOutbound {
    const CONSTRUCTOR_ID: u32 = 0xf5e5a683;
}
impl crate::Serializable for ConfirmSimBindOutbound {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::RemoteCall for ConfirmSimBindOutbound {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSimBindState {}
impl crate::Identifiable for GetSimBindState {
    const CONSTRUCTOR_ID: u32 = 0x4e8a6aad;
}
impl crate::Serializable for GetSimBindState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSimBindState {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportSimState {
    pub sim_present: bool,
    pub sim_changed: bool,
    pub sim: Option<crate::enums::InputSimInfo>,
}
impl crate::Identifiable for ReportSimState {
    const CONSTRUCTOR_ID: u32 = 0x03e968b8;
}
impl crate::Serializable for ReportSimState {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.sim_present { _flag_flags |= 1 << 0; }
        if self.sim_changed { _flag_flags |= 1 << 1; }
        if self.sim.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.sim { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ReportSimState {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportSimBindDiagnostics {
    pub events: Vec<crate::enums::InputSimBindDiagnosticEvent>,
}
impl crate::Identifiable for ReportSimBindDiagnostics {
    const CONSTRUCTOR_ID: u32 = 0x012573e2;
}
impl crate::Serializable for ReportSimBindDiagnostics {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.events.serialize(buf);
    }
}
impl crate::RemoteCall for ReportSimBindDiagnostics {
    type Return = crate::enums::Updates;
}

