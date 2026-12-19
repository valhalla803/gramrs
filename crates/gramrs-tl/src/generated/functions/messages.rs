#[derive(Clone, Debug, PartialEq)]
pub struct GetMessages {
    pub id: Vec<crate::enums::InputMessage>,
}
impl crate::Identifiable for GetMessages {
    const CONSTRUCTOR_ID: u32 = 0x63c66506;
}
impl crate::Serializable for GetMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessages {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDialogs {
    pub exclude_pinned: bool,
    pub folder_id: Option<i32>,
    pub offset_date: i32,
    pub offset_id: i32,
    pub offset_peer: crate::enums::InputPeer,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetDialogs {
    const CONSTRUCTOR_ID: u32 = 0xa0f4cb4f;
}
impl crate::Serializable for GetDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.exclude_pinned { _flag_flags |= 1 << 0; }
        if self.folder_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.folder_id { v.serialize(buf); }
        self.offset_date.serialize(buf);
        self.offset_id.serialize(buf);
        self.offset_peer.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetDialogs {
    type Return = crate::enums::messages::Dialogs;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetHistory {
    pub peer: crate::enums::InputPeer,
    pub offset_id: i32,
    pub offset_date: i32,
    pub add_offset: i32,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetHistory {
    const CONSTRUCTOR_ID: u32 = 0x4423e6c5;
}
impl crate::Serializable for GetHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.offset_id.serialize(buf);
        self.offset_date.serialize(buf);
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetHistory {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub peer: crate::enums::InputPeer,
    pub q: String,
    pub from_id: Option<crate::enums::InputPeer>,
    pub saved_peer_id: Option<crate::enums::InputPeer>,
    pub saved_reaction: Option<Vec<crate::enums::Reaction>>,
    pub top_msg_id: Option<i32>,
    pub filter: crate::enums::MessagesFilter,
    pub min_date: i32,
    pub max_date: i32,
    pub offset_id: i32,
    pub add_offset: i32,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
    pub hash: i64,
}
impl crate::Identifiable for Search {
    const CONSTRUCTOR_ID: u32 = 0x29ee847a;
}
impl crate::Serializable for Search {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.from_id.is_some() { _flag_flags |= 1 << 0; }
        if self.saved_peer_id.is_some() { _flag_flags |= 1 << 2; }
        if self.saved_reaction.is_some() { _flag_flags |= 1 << 3; }
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.q.serialize(buf);
        if let Some(ref v) = self.from_id { v.serialize(buf); }
        if let Some(ref v) = self.saved_peer_id { v.serialize(buf); }
        if let Some(ref v) = self.saved_reaction { v.serialize(buf); }
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        self.filter.serialize(buf);
        self.min_date.serialize(buf);
        self.max_date.serialize(buf);
        self.offset_id.serialize(buf);
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for Search {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadHistory {
    pub peer: crate::enums::InputPeer,
    pub max_id: i32,
}
impl crate::Identifiable for ReadHistory {
    const CONSTRUCTOR_ID: u32 = 0x0e306d3a;
}
impl crate::Serializable for ReadHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.max_id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadHistory {
    type Return = crate::enums::messages::AffectedMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteHistory {
    pub just_clear: bool,
    pub revoke: bool,
    pub peer: crate::enums::InputPeer,
    pub max_id: i32,
    pub min_date: Option<i32>,
    pub max_date: Option<i32>,
}
impl crate::Identifiable for DeleteHistory {
    const CONSTRUCTOR_ID: u32 = 0xb08f922a;
}
impl crate::Serializable for DeleteHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.just_clear { _flag_flags |= 1 << 0; }
        if self.revoke { _flag_flags |= 1 << 1; }
        if self.min_date.is_some() { _flag_flags |= 1 << 2; }
        if self.max_date.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.max_id.serialize(buf);
        if let Some(ref v) = self.min_date { v.serialize(buf); }
        if let Some(ref v) = self.max_date { v.serialize(buf); }
    }
}
impl crate::RemoteCall for DeleteHistory {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteMessages {
    pub revoke: bool,
    pub id: Vec<i32>,
}
impl crate::Identifiable for DeleteMessages {
    const CONSTRUCTOR_ID: u32 = 0xe58e95d2;
}
impl crate::Serializable for DeleteMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.revoke { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteMessages {
    type Return = crate::enums::messages::AffectedMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReceivedMessages {
    pub max_id: i32,
}
impl crate::Identifiable for ReceivedMessages {
    const CONSTRUCTOR_ID: u32 = 0x05a954c0;
}
impl crate::Serializable for ReceivedMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.max_id.serialize(buf);
    }
}
impl crate::RemoteCall for ReceivedMessages {
    type Return = Vec<crate::enums::ReceivedNotifyMessage>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetTyping {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
    pub action: crate::enums::SendMessageAction,
}
impl crate::Identifiable for SetTyping {
    const CONSTRUCTOR_ID: u32 = 0x58943ee2;
}
impl crate::Serializable for SetTyping {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        self.action.serialize(buf);
    }
}
impl crate::RemoteCall for SetTyping {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendMessage {
    pub no_webpage: bool,
    pub silent: bool,
    pub background: bool,
    pub clear_draft: bool,
    pub noforwards: bool,
    pub update_stickersets_order: bool,
    pub invert_media: bool,
    pub allow_paid_floodskip: bool,
    pub peer: crate::enums::InputPeer,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub message: String,
    pub random_id: i64,
    pub reply_markup: Option<crate::enums::ReplyMarkup>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub schedule_date: Option<i32>,
    pub schedule_repeat_period: Option<i32>,
    pub send_as: Option<crate::enums::InputPeer>,
    pub quick_reply_shortcut: Option<crate::enums::InputQuickReplyShortcut>,
    pub effect: Option<i64>,
    pub allow_paid_stars: Option<i64>,
    pub suggested_post: Option<crate::enums::SuggestedPost>,
    pub rich_message: Option<crate::enums::InputRichMessage>,
}
impl crate::Identifiable for SendMessage {
    const CONSTRUCTOR_ID: u32 = 0xfef48f62;
}
impl crate::Serializable for SendMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.no_webpage { _flag_flags |= 1 << 1; }
        if self.silent { _flag_flags |= 1 << 5; }
        if self.background { _flag_flags |= 1 << 6; }
        if self.clear_draft { _flag_flags |= 1 << 7; }
        if self.noforwards { _flag_flags |= 1 << 14; }
        if self.update_stickersets_order { _flag_flags |= 1 << 15; }
        if self.invert_media { _flag_flags |= 1 << 16; }
        if self.allow_paid_floodskip { _flag_flags |= 1 << 19; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 0; }
        if self.reply_markup.is_some() { _flag_flags |= 1 << 2; }
        if self.entities.is_some() { _flag_flags |= 1 << 3; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 10; }
        if self.schedule_repeat_period.is_some() { _flag_flags |= 1 << 24; }
        if self.send_as.is_some() { _flag_flags |= 1 << 13; }
        if self.quick_reply_shortcut.is_some() { _flag_flags |= 1 << 17; }
        if self.effect.is_some() { _flag_flags |= 1 << 18; }
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 21; }
        if self.suggested_post.is_some() { _flag_flags |= 1 << 22; }
        if self.rich_message.is_some() { _flag_flags |= 1 << 23; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        self.message.serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.reply_markup { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
        if let Some(ref v) = self.schedule_repeat_period { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
        if let Some(ref v) = self.quick_reply_shortcut { v.serialize(buf); }
        if let Some(ref v) = self.effect { v.serialize(buf); }
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
        if let Some(ref v) = self.suggested_post { v.serialize(buf); }
        if let Some(ref v) = self.rich_message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendMessage {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendMedia {
    pub silent: bool,
    pub background: bool,
    pub clear_draft: bool,
    pub noforwards: bool,
    pub update_stickersets_order: bool,
    pub invert_media: bool,
    pub allow_paid_floodskip: bool,
    pub peer: crate::enums::InputPeer,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub media: crate::enums::InputMedia,
    pub message: String,
    pub random_id: i64,
    pub reply_markup: Option<crate::enums::ReplyMarkup>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub schedule_date: Option<i32>,
    pub schedule_repeat_period: Option<i32>,
    pub send_as: Option<crate::enums::InputPeer>,
    pub quick_reply_shortcut: Option<crate::enums::InputQuickReplyShortcut>,
    pub effect: Option<i64>,
    pub allow_paid_stars: Option<i64>,
    pub suggested_post: Option<crate::enums::SuggestedPost>,
}
impl crate::Identifiable for SendMedia {
    const CONSTRUCTOR_ID: u32 = 0x0330e77f;
}
impl crate::Serializable for SendMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 5; }
        if self.background { _flag_flags |= 1 << 6; }
        if self.clear_draft { _flag_flags |= 1 << 7; }
        if self.noforwards { _flag_flags |= 1 << 14; }
        if self.update_stickersets_order { _flag_flags |= 1 << 15; }
        if self.invert_media { _flag_flags |= 1 << 16; }
        if self.allow_paid_floodskip { _flag_flags |= 1 << 19; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 0; }
        if self.reply_markup.is_some() { _flag_flags |= 1 << 2; }
        if self.entities.is_some() { _flag_flags |= 1 << 3; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 10; }
        if self.schedule_repeat_period.is_some() { _flag_flags |= 1 << 24; }
        if self.send_as.is_some() { _flag_flags |= 1 << 13; }
        if self.quick_reply_shortcut.is_some() { _flag_flags |= 1 << 17; }
        if self.effect.is_some() { _flag_flags |= 1 << 18; }
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 21; }
        if self.suggested_post.is_some() { _flag_flags |= 1 << 22; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        self.media.serialize(buf);
        self.message.serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.reply_markup { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
        if let Some(ref v) = self.schedule_repeat_period { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
        if let Some(ref v) = self.quick_reply_shortcut { v.serialize(buf); }
        if let Some(ref v) = self.effect { v.serialize(buf); }
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
        if let Some(ref v) = self.suggested_post { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendMedia {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForwardMessages {
    pub silent: bool,
    pub background: bool,
    pub with_my_score: bool,
    pub drop_author: bool,
    pub drop_media_captions: bool,
    pub noforwards: bool,
    pub allow_paid_floodskip: bool,
    pub from_ephemeral: bool,
    pub from_peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
    pub random_id: Vec<i64>,
    pub to_peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub schedule_date: Option<i32>,
    pub schedule_repeat_period: Option<i32>,
    pub send_as: Option<crate::enums::InputPeer>,
    pub quick_reply_shortcut: Option<crate::enums::InputQuickReplyShortcut>,
    pub effect: Option<i64>,
    pub video_timestamp: Option<i32>,
    pub allow_paid_stars: Option<i64>,
    pub suggested_post: Option<crate::enums::SuggestedPost>,
}
impl crate::Identifiable for ForwardMessages {
    const CONSTRUCTOR_ID: u32 = 0x13704a7c;
}
impl crate::Serializable for ForwardMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 5; }
        if self.background { _flag_flags |= 1 << 6; }
        if self.with_my_score { _flag_flags |= 1 << 8; }
        if self.drop_author { _flag_flags |= 1 << 11; }
        if self.drop_media_captions { _flag_flags |= 1 << 12; }
        if self.noforwards { _flag_flags |= 1 << 14; }
        if self.allow_paid_floodskip { _flag_flags |= 1 << 19; }
        if self.from_ephemeral { _flag_flags |= 1 << 25; }
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 9; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 22; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 10; }
        if self.schedule_repeat_period.is_some() { _flag_flags |= 1 << 24; }
        if self.send_as.is_some() { _flag_flags |= 1 << 13; }
        if self.quick_reply_shortcut.is_some() { _flag_flags |= 1 << 17; }
        if self.effect.is_some() { _flag_flags |= 1 << 18; }
        if self.video_timestamp.is_some() { _flag_flags |= 1 << 20; }
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 21; }
        if self.suggested_post.is_some() { _flag_flags |= 1 << 23; }
        (_flag_flags as i32).serialize(buf);
        self.from_peer.serialize(buf);
        self.id.serialize(buf);
        self.random_id.serialize(buf);
        self.to_peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
        if let Some(ref v) = self.schedule_repeat_period { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
        if let Some(ref v) = self.quick_reply_shortcut { v.serialize(buf); }
        if let Some(ref v) = self.effect { v.serialize(buf); }
        if let Some(ref v) = self.video_timestamp { v.serialize(buf); }
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
        if let Some(ref v) = self.suggested_post { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ForwardMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportSpam {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for ReportSpam {
    const CONSTRUCTOR_ID: u32 = 0xcf1592db;
}
impl crate::Serializable for ReportSpam {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ReportSpam {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPeerSettings {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetPeerSettings {
    const CONSTRUCTOR_ID: u32 = 0xefd9a6a2;
}
impl crate::Serializable for GetPeerSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetPeerSettings {
    type Return = crate::enums::messages::PeerSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
    pub option: Vec<u8>,
    pub message: String,
}
impl crate::Identifiable for Report {
    const CONSTRUCTOR_ID: u32 = 0xfc78af9b;
}
impl crate::Serializable for Report {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.option.serialize(buf);
        self.message.serialize(buf);
    }
}
impl crate::RemoteCall for Report {
    type Return = crate::enums::ReportResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChats {
    pub id: Vec<i64>,
}
impl crate::Identifiable for GetChats {
    const CONSTRUCTOR_ID: u32 = 0x49e9528f;
}
impl crate::Serializable for GetChats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetChats {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFullChat {
    pub chat_id: i64,
}
impl crate::Identifiable for GetFullChat {
    const CONSTRUCTOR_ID: u32 = 0xaeb00b34;
}
impl crate::Serializable for GetFullChat {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chat_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetFullChat {
    type Return = crate::enums::messages::ChatFull;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChatTitle {
    pub chat_id: i64,
    pub title: String,
}
impl crate::Identifiable for EditChatTitle {
    const CONSTRUCTOR_ID: u32 = 0x73783ffd;
}
impl crate::Serializable for EditChatTitle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chat_id.serialize(buf);
        self.title.serialize(buf);
    }
}
impl crate::RemoteCall for EditChatTitle {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChatPhoto {
    pub chat_id: i64,
    pub photo: crate::enums::InputChatPhoto,
}
impl crate::Identifiable for EditChatPhoto {
    const CONSTRUCTOR_ID: u32 = 0x35ddd674;
}
impl crate::Serializable for EditChatPhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chat_id.serialize(buf);
        self.photo.serialize(buf);
    }
}
impl crate::RemoteCall for EditChatPhoto {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddChatUser {
    pub chat_id: i64,
    pub user_id: crate::enums::InputUser,
    pub fwd_limit: i32,
}
impl crate::Identifiable for AddChatUser {
    const CONSTRUCTOR_ID: u32 = 0xcbc6d107;
}
impl crate::Serializable for AddChatUser {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chat_id.serialize(buf);
        self.user_id.serialize(buf);
        self.fwd_limit.serialize(buf);
    }
}
impl crate::RemoteCall for AddChatUser {
    type Return = crate::enums::messages::InvitedUsers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteChatUser {
    pub revoke_history: bool,
    pub chat_id: i64,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for DeleteChatUser {
    const CONSTRUCTOR_ID: u32 = 0xa2185cab;
}
impl crate::Serializable for DeleteChatUser {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.revoke_history { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.chat_id.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteChatUser {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateChat {
    pub users: Vec<crate::enums::InputUser>,
    pub title: String,
    pub ttl_period: Option<i32>,
}
impl crate::Identifiable for CreateChat {
    const CONSTRUCTOR_ID: u32 = 0x92ceddd4;
}
impl crate::Serializable for CreateChat {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.ttl_period.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.users.serialize(buf);
        self.title.serialize(buf);
        if let Some(ref v) = self.ttl_period { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateChat {
    type Return = crate::enums::messages::InvitedUsers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDhConfig {
    pub version: i32,
    pub random_length: i32,
}
impl crate::Identifiable for GetDhConfig {
    const CONSTRUCTOR_ID: u32 = 0x26cf8950;
}
impl crate::Serializable for GetDhConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.version.serialize(buf);
        self.random_length.serialize(buf);
    }
}
impl crate::RemoteCall for GetDhConfig {
    type Return = crate::enums::messages::DhConfig;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestEncryption {
    pub user_id: crate::enums::InputUser,
    pub random_id: i32,
    pub g_a: Vec<u8>,
}
impl crate::Identifiable for RequestEncryption {
    const CONSTRUCTOR_ID: u32 = 0xf64daf43;
}
impl crate::Serializable for RequestEncryption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.random_id.serialize(buf);
        self.g_a.serialize(buf);
    }
}
impl crate::RemoteCall for RequestEncryption {
    type Return = crate::enums::EncryptedChat;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptEncryption {
    pub peer: crate::enums::InputEncryptedChat,
    pub g_b: Vec<u8>,
    pub key_fingerprint: i64,
}
impl crate::Identifiable for AcceptEncryption {
    const CONSTRUCTOR_ID: u32 = 0x3dbc0415;
}
impl crate::Serializable for AcceptEncryption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.g_b.serialize(buf);
        self.key_fingerprint.serialize(buf);
    }
}
impl crate::RemoteCall for AcceptEncryption {
    type Return = crate::enums::EncryptedChat;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscardEncryption {
    pub delete_history: bool,
    pub chat_id: i32,
}
impl crate::Identifiable for DiscardEncryption {
    const CONSTRUCTOR_ID: u32 = 0xf393aea0;
}
impl crate::Serializable for DiscardEncryption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.delete_history { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.chat_id.serialize(buf);
    }
}
impl crate::RemoteCall for DiscardEncryption {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetEncryptedTyping {
    pub peer: crate::enums::InputEncryptedChat,
    pub typing: bool,
}
impl crate::Identifiable for SetEncryptedTyping {
    const CONSTRUCTOR_ID: u32 = 0x791451ed;
}
impl crate::Serializable for SetEncryptedTyping {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.typing.serialize(buf);
    }
}
impl crate::RemoteCall for SetEncryptedTyping {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadEncryptedHistory {
    pub peer: crate::enums::InputEncryptedChat,
    pub max_date: i32,
}
impl crate::Identifiable for ReadEncryptedHistory {
    const CONSTRUCTOR_ID: u32 = 0x7f4b690a;
}
impl crate::Serializable for ReadEncryptedHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.max_date.serialize(buf);
    }
}
impl crate::RemoteCall for ReadEncryptedHistory {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendEncrypted {
    pub silent: bool,
    pub peer: crate::enums::InputEncryptedChat,
    pub random_id: i64,
    pub data: Vec<u8>,
}
impl crate::Identifiable for SendEncrypted {
    const CONSTRUCTOR_ID: u32 = 0x44fa7a15;
}
impl crate::Serializable for SendEncrypted {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.random_id.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::RemoteCall for SendEncrypted {
    type Return = crate::enums::messages::SentEncryptedMessage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendEncryptedFile {
    pub silent: bool,
    pub peer: crate::enums::InputEncryptedChat,
    pub random_id: i64,
    pub data: Vec<u8>,
    pub file: crate::enums::InputEncryptedFile,
}
impl crate::Identifiable for SendEncryptedFile {
    const CONSTRUCTOR_ID: u32 = 0x5559481d;
}
impl crate::Serializable for SendEncryptedFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.random_id.serialize(buf);
        self.data.serialize(buf);
        self.file.serialize(buf);
    }
}
impl crate::RemoteCall for SendEncryptedFile {
    type Return = crate::enums::messages::SentEncryptedMessage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendEncryptedService {
    pub peer: crate::enums::InputEncryptedChat,
    pub random_id: i64,
    pub data: Vec<u8>,
}
impl crate::Identifiable for SendEncryptedService {
    const CONSTRUCTOR_ID: u32 = 0x32d439a4;
}
impl crate::Serializable for SendEncryptedService {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.random_id.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::RemoteCall for SendEncryptedService {
    type Return = crate::enums::messages::SentEncryptedMessage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReceivedQueue {
    pub max_qts: i32,
}
impl crate::Identifiable for ReceivedQueue {
    const CONSTRUCTOR_ID: u32 = 0x55a5bb66;
}
impl crate::Serializable for ReceivedQueue {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.max_qts.serialize(buf);
    }
}
impl crate::RemoteCall for ReceivedQueue {
    type Return = Vec<i64>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportEncryptedSpam {
    pub peer: crate::enums::InputEncryptedChat,
}
impl crate::Identifiable for ReportEncryptedSpam {
    const CONSTRUCTOR_ID: u32 = 0x4b0c8c0f;
}
impl crate::Serializable for ReportEncryptedSpam {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ReportEncryptedSpam {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadMessageContents {
    pub id: Vec<i32>,
}
impl crate::Identifiable for ReadMessageContents {
    const CONSTRUCTOR_ID: u32 = 0x36a73f77;
}
impl crate::Serializable for ReadMessageContents {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadMessageContents {
    type Return = crate::enums::messages::AffectedMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStickers {
    pub emoticon: String,
    pub hash: i64,
}
impl crate::Identifiable for GetStickers {
    const CONSTRUCTOR_ID: u32 = 0xd5a5d3a1;
}
impl crate::Serializable for GetStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.emoticon.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetStickers {
    type Return = crate::enums::messages::Stickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAllStickers {
    pub hash: i64,
}
impl crate::Identifiable for GetAllStickers {
    const CONSTRUCTOR_ID: u32 = 0xb8a0a1a8;
}
impl crate::Serializable for GetAllStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetAllStickers {
    type Return = crate::enums::messages::AllStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWebPagePreview {
    pub message: String,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
}
impl crate::Identifiable for GetWebPagePreview {
    const CONSTRUCTOR_ID: u32 = 0x570d6f6f;
}
impl crate::Serializable for GetWebPagePreview {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.entities.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.message.serialize(buf);
        if let Some(ref v) = self.entities { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetWebPagePreview {
    type Return = crate::enums::messages::WebPagePreview;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportChatInvite {
    pub legacy_revoke_permanent: bool,
    pub request_needed: bool,
    pub peer: crate::enums::InputPeer,
    pub expire_date: Option<i32>,
    pub usage_limit: Option<i32>,
    pub title: Option<String>,
    pub subscription_pricing: Option<crate::enums::StarsSubscriptionPricing>,
}
impl crate::Identifiable for ExportChatInvite {
    const CONSTRUCTOR_ID: u32 = 0xa455de90;
}
impl crate::Serializable for ExportChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.legacy_revoke_permanent { _flag_flags |= 1 << 2; }
        if self.request_needed { _flag_flags |= 1 << 3; }
        if self.expire_date.is_some() { _flag_flags |= 1 << 0; }
        if self.usage_limit.is_some() { _flag_flags |= 1 << 1; }
        if self.title.is_some() { _flag_flags |= 1 << 4; }
        if self.subscription_pricing.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.expire_date { v.serialize(buf); }
        if let Some(ref v) = self.usage_limit { v.serialize(buf); }
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.subscription_pricing { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ExportChatInvite {
    type Return = crate::enums::ExportedChatInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckChatInvite {
    pub hash: String,
}
impl crate::Identifiable for CheckChatInvite {
    const CONSTRUCTOR_ID: u32 = 0x3eadb1bb;
}
impl crate::Serializable for CheckChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for CheckChatInvite {
    type Return = crate::enums::ChatInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportChatInvite {
    pub hash: String,
}
impl crate::Identifiable for ImportChatInvite {
    const CONSTRUCTOR_ID: u32 = 0xde91436e;
}
impl crate::Serializable for ImportChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for ImportChatInvite {
    type Return = crate::enums::messages::ChatInviteJoinResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStickerSet {
    pub stickerset: crate::enums::InputStickerSet,
    pub hash: i32,
}
impl crate::Identifiable for GetStickerSet {
    const CONSTRUCTOR_ID: u32 = 0xc8a0ec74;
}
impl crate::Serializable for GetStickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stickerset.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetStickerSet {
    type Return = crate::enums::messages::StickerSet;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstallStickerSet {
    pub stickerset: crate::enums::InputStickerSet,
    pub archived: bool,
}
impl crate::Identifiable for InstallStickerSet {
    const CONSTRUCTOR_ID: u32 = 0xc78fe460;
}
impl crate::Serializable for InstallStickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stickerset.serialize(buf);
        self.archived.serialize(buf);
    }
}
impl crate::RemoteCall for InstallStickerSet {
    type Return = crate::enums::messages::StickerSetInstallResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UninstallStickerSet {
    pub stickerset: crate::enums::InputStickerSet,
}
impl crate::Identifiable for UninstallStickerSet {
    const CONSTRUCTOR_ID: u32 = 0xf96e55de;
}
impl crate::Serializable for UninstallStickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stickerset.serialize(buf);
    }
}
impl crate::RemoteCall for UninstallStickerSet {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartBot {
    pub bot: crate::enums::InputUser,
    pub peer: crate::enums::InputPeer,
    pub random_id: i64,
    pub start_param: String,
}
impl crate::Identifiable for StartBot {
    const CONSTRUCTOR_ID: u32 = 0xe6df7378;
}
impl crate::Serializable for StartBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.peer.serialize(buf);
        self.random_id.serialize(buf);
        self.start_param.serialize(buf);
    }
}
impl crate::RemoteCall for StartBot {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessagesViews {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
    pub increment: bool,
}
impl crate::Identifiable for GetMessagesViews {
    const CONSTRUCTOR_ID: u32 = 0x5784d3e1;
}
impl crate::Serializable for GetMessagesViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.increment.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessagesViews {
    type Return = crate::enums::messages::MessageViews;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChatAdmin {
    pub chat_id: i64,
    pub user_id: crate::enums::InputUser,
    pub is_admin: bool,
}
impl crate::Identifiable for EditChatAdmin {
    const CONSTRUCTOR_ID: u32 = 0xa85bd1c2;
}
impl crate::Serializable for EditChatAdmin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chat_id.serialize(buf);
        self.user_id.serialize(buf);
        self.is_admin.serialize(buf);
    }
}
impl crate::RemoteCall for EditChatAdmin {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct MigrateChat {
    pub chat_id: i64,
}
impl crate::Identifiable for MigrateChat {
    const CONSTRUCTOR_ID: u32 = 0xa2875319;
}
impl crate::Serializable for MigrateChat {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chat_id.serialize(buf);
    }
}
impl crate::RemoteCall for MigrateChat {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchGlobal {
    pub broadcasts_only: bool,
    pub groups_only: bool,
    pub users_only: bool,
    pub folder_id: Option<i32>,
    pub community: Option<crate::enums::InputChannel>,
    pub q: String,
    pub filter: crate::enums::MessagesFilter,
    pub min_date: i32,
    pub max_date: i32,
    pub offset_rate: i32,
    pub offset_peer: crate::enums::InputPeer,
    pub offset_id: i32,
    pub limit: i32,
}
impl crate::Identifiable for SearchGlobal {
    const CONSTRUCTOR_ID: u32 = 0x6126a43c;
}
impl crate::Serializable for SearchGlobal {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.broadcasts_only { _flag_flags |= 1 << 1; }
        if self.groups_only { _flag_flags |= 1 << 2; }
        if self.users_only { _flag_flags |= 1 << 3; }
        if self.folder_id.is_some() { _flag_flags |= 1 << 0; }
        if self.community.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.folder_id { v.serialize(buf); }
        if let Some(ref v) = self.community { v.serialize(buf); }
        self.q.serialize(buf);
        self.filter.serialize(buf);
        self.min_date.serialize(buf);
        self.max_date.serialize(buf);
        self.offset_rate.serialize(buf);
        self.offset_peer.serialize(buf);
        self.offset_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for SearchGlobal {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderStickerSets {
    pub masks: bool,
    pub emojis: bool,
    pub order: Vec<i64>,
}
impl crate::Identifiable for ReorderStickerSets {
    const CONSTRUCTOR_ID: u32 = 0x78337739;
}
impl crate::Serializable for ReorderStickerSets {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.masks { _flag_flags |= 1 << 0; }
        if self.emojis { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderStickerSets {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDocumentByHash {
    pub sha256: Vec<u8>,
    pub size: i64,
    pub mime_type: String,
}
impl crate::Identifiable for GetDocumentByHash {
    const CONSTRUCTOR_ID: u32 = 0xb1f2061f;
}
impl crate::Serializable for GetDocumentByHash {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.sha256.serialize(buf);
        self.size.serialize(buf);
        self.mime_type.serialize(buf);
    }
}
impl crate::RemoteCall for GetDocumentByHash {
    type Return = crate::enums::Document;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedGifs {
    pub hash: i64,
}
impl crate::Identifiable for GetSavedGifs {
    const CONSTRUCTOR_ID: u32 = 0x5cf09635;
}
impl crate::Serializable for GetSavedGifs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedGifs {
    type Return = crate::enums::messages::SavedGifs;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveGif {
    pub id: crate::enums::InputDocument,
    pub unsave: bool,
}
impl crate::Identifiable for SaveGif {
    const CONSTRUCTOR_ID: u32 = 0x327a30cb;
}
impl crate::Serializable for SaveGif {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.unsave.serialize(buf);
    }
}
impl crate::RemoteCall for SaveGif {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetInlineBotResults {
    pub bot: crate::enums::InputUser,
    pub peer: crate::enums::InputPeer,
    pub geo_point: Option<crate::enums::InputGeoPoint>,
    pub query: String,
    pub offset: String,
}
impl crate::Identifiable for GetInlineBotResults {
    const CONSTRUCTOR_ID: u32 = 0x514e999d;
}
impl crate::Serializable for GetInlineBotResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.geo_point.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.bot.serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.geo_point { v.serialize(buf); }
        self.query.serialize(buf);
        self.offset.serialize(buf);
    }
}
impl crate::RemoteCall for GetInlineBotResults {
    type Return = crate::enums::messages::BotResults;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetInlineBotResults {
    pub gallery: bool,
    pub private: bool,
    pub query_id: i64,
    pub results: Vec<crate::enums::InputBotInlineResult>,
    pub cache_time: i32,
    pub next_offset: Option<String>,
    pub switch_pm: Option<crate::enums::InlineBotSwitchPM>,
    pub switch_webview: Option<crate::enums::InlineBotWebView>,
}
impl crate::Identifiable for SetInlineBotResults {
    const CONSTRUCTOR_ID: u32 = 0xbb12a419;
}
impl crate::Serializable for SetInlineBotResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.gallery { _flag_flags |= 1 << 0; }
        if self.private { _flag_flags |= 1 << 1; }
        if self.next_offset.is_some() { _flag_flags |= 1 << 2; }
        if self.switch_pm.is_some() { _flag_flags |= 1 << 3; }
        if self.switch_webview.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.query_id.serialize(buf);
        self.results.serialize(buf);
        self.cache_time.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        if let Some(ref v) = self.switch_pm { v.serialize(buf); }
        if let Some(ref v) = self.switch_webview { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetInlineBotResults {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendInlineBotResult {
    pub silent: bool,
    pub background: bool,
    pub clear_draft: bool,
    pub hide_via: bool,
    pub peer: crate::enums::InputPeer,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub random_id: i64,
    pub query_id: i64,
    pub id: String,
    pub schedule_date: Option<i32>,
    pub send_as: Option<crate::enums::InputPeer>,
    pub quick_reply_shortcut: Option<crate::enums::InputQuickReplyShortcut>,
    pub allow_paid_stars: Option<i64>,
}
impl crate::Identifiable for SendInlineBotResult {
    const CONSTRUCTOR_ID: u32 = 0xc0cf7646;
}
impl crate::Serializable for SendInlineBotResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 5; }
        if self.background { _flag_flags |= 1 << 6; }
        if self.clear_draft { _flag_flags |= 1 << 7; }
        if self.hide_via { _flag_flags |= 1 << 11; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 0; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 10; }
        if self.send_as.is_some() { _flag_flags |= 1 << 13; }
        if self.quick_reply_shortcut.is_some() { _flag_flags |= 1 << 17; }
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 21; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        self.random_id.serialize(buf);
        self.query_id.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
        if let Some(ref v) = self.quick_reply_shortcut { v.serialize(buf); }
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendInlineBotResult {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessageEditData {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
}
impl crate::Identifiable for GetMessageEditData {
    const CONSTRUCTOR_ID: u32 = 0xfda68d36;
}
impl crate::Serializable for GetMessageEditData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessageEditData {
    type Return = crate::enums::messages::MessageEditData;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditMessage {
    pub no_webpage: bool,
    pub invert_media: bool,
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub message: Option<String>,
    pub media: Option<crate::enums::InputMedia>,
    pub reply_markup: Option<crate::enums::ReplyMarkup>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub schedule_date: Option<i32>,
    pub schedule_repeat_period: Option<i32>,
    pub quick_reply_shortcut_id: Option<i32>,
    pub rich_message: Option<crate::enums::InputRichMessage>,
}
impl crate::Identifiable for EditMessage {
    const CONSTRUCTOR_ID: u32 = 0xb106e66c;
}
impl crate::Serializable for EditMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.no_webpage { _flag_flags |= 1 << 1; }
        if self.invert_media { _flag_flags |= 1 << 16; }
        if self.message.is_some() { _flag_flags |= 1 << 11; }
        if self.media.is_some() { _flag_flags |= 1 << 14; }
        if self.reply_markup.is_some() { _flag_flags |= 1 << 2; }
        if self.entities.is_some() { _flag_flags |= 1 << 3; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 15; }
        if self.schedule_repeat_period.is_some() { _flag_flags |= 1 << 18; }
        if self.quick_reply_shortcut_id.is_some() { _flag_flags |= 1 << 17; }
        if self.rich_message.is_some() { _flag_flags |= 1 << 23; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.message { v.serialize(buf); }
        if let Some(ref v) = self.media { v.serialize(buf); }
        if let Some(ref v) = self.reply_markup { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
        if let Some(ref v) = self.schedule_repeat_period { v.serialize(buf); }
        if let Some(ref v) = self.quick_reply_shortcut_id { v.serialize(buf); }
        if let Some(ref v) = self.rich_message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditMessage {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditInlineBotMessage {
    pub no_webpage: bool,
    pub invert_media: bool,
    pub id: crate::enums::InputBotInlineMessageID,
    pub message: Option<String>,
    pub media: Option<crate::enums::InputMedia>,
    pub reply_markup: Option<crate::enums::ReplyMarkup>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub rich_message: Option<crate::enums::InputRichMessage>,
}
impl crate::Identifiable for EditInlineBotMessage {
    const CONSTRUCTOR_ID: u32 = 0xa423bb51;
}
impl crate::Serializable for EditInlineBotMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.no_webpage { _flag_flags |= 1 << 1; }
        if self.invert_media { _flag_flags |= 1 << 16; }
        if self.message.is_some() { _flag_flags |= 1 << 11; }
        if self.media.is_some() { _flag_flags |= 1 << 14; }
        if self.reply_markup.is_some() { _flag_flags |= 1 << 2; }
        if self.entities.is_some() { _flag_flags |= 1 << 3; }
        if self.rich_message.is_some() { _flag_flags |= 1 << 23; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.message { v.serialize(buf); }
        if let Some(ref v) = self.media { v.serialize(buf); }
        if let Some(ref v) = self.reply_markup { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.rich_message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditInlineBotMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotCallbackAnswer {
    pub game: bool,
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub data: Option<Vec<u8>>,
    pub password: Option<crate::enums::InputCheckPasswordSRP>,
}
impl crate::Identifiable for GetBotCallbackAnswer {
    const CONSTRUCTOR_ID: u32 = 0x9342ca07;
}
impl crate::Serializable for GetBotCallbackAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.game { _flag_flags |= 1 << 1; }
        if self.data.is_some() { _flag_flags |= 1 << 0; }
        if self.password.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        if let Some(ref v) = self.data { v.serialize(buf); }
        if let Some(ref v) = self.password { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetBotCallbackAnswer {
    type Return = crate::enums::messages::BotCallbackAnswer;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotCallbackAnswer {
    pub alert: bool,
    pub query_id: i64,
    pub message: Option<String>,
    pub url: Option<String>,
    pub cache_time: i32,
}
impl crate::Identifiable for SetBotCallbackAnswer {
    const CONSTRUCTOR_ID: u32 = 0xd58f130a;
}
impl crate::Serializable for SetBotCallbackAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.alert { _flag_flags |= 1 << 1; }
        if self.message.is_some() { _flag_flags |= 1 << 0; }
        if self.url.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.query_id.serialize(buf);
        if let Some(ref v) = self.message { v.serialize(buf); }
        if let Some(ref v) = self.url { v.serialize(buf); }
        self.cache_time.serialize(buf);
    }
}
impl crate::RemoteCall for SetBotCallbackAnswer {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPeerDialogs {
    pub peers: Vec<crate::enums::InputDialogPeer>,
}
impl crate::Identifiable for GetPeerDialogs {
    const CONSTRUCTOR_ID: u32 = 0xe470bcfd;
}
impl crate::Serializable for GetPeerDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peers.serialize(buf);
    }
}
impl crate::RemoteCall for GetPeerDialogs {
    type Return = crate::enums::messages::PeerDialogs;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveDraft {
    pub no_webpage: bool,
    pub invert_media: bool,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub peer: crate::enums::InputPeer,
    pub message: String,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub media: Option<crate::enums::InputMedia>,
    pub effect: Option<i64>,
    pub suggested_post: Option<crate::enums::SuggestedPost>,
    pub rich_message: Option<crate::enums::InputRichMessage>,
}
impl crate::Identifiable for SaveDraft {
    const CONSTRUCTOR_ID: u32 = 0xad0fa15c;
}
impl crate::Serializable for SaveDraft {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.no_webpage { _flag_flags |= 1 << 1; }
        if self.invert_media { _flag_flags |= 1 << 6; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 4; }
        if self.entities.is_some() { _flag_flags |= 1 << 3; }
        if self.media.is_some() { _flag_flags |= 1 << 5; }
        if self.effect.is_some() { _flag_flags |= 1 << 7; }
        if self.suggested_post.is_some() { _flag_flags |= 1 << 8; }
        if self.rich_message.is_some() { _flag_flags |= 1 << 9; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        self.peer.serialize(buf);
        self.message.serialize(buf);
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.media { v.serialize(buf); }
        if let Some(ref v) = self.effect { v.serialize(buf); }
        if let Some(ref v) = self.suggested_post { v.serialize(buf); }
        if let Some(ref v) = self.rich_message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SaveDraft {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAllDrafts {}
impl crate::Identifiable for GetAllDrafts {
    const CONSTRUCTOR_ID: u32 = 0x6a3f8d65;
}
impl crate::Serializable for GetAllDrafts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAllDrafts {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFeaturedStickers {
    pub hash: i64,
}
impl crate::Identifiable for GetFeaturedStickers {
    const CONSTRUCTOR_ID: u32 = 0x64780b14;
}
impl crate::Serializable for GetFeaturedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetFeaturedStickers {
    type Return = crate::enums::messages::FeaturedStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadFeaturedStickers {
    pub id: Vec<i64>,
}
impl crate::Identifiable for ReadFeaturedStickers {
    const CONSTRUCTOR_ID: u32 = 0x5b118126;
}
impl crate::Serializable for ReadFeaturedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadFeaturedStickers {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRecentStickers {
    pub attached: bool,
    pub hash: i64,
}
impl crate::Identifiable for GetRecentStickers {
    const CONSTRUCTOR_ID: u32 = 0x9da9403b;
}
impl crate::Serializable for GetRecentStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.attached { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetRecentStickers {
    type Return = crate::enums::messages::RecentStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveRecentSticker {
    pub attached: bool,
    pub id: crate::enums::InputDocument,
    pub unsave: bool,
}
impl crate::Identifiable for SaveRecentSticker {
    const CONSTRUCTOR_ID: u32 = 0x392718f8;
}
impl crate::Serializable for SaveRecentSticker {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.attached { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.unsave.serialize(buf);
    }
}
impl crate::RemoteCall for SaveRecentSticker {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearRecentStickers {
    pub attached: bool,
}
impl crate::Identifiable for ClearRecentStickers {
    const CONSTRUCTOR_ID: u32 = 0x8999602d;
}
impl crate::Serializable for ClearRecentStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.attached { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for ClearRecentStickers {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetArchivedStickers {
    pub masks: bool,
    pub emojis: bool,
    pub offset_id: i64,
    pub limit: i32,
}
impl crate::Identifiable for GetArchivedStickers {
    const CONSTRUCTOR_ID: u32 = 0x57f17692;
}
impl crate::Serializable for GetArchivedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.masks { _flag_flags |= 1 << 0; }
        if self.emojis { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.offset_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetArchivedStickers {
    type Return = crate::enums::messages::ArchivedStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMaskStickers {
    pub hash: i64,
}
impl crate::Identifiable for GetMaskStickers {
    const CONSTRUCTOR_ID: u32 = 0x640f82b8;
}
impl crate::Serializable for GetMaskStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetMaskStickers {
    type Return = crate::enums::messages::AllStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAttachedStickers {
    pub media: crate::enums::InputStickeredMedia,
}
impl crate::Identifiable for GetAttachedStickers {
    const CONSTRUCTOR_ID: u32 = 0xcc5b67cc;
}
impl crate::Serializable for GetAttachedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.media.serialize(buf);
    }
}
impl crate::RemoteCall for GetAttachedStickers {
    type Return = Vec<crate::enums::StickerSetCovered>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetGameScore {
    pub edit_message: bool,
    pub force: bool,
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub user_id: crate::enums::InputUser,
    pub score: i32,
}
impl crate::Identifiable for SetGameScore {
    const CONSTRUCTOR_ID: u32 = 0x8ef8ecc0;
}
impl crate::Serializable for SetGameScore {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.edit_message { _flag_flags |= 1 << 0; }
        if self.force { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.user_id.serialize(buf);
        self.score.serialize(buf);
    }
}
impl crate::RemoteCall for SetGameScore {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetInlineGameScore {
    pub edit_message: bool,
    pub force: bool,
    pub id: crate::enums::InputBotInlineMessageID,
    pub user_id: crate::enums::InputUser,
    pub score: i32,
}
impl crate::Identifiable for SetInlineGameScore {
    const CONSTRUCTOR_ID: u32 = 0x15ad9f64;
}
impl crate::Serializable for SetInlineGameScore {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.edit_message { _flag_flags |= 1 << 0; }
        if self.force { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.user_id.serialize(buf);
        self.score.serialize(buf);
    }
}
impl crate::RemoteCall for SetInlineGameScore {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGameHighScores {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for GetGameHighScores {
    const CONSTRUCTOR_ID: u32 = 0xe822649d;
}
impl crate::Serializable for GetGameHighScores {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetGameHighScores {
    type Return = crate::enums::messages::HighScores;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetInlineGameHighScores {
    pub id: crate::enums::InputBotInlineMessageID,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for GetInlineGameHighScores {
    const CONSTRUCTOR_ID: u32 = 0x0f635e1b;
}
impl crate::Serializable for GetInlineGameHighScores {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetInlineGameHighScores {
    type Return = crate::enums::messages::HighScores;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCommonChats {
    pub user_id: crate::enums::InputUser,
    pub max_id: i64,
    pub limit: i32,
}
impl crate::Identifiable for GetCommonChats {
    const CONSTRUCTOR_ID: u32 = 0xe40ca104;
}
impl crate::Serializable for GetCommonChats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.max_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetCommonChats {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWebPage {
    pub url: String,
    pub hash: i32,
}
impl crate::Identifiable for GetWebPage {
    const CONSTRUCTOR_ID: u32 = 0x8d9692a3;
}
impl crate::Serializable for GetWebPage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetWebPage {
    type Return = crate::enums::messages::WebPage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleDialogPin {
    pub pinned: bool,
    pub peer: crate::enums::InputDialogPeer,
}
impl crate::Identifiable for ToggleDialogPin {
    const CONSTRUCTOR_ID: u32 = 0xa731e257;
}
impl crate::Serializable for ToggleDialogPin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pinned { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleDialogPin {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderPinnedDialogs {
    pub force: bool,
    pub folder_id: i32,
    pub order: Vec<crate::enums::InputDialogPeer>,
}
impl crate::Identifiable for ReorderPinnedDialogs {
    const CONSTRUCTOR_ID: u32 = 0x3b1adf37;
}
impl crate::Serializable for ReorderPinnedDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.force { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.folder_id.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderPinnedDialogs {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPinnedDialogs {
    pub folder_id: i32,
}
impl crate::Identifiable for GetPinnedDialogs {
    const CONSTRUCTOR_ID: u32 = 0xd6b94df2;
}
impl crate::Serializable for GetPinnedDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.folder_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetPinnedDialogs {
    type Return = crate::enums::messages::PeerDialogs;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotShippingResults {
    pub query_id: i64,
    pub error: Option<String>,
    pub shipping_options: Option<Vec<crate::enums::ShippingOption>>,
}
impl crate::Identifiable for SetBotShippingResults {
    const CONSTRUCTOR_ID: u32 = 0xe5f672fa;
}
impl crate::Serializable for SetBotShippingResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.error.is_some() { _flag_flags |= 1 << 0; }
        if self.shipping_options.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.query_id.serialize(buf);
        if let Some(ref v) = self.error { v.serialize(buf); }
        if let Some(ref v) = self.shipping_options { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetBotShippingResults {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotPrecheckoutResults {
    pub success: bool,
    pub query_id: i64,
    pub error: Option<String>,
}
impl crate::Identifiable for SetBotPrecheckoutResults {
    const CONSTRUCTOR_ID: u32 = 0x09c2dd95;
}
impl crate::Serializable for SetBotPrecheckoutResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.success { _flag_flags |= 1 << 1; }
        if self.error.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.query_id.serialize(buf);
        if let Some(ref v) = self.error { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetBotPrecheckoutResults {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadMedia {
    pub business_connection_id: Option<String>,
    pub peer: crate::enums::InputPeer,
    pub media: crate::enums::InputMedia,
}
impl crate::Identifiable for UploadMedia {
    const CONSTRUCTOR_ID: u32 = 0x14967978;
}
impl crate::Serializable for UploadMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.business_connection_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.business_connection_id { v.serialize(buf); }
        self.peer.serialize(buf);
        self.media.serialize(buf);
    }
}
impl crate::RemoteCall for UploadMedia {
    type Return = crate::enums::MessageMedia;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendScreenshotNotification {
    pub peer: crate::enums::InputPeer,
    pub reply_to: crate::enums::InputReplyTo,
    pub random_id: i64,
}
impl crate::Identifiable for SendScreenshotNotification {
    const CONSTRUCTOR_ID: u32 = 0xa1405817;
}
impl crate::Serializable for SendScreenshotNotification {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.reply_to.serialize(buf);
        self.random_id.serialize(buf);
    }
}
impl crate::RemoteCall for SendScreenshotNotification {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFavedStickers {
    pub hash: i64,
}
impl crate::Identifiable for GetFavedStickers {
    const CONSTRUCTOR_ID: u32 = 0x04f1aaa9;
}
impl crate::Serializable for GetFavedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetFavedStickers {
    type Return = crate::enums::messages::FavedStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FaveSticker {
    pub id: crate::enums::InputDocument,
    pub unfave: bool,
}
impl crate::Identifiable for FaveSticker {
    const CONSTRUCTOR_ID: u32 = 0xb9ffc55b;
}
impl crate::Serializable for FaveSticker {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.unfave.serialize(buf);
    }
}
impl crate::RemoteCall for FaveSticker {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUnreadMentions {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
    pub offset_id: i32,
    pub add_offset: i32,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
}
impl crate::Identifiable for GetUnreadMentions {
    const CONSTRUCTOR_ID: u32 = 0xf107e790;
}
impl crate::Serializable for GetUnreadMentions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        self.offset_id.serialize(buf);
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetUnreadMentions {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadMentions {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
}
impl crate::Identifiable for ReadMentions {
    const CONSTRUCTOR_ID: u32 = 0x36e5bf4d;
}
impl crate::Serializable for ReadMentions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ReadMentions {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRecentLocations {
    pub peer: crate::enums::InputPeer,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetRecentLocations {
    const CONSTRUCTOR_ID: u32 = 0x702a40e0;
}
impl crate::Serializable for GetRecentLocations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetRecentLocations {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendMultiMedia {
    pub silent: bool,
    pub background: bool,
    pub clear_draft: bool,
    pub noforwards: bool,
    pub update_stickersets_order: bool,
    pub invert_media: bool,
    pub allow_paid_floodskip: bool,
    pub peer: crate::enums::InputPeer,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub multi_media: Vec<crate::enums::InputSingleMedia>,
    pub schedule_date: Option<i32>,
    pub send_as: Option<crate::enums::InputPeer>,
    pub quick_reply_shortcut: Option<crate::enums::InputQuickReplyShortcut>,
    pub effect: Option<i64>,
    pub allow_paid_stars: Option<i64>,
}
impl crate::Identifiable for SendMultiMedia {
    const CONSTRUCTOR_ID: u32 = 0x1bf89d74;
}
impl crate::Serializable for SendMultiMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 5; }
        if self.background { _flag_flags |= 1 << 6; }
        if self.clear_draft { _flag_flags |= 1 << 7; }
        if self.noforwards { _flag_flags |= 1 << 14; }
        if self.update_stickersets_order { _flag_flags |= 1 << 15; }
        if self.invert_media { _flag_flags |= 1 << 16; }
        if self.allow_paid_floodskip { _flag_flags |= 1 << 19; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 0; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 10; }
        if self.send_as.is_some() { _flag_flags |= 1 << 13; }
        if self.quick_reply_shortcut.is_some() { _flag_flags |= 1 << 17; }
        if self.effect.is_some() { _flag_flags |= 1 << 18; }
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 21; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        self.multi_media.serialize(buf);
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
        if let Some(ref v) = self.quick_reply_shortcut { v.serialize(buf); }
        if let Some(ref v) = self.effect { v.serialize(buf); }
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendMultiMedia {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadEncryptedFile {
    pub peer: crate::enums::InputEncryptedChat,
    pub file: crate::enums::InputEncryptedFile,
}
impl crate::Identifiable for UploadEncryptedFile {
    const CONSTRUCTOR_ID: u32 = 0x5057c497;
}
impl crate::Serializable for UploadEncryptedFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.file.serialize(buf);
    }
}
impl crate::RemoteCall for UploadEncryptedFile {
    type Return = crate::enums::EncryptedFile;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchStickerSets {
    pub exclude_featured: bool,
    pub q: String,
    pub hash: i64,
}
impl crate::Identifiable for SearchStickerSets {
    const CONSTRUCTOR_ID: u32 = 0x35705b8a;
}
impl crate::Serializable for SearchStickerSets {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.exclude_featured { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.q.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for SearchStickerSets {
    type Return = crate::enums::messages::FoundStickerSets;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSplitRanges {}
impl crate::Identifiable for GetSplitRanges {
    const CONSTRUCTOR_ID: u32 = 0x1cff7e08;
}
impl crate::Serializable for GetSplitRanges {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSplitRanges {
    type Return = Vec<crate::enums::MessageRange>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkDialogUnread {
    pub unread: bool,
    pub parent_peer: Option<crate::enums::InputPeer>,
    pub peer: crate::enums::InputDialogPeer,
}
impl crate::Identifiable for MarkDialogUnread {
    const CONSTRUCTOR_ID: u32 = 0x8c5006f8;
}
impl crate::Serializable for MarkDialogUnread {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.unread { _flag_flags |= 1 << 0; }
        if self.parent_peer.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for MarkDialogUnread {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDialogUnreadMarks {
    pub parent_peer: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for GetDialogUnreadMarks {
    const CONSTRUCTOR_ID: u32 = 0x21202222;
}
impl crate::Serializable for GetDialogUnreadMarks {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.parent_peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetDialogUnreadMarks {
    type Return = Vec<crate::enums::DialogPeer>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearAllDrafts {}
impl crate::Identifiable for ClearAllDrafts {
    const CONSTRUCTOR_ID: u32 = 0x7e58ee9c;
}
impl crate::Serializable for ClearAllDrafts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ClearAllDrafts {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdatePinnedMessage {
    pub silent: bool,
    pub unpin: bool,
    pub pm_oneside: bool,
    pub peer: crate::enums::InputPeer,
    pub id: i32,
}
impl crate::Identifiable for UpdatePinnedMessage {
    const CONSTRUCTOR_ID: u32 = 0xd2aaf7ec;
}
impl crate::Serializable for UpdatePinnedMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 0; }
        if self.unpin { _flag_flags |= 1 << 1; }
        if self.pm_oneside { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for UpdatePinnedMessage {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendVote {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub options: Vec<Vec<u8>>,
}
impl crate::Identifiable for SendVote {
    const CONSTRUCTOR_ID: u32 = 0x10ea6184;
}
impl crate::Serializable for SendVote {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.options.serialize(buf);
    }
}
impl crate::RemoteCall for SendVote {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPollResults {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub poll_hash: i64,
}
impl crate::Identifiable for GetPollResults {
    const CONSTRUCTOR_ID: u32 = 0xeda3e33b;
}
impl crate::Serializable for GetPollResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.poll_hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetPollResults {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOnlines {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetOnlines {
    const CONSTRUCTOR_ID: u32 = 0x6e2be050;
}
impl crate::Serializable for GetOnlines {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetOnlines {
    type Return = crate::enums::ChatOnlines;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChatAbout {
    pub peer: crate::enums::InputPeer,
    pub about: String,
}
impl crate::Identifiable for EditChatAbout {
    const CONSTRUCTOR_ID: u32 = 0xdef60797;
}
impl crate::Serializable for EditChatAbout {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.about.serialize(buf);
    }
}
impl crate::RemoteCall for EditChatAbout {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChatDefaultBannedRights {
    pub peer: crate::enums::InputPeer,
    pub banned_rights: crate::enums::ChatBannedRights,
}
impl crate::Identifiable for EditChatDefaultBannedRights {
    const CONSTRUCTOR_ID: u32 = 0xa5866b41;
}
impl crate::Serializable for EditChatDefaultBannedRights {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.banned_rights.serialize(buf);
    }
}
impl crate::RemoteCall for EditChatDefaultBannedRights {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiKeywords {
    pub lang_code: String,
}
impl crate::Identifiable for GetEmojiKeywords {
    const CONSTRUCTOR_ID: u32 = 0x35a0e062;
}
impl crate::Serializable for GetEmojiKeywords {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiKeywords {
    type Return = crate::enums::EmojiKeywordsDifference;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiKeywordsDifference {
    pub lang_code: String,
    pub from_version: i32,
}
impl crate::Identifiable for GetEmojiKeywordsDifference {
    const CONSTRUCTOR_ID: u32 = 0x1508b6af;
}
impl crate::Serializable for GetEmojiKeywordsDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_code.serialize(buf);
        self.from_version.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiKeywordsDifference {
    type Return = crate::enums::EmojiKeywordsDifference;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiKeywordsLanguages {
    pub lang_codes: Vec<String>,
}
impl crate::Identifiable for GetEmojiKeywordsLanguages {
    const CONSTRUCTOR_ID: u32 = 0x4e9963b2;
}
impl crate::Serializable for GetEmojiKeywordsLanguages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_codes.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiKeywordsLanguages {
    type Return = Vec<crate::enums::EmojiLanguage>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiURL {
    pub lang_code: String,
}
impl crate::Identifiable for GetEmojiURL {
    const CONSTRUCTOR_ID: u32 = 0xd5b10c26;
}
impl crate::Serializable for GetEmojiURL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiURL {
    type Return = crate::enums::EmojiURL;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSearchCounters {
    pub peer: crate::enums::InputPeer,
    pub saved_peer_id: Option<crate::enums::InputPeer>,
    pub top_msg_id: Option<i32>,
    pub filters: Vec<crate::enums::MessagesFilter>,
}
impl crate::Identifiable for GetSearchCounters {
    const CONSTRUCTOR_ID: u32 = 0x1bbcf300;
}
impl crate::Serializable for GetSearchCounters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.saved_peer_id.is_some() { _flag_flags |= 1 << 2; }
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.saved_peer_id { v.serialize(buf); }
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        self.filters.serialize(buf);
    }
}
impl crate::RemoteCall for GetSearchCounters {
    type Return = Vec<crate::enums::messages::SearchCounter>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestUrlAuth {
    pub peer: Option<crate::enums::InputPeer>,
    pub msg_id: Option<i32>,
    pub button_id: Option<i32>,
    pub url: Option<String>,
    pub in_app_origin: Option<String>,
}
impl crate::Identifiable for RequestUrlAuth {
    const CONSTRUCTOR_ID: u32 = 0x894cc99c;
}
impl crate::Serializable for RequestUrlAuth {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer.is_some() { _flag_flags |= 1 << 1; }
        if self.msg_id.is_some() { _flag_flags |= 1 << 1; }
        if self.button_id.is_some() { _flag_flags |= 1 << 1; }
        if self.url.is_some() { _flag_flags |= 1 << 2; }
        if self.in_app_origin.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        if let Some(ref v) = self.msg_id { v.serialize(buf); }
        if let Some(ref v) = self.button_id { v.serialize(buf); }
        if let Some(ref v) = self.url { v.serialize(buf); }
        if let Some(ref v) = self.in_app_origin { v.serialize(buf); }
    }
}
impl crate::RemoteCall for RequestUrlAuth {
    type Return = crate::enums::UrlAuthResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptUrlAuth {
    pub write_allowed: bool,
    pub share_phone_number: bool,
    pub peer: Option<crate::enums::InputPeer>,
    pub msg_id: Option<i32>,
    pub button_id: Option<i32>,
    pub url: Option<String>,
    pub match_code: Option<String>,
    pub tonconnect_session: Option<crate::enums::InputTonConnectOauthSession>,
}
impl crate::Identifiable for AcceptUrlAuth {
    const CONSTRUCTOR_ID: u32 = 0x18dd4e92;
}
impl crate::Serializable for AcceptUrlAuth {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.write_allowed { _flag_flags |= 1 << 0; }
        if self.share_phone_number { _flag_flags |= 1 << 3; }
        if self.peer.is_some() { _flag_flags |= 1 << 1; }
        if self.msg_id.is_some() { _flag_flags |= 1 << 1; }
        if self.button_id.is_some() { _flag_flags |= 1 << 1; }
        if self.url.is_some() { _flag_flags |= 1 << 2; }
        if self.match_code.is_some() { _flag_flags |= 1 << 4; }
        if self.tonconnect_session.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        if let Some(ref v) = self.msg_id { v.serialize(buf); }
        if let Some(ref v) = self.button_id { v.serialize(buf); }
        if let Some(ref v) = self.url { v.serialize(buf); }
        if let Some(ref v) = self.match_code { v.serialize(buf); }
        if let Some(ref v) = self.tonconnect_session { v.serialize(buf); }
    }
}
impl crate::RemoteCall for AcceptUrlAuth {
    type Return = crate::enums::UrlAuthResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct HidePeerSettingsBar {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for HidePeerSettingsBar {
    const CONSTRUCTOR_ID: u32 = 0x4facb138;
}
impl crate::Serializable for HidePeerSettingsBar {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for HidePeerSettingsBar {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetScheduledHistory {
    pub peer: crate::enums::InputPeer,
    pub hash: i64,
}
impl crate::Identifiable for GetScheduledHistory {
    const CONSTRUCTOR_ID: u32 = 0xf516760b;
}
impl crate::Serializable for GetScheduledHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetScheduledHistory {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetScheduledMessages {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for GetScheduledMessages {
    const CONSTRUCTOR_ID: u32 = 0xbdbb0464;
}
impl crate::Serializable for GetScheduledMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetScheduledMessages {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendScheduledMessages {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for SendScheduledMessages {
    const CONSTRUCTOR_ID: u32 = 0xbd38850a;
}
impl crate::Serializable for SendScheduledMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for SendScheduledMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteScheduledMessages {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for DeleteScheduledMessages {
    const CONSTRUCTOR_ID: u32 = 0x59ae2b16;
}
impl crate::Serializable for DeleteScheduledMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteScheduledMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPollVotes {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub option: Option<Vec<u8>>,
    pub offset: Option<String>,
    pub limit: i32,
}
impl crate::Identifiable for GetPollVotes {
    const CONSTRUCTOR_ID: u32 = 0xb86e380e;
}
impl crate::Serializable for GetPollVotes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.option.is_some() { _flag_flags |= 1 << 0; }
        if self.offset.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.option { v.serialize(buf); }
        if let Some(ref v) = self.offset { v.serialize(buf); }
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetPollVotes {
    type Return = crate::enums::messages::VotesList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleStickerSets {
    pub uninstall: bool,
    pub archive: bool,
    pub unarchive: bool,
    pub stickersets: Vec<crate::enums::InputStickerSet>,
}
impl crate::Identifiable for ToggleStickerSets {
    const CONSTRUCTOR_ID: u32 = 0xb5052fea;
}
impl crate::Serializable for ToggleStickerSets {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.uninstall { _flag_flags |= 1 << 0; }
        if self.archive { _flag_flags |= 1 << 1; }
        if self.unarchive { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.stickersets.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleStickerSets {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDialogFilters {}
impl crate::Identifiable for GetDialogFilters {
    const CONSTRUCTOR_ID: u32 = 0xefd48c89;
}
impl crate::Serializable for GetDialogFilters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetDialogFilters {
    type Return = crate::enums::messages::DialogFilters;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSuggestedDialogFilters {}
impl crate::Identifiable for GetSuggestedDialogFilters {
    const CONSTRUCTOR_ID: u32 = 0xa29cd42c;
}
impl crate::Serializable for GetSuggestedDialogFilters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSuggestedDialogFilters {
    type Return = Vec<crate::enums::DialogFilterSuggested>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateDialogFilter {
    pub id: i32,
    pub filter: Option<crate::enums::DialogFilter>,
}
impl crate::Identifiable for UpdateDialogFilter {
    const CONSTRUCTOR_ID: u32 = 0x1ad4a04a;
}
impl crate::Serializable for UpdateDialogFilter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.filter.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.filter { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateDialogFilter {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateDialogFiltersOrder {
    pub order: Vec<i32>,
}
impl crate::Identifiable for UpdateDialogFiltersOrder {
    const CONSTRUCTOR_ID: u32 = 0xc563c1e4;
}
impl crate::Serializable for UpdateDialogFiltersOrder {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateDialogFiltersOrder {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOldFeaturedStickers {
    pub offset: i32,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetOldFeaturedStickers {
    const CONSTRUCTOR_ID: u32 = 0x7ed094a1;
}
impl crate::Serializable for GetOldFeaturedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetOldFeaturedStickers {
    type Return = crate::enums::messages::FeaturedStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetReplies {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub offset_id: i32,
    pub offset_date: i32,
    pub add_offset: i32,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetReplies {
    const CONSTRUCTOR_ID: u32 = 0x22ddd30c;
}
impl crate::Serializable for GetReplies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.offset_id.serialize(buf);
        self.offset_date.serialize(buf);
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetReplies {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDiscussionMessage {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for GetDiscussionMessage {
    const CONSTRUCTOR_ID: u32 = 0x446972fd;
}
impl crate::Serializable for GetDiscussionMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetDiscussionMessage {
    type Return = crate::enums::messages::DiscussionMessage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadDiscussion {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub read_max_id: i32,
}
impl crate::Identifiable for ReadDiscussion {
    const CONSTRUCTOR_ID: u32 = 0xf731a9f4;
}
impl crate::Serializable for ReadDiscussion {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.read_max_id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadDiscussion {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnpinAllMessages {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
    pub saved_peer_id: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for UnpinAllMessages {
    const CONSTRUCTOR_ID: u32 = 0x062dd747;
}
impl crate::Serializable for UnpinAllMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        if self.saved_peer_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        if let Some(ref v) = self.saved_peer_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UnpinAllMessages {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteChat {
    pub chat_id: i64,
}
impl crate::Identifiable for DeleteChat {
    const CONSTRUCTOR_ID: u32 = 0x5bd0ee50;
}
impl crate::Serializable for DeleteChat {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chat_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteChat {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeletePhoneCallHistory {
    pub revoke: bool,
}
impl crate::Identifiable for DeletePhoneCallHistory {
    const CONSTRUCTOR_ID: u32 = 0xf9cbe409;
}
impl crate::Serializable for DeletePhoneCallHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.revoke { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for DeletePhoneCallHistory {
    type Return = crate::enums::messages::AffectedFoundMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckHistoryImport {
    pub import_head: String,
}
impl crate::Identifiable for CheckHistoryImport {
    const CONSTRUCTOR_ID: u32 = 0x43fe19f3;
}
impl crate::Serializable for CheckHistoryImport {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.import_head.serialize(buf);
    }
}
impl crate::RemoteCall for CheckHistoryImport {
    type Return = crate::enums::messages::HistoryImportParsed;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InitHistoryImport {
    pub peer: crate::enums::InputPeer,
    pub file: crate::enums::InputFile,
    pub media_count: i32,
}
impl crate::Identifiable for InitHistoryImport {
    const CONSTRUCTOR_ID: u32 = 0x34090c3b;
}
impl crate::Serializable for InitHistoryImport {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.file.serialize(buf);
        self.media_count.serialize(buf);
    }
}
impl crate::RemoteCall for InitHistoryImport {
    type Return = crate::enums::messages::HistoryImport;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadImportedMedia {
    pub peer: crate::enums::InputPeer,
    pub import_id: i64,
    pub file_name: String,
    pub media: crate::enums::InputMedia,
}
impl crate::Identifiable for UploadImportedMedia {
    const CONSTRUCTOR_ID: u32 = 0x2a862092;
}
impl crate::Serializable for UploadImportedMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.import_id.serialize(buf);
        self.file_name.serialize(buf);
        self.media.serialize(buf);
    }
}
impl crate::RemoteCall for UploadImportedMedia {
    type Return = crate::enums::MessageMedia;
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartHistoryImport {
    pub peer: crate::enums::InputPeer,
    pub import_id: i64,
}
impl crate::Identifiable for StartHistoryImport {
    const CONSTRUCTOR_ID: u32 = 0xb43df344;
}
impl crate::Serializable for StartHistoryImport {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.import_id.serialize(buf);
    }
}
impl crate::RemoteCall for StartHistoryImport {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetExportedChatInvites {
    pub revoked: bool,
    pub peer: crate::enums::InputPeer,
    pub admin_id: crate::enums::InputUser,
    pub offset_date: Option<i32>,
    pub offset_link: Option<String>,
    pub limit: i32,
}
impl crate::Identifiable for GetExportedChatInvites {
    const CONSTRUCTOR_ID: u32 = 0xa2b5a3f6;
}
impl crate::Serializable for GetExportedChatInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.revoked { _flag_flags |= 1 << 3; }
        if self.offset_date.is_some() { _flag_flags |= 1 << 2; }
        if self.offset_link.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.admin_id.serialize(buf);
        if let Some(ref v) = self.offset_date { v.serialize(buf); }
        if let Some(ref v) = self.offset_link { v.serialize(buf); }
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetExportedChatInvites {
    type Return = crate::enums::messages::ExportedChatInvites;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetExportedChatInvite {
    pub peer: crate::enums::InputPeer,
    pub link: String,
}
impl crate::Identifiable for GetExportedChatInvite {
    const CONSTRUCTOR_ID: u32 = 0x73746f5c;
}
impl crate::Serializable for GetExportedChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.link.serialize(buf);
    }
}
impl crate::RemoteCall for GetExportedChatInvite {
    type Return = crate::enums::messages::ExportedChatInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditExportedChatInvite {
    pub revoked: bool,
    pub peer: crate::enums::InputPeer,
    pub link: String,
    pub expire_date: Option<i32>,
    pub usage_limit: Option<i32>,
    pub request_needed: Option<bool>,
    pub title: Option<String>,
}
impl crate::Identifiable for EditExportedChatInvite {
    const CONSTRUCTOR_ID: u32 = 0xbdca2f75;
}
impl crate::Serializable for EditExportedChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.revoked { _flag_flags |= 1 << 2; }
        if self.expire_date.is_some() { _flag_flags |= 1 << 0; }
        if self.usage_limit.is_some() { _flag_flags |= 1 << 1; }
        if self.request_needed.is_some() { _flag_flags |= 1 << 3; }
        if self.title.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.link.serialize(buf);
        if let Some(ref v) = self.expire_date { v.serialize(buf); }
        if let Some(ref v) = self.usage_limit { v.serialize(buf); }
        if let Some(ref v) = self.request_needed { v.serialize(buf); }
        if let Some(ref v) = self.title { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditExportedChatInvite {
    type Return = crate::enums::messages::ExportedChatInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteRevokedExportedChatInvites {
    pub peer: crate::enums::InputPeer,
    pub admin_id: crate::enums::InputUser,
}
impl crate::Identifiable for DeleteRevokedExportedChatInvites {
    const CONSTRUCTOR_ID: u32 = 0x56987bd5;
}
impl crate::Serializable for DeleteRevokedExportedChatInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.admin_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteRevokedExportedChatInvites {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteExportedChatInvite {
    pub peer: crate::enums::InputPeer,
    pub link: String,
}
impl crate::Identifiable for DeleteExportedChatInvite {
    const CONSTRUCTOR_ID: u32 = 0xd464a42b;
}
impl crate::Serializable for DeleteExportedChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.link.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteExportedChatInvite {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAdminsWithInvites {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetAdminsWithInvites {
    const CONSTRUCTOR_ID: u32 = 0x3920e6ef;
}
impl crate::Serializable for GetAdminsWithInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetAdminsWithInvites {
    type Return = crate::enums::messages::ChatAdminsWithInvites;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChatInviteImporters {
    pub requested: bool,
    pub subscription_expired: bool,
    pub peer: crate::enums::InputPeer,
    pub link: Option<String>,
    pub q: Option<String>,
    pub offset_date: i32,
    pub offset_user: crate::enums::InputUser,
    pub limit: i32,
}
impl crate::Identifiable for GetChatInviteImporters {
    const CONSTRUCTOR_ID: u32 = 0xdf04dd4e;
}
impl crate::Serializable for GetChatInviteImporters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.requested { _flag_flags |= 1 << 0; }
        if self.subscription_expired { _flag_flags |= 1 << 3; }
        if self.link.is_some() { _flag_flags |= 1 << 1; }
        if self.q.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.link { v.serialize(buf); }
        if let Some(ref v) = self.q { v.serialize(buf); }
        self.offset_date.serialize(buf);
        self.offset_user.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetChatInviteImporters {
    type Return = crate::enums::messages::ChatInviteImporters;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetHistoryTTL {
    pub peer: crate::enums::InputPeer,
    pub period: i32,
}
impl crate::Identifiable for SetHistoryTTL {
    const CONSTRUCTOR_ID: u32 = 0xb80e5fe4;
}
impl crate::Serializable for SetHistoryTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.period.serialize(buf);
    }
}
impl crate::RemoteCall for SetHistoryTTL {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckHistoryImportPeer {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for CheckHistoryImportPeer {
    const CONSTRUCTOR_ID: u32 = 0x5dc60f03;
}
impl crate::Serializable for CheckHistoryImportPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for CheckHistoryImportPeer {
    type Return = crate::enums::messages::CheckedHistoryImportPeer;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetChatTheme {
    pub peer: crate::enums::InputPeer,
    pub theme: crate::enums::InputChatTheme,
}
impl crate::Identifiable for SetChatTheme {
    const CONSTRUCTOR_ID: u32 = 0x081202c9;
}
impl crate::Serializable for SetChatTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.theme.serialize(buf);
    }
}
impl crate::RemoteCall for SetChatTheme {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessageReadParticipants {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for GetMessageReadParticipants {
    const CONSTRUCTOR_ID: u32 = 0x31c1c44f;
}
impl crate::Serializable for GetMessageReadParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessageReadParticipants {
    type Return = Vec<crate::enums::ReadParticipantDate>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSearchResultsCalendar {
    pub peer: crate::enums::InputPeer,
    pub saved_peer_id: Option<crate::enums::InputPeer>,
    pub filter: crate::enums::MessagesFilter,
    pub offset_id: i32,
    pub offset_date: i32,
}
impl crate::Identifiable for GetSearchResultsCalendar {
    const CONSTRUCTOR_ID: u32 = 0x6aa3f6bd;
}
impl crate::Serializable for GetSearchResultsCalendar {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.saved_peer_id.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.saved_peer_id { v.serialize(buf); }
        self.filter.serialize(buf);
        self.offset_id.serialize(buf);
        self.offset_date.serialize(buf);
    }
}
impl crate::RemoteCall for GetSearchResultsCalendar {
    type Return = crate::enums::messages::SearchResultsCalendar;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSearchResultsPositions {
    pub peer: crate::enums::InputPeer,
    pub saved_peer_id: Option<crate::enums::InputPeer>,
    pub filter: crate::enums::MessagesFilter,
    pub offset_id: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetSearchResultsPositions {
    const CONSTRUCTOR_ID: u32 = 0x9c7f2f10;
}
impl crate::Serializable for GetSearchResultsPositions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.saved_peer_id.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.saved_peer_id { v.serialize(buf); }
        self.filter.serialize(buf);
        self.offset_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetSearchResultsPositions {
    type Return = crate::enums::messages::SearchResultsPositions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct HideChatJoinRequest {
    pub approved: bool,
    pub peer: crate::enums::InputPeer,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for HideChatJoinRequest {
    const CONSTRUCTOR_ID: u32 = 0x7fe7e815;
}
impl crate::Serializable for HideChatJoinRequest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.approved { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for HideChatJoinRequest {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct HideAllChatJoinRequests {
    pub approved: bool,
    pub peer: crate::enums::InputPeer,
    pub link: Option<String>,
}
impl crate::Identifiable for HideAllChatJoinRequests {
    const CONSTRUCTOR_ID: u32 = 0xe085f4ea;
}
impl crate::Serializable for HideAllChatJoinRequests {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.approved { _flag_flags |= 1 << 0; }
        if self.link.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.link { v.serialize(buf); }
    }
}
impl crate::RemoteCall for HideAllChatJoinRequests {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleNoForwards {
    pub peer: crate::enums::InputPeer,
    pub enabled: bool,
    pub request_msg_id: Option<i32>,
}
impl crate::Identifiable for ToggleNoForwards {
    const CONSTRUCTOR_ID: u32 = 0xb2081a35;
}
impl crate::Serializable for ToggleNoForwards {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.request_msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.enabled.serialize(buf);
        if let Some(ref v) = self.request_msg_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ToggleNoForwards {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveDefaultSendAs {
    pub peer: crate::enums::InputPeer,
    pub send_as: crate::enums::InputPeer,
}
impl crate::Identifiable for SaveDefaultSendAs {
    const CONSTRUCTOR_ID: u32 = 0xccfddf96;
}
impl crate::Serializable for SaveDefaultSendAs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.send_as.serialize(buf);
    }
}
impl crate::RemoteCall for SaveDefaultSendAs {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendReaction {
    pub big: bool,
    pub add_to_recent: bool,
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub reaction: Option<Vec<crate::enums::Reaction>>,
}
impl crate::Identifiable for SendReaction {
    const CONSTRUCTOR_ID: u32 = 0xd30d78d4;
}
impl crate::Serializable for SendReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.big { _flag_flags |= 1 << 1; }
        if self.add_to_recent { _flag_flags |= 1 << 2; }
        if self.reaction.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        if let Some(ref v) = self.reaction { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendReaction {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessagesReactions {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for GetMessagesReactions {
    const CONSTRUCTOR_ID: u32 = 0x8bba90e6;
}
impl crate::Serializable for GetMessagesReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessagesReactions {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessageReactionsList {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub reaction: Option<crate::enums::Reaction>,
    pub offset: Option<String>,
    pub limit: i32,
}
impl crate::Identifiable for GetMessageReactionsList {
    const CONSTRUCTOR_ID: u32 = 0x461b3f48;
}
impl crate::Serializable for GetMessageReactionsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.reaction.is_some() { _flag_flags |= 1 << 0; }
        if self.offset.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.reaction { v.serialize(buf); }
        if let Some(ref v) = self.offset { v.serialize(buf); }
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessageReactionsList {
    type Return = crate::enums::messages::MessageReactionsList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetChatAvailableReactions {
    pub peer: crate::enums::InputPeer,
    pub available_reactions: crate::enums::ChatReactions,
    pub reactions_limit: Option<i32>,
    pub paid_enabled: Option<bool>,
}
impl crate::Identifiable for SetChatAvailableReactions {
    const CONSTRUCTOR_ID: u32 = 0x864b2581;
}
impl crate::Serializable for SetChatAvailableReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.reactions_limit.is_some() { _flag_flags |= 1 << 0; }
        if self.paid_enabled.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.available_reactions.serialize(buf);
        if let Some(ref v) = self.reactions_limit { v.serialize(buf); }
        if let Some(ref v) = self.paid_enabled { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetChatAvailableReactions {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAvailableReactions {
    pub hash: i32,
}
impl crate::Identifiable for GetAvailableReactions {
    const CONSTRUCTOR_ID: u32 = 0x18dea0ac;
}
impl crate::Serializable for GetAvailableReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetAvailableReactions {
    type Return = crate::enums::messages::AvailableReactions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetDefaultReaction {
    pub reaction: crate::enums::Reaction,
}
impl crate::Identifiable for SetDefaultReaction {
    const CONSTRUCTOR_ID: u32 = 0x4f47a016;
}
impl crate::Serializable for SetDefaultReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.reaction.serialize(buf);
    }
}
impl crate::RemoteCall for SetDefaultReaction {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranslateText {
    pub peer: Option<crate::enums::InputPeer>,
    pub id: Option<Vec<i32>>,
    pub text: Option<Vec<crate::enums::TextWithEntities>>,
    pub to_lang: String,
    pub tone: Option<String>,
}
impl crate::Identifiable for TranslateText {
    const CONSTRUCTOR_ID: u32 = 0xa5eec345;
}
impl crate::Serializable for TranslateText {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        if self.id.is_some() { _flag_flags |= 1 << 0; }
        if self.text.is_some() { _flag_flags |= 1 << 1; }
        if self.tone.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        if let Some(ref v) = self.id { v.serialize(buf); }
        if let Some(ref v) = self.text { v.serialize(buf); }
        self.to_lang.serialize(buf);
        if let Some(ref v) = self.tone { v.serialize(buf); }
    }
}
impl crate::RemoteCall for TranslateText {
    type Return = crate::enums::messages::TranslatedText;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUnreadReactions {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
    pub saved_peer_id: Option<crate::enums::InputPeer>,
    pub offset_id: i32,
    pub add_offset: i32,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
}
impl crate::Identifiable for GetUnreadReactions {
    const CONSTRUCTOR_ID: u32 = 0xbd7f90ac;
}
impl crate::Serializable for GetUnreadReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        if self.saved_peer_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        if let Some(ref v) = self.saved_peer_id { v.serialize(buf); }
        self.offset_id.serialize(buf);
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetUnreadReactions {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadReactions {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
    pub saved_peer_id: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for ReadReactions {
    const CONSTRUCTOR_ID: u32 = 0x9ec44f93;
}
impl crate::Serializable for ReadReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        if self.saved_peer_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        if let Some(ref v) = self.saved_peer_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ReadReactions {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchSentMedia {
    pub q: String,
    pub filter: crate::enums::MessagesFilter,
    pub limit: i32,
}
impl crate::Identifiable for SearchSentMedia {
    const CONSTRUCTOR_ID: u32 = 0x107e31a0;
}
impl crate::Serializable for SearchSentMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.q.serialize(buf);
        self.filter.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for SearchSentMedia {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAttachMenuBots {
    pub hash: i64,
}
impl crate::Identifiable for GetAttachMenuBots {
    const CONSTRUCTOR_ID: u32 = 0x16fcc2cb;
}
impl crate::Serializable for GetAttachMenuBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetAttachMenuBots {
    type Return = crate::enums::AttachMenuBots;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAttachMenuBot {
    pub bot: crate::enums::InputUser,
}
impl crate::Identifiable for GetAttachMenuBot {
    const CONSTRUCTOR_ID: u32 = 0x77216192;
}
impl crate::Serializable for GetAttachMenuBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
    }
}
impl crate::RemoteCall for GetAttachMenuBot {
    type Return = crate::enums::AttachMenuBotsBot;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleBotInAttachMenu {
    pub write_allowed: bool,
    pub bot: crate::enums::InputUser,
    pub enabled: bool,
}
impl crate::Identifiable for ToggleBotInAttachMenu {
    const CONSTRUCTOR_ID: u32 = 0x69f59d69;
}
impl crate::Serializable for ToggleBotInAttachMenu {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.write_allowed { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.bot.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleBotInAttachMenu {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestWebView {
    pub from_bot_menu: bool,
    pub silent: bool,
    pub compact: bool,
    pub fullscreen: bool,
    pub peer: crate::enums::InputPeer,
    pub bot: crate::enums::InputUser,
    pub url: Option<String>,
    pub start_param: Option<String>,
    pub theme_params: Option<crate::enums::DataJSON>,
    pub platform: String,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub send_as: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for RequestWebView {
    const CONSTRUCTOR_ID: u32 = 0x269dc2c1;
}
impl crate::Serializable for RequestWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.from_bot_menu { _flag_flags |= 1 << 4; }
        if self.silent { _flag_flags |= 1 << 5; }
        if self.compact { _flag_flags |= 1 << 7; }
        if self.fullscreen { _flag_flags |= 1 << 8; }
        if self.url.is_some() { _flag_flags |= 1 << 1; }
        if self.start_param.is_some() { _flag_flags |= 1 << 3; }
        if self.theme_params.is_some() { _flag_flags |= 1 << 2; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 0; }
        if self.send_as.is_some() { _flag_flags |= 1 << 13; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.bot.serialize(buf);
        if let Some(ref v) = self.url { v.serialize(buf); }
        if let Some(ref v) = self.start_param { v.serialize(buf); }
        if let Some(ref v) = self.theme_params { v.serialize(buf); }
        self.platform.serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
    }
}
impl crate::RemoteCall for RequestWebView {
    type Return = crate::enums::WebViewResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProlongWebView {
    pub silent: bool,
    pub peer: crate::enums::InputPeer,
    pub bot: crate::enums::InputUser,
    pub query_id: i64,
    pub reply_to: Option<crate::enums::InputReplyTo>,
    pub send_as: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for ProlongWebView {
    const CONSTRUCTOR_ID: u32 = 0xb0d81a83;
}
impl crate::Serializable for ProlongWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.silent { _flag_flags |= 1 << 5; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 0; }
        if self.send_as.is_some() { _flag_flags |= 1 << 13; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.bot.serialize(buf);
        self.query_id.serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ProlongWebView {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestSimpleWebView {
    pub from_switch_webview: bool,
    pub from_side_menu: bool,
    pub compact: bool,
    pub fullscreen: bool,
    pub bot: crate::enums::InputUser,
    pub url: Option<String>,
    pub start_param: Option<String>,
    pub theme_params: Option<crate::enums::DataJSON>,
    pub platform: String,
}
impl crate::Identifiable for RequestSimpleWebView {
    const CONSTRUCTOR_ID: u32 = 0x413a3e73;
}
impl crate::Serializable for RequestSimpleWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.from_switch_webview { _flag_flags |= 1 << 1; }
        if self.from_side_menu { _flag_flags |= 1 << 2; }
        if self.compact { _flag_flags |= 1 << 7; }
        if self.fullscreen { _flag_flags |= 1 << 8; }
        if self.url.is_some() { _flag_flags |= 1 << 3; }
        if self.start_param.is_some() { _flag_flags |= 1 << 4; }
        if self.theme_params.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.bot.serialize(buf);
        if let Some(ref v) = self.url { v.serialize(buf); }
        if let Some(ref v) = self.start_param { v.serialize(buf); }
        if let Some(ref v) = self.theme_params { v.serialize(buf); }
        self.platform.serialize(buf);
    }
}
impl crate::RemoteCall for RequestSimpleWebView {
    type Return = crate::enums::WebViewResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendWebViewResultMessage {
    pub bot_query_id: String,
    pub result: crate::enums::InputBotInlineResult,
}
impl crate::Identifiable for SendWebViewResultMessage {
    const CONSTRUCTOR_ID: u32 = 0x0a4314f5;
}
impl crate::Serializable for SendWebViewResultMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot_query_id.serialize(buf);
        self.result.serialize(buf);
    }
}
impl crate::RemoteCall for SendWebViewResultMessage {
    type Return = crate::enums::WebViewMessageSent;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendWebViewData {
    pub bot: crate::enums::InputUser,
    pub random_id: i64,
    pub button_text: String,
    pub data: String,
}
impl crate::Identifiable for SendWebViewData {
    const CONSTRUCTOR_ID: u32 = 0xdc0242c8;
}
impl crate::Serializable for SendWebViewData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.random_id.serialize(buf);
        self.button_text.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::RemoteCall for SendWebViewData {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranscribeAudio {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for TranscribeAudio {
    const CONSTRUCTOR_ID: u32 = 0x269e9a49;
}
impl crate::Serializable for TranscribeAudio {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for TranscribeAudio {
    type Return = crate::enums::messages::TranscribedAudio;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RateTranscribedAudio {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub transcription_id: i64,
    pub good: bool,
}
impl crate::Identifiable for RateTranscribedAudio {
    const CONSTRUCTOR_ID: u32 = 0x7f1d072f;
}
impl crate::Serializable for RateTranscribedAudio {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.transcription_id.serialize(buf);
        self.good.serialize(buf);
    }
}
impl crate::RemoteCall for RateTranscribedAudio {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCustomEmojiDocuments {
    pub document_id: Vec<i64>,
}
impl crate::Identifiable for GetCustomEmojiDocuments {
    const CONSTRUCTOR_ID: u32 = 0xd9ab0f54;
}
impl crate::Serializable for GetCustomEmojiDocuments {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.document_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetCustomEmojiDocuments {
    type Return = Vec<crate::enums::Document>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiStickers {
    pub hash: i64,
}
impl crate::Identifiable for GetEmojiStickers {
    const CONSTRUCTOR_ID: u32 = 0xfbfca18f;
}
impl crate::Serializable for GetEmojiStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiStickers {
    type Return = crate::enums::messages::AllStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFeaturedEmojiStickers {
    pub hash: i64,
}
impl crate::Identifiable for GetFeaturedEmojiStickers {
    const CONSTRUCTOR_ID: u32 = 0x0ecf6736;
}
impl crate::Serializable for GetFeaturedEmojiStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetFeaturedEmojiStickers {
    type Return = crate::enums::messages::FeaturedStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportReaction {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub reaction_peer: crate::enums::InputPeer,
}
impl crate::Identifiable for ReportReaction {
    const CONSTRUCTOR_ID: u32 = 0x3f64c076;
}
impl crate::Serializable for ReportReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.reaction_peer.serialize(buf);
    }
}
impl crate::RemoteCall for ReportReaction {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTopReactions {
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetTopReactions {
    const CONSTRUCTOR_ID: u32 = 0xbb8125ba;
}
impl crate::Serializable for GetTopReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetTopReactions {
    type Return = crate::enums::messages::Reactions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRecentReactions {
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetRecentReactions {
    const CONSTRUCTOR_ID: u32 = 0x39461db2;
}
impl crate::Serializable for GetRecentReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetRecentReactions {
    type Return = crate::enums::messages::Reactions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearRecentReactions {}
impl crate::Identifiable for ClearRecentReactions {
    const CONSTRUCTOR_ID: u32 = 0x9dfeefb4;
}
impl crate::Serializable for ClearRecentReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for ClearRecentReactions {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetExtendedMedia {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for GetExtendedMedia {
    const CONSTRUCTOR_ID: u32 = 0x84f80814;
}
impl crate::Serializable for GetExtendedMedia {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetExtendedMedia {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetDefaultHistoryTTL {
    pub period: i32,
}
impl crate::Identifiable for SetDefaultHistoryTTL {
    const CONSTRUCTOR_ID: u32 = 0x9eb51445;
}
impl crate::Serializable for SetDefaultHistoryTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.period.serialize(buf);
    }
}
impl crate::RemoteCall for SetDefaultHistoryTTL {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDefaultHistoryTTL {}
impl crate::Identifiable for GetDefaultHistoryTTL {
    const CONSTRUCTOR_ID: u32 = 0x658b7188;
}
impl crate::Serializable for GetDefaultHistoryTTL {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetDefaultHistoryTTL {
    type Return = crate::enums::DefaultHistoryTTL;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendBotRequestedPeer {
    pub peer: crate::enums::InputPeer,
    pub msg_id: Option<i32>,
    pub webapp_req_id: Option<String>,
    pub button_id: i32,
    pub requested_peers: Vec<crate::enums::InputPeer>,
}
impl crate::Identifiable for SendBotRequestedPeer {
    const CONSTRUCTOR_ID: u32 = 0x6c5cf2a7;
}
impl crate::Serializable for SendBotRequestedPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.msg_id.is_some() { _flag_flags |= 1 << 0; }
        if self.webapp_req_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.msg_id { v.serialize(buf); }
        if let Some(ref v) = self.webapp_req_id { v.serialize(buf); }
        self.button_id.serialize(buf);
        self.requested_peers.serialize(buf);
    }
}
impl crate::RemoteCall for SendBotRequestedPeer {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiGroups {
    pub hash: i32,
}
impl crate::Identifiable for GetEmojiGroups {
    const CONSTRUCTOR_ID: u32 = 0x7488ce5b;
}
impl crate::Serializable for GetEmojiGroups {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiGroups {
    type Return = crate::enums::messages::EmojiGroups;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiStatusGroups {
    pub hash: i32,
}
impl crate::Identifiable for GetEmojiStatusGroups {
    const CONSTRUCTOR_ID: u32 = 0x2ecd56cd;
}
impl crate::Serializable for GetEmojiStatusGroups {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiStatusGroups {
    type Return = crate::enums::messages::EmojiGroups;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiProfilePhotoGroups {
    pub hash: i32,
}
impl crate::Identifiable for GetEmojiProfilePhotoGroups {
    const CONSTRUCTOR_ID: u32 = 0x21a548f3;
}
impl crate::Serializable for GetEmojiProfilePhotoGroups {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiProfilePhotoGroups {
    type Return = crate::enums::messages::EmojiGroups;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchCustomEmoji {
    pub emoticon: String,
    pub hash: i64,
}
impl crate::Identifiable for SearchCustomEmoji {
    const CONSTRUCTOR_ID: u32 = 0x2c11c0d7;
}
impl crate::Serializable for SearchCustomEmoji {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.emoticon.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for SearchCustomEmoji {
    type Return = crate::enums::EmojiList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePeerTranslations {
    pub disabled: bool,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for TogglePeerTranslations {
    const CONSTRUCTOR_ID: u32 = 0xe47cb579;
}
impl crate::Serializable for TogglePeerTranslations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.disabled { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePeerTranslations {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotApp {
    pub app: crate::enums::InputBotApp,
    pub hash: i64,
}
impl crate::Identifiable for GetBotApp {
    const CONSTRUCTOR_ID: u32 = 0x34fdc5c3;
}
impl crate::Serializable for GetBotApp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.app.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetBotApp {
    type Return = crate::enums::messages::BotApp;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestAppWebView {
    pub write_allowed: bool,
    pub compact: bool,
    pub fullscreen: bool,
    pub peer: crate::enums::InputPeer,
    pub app: crate::enums::InputBotApp,
    pub start_param: Option<String>,
    pub theme_params: Option<crate::enums::DataJSON>,
    pub platform: String,
}
impl crate::Identifiable for RequestAppWebView {
    const CONSTRUCTOR_ID: u32 = 0x53618bce;
}
impl crate::Serializable for RequestAppWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.write_allowed { _flag_flags |= 1 << 0; }
        if self.compact { _flag_flags |= 1 << 7; }
        if self.fullscreen { _flag_flags |= 1 << 8; }
        if self.start_param.is_some() { _flag_flags |= 1 << 1; }
        if self.theme_params.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.app.serialize(buf);
        if let Some(ref v) = self.start_param { v.serialize(buf); }
        if let Some(ref v) = self.theme_params { v.serialize(buf); }
        self.platform.serialize(buf);
    }
}
impl crate::RemoteCall for RequestAppWebView {
    type Return = crate::enums::WebViewResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetChatWallPaper {
    pub for_both: bool,
    pub revert: bool,
    pub peer: crate::enums::InputPeer,
    pub wallpaper: Option<crate::enums::InputWallPaper>,
    pub settings: Option<crate::enums::WallPaperSettings>,
    pub id: Option<i32>,
}
impl crate::Identifiable for SetChatWallPaper {
    const CONSTRUCTOR_ID: u32 = 0x8ffacae1;
}
impl crate::Serializable for SetChatWallPaper {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_both { _flag_flags |= 1 << 3; }
        if self.revert { _flag_flags |= 1 << 4; }
        if self.wallpaper.is_some() { _flag_flags |= 1 << 0; }
        if self.settings.is_some() { _flag_flags |= 1 << 2; }
        if self.id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.wallpaper { v.serialize(buf); }
        if let Some(ref v) = self.settings { v.serialize(buf); }
        if let Some(ref v) = self.id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetChatWallPaper {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchEmojiStickerSets {
    pub exclude_featured: bool,
    pub q: String,
    pub hash: i64,
}
impl crate::Identifiable for SearchEmojiStickerSets {
    const CONSTRUCTOR_ID: u32 = 0x92b4494c;
}
impl crate::Serializable for SearchEmojiStickerSets {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.exclude_featured { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.q.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for SearchEmojiStickerSets {
    type Return = crate::enums::messages::FoundStickerSets;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedDialogs {
    pub exclude_pinned: bool,
    pub parent_peer: Option<crate::enums::InputPeer>,
    pub offset_date: i32,
    pub offset_id: i32,
    pub offset_peer: crate::enums::InputPeer,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetSavedDialogs {
    const CONSTRUCTOR_ID: u32 = 0x1e91fc99;
}
impl crate::Serializable for GetSavedDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.exclude_pinned { _flag_flags |= 1 << 0; }
        if self.parent_peer.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
        self.offset_date.serialize(buf);
        self.offset_id.serialize(buf);
        self.offset_peer.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedDialogs {
    type Return = crate::enums::messages::SavedDialogs;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedHistory {
    pub parent_peer: Option<crate::enums::InputPeer>,
    pub peer: crate::enums::InputPeer,
    pub offset_id: i32,
    pub offset_date: i32,
    pub add_offset: i32,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetSavedHistory {
    const CONSTRUCTOR_ID: u32 = 0x998ab009;
}
impl crate::Serializable for GetSavedHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.parent_peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
        self.peer.serialize(buf);
        self.offset_id.serialize(buf);
        self.offset_date.serialize(buf);
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedHistory {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteSavedHistory {
    pub parent_peer: Option<crate::enums::InputPeer>,
    pub peer: crate::enums::InputPeer,
    pub max_id: i32,
    pub min_date: Option<i32>,
    pub max_date: Option<i32>,
}
impl crate::Identifiable for DeleteSavedHistory {
    const CONSTRUCTOR_ID: u32 = 0x4dc5085f;
}
impl crate::Serializable for DeleteSavedHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.parent_peer.is_some() { _flag_flags |= 1 << 0; }
        if self.min_date.is_some() { _flag_flags |= 1 << 2; }
        if self.max_date.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
        self.peer.serialize(buf);
        self.max_id.serialize(buf);
        if let Some(ref v) = self.min_date { v.serialize(buf); }
        if let Some(ref v) = self.max_date { v.serialize(buf); }
    }
}
impl crate::RemoteCall for DeleteSavedHistory {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPinnedSavedDialogs {}
impl crate::Identifiable for GetPinnedSavedDialogs {
    const CONSTRUCTOR_ID: u32 = 0xd63d94e0;
}
impl crate::Serializable for GetPinnedSavedDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetPinnedSavedDialogs {
    type Return = crate::enums::messages::SavedDialogs;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleSavedDialogPin {
    pub pinned: bool,
    pub peer: crate::enums::InputDialogPeer,
}
impl crate::Identifiable for ToggleSavedDialogPin {
    const CONSTRUCTOR_ID: u32 = 0xac81bbde;
}
impl crate::Serializable for ToggleSavedDialogPin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pinned { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleSavedDialogPin {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderPinnedSavedDialogs {
    pub force: bool,
    pub order: Vec<crate::enums::InputDialogPeer>,
}
impl crate::Identifiable for ReorderPinnedSavedDialogs {
    const CONSTRUCTOR_ID: u32 = 0x8b716587;
}
impl crate::Serializable for ReorderPinnedSavedDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.force { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderPinnedSavedDialogs {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedReactionTags {
    pub peer: Option<crate::enums::InputPeer>,
    pub hash: i64,
}
impl crate::Identifiable for GetSavedReactionTags {
    const CONSTRUCTOR_ID: u32 = 0x3637e05b;
}
impl crate::Serializable for GetSavedReactionTags {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedReactionTags {
    type Return = crate::enums::messages::SavedReactionTags;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateSavedReactionTag {
    pub reaction: crate::enums::Reaction,
    pub title: Option<String>,
}
impl crate::Identifiable for UpdateSavedReactionTag {
    const CONSTRUCTOR_ID: u32 = 0x60297dec;
}
impl crate::Serializable for UpdateSavedReactionTag {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.title.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.reaction.serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateSavedReactionTag {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDefaultTagReactions {
    pub hash: i64,
}
impl crate::Identifiable for GetDefaultTagReactions {
    const CONSTRUCTOR_ID: u32 = 0xbdf93428;
}
impl crate::Serializable for GetDefaultTagReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetDefaultTagReactions {
    type Return = crate::enums::messages::Reactions;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetOutboxReadDate {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for GetOutboxReadDate {
    const CONSTRUCTOR_ID: u32 = 0x8c4bfe5d;
}
impl crate::Serializable for GetOutboxReadDate {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetOutboxReadDate {
    type Return = crate::enums::OutboxReadDate;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetQuickReplies {
    pub hash: i64,
}
impl crate::Identifiable for GetQuickReplies {
    const CONSTRUCTOR_ID: u32 = 0xd483f2a8;
}
impl crate::Serializable for GetQuickReplies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetQuickReplies {
    type Return = crate::enums::messages::QuickReplies;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderQuickReplies {
    pub order: Vec<i32>,
}
impl crate::Identifiable for ReorderQuickReplies {
    const CONSTRUCTOR_ID: u32 = 0x60331907;
}
impl crate::Serializable for ReorderQuickReplies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderQuickReplies {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckQuickReplyShortcut {
    pub shortcut: String,
}
impl crate::Identifiable for CheckQuickReplyShortcut {
    const CONSTRUCTOR_ID: u32 = 0xf1d0fbd3;
}
impl crate::Serializable for CheckQuickReplyShortcut {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.shortcut.serialize(buf);
    }
}
impl crate::RemoteCall for CheckQuickReplyShortcut {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditQuickReplyShortcut {
    pub shortcut_id: i32,
    pub shortcut: String,
}
impl crate::Identifiable for EditQuickReplyShortcut {
    const CONSTRUCTOR_ID: u32 = 0x5c003cef;
}
impl crate::Serializable for EditQuickReplyShortcut {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.shortcut_id.serialize(buf);
        self.shortcut.serialize(buf);
    }
}
impl crate::RemoteCall for EditQuickReplyShortcut {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteQuickReplyShortcut {
    pub shortcut_id: i32,
}
impl crate::Identifiable for DeleteQuickReplyShortcut {
    const CONSTRUCTOR_ID: u32 = 0x3cc04740;
}
impl crate::Serializable for DeleteQuickReplyShortcut {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.shortcut_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteQuickReplyShortcut {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetQuickReplyMessages {
    pub shortcut_id: i32,
    pub id: Option<Vec<i32>>,
    pub hash: i64,
}
impl crate::Identifiable for GetQuickReplyMessages {
    const CONSTRUCTOR_ID: u32 = 0x94a495c3;
}
impl crate::Serializable for GetQuickReplyMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.shortcut_id.serialize(buf);
        if let Some(ref v) = self.id { v.serialize(buf); }
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetQuickReplyMessages {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendQuickReplyMessages {
    pub peer: crate::enums::InputPeer,
    pub shortcut_id: i32,
    pub id: Vec<i32>,
    pub random_id: Vec<i64>,
}
impl crate::Identifiable for SendQuickReplyMessages {
    const CONSTRUCTOR_ID: u32 = 0x6c750de1;
}
impl crate::Serializable for SendQuickReplyMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.shortcut_id.serialize(buf);
        self.id.serialize(buf);
        self.random_id.serialize(buf);
    }
}
impl crate::RemoteCall for SendQuickReplyMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteQuickReplyMessages {
    pub shortcut_id: i32,
    pub id: Vec<i32>,
}
impl crate::Identifiable for DeleteQuickReplyMessages {
    const CONSTRUCTOR_ID: u32 = 0xe105e910;
}
impl crate::Serializable for DeleteQuickReplyMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.shortcut_id.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteQuickReplyMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleDialogFilterTags {
    pub enabled: bool,
}
impl crate::Identifiable for ToggleDialogFilterTags {
    const CONSTRUCTOR_ID: u32 = 0xfd2dda49;
}
impl crate::Serializable for ToggleDialogFilterTags {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleDialogFilterTags {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMyStickers {
    pub offset_id: i64,
    pub limit: i32,
}
impl crate::Identifiable for GetMyStickers {
    const CONSTRUCTOR_ID: u32 = 0xd0b5e1fc;
}
impl crate::Serializable for GetMyStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offset_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetMyStickers {
    type Return = crate::enums::messages::MyStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiStickerGroups {
    pub hash: i32,
}
impl crate::Identifiable for GetEmojiStickerGroups {
    const CONSTRUCTOR_ID: u32 = 0x1dd840f5;
}
impl crate::Serializable for GetEmojiStickerGroups {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiStickerGroups {
    type Return = crate::enums::messages::EmojiGroups;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAvailableEffects {
    pub hash: i32,
}
impl crate::Identifiable for GetAvailableEffects {
    const CONSTRUCTOR_ID: u32 = 0xdea20a39;
}
impl crate::Serializable for GetAvailableEffects {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetAvailableEffects {
    type Return = crate::enums::messages::AvailableEffects;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditFactCheck {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub text: crate::enums::TextWithEntities,
}
impl crate::Identifiable for EditFactCheck {
    const CONSTRUCTOR_ID: u32 = 0x0589ee75;
}
impl crate::Serializable for EditFactCheck {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.text.serialize(buf);
    }
}
impl crate::RemoteCall for EditFactCheck {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteFactCheck {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for DeleteFactCheck {
    const CONSTRUCTOR_ID: u32 = 0xd1da940c;
}
impl crate::Serializable for DeleteFactCheck {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteFactCheck {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFactCheck {
    pub peer: crate::enums::InputPeer,
    pub msg_id: Vec<i32>,
}
impl crate::Identifiable for GetFactCheck {
    const CONSTRUCTOR_ID: u32 = 0xb9cdc5ee;
}
impl crate::Serializable for GetFactCheck {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetFactCheck {
    type Return = Vec<crate::enums::FactCheck>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestMainWebView {
    pub compact: bool,
    pub fullscreen: bool,
    pub peer: crate::enums::InputPeer,
    pub bot: crate::enums::InputUser,
    pub start_param: Option<String>,
    pub theme_params: Option<crate::enums::DataJSON>,
    pub platform: String,
}
impl crate::Identifiable for RequestMainWebView {
    const CONSTRUCTOR_ID: u32 = 0xc9e01e7b;
}
impl crate::Serializable for RequestMainWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.compact { _flag_flags |= 1 << 7; }
        if self.fullscreen { _flag_flags |= 1 << 8; }
        if self.start_param.is_some() { _flag_flags |= 1 << 1; }
        if self.theme_params.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.bot.serialize(buf);
        if let Some(ref v) = self.start_param { v.serialize(buf); }
        if let Some(ref v) = self.theme_params { v.serialize(buf); }
        self.platform.serialize(buf);
    }
}
impl crate::RemoteCall for RequestMainWebView {
    type Return = crate::enums::WebViewResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendPaidReaction {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub count: i32,
    pub random_id: i64,
    pub private: Option<crate::enums::PaidReactionPrivacy>,
}
impl crate::Identifiable for SendPaidReaction {
    const CONSTRUCTOR_ID: u32 = 0x58bbcb50;
}
impl crate::Serializable for SendPaidReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.private.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.count.serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.private { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendPaidReaction {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePaidReactionPrivacy {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub private: crate::enums::PaidReactionPrivacy,
}
impl crate::Identifiable for TogglePaidReactionPrivacy {
    const CONSTRUCTOR_ID: u32 = 0x435885b5;
}
impl crate::Serializable for TogglePaidReactionPrivacy {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.private.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePaidReactionPrivacy {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPaidReactionPrivacy {}
impl crate::Identifiable for GetPaidReactionPrivacy {
    const CONSTRUCTOR_ID: u32 = 0x472455aa;
}
impl crate::Serializable for GetPaidReactionPrivacy {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetPaidReactionPrivacy {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewSponsoredMessage {
    pub random_id: Vec<u8>,
}
impl crate::Identifiable for ViewSponsoredMessage {
    const CONSTRUCTOR_ID: u32 = 0x269e3643;
}
impl crate::Serializable for ViewSponsoredMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.random_id.serialize(buf);
    }
}
impl crate::RemoteCall for ViewSponsoredMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClickSponsoredMessage {
    pub media: bool,
    pub fullscreen: bool,
    pub random_id: Vec<u8>,
}
impl crate::Identifiable for ClickSponsoredMessage {
    const CONSTRUCTOR_ID: u32 = 0x8235057e;
}
impl crate::Serializable for ClickSponsoredMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.media { _flag_flags |= 1 << 0; }
        if self.fullscreen { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.random_id.serialize(buf);
    }
}
impl crate::RemoteCall for ClickSponsoredMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportSponsoredMessage {
    pub random_id: Vec<u8>,
    pub option: Vec<u8>,
}
impl crate::Identifiable for ReportSponsoredMessage {
    const CONSTRUCTOR_ID: u32 = 0x12cbf0c4;
}
impl crate::Serializable for ReportSponsoredMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.random_id.serialize(buf);
        self.option.serialize(buf);
    }
}
impl crate::RemoteCall for ReportSponsoredMessage {
    type Return = crate::enums::channels::SponsoredMessageReportResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSponsoredMessages {
    pub peer: crate::enums::InputPeer,
    pub msg_id: Option<i32>,
}
impl crate::Identifiable for GetSponsoredMessages {
    const CONSTRUCTOR_ID: u32 = 0x3d6ce850;
}
impl crate::Serializable for GetSponsoredMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.msg_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetSponsoredMessages {
    type Return = crate::enums::messages::SponsoredMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavePreparedInlineMessage {
    pub result: crate::enums::InputBotInlineResult,
    pub user_id: crate::enums::InputUser,
    pub peer_types: Option<Vec<crate::enums::InlineQueryPeerType>>,
}
impl crate::Identifiable for SavePreparedInlineMessage {
    const CONSTRUCTOR_ID: u32 = 0xf21f7f2f;
}
impl crate::Serializable for SavePreparedInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer_types.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.result.serialize(buf);
        self.user_id.serialize(buf);
        if let Some(ref v) = self.peer_types { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SavePreparedInlineMessage {
    type Return = crate::enums::messages::BotPreparedInlineMessage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPreparedInlineMessage {
    pub bot: crate::enums::InputUser,
    pub id: String,
}
impl crate::Identifiable for GetPreparedInlineMessage {
    const CONSTRUCTOR_ID: u32 = 0x857ebdb8;
}
impl crate::Serializable for GetPreparedInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetPreparedInlineMessage {
    type Return = crate::enums::messages::PreparedInlineMessage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchStickers {
    pub emojis: bool,
    pub q: String,
    pub emoticon: String,
    pub lang_code: Vec<String>,
    pub offset: i32,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for SearchStickers {
    const CONSTRUCTOR_ID: u32 = 0x29b1c66a;
}
impl crate::Serializable for SearchStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.emojis { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.q.serialize(buf);
        self.emoticon.serialize(buf);
        self.lang_code.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for SearchStickers {
    type Return = crate::enums::messages::FoundStickers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportMessagesDelivery {
    pub push: bool,
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for ReportMessagesDelivery {
    const CONSTRUCTOR_ID: u32 = 0x5a6d7395;
}
impl crate::Serializable for ReportMessagesDelivery {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.push { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for ReportMessagesDelivery {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedDialogsByID {
    pub parent_peer: Option<crate::enums::InputPeer>,
    pub ids: Vec<crate::enums::InputPeer>,
}
impl crate::Identifiable for GetSavedDialogsByID {
    const CONSTRUCTOR_ID: u32 = 0x6f6f9c96;
}
impl crate::Serializable for GetSavedDialogsByID {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.parent_peer.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.parent_peer { v.serialize(buf); }
        self.ids.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedDialogsByID {
    type Return = crate::enums::messages::SavedDialogs;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadSavedHistory {
    pub parent_peer: crate::enums::InputPeer,
    pub peer: crate::enums::InputPeer,
    pub max_id: i32,
}
impl crate::Identifiable for ReadSavedHistory {
    const CONSTRUCTOR_ID: u32 = 0xba4a3b5b;
}
impl crate::Serializable for ReadSavedHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.parent_peer.serialize(buf);
        self.peer.serialize(buf);
        self.max_id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadSavedHistory {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleTodoCompleted {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub completed: Vec<i32>,
    pub incompleted: Vec<i32>,
}
impl crate::Identifiable for ToggleTodoCompleted {
    const CONSTRUCTOR_ID: u32 = 0xd3e03124;
}
impl crate::Serializable for ToggleTodoCompleted {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.completed.serialize(buf);
        self.incompleted.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleTodoCompleted {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppendTodoList {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub list: Vec<crate::enums::TodoItem>,
}
impl crate::Identifiable for AppendTodoList {
    const CONSTRUCTOR_ID: u32 = 0x21a61057;
}
impl crate::Serializable for AppendTodoList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.list.serialize(buf);
    }
}
impl crate::RemoteCall for AppendTodoList {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleSuggestedPostApproval {
    pub reject: bool,
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub schedule_date: Option<i32>,
    pub reject_comment: Option<String>,
}
impl crate::Identifiable for ToggleSuggestedPostApproval {
    const CONSTRUCTOR_ID: u32 = 0x8107455c;
}
impl crate::Serializable for ToggleSuggestedPostApproval {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.reject { _flag_flags |= 1 << 1; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 0; }
        if self.reject_comment.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
        if let Some(ref v) = self.reject_comment { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ToggleSuggestedPostApproval {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetForumTopics {
    pub peer: crate::enums::InputPeer,
    pub q: Option<String>,
    pub icon_emoji_id: Option<i64>,
    pub closed: Option<bool>,
    pub offset_date: i32,
    pub offset_id: i32,
    pub offset_topic: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetForumTopics {
    const CONSTRUCTOR_ID: u32 = 0xc68c219a;
}
impl crate::Serializable for GetForumTopics {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.q.is_some() { _flag_flags |= 1 << 0; }
        if self.icon_emoji_id.is_some() { _flag_flags |= 1 << 1; }
        if self.closed.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.q { v.serialize(buf); }
        if let Some(ref v) = self.icon_emoji_id { v.serialize(buf); }
        if let Some(ref v) = self.closed { v.serialize(buf); }
        self.offset_date.serialize(buf);
        self.offset_id.serialize(buf);
        self.offset_topic.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetForumTopics {
    type Return = crate::enums::messages::ForumTopics;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetForumTopicsByID {
    pub peer: crate::enums::InputPeer,
    pub topics: Vec<i32>,
}
impl crate::Identifiable for GetForumTopicsByID {
    const CONSTRUCTOR_ID: u32 = 0xaf0a4a08;
}
impl crate::Serializable for GetForumTopicsByID {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.topics.serialize(buf);
    }
}
impl crate::RemoteCall for GetForumTopicsByID {
    type Return = crate::enums::messages::ForumTopics;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditForumTopic {
    pub peer: crate::enums::InputPeer,
    pub topic_id: i32,
    pub title: Option<String>,
    pub icon_emoji_id: Option<i64>,
    pub closed: Option<bool>,
    pub hidden: Option<bool>,
}
impl crate::Identifiable for EditForumTopic {
    const CONSTRUCTOR_ID: u32 = 0xcecc1134;
}
impl crate::Serializable for EditForumTopic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.title.is_some() { _flag_flags |= 1 << 0; }
        if self.icon_emoji_id.is_some() { _flag_flags |= 1 << 1; }
        if self.closed.is_some() { _flag_flags |= 1 << 2; }
        if self.hidden.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.topic_id.serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.icon_emoji_id { v.serialize(buf); }
        if let Some(ref v) = self.closed { v.serialize(buf); }
        if let Some(ref v) = self.hidden { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditForumTopic {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdatePinnedForumTopic {
    pub peer: crate::enums::InputPeer,
    pub topic_id: i32,
    pub pinned: bool,
}
impl crate::Identifiable for UpdatePinnedForumTopic {
    const CONSTRUCTOR_ID: u32 = 0x175df251;
}
impl crate::Serializable for UpdatePinnedForumTopic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.topic_id.serialize(buf);
        self.pinned.serialize(buf);
    }
}
impl crate::RemoteCall for UpdatePinnedForumTopic {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderPinnedForumTopics {
    pub force: bool,
    pub peer: crate::enums::InputPeer,
    pub order: Vec<i32>,
}
impl crate::Identifiable for ReorderPinnedForumTopics {
    const CONSTRUCTOR_ID: u32 = 0x0e7841f0;
}
impl crate::Serializable for ReorderPinnedForumTopics {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.force { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderPinnedForumTopics {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateForumTopic {
    pub title_missing: bool,
    pub peer: crate::enums::InputPeer,
    pub title: String,
    pub icon_color: Option<i32>,
    pub icon_emoji_id: Option<i64>,
    pub random_id: i64,
    pub send_as: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for CreateForumTopic {
    const CONSTRUCTOR_ID: u32 = 0x2f98c3d5;
}
impl crate::Serializable for CreateForumTopic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.title_missing { _flag_flags |= 1 << 4; }
        if self.icon_color.is_some() { _flag_flags |= 1 << 0; }
        if self.icon_emoji_id.is_some() { _flag_flags |= 1 << 3; }
        if self.send_as.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.title.serialize(buf);
        if let Some(ref v) = self.icon_color { v.serialize(buf); }
        if let Some(ref v) = self.icon_emoji_id { v.serialize(buf); }
        self.random_id.serialize(buf);
        if let Some(ref v) = self.send_as { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateForumTopic {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteTopicHistory {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: i32,
}
impl crate::Identifiable for DeleteTopicHistory {
    const CONSTRUCTOR_ID: u32 = 0xd2816f10;
}
impl crate::Serializable for DeleteTopicHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.top_msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteTopicHistory {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEmojiGameInfo {}
impl crate::Identifiable for GetEmojiGameInfo {
    const CONSTRUCTOR_ID: u32 = 0xfb7e8ca7;
}
impl crate::Serializable for GetEmojiGameInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetEmojiGameInfo {
    type Return = crate::enums::messages::EmojiGameInfo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SummarizeText {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub to_lang: Option<String>,
    pub tone: Option<String>,
}
impl crate::Identifiable for SummarizeText {
    const CONSTRUCTOR_ID: u32 = 0xabbbd346;
}
impl crate::Serializable for SummarizeText {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.to_lang.is_some() { _flag_flags |= 1 << 0; }
        if self.tone.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.to_lang { v.serialize(buf); }
        if let Some(ref v) = self.tone { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SummarizeText {
    type Return = crate::enums::TextWithEntities;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChatCreator {
    pub peer: crate::enums::InputPeer,
    pub user_id: crate::enums::InputUser,
    pub password: crate::enums::InputCheckPasswordSRP,
}
impl crate::Identifiable for EditChatCreator {
    const CONSTRUCTOR_ID: u32 = 0xf743b857;
}
impl crate::Serializable for EditChatCreator {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.user_id.serialize(buf);
        self.password.serialize(buf);
    }
}
impl crate::RemoteCall for EditChatCreator {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFutureChatCreatorAfterLeave {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetFutureChatCreatorAfterLeave {
    const CONSTRUCTOR_ID: u32 = 0x3b7d0ea6;
}
impl crate::Serializable for GetFutureChatCreatorAfterLeave {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetFutureChatCreatorAfterLeave {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChatParticipantRank {
    pub peer: crate::enums::InputPeer,
    pub participant: crate::enums::InputPeer,
    pub rank: String,
}
impl crate::Identifiable for EditChatParticipantRank {
    const CONSTRUCTOR_ID: u32 = 0xa00f32b0;
}
impl crate::Serializable for EditChatParticipantRank {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.participant.serialize(buf);
        self.rank.serialize(buf);
    }
}
impl crate::RemoteCall for EditChatParticipantRank {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeclineUrlAuth {
    pub url: String,
}
impl crate::Identifiable for DeclineUrlAuth {
    const CONSTRUCTOR_ID: u32 = 0x35436bbc;
}
impl crate::Serializable for DeclineUrlAuth {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::RemoteCall for DeclineUrlAuth {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckUrlAuthMatchCode {
    pub url: String,
    pub match_code: String,
}
impl crate::Identifiable for CheckUrlAuthMatchCode {
    const CONSTRUCTOR_ID: u32 = 0xc9a47b0b;
}
impl crate::Serializable for CheckUrlAuthMatchCode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
        self.match_code.serialize(buf);
    }
}
impl crate::RemoteCall for CheckUrlAuthMatchCode {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComposeMessageWithAI {
    pub proofread: bool,
    pub emojify: bool,
    pub text: crate::enums::TextWithEntities,
    pub translate_to_lang: Option<String>,
    pub tone: Option<crate::enums::InputAiComposeTone>,
}
impl crate::Identifiable for ComposeMessageWithAI {
    const CONSTRUCTOR_ID: u32 = 0xdaecc589;
}
impl crate::Serializable for ComposeMessageWithAI {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.proofread { _flag_flags |= 1 << 0; }
        if self.emojify { _flag_flags |= 1 << 3; }
        if self.translate_to_lang.is_some() { _flag_flags |= 1 << 1; }
        if self.tone.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.text.serialize(buf);
        if let Some(ref v) = self.translate_to_lang { v.serialize(buf); }
        if let Some(ref v) = self.tone { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ComposeMessageWithAI {
    type Return = crate::enums::messages::ComposedMessageWithAI;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportReadMetrics {
    pub peer: crate::enums::InputPeer,
    pub metrics: Vec<crate::enums::InputMessageReadMetric>,
}
impl crate::Identifiable for ReportReadMetrics {
    const CONSTRUCTOR_ID: u32 = 0x4067c5e6;
}
impl crate::Serializable for ReportReadMetrics {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.metrics.serialize(buf);
    }
}
impl crate::RemoteCall for ReportReadMetrics {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportMusicListen {
    pub id: crate::enums::InputDocument,
    pub listened_duration: i32,
}
impl crate::Identifiable for ReportMusicListen {
    const CONSTRUCTOR_ID: u32 = 0xddbcd819;
}
impl crate::Serializable for ReportMusicListen {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.listened_duration.serialize(buf);
    }
}
impl crate::RemoteCall for ReportMusicListen {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddPollAnswer {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub answer: crate::enums::PollAnswer,
}
impl crate::Identifiable for AddPollAnswer {
    const CONSTRUCTOR_ID: u32 = 0x19bc4b6d;
}
impl crate::Serializable for AddPollAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.answer.serialize(buf);
    }
}
impl crate::RemoteCall for AddPollAnswer {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeletePollAnswer {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub option: Vec<u8>,
}
impl crate::Identifiable for DeletePollAnswer {
    const CONSTRUCTOR_ID: u32 = 0xac8505a5;
}
impl crate::Serializable for DeletePollAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.option.serialize(buf);
    }
}
impl crate::RemoteCall for DeletePollAnswer {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUnreadPollVotes {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
    pub offset_id: i32,
    pub add_offset: i32,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
}
impl crate::Identifiable for GetUnreadPollVotes {
    const CONSTRUCTOR_ID: u32 = 0x43286cf2;
}
impl crate::Serializable for GetUnreadPollVotes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
        self.offset_id.serialize(buf);
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
    }
}
impl crate::RemoteCall for GetUnreadPollVotes {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadPollVotes {
    pub peer: crate::enums::InputPeer,
    pub top_msg_id: Option<i32>,
}
impl crate::Identifiable for ReadPollVotes {
    const CONSTRUCTOR_ID: u32 = 0x1720b4d8;
}
impl crate::Serializable for ReadPollVotes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.top_msg_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.top_msg_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ReadPollVotes {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotGuestChatResult {
    pub query_id: i64,
    pub result: crate::enums::InputBotInlineResult,
}
impl crate::Identifiable for SetBotGuestChatResult {
    const CONSTRUCTOR_ID: u32 = 0xb8f106e3;
}
impl crate::Serializable for SetBotGuestChatResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.query_id.serialize(buf);
        self.result.serialize(buf);
    }
}
impl crate::RemoteCall for SetBotGuestChatResult {
    type Return = crate::enums::InputBotInlineMessageID;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteParticipantReactions {
    pub peer: crate::enums::InputPeer,
    pub participant: crate::enums::InputPeer,
}
impl crate::Identifiable for DeleteParticipantReactions {
    const CONSTRUCTOR_ID: u32 = 0xa0b80cf8;
}
impl crate::Serializable for DeleteParticipantReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.participant.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteParticipantReactions {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteParticipantReaction {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub participant: crate::enums::InputPeer,
}
impl crate::Identifiable for DeleteParticipantReaction {
    const CONSTRUCTOR_ID: u32 = 0xe3b7f82c;
}
impl crate::Serializable for DeleteParticipantReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.participant.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteParticipantReaction {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPersonalChannelHistory {
    pub user_id: crate::enums::InputUser,
    pub limit: i32,
    pub max_id: i32,
    pub min_id: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetPersonalChannelHistory {
    const CONSTRUCTOR_ID: u32 = 0x55fb0996;
}
impl crate::Serializable for GetPersonalChannelHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.limit.serialize(buf);
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetPersonalChannelHistory {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRichMessage {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
}
impl crate::Identifiable for GetRichMessage {
    const CONSTRUCTOR_ID: u32 = 0x501569cf;
}
impl crate::Serializable for GetRichMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetRichMessage {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranslateRichMessage {
    pub peer: Option<crate::enums::InputPeer>,
    pub id: Option<Vec<i32>>,
    pub text: Option<Vec<crate::enums::InputRichMessage>>,
    pub to_lang: String,
    pub tone: Option<String>,
}
impl crate::Identifiable for TranslateRichMessage {
    const CONSTRUCTOR_ID: u32 = 0x1a542004;
}
impl crate::Serializable for TranslateRichMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        if self.id.is_some() { _flag_flags |= 1 << 0; }
        if self.text.is_some() { _flag_flags |= 1 << 1; }
        if self.tone.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        if let Some(ref v) = self.id { v.serialize(buf); }
        if let Some(ref v) = self.text { v.serialize(buf); }
        self.to_lang.serialize(buf);
        if let Some(ref v) = self.tone { v.serialize(buf); }
    }
}
impl crate::RemoteCall for TranslateRichMessage {
    type Return = crate::enums::messages::TranslatedRichMessage;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComposeRichMessageWithAI {
    pub proofread: bool,
    pub emojify: bool,
    pub text: Option<crate::enums::InputRichMessage>,
    pub translate_to_lang: Option<String>,
    pub tone: Option<crate::enums::InputAiComposeTone>,
}
impl crate::Identifiable for ComposeRichMessageWithAI {
    const CONSTRUCTOR_ID: u32 = 0x8d7ae6af;
}
impl crate::Serializable for ComposeRichMessageWithAI {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.proofread { _flag_flags |= 1 << 0; }
        if self.emojify { _flag_flags |= 1 << 3; }
        if self.text.is_some() { _flag_flags |= 1 << 4; }
        if self.translate_to_lang.is_some() { _flag_flags |= 1 << 1; }
        if self.tone.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.text { v.serialize(buf); }
        if let Some(ref v) = self.translate_to_lang { v.serialize(buf); }
        if let Some(ref v) = self.tone { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ComposeRichMessageWithAI {
    type Return = crate::enums::messages::ComposedRichMessageWithAI;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestChatJoinWebView {
    pub query_id: i64,
    pub theme_params: Option<crate::enums::DataJSON>,
    pub platform: String,
}
impl crate::Identifiable for RequestChatJoinWebView {
    const CONSTRUCTOR_ID: u32 = 0xba9ee679;
}
impl crate::Serializable for RequestChatJoinWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.theme_params.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.query_id.serialize(buf);
        if let Some(ref v) = self.theme_params { v.serialize(buf); }
        self.platform.serialize(buf);
    }
}
impl crate::RemoteCall for RequestChatJoinWebView {
    type Return = crate::enums::WebViewResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetShareTheme {
    pub peer: crate::enums::InputPeer,
    pub theme: crate::enums::ShareTheme,
}
impl crate::Identifiable for SetShareTheme {
    const CONSTRUCTOR_ID: u32 = 0x698a9b1a;
}
impl crate::Serializable for SetShareTheme {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.theme.serialize(buf);
    }
}
impl crate::RemoteCall for SetShareTheme {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetShareThemeBackdrops {
    pub hash: i32,
}
impl crate::Identifiable for GetShareThemeBackdrops {
    const CONSTRUCTOR_ID: u32 = 0xf4599ef2;
}
impl crate::Serializable for GetShareThemeBackdrops {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetShareThemeBackdrops {
    type Return = crate::enums::ShareThemeBackdrops;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetBotWidgetQueryAnswer {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub query_type: crate::enums::WidgetQueryType,
    pub data: Vec<u8>,
}
impl crate::Identifiable for GetBotWidgetQueryAnswer {
    const CONSTRUCTOR_ID: u32 = 0x5c550579;
}
impl crate::Serializable for GetBotWidgetQueryAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.query_type.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::RemoteCall for GetBotWidgetQueryAnswer {
    type Return = crate::enums::messages::BotWidgetQueryAnswer;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBotWidgetQueryAnswer {
    pub query_id: i64,
    pub result: Option<String>,
}
impl crate::Identifiable for SetBotWidgetQueryAnswer {
    const CONSTRUCTOR_ID: u32 = 0xf8cdec6a;
}
impl crate::Serializable for SetBotWidgetQueryAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.result.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.query_id.serialize(buf);
        if let Some(ref v) = self.result { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetBotWidgetQueryAnswer {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditMessageWidgetData {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub public_data: Option<String>,
    pub chat_data: Option<String>,
}
impl crate::Identifiable for EditMessageWidgetData {
    const CONSTRUCTOR_ID: u32 = 0xf624bc1e;
}
impl crate::Serializable for EditMessageWidgetData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.public_data.is_some() { _flag_flags |= 1 << 0; }
        if self.chat_data.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.public_data { v.serialize(buf); }
        if let Some(ref v) = self.chat_data { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditMessageWidgetData {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditInlineBotMessageWidgetData {
    pub id: crate::enums::InputBotInlineMessageID,
    pub public_data: Option<String>,
    pub chat_data: Option<String>,
}
impl crate::Identifiable for EditInlineBotMessageWidgetData {
    const CONSTRUCTOR_ID: u32 = 0x6396ce2b;
}
impl crate::Serializable for EditInlineBotMessageWidgetData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.public_data.is_some() { _flag_flags |= 1 << 0; }
        if self.chat_data.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.public_data { v.serialize(buf); }
        if let Some(ref v) = self.chat_data { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditInlineBotMessageWidgetData {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditWidgetData {
    pub widget_id: i64,
    pub public_data: String,
    pub cache_time: Option<i32>,
}
impl crate::Identifiable for EditWidgetData {
    const CONSTRUCTOR_ID: u32 = 0xeac343c0;
}
impl crate::Serializable for EditWidgetData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.cache_time.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.widget_id.serialize(buf);
        self.public_data.serialize(buf);
        if let Some(ref v) = self.cache_time { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditWidgetData {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWidgetPublicData {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetWidgetPublicData {
    const CONSTRUCTOR_ID: u32 = 0x6fc53181;
}
impl crate::Serializable for GetWidgetPublicData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetWidgetPublicData {
    type Return = crate::enums::messages::WidgetPublicData;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranscribeAudioFile {
    pub file: crate::enums::InputFile,
}
impl crate::Identifiable for TranscribeAudioFile {
    const CONSTRUCTOR_ID: u32 = 0x072d2ef7;
}
impl crate::Serializable for TranscribeAudioFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.file.serialize(buf);
    }
}
impl crate::RemoteCall for TranscribeAudioFile {
    type Return = crate::enums::messages::TranscribedAudio;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTranscriptionLangs {
    pub peer: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for GetTranscriptionLangs {
    const CONSTRUCTOR_ID: u32 = 0xba6cd9aa;
}
impl crate::Serializable for GetTranscriptionLangs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetTranscriptionLangs {
    type Return = Vec<String>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InviteUsersToBot {
    pub bot: crate::enums::InputUser,
    pub users: Vec<crate::enums::InputUser>,
}
impl crate::Identifiable for InviteUsersToBot {
    const CONSTRUCTOR_ID: u32 = 0x1db7effb;
}
impl crate::Serializable for InviteUsersToBot {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::RemoteCall for InviteUsersToBot {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTranscriptionModels {
    pub version: i32,
}
impl crate::Identifiable for GetTranscriptionModels {
    const CONSTRUCTOR_ID: u32 = 0x081f6321;
}
impl crate::Serializable for GetTranscriptionModels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.version.serialize(buf);
    }
}
impl crate::RemoteCall for GetTranscriptionModels {
    type Return = Vec<crate::enums::TranscriptionModel>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportFeedEvents {
    pub events: Vec<crate::enums::InputFeedEvent>,
}
impl crate::Identifiable for ReportFeedEvents {
    const CONSTRUCTOR_ID: u32 = 0xe4a2d5d0;
}
impl crate::Serializable for ReportFeedEvents {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.events.serialize(buf);
    }
}
impl crate::RemoteCall for ReportFeedEvents {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportNotSpam {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for ReportNotSpam {
    const CONSTRUCTOR_ID: u32 = 0xcbc097bb;
}
impl crate::Serializable for ReportNotSpam {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ReportNotSpam {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetVoipModels {
    pub version: i32,
}
impl crate::Identifiable for GetVoipModels {
    const CONSTRUCTOR_ID: u32 = 0x208de40b;
}
impl crate::Serializable for GetVoipModels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.version.serialize(buf);
    }
}
impl crate::RemoteCall for GetVoipModels {
    type Return = Vec<crate::enums::VoipModel>;
}

