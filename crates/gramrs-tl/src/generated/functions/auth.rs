#[derive(Clone, Debug, PartialEq)]
pub struct SendCode {
    pub phone_number: String,
    pub api_id: i32,
    pub api_hash: String,
    pub settings: crate::enums::CodeSettings,
}
impl crate::Identifiable for SendCode {
    const CONSTRUCTOR_ID: u32 = 0xa677244f;
}
impl crate::Serializable for SendCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.api_id.serialize(buf);
        self.api_hash.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::RemoteCall for SendCode {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SignUp {
    pub no_joined_notifications: bool,
    pub phone_number: String,
    pub phone_code_hash: String,
    pub first_name: String,
    pub last_name: String,
}
impl crate::Identifiable for SignUp {
    const CONSTRUCTOR_ID: u32 = 0xaac7b717;
}
impl crate::Serializable for SignUp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.no_joined_notifications { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.first_name.serialize(buf);
        self.last_name.serialize(buf);
    }
}
impl crate::RemoteCall for SignUp {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SignIn {
    pub phone_number: String,
    pub phone_code_hash: String,
    pub phone_code: Option<String>,
    pub email_verification: Option<crate::enums::EmailVerification>,
}
impl crate::Identifiable for SignIn {
    const CONSTRUCTOR_ID: u32 = 0x8d52a951;
}
impl crate::Serializable for SignIn {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.phone_code.is_some() { _flag_flags |= 1 << 0; }
        if self.email_verification.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        if let Some(ref v) = self.phone_code { v.serialize(buf); }
        if let Some(ref v) = self.email_verification { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SignIn {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LogOut {}
impl crate::Identifiable for LogOut {
    const CONSTRUCTOR_ID: u32 = 0x3e72ba19;
}
impl crate::Serializable for LogOut {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for LogOut {
    type Return = crate::enums::auth::LoggedOut;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetAuthorizations {}
impl crate::Identifiable for ResetAuthorizations {
    const CONSTRUCTOR_ID: u32 = 0x9fab0d1a;
}
impl crate::Serializable for ResetAuthorizations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ResetAuthorizations {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportAuthorization {
    pub dc_id: i32,
}
impl crate::Identifiable for ExportAuthorization {
    const CONSTRUCTOR_ID: u32 = 0xe5bfffcd;
}
impl crate::Serializable for ExportAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.dc_id.serialize(buf);
    }
}
impl crate::RemoteCall for ExportAuthorization {
    type Return = crate::enums::auth::ExportedAuthorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportAuthorization {
    pub id: i64,
    pub bytes: Vec<u8>,
}
impl crate::Identifiable for ImportAuthorization {
    const CONSTRUCTOR_ID: u32 = 0xa57a7dad;
}
impl crate::Serializable for ImportAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.bytes.serialize(buf);
    }
}
impl crate::RemoteCall for ImportAuthorization {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct BindTempAuthKey {
    pub perm_auth_key_id: i64,
    pub nonce: i64,
    pub expires_at: i32,
    pub encrypted_message: Vec<u8>,
}
impl crate::Identifiable for BindTempAuthKey {
    const CONSTRUCTOR_ID: u32 = 0xcdd42a05;
}
impl crate::Serializable for BindTempAuthKey {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.perm_auth_key_id.serialize(buf);
        self.nonce.serialize(buf);
        self.expires_at.serialize(buf);
        self.encrypted_message.serialize(buf);
    }
}
impl crate::RemoteCall for BindTempAuthKey {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportBotAuthorization {
    pub flags: i32,
    pub api_id: i32,
    pub api_hash: String,
    pub bot_auth_token: String,
}
impl crate::Identifiable for ImportBotAuthorization {
    const CONSTRUCTOR_ID: u32 = 0x67a3ff2c;
}
impl crate::Serializable for ImportBotAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.flags.serialize(buf);
        self.api_id.serialize(buf);
        self.api_hash.serialize(buf);
        self.bot_auth_token.serialize(buf);
    }
}
impl crate::RemoteCall for ImportBotAuthorization {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckPassword {
    pub password: crate::enums::InputCheckPasswordSRP,
}
impl crate::Identifiable for CheckPassword {
    const CONSTRUCTOR_ID: u32 = 0xd18b4d16;
}
impl crate::Serializable for CheckPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.password.serialize(buf);
    }
}
impl crate::RemoteCall for CheckPassword {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestPasswordRecovery {}
impl crate::Identifiable for RequestPasswordRecovery {
    const CONSTRUCTOR_ID: u32 = 0xd897bc66;
}
impl crate::Serializable for RequestPasswordRecovery {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for RequestPasswordRecovery {
    type Return = crate::enums::auth::PasswordRecovery;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecoverPassword {
    pub code: String,
    pub new_settings: Option<crate::enums::account::PasswordInputSettings>,
}
impl crate::Identifiable for RecoverPassword {
    const CONSTRUCTOR_ID: u32 = 0x37096c70;
}
impl crate::Serializable for RecoverPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.new_settings.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.code.serialize(buf);
        if let Some(ref v) = self.new_settings { v.serialize(buf); }
    }
}
impl crate::RemoteCall for RecoverPassword {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResendCode {
    pub phone_number: String,
    pub phone_code_hash: String,
    pub reason: Option<String>,
}
impl crate::Identifiable for ResendCode {
    const CONSTRUCTOR_ID: u32 = 0xcae47523;
}
impl crate::Serializable for ResendCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.reason.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        if let Some(ref v) = self.reason { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ResendCode {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CancelCode {
    pub phone_number: String,
    pub phone_code_hash: String,
}
impl crate::Identifiable for CancelCode {
    const CONSTRUCTOR_ID: u32 = 0x1f040578;
}
impl crate::Serializable for CancelCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
    }
}
impl crate::RemoteCall for CancelCode {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DropTempAuthKeys {
    pub except_auth_keys: Vec<i64>,
}
impl crate::Identifiable for DropTempAuthKeys {
    const CONSTRUCTOR_ID: u32 = 0x8e48a188;
}
impl crate::Serializable for DropTempAuthKeys {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.except_auth_keys.serialize(buf);
    }
}
impl crate::RemoteCall for DropTempAuthKeys {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportLoginToken {
    pub api_id: i32,
    pub api_hash: String,
    pub except_ids: Vec<i64>,
}
impl crate::Identifiable for ExportLoginToken {
    const CONSTRUCTOR_ID: u32 = 0xb7e085fe;
}
impl crate::Serializable for ExportLoginToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.api_id.serialize(buf);
        self.api_hash.serialize(buf);
        self.except_ids.serialize(buf);
    }
}
impl crate::RemoteCall for ExportLoginToken {
    type Return = crate::enums::auth::LoginToken;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportLoginToken {
    pub token: Vec<u8>,
}
impl crate::Identifiable for ImportLoginToken {
    const CONSTRUCTOR_ID: u32 = 0x95ac5ce4;
}
impl crate::Serializable for ImportLoginToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::RemoteCall for ImportLoginToken {
    type Return = crate::enums::auth::LoginToken;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptLoginToken {
    pub token: Vec<u8>,
}
impl crate::Identifiable for AcceptLoginToken {
    const CONSTRUCTOR_ID: u32 = 0xe894ad4d;
}
impl crate::Serializable for AcceptLoginToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::RemoteCall for AcceptLoginToken {
    type Return = crate::enums::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckRecoveryPassword {
    pub code: String,
}
impl crate::Identifiable for CheckRecoveryPassword {
    const CONSTRUCTOR_ID: u32 = 0x0d36bf79;
}
impl crate::Serializable for CheckRecoveryPassword {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.code.serialize(buf);
    }
}
impl crate::RemoteCall for CheckRecoveryPassword {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportWebTokenAuthorization {
    pub api_id: i32,
    pub api_hash: String,
    pub web_auth_token: String,
}
impl crate::Identifiable for ImportWebTokenAuthorization {
    const CONSTRUCTOR_ID: u32 = 0x2db873a9;
}
impl crate::Serializable for ImportWebTokenAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.api_id.serialize(buf);
        self.api_hash.serialize(buf);
        self.web_auth_token.serialize(buf);
    }
}
impl crate::RemoteCall for ImportWebTokenAuthorization {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestFirebaseSms {
    pub phone_number: String,
    pub phone_code_hash: String,
    pub safety_net_token: Option<String>,
    pub play_integrity_token: Option<String>,
    pub ios_push_secret: Option<String>,
}
impl crate::Identifiable for RequestFirebaseSms {
    const CONSTRUCTOR_ID: u32 = 0x8e39261e;
}
impl crate::Serializable for RequestFirebaseSms {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.safety_net_token.is_some() { _flag_flags |= 1 << 0; }
        if self.play_integrity_token.is_some() { _flag_flags |= 1 << 2; }
        if self.ios_push_secret.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        if let Some(ref v) = self.safety_net_token { v.serialize(buf); }
        if let Some(ref v) = self.play_integrity_token { v.serialize(buf); }
        if let Some(ref v) = self.ios_push_secret { v.serialize(buf); }
    }
}
impl crate::RemoteCall for RequestFirebaseSms {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetLoginEmail {
    pub phone_number: String,
    pub phone_code_hash: String,
}
impl crate::Identifiable for ResetLoginEmail {
    const CONSTRUCTOR_ID: u32 = 0x7e960193;
}
impl crate::Serializable for ResetLoginEmail {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
    }
}
impl crate::RemoteCall for ResetLoginEmail {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportMissingCode {
    pub phone_number: String,
    pub phone_code_hash: String,
    pub mnc: String,
}
impl crate::Identifiable for ReportMissingCode {
    const CONSTRUCTOR_ID: u32 = 0xcb9deff6;
}
impl crate::Serializable for ReportMissingCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.mnc.serialize(buf);
    }
}
impl crate::RemoteCall for ReportMissingCode {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckPaidAuth {
    pub phone_number: String,
    pub phone_code_hash: String,
    pub form_id: i64,
}
impl crate::Identifiable for CheckPaidAuth {
    const CONSTRUCTOR_ID: u32 = 0x56e59f9c;
}
impl crate::Serializable for CheckPaidAuth {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_number.serialize(buf);
        self.phone_code_hash.serialize(buf);
        self.form_id.serialize(buf);
    }
}
impl crate::RemoteCall for CheckPaidAuth {
    type Return = crate::enums::auth::SentCode;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InitPasskeyLogin {
    pub api_id: i32,
    pub api_hash: String,
}
impl crate::Identifiable for InitPasskeyLogin {
    const CONSTRUCTOR_ID: u32 = 0x518ad0b7;
}
impl crate::Serializable for InitPasskeyLogin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.api_id.serialize(buf);
        self.api_hash.serialize(buf);
    }
}
impl crate::RemoteCall for InitPasskeyLogin {
    type Return = crate::enums::auth::PasskeyLoginOptions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinishPasskeyLogin {
    pub credential: crate::enums::InputPasskeyCredential,
    pub from_dc_id: Option<i32>,
    pub from_auth_key_id: Option<i64>,
}
impl crate::Identifiable for FinishPasskeyLogin {
    const CONSTRUCTOR_ID: u32 = 0x9857ad07;
}
impl crate::Serializable for FinishPasskeyLogin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.from_dc_id.is_some() { _flag_flags |= 1 << 0; }
        if self.from_auth_key_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.credential.serialize(buf);
        if let Some(ref v) = self.from_dc_id { v.serialize(buf); }
        if let Some(ref v) = self.from_auth_key_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for FinishPasskeyLogin {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CancelWebTokenAuthorization {
    pub web_auth_token: String,
}
impl crate::Identifiable for CancelWebTokenAuthorization {
    const CONSTRUCTOR_ID: u32 = 0x490dada1;
}
impl crate::Serializable for CancelWebTokenAuthorization {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.web_auth_token.serialize(buf);
    }
}
impl crate::RemoteCall for CancelWebTokenAuthorization {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InitFirebasePnvLogin {
    pub except_ids: Option<Vec<i64>>,
    pub api_id: i32,
    pub api_hash: String,
}
impl crate::Identifiable for InitFirebasePnvLogin {
    const CONSTRUCTOR_ID: u32 = 0x644f15c0;
}
impl crate::Serializable for InitFirebasePnvLogin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.except_ids.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.except_ids { v.serialize(buf); }
        self.api_id.serialize(buf);
        self.api_hash.serialize(buf);
    }
}
impl crate::RemoteCall for InitFirebasePnvLogin {
    type Return = crate::enums::auth::FirebasePnvIntent;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinishFirebasePnvLogin {
    pub google_token: String,
}
impl crate::Identifiable for FinishFirebasePnvLogin {
    const CONSTRUCTOR_ID: u32 = 0x2c85094c;
}
impl crate::Serializable for FinishFirebasePnvLogin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.google_token.serialize(buf);
    }
}
impl crate::RemoteCall for FinishFirebasePnvLogin {
    type Return = crate::enums::auth::Authorization;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FirebasePnvSignUp {
    pub no_joined_notifications: bool,
    pub first_name: String,
    pub last_name: String,
}
impl crate::Identifiable for FirebasePnvSignUp {
    const CONSTRUCTOR_ID: u32 = 0x783f6b56;
}
impl crate::Serializable for FirebasePnvSignUp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.no_joined_notifications { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.first_name.serialize(buf);
        self.last_name.serialize(buf);
    }
}
impl crate::RemoteCall for FirebasePnvSignUp {
    type Return = crate::enums::auth::Authorization;
}

