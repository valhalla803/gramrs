#[derive(Clone, Debug, PartialEq)]
pub struct SendCustomRequest {
    pub custom_method: String,
    pub params: crate::enums::DataJSON,
}
impl crate::Identifiable for SendCustomRequest {
    const CONSTRUCTOR_ID: u32 = 0xaa2769ed;
}
impl crate::Serializable for SendCustomRequest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.custom_method.serialize(buf);
        self.params.serialize(buf);
    }
}
impl crate::RemoteCall for SendCustomRequest {
    type Return = crate::enums::DataJSON;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnswerWebhookJSONQuery {
    pub query_id: i64,
    pub data: crate::enums::DataJSON,
}
impl crate::Identifiable for AnswerWebhookJSONQuery {
    const CONSTRUCTOR_ID: u32 = 0xe6213f4d;
}
impl crate::Serializable for AnswerWebhookJSONQuery {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.query_id.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::RemoteCall for AnswerWebhookJSONQuery {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotCommands {
    pub scope: crate::enums::BotCommandScope,
    pub lang_code: String,
    pub commands: Vec<crate::enums::BotCommand>,
}
impl crate::Identifiable for SetBotCommands {
    const CONSTRUCTOR_ID: u32 = 0x0517165a;
}
impl crate::Serializable for SetBotCommands {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.scope.serialize(buf);
        self.lang_code.serialize(buf);
        self.commands.serialize(buf);
    }
}
impl crate::RemoteCall for SetBotCommands {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResetBotCommands {
    pub scope: crate::enums::BotCommandScope,
    pub lang_code: String,
}
impl crate::Identifiable for ResetBotCommands {
    const CONSTRUCTOR_ID: u32 = 0x3d8de0f9;
}
impl crate::Serializable for ResetBotCommands {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.scope.serialize(buf);
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for ResetBotCommands {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotCommands {
    pub scope: crate::enums::BotCommandScope,
    pub lang_code: String,
}
impl crate::Identifiable for GetBotCommands {
    const CONSTRUCTOR_ID: u32 = 0xe34c0dd6;
}
impl crate::Serializable for GetBotCommands {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.scope.serialize(buf);
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for GetBotCommands {
    type Return = Vec<crate::enums::BotCommand>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotMenuButton {
    pub user_id: crate::enums::InputUser,
    pub button: crate::enums::BotMenuButton,
}
impl crate::Identifiable for SetBotMenuButton {
    const CONSTRUCTOR_ID: u32 = 0x4504d54f;
}
impl crate::Serializable for SetBotMenuButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.button.serialize(buf);
    }
}
impl crate::RemoteCall for SetBotMenuButton {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotMenuButton {
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for GetBotMenuButton {
    const CONSTRUCTOR_ID: u32 = 0x9c60eb28;
}
impl crate::Serializable for GetBotMenuButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetBotMenuButton {
    type Return = crate::enums::BotMenuButton;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotBroadcastDefaultAdminRights {
    pub admin_rights: crate::enums::ChatAdminRights,
}
impl crate::Identifiable for SetBotBroadcastDefaultAdminRights {
    const CONSTRUCTOR_ID: u32 = 0x788464e1;
}
impl crate::Serializable for SetBotBroadcastDefaultAdminRights {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.admin_rights.serialize(buf);
    }
}
impl crate::RemoteCall for SetBotBroadcastDefaultAdminRights {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotGroupDefaultAdminRights {
    pub admin_rights: crate::enums::ChatAdminRights,
}
impl crate::Identifiable for SetBotGroupDefaultAdminRights {
    const CONSTRUCTOR_ID: u32 = 0x925ec9ea;
}
impl crate::Serializable for SetBotGroupDefaultAdminRights {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.admin_rights.serialize(buf);
    }
}
impl crate::RemoteCall for SetBotGroupDefaultAdminRights {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotInfo {
    pub bot: Option<crate::enums::InputUser>,
    pub lang_code: String,
    pub name: Option<String>,
    pub about: Option<String>,
    pub description: Option<String>,
}
impl crate::Identifiable for SetBotInfo {
    const CONSTRUCTOR_ID: u32 = 0x10cf3123;
}
impl crate::Serializable for SetBotInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.bot.is_some() { _flag_flags |= 1 << 2; }
        if self.name.is_some() { _flag_flags |= 1 << 3; }
        if self.about.is_some() { _flag_flags |= 1 << 0; }
        if self.description.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.bot { v.serialize(buf); }
        self.lang_code.serialize(buf);
        if let Some(ref v) = self.name { v.serialize(buf); }
        if let Some(ref v) = self.about { v.serialize(buf); }
        if let Some(ref v) = self.description { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetBotInfo {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotInfo {
    pub bot: Option<crate::enums::InputUser>,
    pub lang_code: String,
}
impl crate::Identifiable for GetBotInfo {
    const CONSTRUCTOR_ID: u32 = 0xdcd914fd;
}
impl crate::Serializable for GetBotInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.bot.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.bot { v.serialize(buf); }
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for GetBotInfo {
    type Return = crate::enums::bots::BotInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderUsernames {
    pub bot: crate::enums::InputUser,
    pub order: Vec<String>,
}
impl crate::Identifiable for ReorderUsernames {
    const CONSTRUCTOR_ID: u32 = 0x9709b1c2;
}
impl crate::Serializable for ReorderUsernames {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderUsernames {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleUsername {
    pub bot: crate::enums::InputUser,
    pub username: String,
    pub active: bool,
}
impl crate::Identifiable for ToggleUsername {
    const CONSTRUCTOR_ID: u32 = 0x053ca973;
}
impl crate::Serializable for ToggleUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.username.serialize(buf);
        self.active.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanSendMessage {
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for CanSendMessage {
    const CONSTRUCTOR_ID: u32 = 0x1359f4e6;
}
impl crate::Serializable for CanSendMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for CanSendMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AllowSendMessage {
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for AllowSendMessage {
    const CONSTRUCTOR_ID: u32 = 0xf132e3ef;
}
impl crate::Serializable for AllowSendMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for AllowSendMessage {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvokeWebViewCustomMethod {
    pub bot: crate::enums::InputUser,
    pub custom_method: String,
    pub params: crate::enums::DataJSON,
}
impl crate::Identifiable for InvokeWebViewCustomMethod {
    const CONSTRUCTOR_ID: u32 = 0x087fc5e7;
}
impl crate::Serializable for InvokeWebViewCustomMethod {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.custom_method.serialize(buf);
        self.params.serialize(buf);
    }
}
impl crate::RemoteCall for InvokeWebViewCustomMethod {
    type Return = crate::enums::DataJSON;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPopularAppBots {
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetPopularAppBots {
    const CONSTRUCTOR_ID: u32 = 0xc2510192;
}
impl crate::Serializable for GetPopularAppBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetPopularAppBots {
    type Return = crate::enums::bots::PopularAppBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddPreviewMedia {
    pub bot: crate::enums::InputUser,
    pub lang_code: String,
    pub media: crate::enums::InputMedia,
}
impl crate::Identifiable for AddPreviewMedia {
    const CONSTRUCTOR_ID: u32 = 0x17aeb75a;
}
impl crate::Serializable for AddPreviewMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.lang_code.serialize(buf);
        self.media.serialize(buf);
    }
}
impl crate::RemoteCall for AddPreviewMedia {
    type Return = crate::enums::BotPreviewMedia;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditPreviewMedia {
    pub bot: crate::enums::InputUser,
    pub lang_code: String,
    pub media: crate::enums::InputMedia,
    pub new_media: crate::enums::InputMedia,
}
impl crate::Identifiable for EditPreviewMedia {
    const CONSTRUCTOR_ID: u32 = 0x8525606f;
}
impl crate::Serializable for EditPreviewMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.lang_code.serialize(buf);
        self.media.serialize(buf);
        self.new_media.serialize(buf);
    }
}
impl crate::RemoteCall for EditPreviewMedia {
    type Return = crate::enums::BotPreviewMedia;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeletePreviewMedia {
    pub bot: crate::enums::InputUser,
    pub lang_code: String,
    pub media: Vec<crate::enums::InputMedia>,
}
impl crate::Identifiable for DeletePreviewMedia {
    const CONSTRUCTOR_ID: u32 = 0x2d0135b3;
}
impl crate::Serializable for DeletePreviewMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.lang_code.serialize(buf);
        self.media.serialize(buf);
    }
}
impl crate::RemoteCall for DeletePreviewMedia {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderPreviewMedias {
    pub bot: crate::enums::InputUser,
    pub lang_code: String,
    pub order: Vec<crate::enums::InputMedia>,
}
impl crate::Identifiable for ReorderPreviewMedias {
    const CONSTRUCTOR_ID: u32 = 0xb627f3aa;
}
impl crate::Serializable for ReorderPreviewMedias {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.lang_code.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderPreviewMedias {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPreviewInfo {
    pub bot: crate::enums::InputUser,
    pub lang_code: String,
}
impl crate::Identifiable for GetPreviewInfo {
    const CONSTRUCTOR_ID: u32 = 0x423ab3ad;
}
impl crate::Serializable for GetPreviewInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for GetPreviewInfo {
    type Return = crate::enums::bots::PreviewInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPreviewMedias {
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for GetPreviewMedias {
    const CONSTRUCTOR_ID: u32 = 0xa2a5594d;
}
impl crate::Serializable for GetPreviewMedias {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for GetPreviewMedias {
    type Return = Vec<crate::enums::BotPreviewMedia>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateUserEmojiStatus {
    pub user_id: crate::enums::InputUser,
    pub emoji_status: crate::enums::EmojiStatus,
}
impl crate::Identifiable for UpdateUserEmojiStatus {
    const CONSTRUCTOR_ID: u32 = 0xed9f30c5;
}
impl crate::Serializable for UpdateUserEmojiStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.emoji_status.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateUserEmojiStatus {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleUserEmojiStatusPermission {
    pub bot: crate::enums::InputUser,
    pub enabled: bool,
}
impl crate::Identifiable for ToggleUserEmojiStatusPermission {
    const CONSTRUCTOR_ID: u32 = 0x06de6392;
}
impl crate::Serializable for ToggleUserEmojiStatusPermission {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleUserEmojiStatusPermission {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckDownloadFileParams {
    pub bot: crate::enums::InputUser,
    pub file_name: String,
    pub url: String,
}
impl crate::Identifiable for CheckDownloadFileParams {
    const CONSTRUCTOR_ID: u32 = 0x50077589;
}
impl crate::Serializable for CheckDownloadFileParams {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.file_name.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::RemoteCall for CheckDownloadFileParams {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAdminedBots {}
impl crate::Identifiable for GetAdminedBots {
    const CONSTRUCTOR_ID: u32 = 0xb0711d83;
}
impl crate::Serializable for GetAdminedBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAdminedBots {
    type Return = Vec<crate::enums::User>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateStarRefProgram {
    pub bot: crate::enums::InputUser,
    pub commission_permille: i32,
    pub duration_months: Option<i32>,
}
impl crate::Identifiable for UpdateStarRefProgram {
    const CONSTRUCTOR_ID: u32 = 0x778b5ab3;
}
impl crate::Serializable for UpdateStarRefProgram {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.duration_months.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.bot.serialize(buf);
        self.commission_permille.serialize(buf);
        if let Some(ref v) = self.duration_months { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateStarRefProgram {
    type Return = crate::enums::StarRefProgram;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetCustomVerification {
    pub enabled: bool,
    pub bot: Option<crate::enums::InputUser>,
    pub peer: crate::enums::InputPeer,
    pub custom_description: Option<crate::enums::TextWithEntities>,
}
impl crate::Identifiable for SetCustomVerification {
    const CONSTRUCTOR_ID: u32 = 0xf4946757;
}
impl crate::Serializable for SetCustomVerification {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.enabled { _flag_flags |= 1 << 1; }
        if self.bot.is_some() { _flag_flags |= 1 << 0; }
        if self.custom_description.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.bot { v.serialize(buf); }
        self.peer.serialize(buf);
        if let Some(ref v) = self.custom_description { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetCustomVerification {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotRecommendations {
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for GetBotRecommendations {
    const CONSTRUCTOR_ID: u32 = 0xa1b70815;
}
impl crate::Serializable for GetBotRecommendations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for GetBotRecommendations {
    type Return = crate::enums::users::Users;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckUsername {
    pub additional: bool,
    pub username: String,
}
impl crate::Identifiable for CheckUsername {
    const CONSTRUCTOR_ID: u32 = 0xe3ac4c61;
}
impl crate::Serializable for CheckUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.additional { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.username.serialize(buf);
    }
}
impl crate::RemoteCall for CheckUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateBot {
    pub via_deeplink: bool,
    pub name: String,
    pub username: String,
    pub manager_id: crate::enums::InputUser,
}
impl crate::Identifiable for CreateBot {
    const CONSTRUCTOR_ID: u32 = 0xe5b17f2b;
}
impl crate::Serializable for CreateBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.via_deeplink { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.name.serialize(buf);
        self.username.serialize(buf);
        self.manager_id.serialize(buf);
    }
}
impl crate::RemoteCall for CreateBot {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportBotToken {
    pub bot: crate::enums::InputUser,
    pub revoke: bool,
}
impl crate::Identifiable for ExportBotToken {
    const CONSTRUCTOR_ID: u32 = 0xbd0d99eb;
}
impl crate::Serializable for ExportBotToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.revoke.serialize(buf);
    }
}
impl crate::RemoteCall for ExportBotToken {
    type Return = crate::enums::bots::ExportedBotToken;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestWebViewButton {
    pub user_id: crate::enums::InputUser,
    pub button: crate::enums::KeyboardButton,
}
impl crate::Identifiable for RequestWebViewButton {
    const CONSTRUCTOR_ID: u32 = 0x31a2a35e;
}
impl crate::Serializable for RequestWebViewButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.button.serialize(buf);
    }
}
impl crate::RemoteCall for RequestWebViewButton {
    type Return = crate::enums::bots::RequestedButton;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRequestedWebViewButton {
    pub bot: crate::enums::InputUser,
    pub webapp_req_id: String,
}
impl crate::Identifiable for GetRequestedWebViewButton {
    const CONSTRUCTOR_ID: u32 = 0xbf25b7f3;
}
impl crate::Serializable for GetRequestedWebViewButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.webapp_req_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetRequestedWebViewButton {
    type Return = crate::enums::KeyboardButton;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAccessSettings {
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for GetAccessSettings {
    const CONSTRUCTOR_ID: u32 = 0x213853a3;
}
impl crate::Serializable for GetAccessSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for GetAccessSettings {
    type Return = crate::enums::bots::AccessSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditAccessSettings {
    pub restricted: bool,
    pub bot: crate::enums::InputUser,
    pub add_users: Option<Vec<crate::enums::InputUser>>,
}
impl crate::Identifiable for EditAccessSettings {
    const CONSTRUCTOR_ID: u32 = 0x31813cd8;
}
impl crate::Serializable for EditAccessSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.restricted { _flag_flags |= 1 << 0; }
        if self.add_users.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.bot.serialize(buf);
        if let Some(ref v) = self.add_users { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditAccessSettings {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetJoinChatResults {
    pub query_id: i64,
    pub result: crate::enums::JoinChatBotResult,
}
impl crate::Identifiable for SetJoinChatResults {
    const CONSTRUCTOR_ID: u32 = 0xe71a4810;
}
impl crate::Serializable for SetJoinChatResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.query_id.serialize(buf);
        self.result.serialize(buf);
    }
}
impl crate::RemoteCall for SetJoinChatResults {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddUsername {
    pub bot: crate::enums::InputUser,
    pub username: String,
}
impl crate::Identifiable for AddUsername {
    const CONSTRUCTOR_ID: u32 = 0x3501c08a;
}
impl crate::Serializable for AddUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.username.serialize(buf);
    }
}
impl crate::RemoteCall for AddUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RemoveUsername {
    pub bot: crate::enums::InputUser,
    pub username: String,
}
impl crate::Identifiable for RemoveUsername {
    const CONSTRUCTOR_ID: u32 = 0xc704147d;
}
impl crate::Serializable for RemoveUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.username.serialize(buf);
    }
}
impl crate::RemoteCall for RemoveUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotSettings {
    pub bot: Option<crate::enums::InputUser>,
    pub inline_mode: Option<bool>,
    pub inline_placeholder: Option<String>,
    pub inline_geo: Option<bool>,
    pub inline_feedback: Option<i32>,
    pub nochats: Option<bool>,
    pub chat_history: Option<bool>,
    pub business: Option<bool>,
    pub can_manage_bots: Option<bool>,
    pub guestchat: Option<bool>,
    pub guard: Option<bool>,
    pub forum_view: Option<bool>,
    pub forum_can_manage_topics: Option<bool>,
    pub forum_sidebar: Option<bool>,
    pub bot_to_bot_communication_mode: Option<bool>,
    pub callback_mode: Option<String>,
}
impl crate::Identifiable for SetBotSettings {
    const CONSTRUCTOR_ID: u32 = 0x7cc0c0ca;
}
impl crate::Serializable for SetBotSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.bot.is_some() { _flag_flags |= 1 << 0; }
        if self.inline_mode.is_some() { _flag_flags |= 1 << 1; }
        if self.inline_placeholder.is_some() { _flag_flags |= 1 << 2; }
        if self.inline_geo.is_some() { _flag_flags |= 1 << 3; }
        if self.inline_feedback.is_some() { _flag_flags |= 1 << 4; }
        if self.nochats.is_some() { _flag_flags |= 1 << 5; }
        if self.chat_history.is_some() { _flag_flags |= 1 << 6; }
        if self.business.is_some() { _flag_flags |= 1 << 7; }
        if self.can_manage_bots.is_some() { _flag_flags |= 1 << 8; }
        if self.guestchat.is_some() { _flag_flags |= 1 << 9; }
        if self.guard.is_some() { _flag_flags |= 1 << 10; }
        if self.forum_view.is_some() { _flag_flags |= 1 << 11; }
        if self.forum_can_manage_topics.is_some() { _flag_flags |= 1 << 12; }
        if self.forum_sidebar.is_some() { _flag_flags |= 1 << 13; }
        if self.bot_to_bot_communication_mode.is_some() { _flag_flags |= 1 << 14; }
        if self.callback_mode.is_some() { _flag_flags |= 1 << 15; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.bot { v.serialize(buf); }
        if let Some(ref v) = self.inline_mode { v.serialize(buf); }
        if let Some(ref v) = self.inline_placeholder { v.serialize(buf); }
        if let Some(ref v) = self.inline_geo { v.serialize(buf); }
        if let Some(ref v) = self.inline_feedback { v.serialize(buf); }
        if let Some(ref v) = self.nochats { v.serialize(buf); }
        if let Some(ref v) = self.chat_history { v.serialize(buf); }
        if let Some(ref v) = self.business { v.serialize(buf); }
        if let Some(ref v) = self.can_manage_bots { v.serialize(buf); }
        if let Some(ref v) = self.guestchat { v.serialize(buf); }
        if let Some(ref v) = self.guard { v.serialize(buf); }
        if let Some(ref v) = self.forum_view { v.serialize(buf); }
        if let Some(ref v) = self.forum_can_manage_topics { v.serialize(buf); }
        if let Some(ref v) = self.forum_sidebar { v.serialize(buf); }
        if let Some(ref v) = self.bot_to_bot_communication_mode { v.serialize(buf); }
        if let Some(ref v) = self.callback_mode { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetBotSettings {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetProfileWidgetQueryAnswer {
    pub bot: crate::enums::InputUser,
    pub query_type: crate::enums::WidgetQueryType,
    pub data: Vec<u8>,
}
impl crate::Identifiable for GetProfileWidgetQueryAnswer {
    const CONSTRUCTOR_ID: u32 = 0x85748074;
}
impl crate::Serializable for GetProfileWidgetQueryAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.query_type.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::RemoteCall for GetProfileWidgetQueryAnswer {
    type Return = crate::enums::messages::BotWidgetQueryAnswer;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditProfileWidgetData {
    pub cache_time: Option<i32>,
    pub public_data: String,
}
impl crate::Identifiable for EditProfileWidgetData {
    const CONSTRUCTOR_ID: u32 = 0x35ff9572;
}
impl crate::Serializable for EditProfileWidgetData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.cache_time.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.cache_time { v.serialize(buf); }
        self.public_data.serialize(buf);
    }
}
impl crate::RemoteCall for EditProfileWidgetData {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditProfileWidgetChatData {
    pub user_id: crate::enums::InputUser,
    pub chat_data: String,
}
impl crate::Identifiable for EditProfileWidgetChatData {
    const CONSTRUCTOR_ID: u32 = 0xfcc22359;
}
impl crate::Serializable for EditProfileWidgetChatData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.chat_data.serialize(buf);
    }
}
impl crate::RemoteCall for EditProfileWidgetChatData {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetProfileWidgetPublicData {
    pub bot: crate::enums::InputUser,
    pub hash: i64,
}
impl crate::Identifiable for GetProfileWidgetPublicData {
    const CONSTRUCTOR_ID: u32 = 0x72a0d773;
}
impl crate::Serializable for GetProfileWidgetPublicData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetProfileWidgetPublicData {
    type Return = crate::enums::messages::WidgetPublicData;
}

