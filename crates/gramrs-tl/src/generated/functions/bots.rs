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
    pub custom_description: Option<String>,
}
impl crate::Identifiable for SetCustomVerification {
    const CONSTRUCTOR_ID: u32 = 0x8b89dfbd;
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

