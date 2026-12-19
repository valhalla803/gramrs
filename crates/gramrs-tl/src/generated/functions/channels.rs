#[derive(Clone, Debug, PartialEq)]
pub struct ReadHistory {
    pub channel: crate::enums::InputChannel,
    pub max_id: i32,
}
impl crate::Identifiable for ReadHistory {
    const CONSTRUCTOR_ID: u32 = 0xcc104937;
}
impl crate::Serializable for ReadHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.max_id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadHistory {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteMessages {
    pub channel: crate::enums::InputChannel,
    pub id: Vec<i32>,
}
impl crate::Identifiable for DeleteMessages {
    const CONSTRUCTOR_ID: u32 = 0x84c1fd4e;
}
impl crate::Serializable for DeleteMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteMessages {
    type Return = crate::enums::messages::AffectedMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportSpam {
    pub channel: crate::enums::InputChannel,
    pub participant: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for ReportSpam {
    const CONSTRUCTOR_ID: u32 = 0xf44a8315;
}
impl crate::Serializable for ReportSpam {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.participant.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for ReportSpam {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessages {
    pub channel: crate::enums::InputChannel,
    pub id: Vec<crate::enums::InputMessage>,
}
impl crate::Identifiable for GetMessages {
    const CONSTRUCTOR_ID: u32 = 0xad8c9a23;
}
impl crate::Serializable for GetMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessages {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetParticipants {
    pub channel: crate::enums::InputChannel,
    pub filter: crate::enums::ChannelParticipantsFilter,
    pub offset: i32,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetParticipants {
    const CONSTRUCTOR_ID: u32 = 0x77ced9d0;
}
impl crate::Serializable for GetParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.filter.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetParticipants {
    type Return = crate::enums::channels::ChannelParticipants;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetParticipant {
    pub channel: crate::enums::InputChannel,
    pub participant: crate::enums::InputPeer,
}
impl crate::Identifiable for GetParticipant {
    const CONSTRUCTOR_ID: u32 = 0xa0ab6cc6;
}
impl crate::Serializable for GetParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.participant.serialize(buf);
    }
}
impl crate::RemoteCall for GetParticipant {
    type Return = crate::enums::channels::ChannelParticipant;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChannels {
    pub id: Vec<crate::enums::InputChannel>,
}
impl crate::Identifiable for GetChannels {
    const CONSTRUCTOR_ID: u32 = 0x0a7f6bbb;
}
impl crate::Serializable for GetChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetChannels {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFullChannel {
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for GetFullChannel {
    const CONSTRUCTOR_ID: u32 = 0x08736a09;
}
impl crate::Serializable for GetFullChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for GetFullChannel {
    type Return = crate::enums::messages::ChatFull;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateChannel {
    pub broadcast: bool,
    pub megagroup: bool,
    pub for_import: bool,
    pub forum: bool,
    pub title: String,
    pub about: String,
    pub geo_point: Option<crate::enums::InputGeoPoint>,
    pub address: Option<String>,
    pub ttl_period: Option<i32>,
}
impl crate::Identifiable for CreateChannel {
    const CONSTRUCTOR_ID: u32 = 0x91006707;
}
impl crate::Serializable for CreateChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.broadcast { _flag_flags |= 1 << 0; }
        if self.megagroup { _flag_flags |= 1 << 1; }
        if self.for_import { _flag_flags |= 1 << 3; }
        if self.forum { _flag_flags |= 1 << 5; }
        if self.geo_point.is_some() { _flag_flags |= 1 << 2; }
        if self.address.is_some() { _flag_flags |= 1 << 2; }
        if self.ttl_period.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.title.serialize(buf);
        self.about.serialize(buf);
        if let Some(ref v) = self.geo_point { v.serialize(buf); }
        if let Some(ref v) = self.address { v.serialize(buf); }
        if let Some(ref v) = self.ttl_period { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateChannel {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditAdmin {
    pub channel: crate::enums::InputChannel,
    pub user_id: crate::enums::InputUser,
    pub admin_rights: crate::enums::ChatAdminRights,
    pub rank: Option<String>,
}
impl crate::Identifiable for EditAdmin {
    const CONSTRUCTOR_ID: u32 = 0x9a98ad68;
}
impl crate::Serializable for EditAdmin {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.rank.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.user_id.serialize(buf);
        self.admin_rights.serialize(buf);
        if let Some(ref v) = self.rank { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditAdmin {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditTitle {
    pub channel: crate::enums::InputChannel,
    pub title: String,
}
impl crate::Identifiable for EditTitle {
    const CONSTRUCTOR_ID: u32 = 0x566decd0;
}
impl crate::Serializable for EditTitle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.title.serialize(buf);
    }
}
impl crate::RemoteCall for EditTitle {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditPhoto {
    pub channel: crate::enums::InputChannel,
    pub photo: crate::enums::InputChatPhoto,
}
impl crate::Identifiable for EditPhoto {
    const CONSTRUCTOR_ID: u32 = 0xf12e57c9;
}
impl crate::Serializable for EditPhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.photo.serialize(buf);
    }
}
impl crate::RemoteCall for EditPhoto {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckUsername {
    pub channel: crate::enums::InputChannel,
    pub username: String,
}
impl crate::Identifiable for CheckUsername {
    const CONSTRUCTOR_ID: u32 = 0x10e6bd2c;
}
impl crate::Serializable for CheckUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.username.serialize(buf);
    }
}
impl crate::RemoteCall for CheckUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateUsername {
    pub channel: crate::enums::InputChannel,
    pub username: String,
}
impl crate::Identifiable for UpdateUsername {
    const CONSTRUCTOR_ID: u32 = 0x3514b3de;
}
impl crate::Serializable for UpdateUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.username.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct JoinChannel {
    pub for_news: bool,
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for JoinChannel {
    const CONSTRUCTOR_ID: u32 = 0x416cb50c;
}
impl crate::Serializable for JoinChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_news { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for JoinChannel {
    type Return = crate::enums::messages::ChatInviteJoinResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeaveChannel {
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for LeaveChannel {
    const CONSTRUCTOR_ID: u32 = 0xf836aa95;
}
impl crate::Serializable for LeaveChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for LeaveChannel {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InviteToChannel {
    pub channel: crate::enums::InputChannel,
    pub users: Vec<crate::enums::InputUser>,
}
impl crate::Identifiable for InviteToChannel {
    const CONSTRUCTOR_ID: u32 = 0xc9e33d54;
}
impl crate::Serializable for InviteToChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::RemoteCall for InviteToChannel {
    type Return = crate::enums::messages::InvitedUsers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteChannel {
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for DeleteChannel {
    const CONSTRUCTOR_ID: u32 = 0xc0111fe3;
}
impl crate::Serializable for DeleteChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteChannel {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportMessageLink {
    pub grouped: bool,
    pub thread: bool,
    pub channel: crate::enums::InputChannel,
    pub id: i32,
}
impl crate::Identifiable for ExportMessageLink {
    const CONSTRUCTOR_ID: u32 = 0xe63fadeb;
}
impl crate::Serializable for ExportMessageLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.grouped { _flag_flags |= 1 << 0; }
        if self.thread { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for ExportMessageLink {
    type Return = crate::enums::ExportedMessageLink;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleSignatures {
    pub signatures_enabled: bool,
    pub profiles_enabled: bool,
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for ToggleSignatures {
    const CONSTRUCTOR_ID: u32 = 0x418d549c;
}
impl crate::Serializable for ToggleSignatures {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.signatures_enabled { _flag_flags |= 1 << 0; }
        if self.profiles_enabled { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleSignatures {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAdminedPublicChannels {
    pub by_location: bool,
    pub check_limit: bool,
    pub for_personal: bool,
    pub for_community_peer: bool,
}
impl crate::Identifiable for GetAdminedPublicChannels {
    const CONSTRUCTOR_ID: u32 = 0xf8b036af;
}
impl crate::Serializable for GetAdminedPublicChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.by_location { _flag_flags |= 1 << 0; }
        if self.check_limit { _flag_flags |= 1 << 1; }
        if self.for_personal { _flag_flags |= 1 << 2; }
        if self.for_community_peer { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for GetAdminedPublicChannels {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditBanned {
    pub channel: crate::enums::InputChannel,
    pub participant: crate::enums::InputPeer,
    pub banned_rights: crate::enums::ChatBannedRights,
}
impl crate::Identifiable for EditBanned {
    const CONSTRUCTOR_ID: u32 = 0x96e6cd81;
}
impl crate::Serializable for EditBanned {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.participant.serialize(buf);
        self.banned_rights.serialize(buf);
    }
}
impl crate::RemoteCall for EditBanned {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAdminLog {
    pub channel: crate::enums::InputChannel,
    pub q: String,
    pub events_filter: Option<crate::enums::ChannelAdminLogEventsFilter>,
    pub admins: Option<Vec<crate::enums::InputUser>>,
    pub max_id: i64,
    pub min_id: i64,
    pub limit: i32,
}
impl crate::Identifiable for GetAdminLog {
    const CONSTRUCTOR_ID: u32 = 0x33ddf480;
}
impl crate::Serializable for GetAdminLog {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.events_filter.is_some() { _flag_flags |= 1 << 0; }
        if self.admins.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.q.serialize(buf);
        if let Some(ref v) = self.events_filter { v.serialize(buf); }
        if let Some(ref v) = self.admins { v.serialize(buf); }
        self.max_id.serialize(buf);
        self.min_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetAdminLog {
    type Return = crate::enums::channels::AdminLogResults;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetStickers {
    pub channel: crate::enums::InputChannel,
    pub stickerset: crate::enums::InputStickerSet,
}
impl crate::Identifiable for SetStickers {
    const CONSTRUCTOR_ID: u32 = 0xea8ca4f9;
}
impl crate::Serializable for SetStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.stickerset.serialize(buf);
    }
}
impl crate::RemoteCall for SetStickers {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadMessageContents {
    pub channel: crate::enums::InputChannel,
    pub id: Vec<i32>,
}
impl crate::Identifiable for ReadMessageContents {
    const CONSTRUCTOR_ID: u32 = 0xeab5dc38;
}
impl crate::Serializable for ReadMessageContents {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadMessageContents {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteHistory {
    pub for_everyone: bool,
    pub channel: crate::enums::InputChannel,
    pub max_id: i32,
}
impl crate::Identifiable for DeleteHistory {
    const CONSTRUCTOR_ID: u32 = 0x9baa9647;
}
impl crate::Serializable for DeleteHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_everyone { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.max_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteHistory {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePreHistoryHidden {
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
}
impl crate::Identifiable for TogglePreHistoryHidden {
    const CONSTRUCTOR_ID: u32 = 0xeabbb94c;
}
impl crate::Serializable for TogglePreHistoryHidden {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePreHistoryHidden {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetLeftChannels {
    pub offset: i32,
}
impl crate::Identifiable for GetLeftChannels {
    const CONSTRUCTOR_ID: u32 = 0x8341ecc0;
}
impl crate::Serializable for GetLeftChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.offset.serialize(buf);
    }
}
impl crate::RemoteCall for GetLeftChannels {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupsForDiscussion {}
impl crate::Identifiable for GetGroupsForDiscussion {
    const CONSTRUCTOR_ID: u32 = 0xf5dad378;
}
impl crate::Serializable for GetGroupsForDiscussion {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupsForDiscussion {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetDiscussionGroup {
    pub broadcast: crate::enums::InputChannel,
    pub group: crate::enums::InputChannel,
}
impl crate::Identifiable for SetDiscussionGroup {
    const CONSTRUCTOR_ID: u32 = 0x40582bb2;
}
impl crate::Serializable for SetDiscussionGroup {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.broadcast.serialize(buf);
        self.group.serialize(buf);
    }
}
impl crate::RemoteCall for SetDiscussionGroup {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditLocation {
    pub channel: crate::enums::InputChannel,
    pub geo_point: crate::enums::InputGeoPoint,
    pub address: String,
}
impl crate::Identifiable for EditLocation {
    const CONSTRUCTOR_ID: u32 = 0x58e63f6d;
}
impl crate::Serializable for EditLocation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.geo_point.serialize(buf);
        self.address.serialize(buf);
    }
}
impl crate::RemoteCall for EditLocation {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleSlowMode {
    pub channel: crate::enums::InputChannel,
    pub seconds: i32,
}
impl crate::Identifiable for ToggleSlowMode {
    const CONSTRUCTOR_ID: u32 = 0xedd49ef0;
}
impl crate::Serializable for ToggleSlowMode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.seconds.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleSlowMode {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetInactiveChannels {}
impl crate::Identifiable for GetInactiveChannels {
    const CONSTRUCTOR_ID: u32 = 0x11e831ee;
}
impl crate::Serializable for GetInactiveChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetInactiveChannels {
    type Return = crate::enums::messages::InactiveChats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConvertToGigagroup {
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for ConvertToGigagroup {
    const CONSTRUCTOR_ID: u32 = 0x0b290c69;
}
impl crate::Serializable for ConvertToGigagroup {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for ConvertToGigagroup {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSendAs {
    pub for_paid_reactions: bool,
    pub for_live_stories: bool,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetSendAs {
    const CONSTRUCTOR_ID: u32 = 0xe785a43f;
}
impl crate::Serializable for GetSendAs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_paid_reactions { _flag_flags |= 1 << 0; }
        if self.for_live_stories { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetSendAs {
    type Return = crate::enums::channels::SendAsPeers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteParticipantHistory {
    pub channel: crate::enums::InputChannel,
    pub participant: crate::enums::InputPeer,
}
impl crate::Identifiable for DeleteParticipantHistory {
    const CONSTRUCTOR_ID: u32 = 0x367544db;
}
impl crate::Serializable for DeleteParticipantHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.participant.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteParticipantHistory {
    type Return = crate::enums::messages::AffectedHistory;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleJoinToSend {
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
}
impl crate::Identifiable for ToggleJoinToSend {
    const CONSTRUCTOR_ID: u32 = 0xe4cb9580;
}
impl crate::Serializable for ToggleJoinToSend {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleJoinToSend {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleJoinRequest {
    pub apply_to_invites: bool,
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
    pub guard_bot: Option<crate::enums::InputUser>,
}
impl crate::Identifiable for ToggleJoinRequest {
    const CONSTRUCTOR_ID: u32 = 0x0ecc2618;
}
impl crate::Serializable for ToggleJoinRequest {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.apply_to_invites { _flag_flags |= 1 << 1; }
        if self.guard_bot.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
        if let Some(ref v) = self.guard_bot { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ToggleJoinRequest {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderUsernames {
    pub channel: crate::enums::InputChannel,
    pub order: Vec<String>,
}
impl crate::Identifiable for ReorderUsernames {
    const CONSTRUCTOR_ID: u32 = 0xb45ced1d;
}
impl crate::Serializable for ReorderUsernames {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderUsernames {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleUsername {
    pub channel: crate::enums::InputChannel,
    pub username: String,
    pub active: bool,
}
impl crate::Identifiable for ToggleUsername {
    const CONSTRUCTOR_ID: u32 = 0x50f24105;
}
impl crate::Serializable for ToggleUsername {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.username.serialize(buf);
        self.active.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleUsername {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeactivateAllUsernames {
    pub channel: crate::enums::InputChannel,
}
impl crate::Identifiable for DeactivateAllUsernames {
    const CONSTRUCTOR_ID: u32 = 0x0a245dd3;
}
impl crate::Serializable for DeactivateAllUsernames {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
    }
}
impl crate::RemoteCall for DeactivateAllUsernames {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleForum {
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
    pub tabs: bool,
    pub sidebar: bool,
}
impl crate::Identifiable for ToggleForum {
    const CONSTRUCTOR_ID: u32 = 0xa2952b54;
}
impl crate::Serializable for ToggleForum {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
        self.tabs.serialize(buf);
        self.sidebar.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleForum {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleAntiSpam {
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
}
impl crate::Identifiable for ToggleAntiSpam {
    const CONSTRUCTOR_ID: u32 = 0x68f3e4eb;
}
impl crate::Serializable for ToggleAntiSpam {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleAntiSpam {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportAntiSpamFalsePositive {
    pub channel: crate::enums::InputChannel,
    pub msg_id: i32,
}
impl crate::Identifiable for ReportAntiSpamFalsePositive {
    const CONSTRUCTOR_ID: u32 = 0xa850a693;
}
impl crate::Serializable for ReportAntiSpamFalsePositive {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for ReportAntiSpamFalsePositive {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleParticipantsHidden {
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
}
impl crate::Identifiable for ToggleParticipantsHidden {
    const CONSTRUCTOR_ID: u32 = 0x6a6e7854;
}
impl crate::Serializable for ToggleParticipantsHidden {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleParticipantsHidden {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateColor {
    pub for_profile: bool,
    pub channel: crate::enums::InputChannel,
    pub color: Option<i32>,
    pub background_emoji_id: Option<i64>,
}
impl crate::Identifiable for UpdateColor {
    const CONSTRUCTOR_ID: u32 = 0xd8aa3671;
}
impl crate::Serializable for UpdateColor {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_profile { _flag_flags |= 1 << 1; }
        if self.color.is_some() { _flag_flags |= 1 << 2; }
        if self.background_emoji_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        if let Some(ref v) = self.color { v.serialize(buf); }
        if let Some(ref v) = self.background_emoji_id { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateColor {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleViewForumAsMessages {
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
}
impl crate::Identifiable for ToggleViewForumAsMessages {
    const CONSTRUCTOR_ID: u32 = 0x9738bb15;
}
impl crate::Serializable for ToggleViewForumAsMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleViewForumAsMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChannelRecommendations {
    pub channel: Option<crate::enums::InputChannel>,
}
impl crate::Identifiable for GetChannelRecommendations {
    const CONSTRUCTOR_ID: u32 = 0x25a71742;
}
impl crate::Serializable for GetChannelRecommendations {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.channel.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.channel { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetChannelRecommendations {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateEmojiStatus {
    pub channel: crate::enums::InputChannel,
    pub emoji_status: crate::enums::EmojiStatus,
}
impl crate::Identifiable for UpdateEmojiStatus {
    const CONSTRUCTOR_ID: u32 = 0xf0d3e6a8;
}
impl crate::Serializable for UpdateEmojiStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.emoji_status.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateEmojiStatus {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetBoostsToUnblockRestrictions {
    pub channel: crate::enums::InputChannel,
    pub boosts: i32,
}
impl crate::Identifiable for SetBoostsToUnblockRestrictions {
    const CONSTRUCTOR_ID: u32 = 0xad399cee;
}
impl crate::Serializable for SetBoostsToUnblockRestrictions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.boosts.serialize(buf);
    }
}
impl crate::RemoteCall for SetBoostsToUnblockRestrictions {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetEmojiStickers {
    pub channel: crate::enums::InputChannel,
    pub stickerset: crate::enums::InputStickerSet,
}
impl crate::Identifiable for SetEmojiStickers {
    const CONSTRUCTOR_ID: u32 = 0x3cd930b7;
}
impl crate::Serializable for SetEmojiStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.stickerset.serialize(buf);
    }
}
impl crate::RemoteCall for SetEmojiStickers {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RestrictSponsoredMessages {
    pub channel: crate::enums::InputChannel,
    pub restricted: bool,
}
impl crate::Identifiable for RestrictSponsoredMessages {
    const CONSTRUCTOR_ID: u32 = 0x9ae91519;
}
impl crate::Serializable for RestrictSponsoredMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.restricted.serialize(buf);
    }
}
impl crate::RemoteCall for RestrictSponsoredMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchPosts {
    pub hashtag: Option<String>,
    pub query: Option<String>,
    pub offset_rate: i32,
    pub offset_peer: crate::enums::InputPeer,
    pub offset_id: i32,
    pub limit: i32,
    pub allow_paid_stars: Option<i64>,
}
impl crate::Identifiable for SearchPosts {
    const CONSTRUCTOR_ID: u32 = 0xf2c4f24d;
}
impl crate::Serializable for SearchPosts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.hashtag.is_some() { _flag_flags |= 1 << 0; }
        if self.query.is_some() { _flag_flags |= 1 << 1; }
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.hashtag { v.serialize(buf); }
        if let Some(ref v) = self.query { v.serialize(buf); }
        self.offset_rate.serialize(buf);
        self.offset_peer.serialize(buf);
        self.offset_id.serialize(buf);
        self.limit.serialize(buf);
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SearchPosts {
    type Return = crate::enums::messages::Messages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdatePaidMessagesPrice {
    pub broadcast_messages_allowed: bool,
    pub channel: crate::enums::InputChannel,
    pub send_paid_messages_stars: i64,
}
impl crate::Identifiable for UpdatePaidMessagesPrice {
    const CONSTRUCTOR_ID: u32 = 0x4b12327b;
}
impl crate::Serializable for UpdatePaidMessagesPrice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.broadcast_messages_allowed { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.channel.serialize(buf);
        self.send_paid_messages_stars.serialize(buf);
    }
}
impl crate::RemoteCall for UpdatePaidMessagesPrice {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleAutotranslation {
    pub channel: crate::enums::InputChannel,
    pub enabled: bool,
}
impl crate::Identifiable for ToggleAutotranslation {
    const CONSTRUCTOR_ID: u32 = 0x167fc0a1;
}
impl crate::Serializable for ToggleAutotranslation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.enabled.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleAutotranslation {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetMessageAuthor {
    pub channel: crate::enums::InputChannel,
    pub id: i32,
}
impl crate::Identifiable for GetMessageAuthor {
    const CONSTRUCTOR_ID: u32 = 0xece2a0e6;
}
impl crate::Serializable for GetMessageAuthor {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetMessageAuthor {
    type Return = crate::enums::User;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckSearchPostsFlood {
    pub query: Option<String>,
}
impl crate::Identifiable for CheckSearchPostsFlood {
    const CONSTRUCTOR_ID: u32 = 0x22567115;
}
impl crate::Serializable for CheckSearchPostsFlood {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.query.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.query { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CheckSearchPostsFlood {
    type Return = crate::enums::SearchPostsFlood;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetMainProfileTab {
    pub channel: crate::enums::InputChannel,
    pub tab: crate::enums::ProfileTab,
}
impl crate::Identifiable for SetMainProfileTab {
    const CONSTRUCTOR_ID: u32 = 0x3583fcb1;
}
impl crate::Serializable for SetMainProfileTab {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.tab.serialize(buf);
    }
}
impl crate::RemoteCall for SetMainProfileTab {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditChannelNews {
    pub channel: crate::enums::InputChannel,
    pub news: bool,
}
impl crate::Identifiable for EditChannelNews {
    const CONSTRUCTOR_ID: u32 = 0xd704f985;
}
impl crate::Serializable for EditChannelNews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.news.serialize(buf);
    }
}
impl crate::RemoteCall for EditChannelNews {
    type Return = crate::enums::Updates;
}

