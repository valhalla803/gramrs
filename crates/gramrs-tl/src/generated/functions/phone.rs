#[derive(Clone, Debug, PartialEq)]
pub struct GetCallConfig {}
impl crate::Identifiable for GetCallConfig {
    const CONSTRUCTOR_ID: u32 = 0x55451fa9;
}
impl crate::Serializable for GetCallConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetCallConfig {
    type Return = crate::enums::DataJSON;
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestCall {
    pub video: bool,
    pub user_id: crate::enums::InputUser,
    pub random_id: i32,
    pub g_a_hash: Vec<u8>,
    pub protocol: crate::enums::PhoneCallProtocol,
}
impl crate::Identifiable for RequestCall {
    const CONSTRUCTOR_ID: u32 = 0x42ff96ed;
}
impl crate::Serializable for RequestCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.video { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.user_id.serialize(buf);
        self.random_id.serialize(buf);
        self.g_a_hash.serialize(buf);
        self.protocol.serialize(buf);
    }
}
impl crate::RemoteCall for RequestCall {
    type Return = crate::enums::phone::PhoneCall;
}

#[derive(Clone, Debug, PartialEq)]
pub struct AcceptCall {
    pub peer: crate::enums::InputPhoneCall,
    pub g_b: Vec<u8>,
    pub protocol: crate::enums::PhoneCallProtocol,
}
impl crate::Identifiable for AcceptCall {
    const CONSTRUCTOR_ID: u32 = 0x3bd2b4a0;
}
impl crate::Serializable for AcceptCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.g_b.serialize(buf);
        self.protocol.serialize(buf);
    }
}
impl crate::RemoteCall for AcceptCall {
    type Return = crate::enums::phone::PhoneCall;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmCall {
    pub peer: crate::enums::InputPhoneCall,
    pub g_a: Vec<u8>,
    pub key_fingerprint: i64,
    pub protocol: crate::enums::PhoneCallProtocol,
}
impl crate::Identifiable for ConfirmCall {
    const CONSTRUCTOR_ID: u32 = 0x2efe1722;
}
impl crate::Serializable for ConfirmCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.g_a.serialize(buf);
        self.key_fingerprint.serialize(buf);
        self.protocol.serialize(buf);
    }
}
impl crate::RemoteCall for ConfirmCall {
    type Return = crate::enums::phone::PhoneCall;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReceivedCall {
    pub peer: crate::enums::InputPhoneCall,
}
impl crate::Identifiable for ReceivedCall {
    const CONSTRUCTOR_ID: u32 = 0x17d54f61;
}
impl crate::Serializable for ReceivedCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for ReceivedCall {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscardCall {
    pub video: bool,
    pub peer: crate::enums::InputPhoneCall,
    pub duration: i32,
    pub reason: crate::enums::PhoneCallDiscardReason,
    pub connection_id: i64,
}
impl crate::Identifiable for DiscardCall {
    const CONSTRUCTOR_ID: u32 = 0xb2cbc1c0;
}
impl crate::Serializable for DiscardCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.video { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.duration.serialize(buf);
        self.reason.serialize(buf);
        self.connection_id.serialize(buf);
    }
}
impl crate::RemoteCall for DiscardCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetCallRating {
    pub user_initiative: bool,
    pub peer: crate::enums::InputPhoneCall,
    pub rating: i32,
    pub comment: String,
}
impl crate::Identifiable for SetCallRating {
    const CONSTRUCTOR_ID: u32 = 0x59ead627;
}
impl crate::Serializable for SetCallRating {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.user_initiative { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.rating.serialize(buf);
        self.comment.serialize(buf);
    }
}
impl crate::RemoteCall for SetCallRating {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveCallDebug {
    pub peer: crate::enums::InputPhoneCall,
    pub debug: crate::enums::DataJSON,
}
impl crate::Identifiable for SaveCallDebug {
    const CONSTRUCTOR_ID: u32 = 0x277add7e;
}
impl crate::Serializable for SaveCallDebug {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.debug.serialize(buf);
    }
}
impl crate::RemoteCall for SaveCallDebug {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendSignalingData {
    pub peer: crate::enums::InputPhoneCall,
    pub data: Vec<u8>,
}
impl crate::Identifiable for SendSignalingData {
    const CONSTRUCTOR_ID: u32 = 0xff7a9383;
}
impl crate::Serializable for SendSignalingData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.data.serialize(buf);
    }
}
impl crate::RemoteCall for SendSignalingData {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateGroupCall {
    pub rtmp_stream: bool,
    pub peer: crate::enums::InputPeer,
    pub random_id: i32,
    pub title: Option<String>,
    pub schedule_date: Option<i32>,
}
impl crate::Identifiable for CreateGroupCall {
    const CONSTRUCTOR_ID: u32 = 0x48cdc6d8;
}
impl crate::Serializable for CreateGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.rtmp_stream { _flag_flags |= 1 << 2; }
        if self.title.is_some() { _flag_flags |= 1 << 0; }
        if self.schedule_date.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.schedule_date { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateGroupCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct JoinGroupCall {
    pub muted: bool,
    pub video_stopped: bool,
    pub call: crate::enums::InputGroupCall,
    pub join_as: crate::enums::InputPeer,
    pub invite_hash: Option<String>,
    pub public_key: Option<[u8; 32]>,
    pub block: Option<Vec<u8>>,
    pub params: crate::enums::DataJSON,
}
impl crate::Identifiable for JoinGroupCall {
    const CONSTRUCTOR_ID: u32 = 0x8fb53057;
}
impl crate::Serializable for JoinGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.muted { _flag_flags |= 1 << 0; }
        if self.video_stopped { _flag_flags |= 1 << 2; }
        if self.invite_hash.is_some() { _flag_flags |= 1 << 1; }
        if self.public_key.is_some() { _flag_flags |= 1 << 3; }
        if self.block.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        self.join_as.serialize(buf);
        if let Some(ref v) = self.invite_hash { v.serialize(buf); }
        if let Some(ref v) = self.public_key { v.serialize(buf); }
        if let Some(ref v) = self.block { v.serialize(buf); }
        self.params.serialize(buf);
    }
}
impl crate::RemoteCall for JoinGroupCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeaveGroupCall {
    pub call: crate::enums::InputGroupCall,
    pub source: i32,
}
impl crate::Identifiable for LeaveGroupCall {
    const CONSTRUCTOR_ID: u32 = 0x500377f9;
}
impl crate::Serializable for LeaveGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.source.serialize(buf);
    }
}
impl crate::RemoteCall for LeaveGroupCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InviteToGroupCall {
    pub call: crate::enums::InputGroupCall,
    pub users: Vec<crate::enums::InputUser>,
}
impl crate::Identifiable for InviteToGroupCall {
    const CONSTRUCTOR_ID: u32 = 0x7b393160;
}
impl crate::Serializable for InviteToGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::RemoteCall for InviteToGroupCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscardGroupCall {
    pub call: crate::enums::InputGroupCall,
}
impl crate::Identifiable for DiscardGroupCall {
    const CONSTRUCTOR_ID: u32 = 0x7a777135;
}
impl crate::Serializable for DiscardGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
    }
}
impl crate::RemoteCall for DiscardGroupCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleGroupCallSettings {
    pub reset_invite_hash: bool,
    pub call: crate::enums::InputGroupCall,
    pub join_muted: Option<bool>,
    pub messages_enabled: Option<bool>,
    pub send_paid_messages_stars: Option<i64>,
}
impl crate::Identifiable for ToggleGroupCallSettings {
    const CONSTRUCTOR_ID: u32 = 0x974392f2;
}
impl crate::Serializable for ToggleGroupCallSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.reset_invite_hash { _flag_flags |= 1 << 1; }
        if self.join_muted.is_some() { _flag_flags |= 1 << 0; }
        if self.messages_enabled.is_some() { _flag_flags |= 1 << 2; }
        if self.send_paid_messages_stars.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        if let Some(ref v) = self.join_muted { v.serialize(buf); }
        if let Some(ref v) = self.messages_enabled { v.serialize(buf); }
        if let Some(ref v) = self.send_paid_messages_stars { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ToggleGroupCallSettings {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupCall {
    pub call: crate::enums::InputGroupCall,
    pub limit: i32,
}
impl crate::Identifiable for GetGroupCall {
    const CONSTRUCTOR_ID: u32 = 0x041845db;
}
impl crate::Serializable for GetGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupCall {
    type Return = crate::enums::phone::GroupCall;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupParticipants {
    pub call: crate::enums::InputGroupCall,
    pub ids: Vec<crate::enums::InputPeer>,
    pub sources: Vec<i32>,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetGroupParticipants {
    const CONSTRUCTOR_ID: u32 = 0xc558d8ab;
}
impl crate::Serializable for GetGroupParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.ids.serialize(buf);
        self.sources.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupParticipants {
    type Return = crate::enums::phone::GroupParticipants;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckGroupCall {
    pub call: crate::enums::InputGroupCall,
    pub sources: Vec<i32>,
}
impl crate::Identifiable for CheckGroupCall {
    const CONSTRUCTOR_ID: u32 = 0xb59cf977;
}
impl crate::Serializable for CheckGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.sources.serialize(buf);
    }
}
impl crate::RemoteCall for CheckGroupCall {
    type Return = Vec<i32>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleGroupCallRecord {
    pub start: bool,
    pub video: bool,
    pub call: crate::enums::InputGroupCall,
    pub title: Option<String>,
    pub video_portrait: Option<bool>,
}
impl crate::Identifiable for ToggleGroupCallRecord {
    const CONSTRUCTOR_ID: u32 = 0xf128c708;
}
impl crate::Serializable for ToggleGroupCallRecord {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.start { _flag_flags |= 1 << 0; }
        if self.video { _flag_flags |= 1 << 2; }
        if self.title.is_some() { _flag_flags |= 1 << 1; }
        if self.video_portrait.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.video_portrait { v.serialize(buf); }
    }
}
impl crate::RemoteCall for ToggleGroupCallRecord {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditGroupCallParticipant {
    pub call: crate::enums::InputGroupCall,
    pub participant: crate::enums::InputPeer,
    pub muted: Option<bool>,
    pub volume: Option<i32>,
    pub raise_hand: Option<bool>,
    pub video_stopped: Option<bool>,
    pub video_paused: Option<bool>,
    pub presentation_paused: Option<bool>,
}
impl crate::Identifiable for EditGroupCallParticipant {
    const CONSTRUCTOR_ID: u32 = 0xa5273abf;
}
impl crate::Serializable for EditGroupCallParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.muted.is_some() { _flag_flags |= 1 << 0; }
        if self.volume.is_some() { _flag_flags |= 1 << 1; }
        if self.raise_hand.is_some() { _flag_flags |= 1 << 2; }
        if self.video_stopped.is_some() { _flag_flags |= 1 << 3; }
        if self.video_paused.is_some() { _flag_flags |= 1 << 4; }
        if self.presentation_paused.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        self.participant.serialize(buf);
        if let Some(ref v) = self.muted { v.serialize(buf); }
        if let Some(ref v) = self.volume { v.serialize(buf); }
        if let Some(ref v) = self.raise_hand { v.serialize(buf); }
        if let Some(ref v) = self.video_stopped { v.serialize(buf); }
        if let Some(ref v) = self.video_paused { v.serialize(buf); }
        if let Some(ref v) = self.presentation_paused { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditGroupCallParticipant {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditGroupCallTitle {
    pub call: crate::enums::InputGroupCall,
    pub title: String,
}
impl crate::Identifiable for EditGroupCallTitle {
    const CONSTRUCTOR_ID: u32 = 0x1ca6ac0a;
}
impl crate::Serializable for EditGroupCallTitle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.title.serialize(buf);
    }
}
impl crate::RemoteCall for EditGroupCallTitle {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupCallJoinAs {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetGroupCallJoinAs {
    const CONSTRUCTOR_ID: u32 = 0xef7c213a;
}
impl crate::Serializable for GetGroupCallJoinAs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupCallJoinAs {
    type Return = crate::enums::phone::JoinAsPeers;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportGroupCallInvite {
    pub can_self_unmute: bool,
    pub call: crate::enums::InputGroupCall,
}
impl crate::Identifiable for ExportGroupCallInvite {
    const CONSTRUCTOR_ID: u32 = 0xe6aa647f;
}
impl crate::Serializable for ExportGroupCallInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.can_self_unmute { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
    }
}
impl crate::RemoteCall for ExportGroupCallInvite {
    type Return = crate::enums::phone::ExportedGroupCallInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleGroupCallStartSubscription {
    pub call: crate::enums::InputGroupCall,
    pub subscribed: bool,
}
impl crate::Identifiable for ToggleGroupCallStartSubscription {
    const CONSTRUCTOR_ID: u32 = 0x219c34e6;
}
impl crate::Serializable for ToggleGroupCallStartSubscription {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.subscribed.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleGroupCallStartSubscription {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartScheduledGroupCall {
    pub call: crate::enums::InputGroupCall,
}
impl crate::Identifiable for StartScheduledGroupCall {
    const CONSTRUCTOR_ID: u32 = 0x5680e342;
}
impl crate::Serializable for StartScheduledGroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
    }
}
impl crate::RemoteCall for StartScheduledGroupCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveDefaultGroupCallJoinAs {
    pub peer: crate::enums::InputPeer,
    pub join_as: crate::enums::InputPeer,
}
impl crate::Identifiable for SaveDefaultGroupCallJoinAs {
    const CONSTRUCTOR_ID: u32 = 0x575e1f8c;
}
impl crate::Serializable for SaveDefaultGroupCallJoinAs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.join_as.serialize(buf);
    }
}
impl crate::RemoteCall for SaveDefaultGroupCallJoinAs {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct JoinGroupCallPresentation {
    pub call: crate::enums::InputGroupCall,
    pub params: crate::enums::DataJSON,
}
impl crate::Identifiable for JoinGroupCallPresentation {
    const CONSTRUCTOR_ID: u32 = 0xcbea6bc4;
}
impl crate::Serializable for JoinGroupCallPresentation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.params.serialize(buf);
    }
}
impl crate::RemoteCall for JoinGroupCallPresentation {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeaveGroupCallPresentation {
    pub call: crate::enums::InputGroupCall,
}
impl crate::Identifiable for LeaveGroupCallPresentation {
    const CONSTRUCTOR_ID: u32 = 0x1c50d144;
}
impl crate::Serializable for LeaveGroupCallPresentation {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
    }
}
impl crate::RemoteCall for LeaveGroupCallPresentation {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupCallStreamChannels {
    pub call: crate::enums::InputGroupCall,
}
impl crate::Identifiable for GetGroupCallStreamChannels {
    const CONSTRUCTOR_ID: u32 = 0x1ab21940;
}
impl crate::Serializable for GetGroupCallStreamChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupCallStreamChannels {
    type Return = crate::enums::phone::GroupCallStreamChannels;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupCallStreamRtmpUrl {
    pub live_story: bool,
    pub peer: crate::enums::InputPeer,
    pub revoke: bool,
}
impl crate::Identifiable for GetGroupCallStreamRtmpUrl {
    const CONSTRUCTOR_ID: u32 = 0x5af4c73a;
}
impl crate::Serializable for GetGroupCallStreamRtmpUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.live_story { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.revoke.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupCallStreamRtmpUrl {
    type Return = crate::enums::phone::GroupCallStreamRtmpUrl;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveCallLog {
    pub peer: crate::enums::InputPhoneCall,
    pub file: crate::enums::InputFile,
}
impl crate::Identifiable for SaveCallLog {
    const CONSTRUCTOR_ID: u32 = 0x41248786;
}
impl crate::Serializable for SaveCallLog {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.file.serialize(buf);
    }
}
impl crate::RemoteCall for SaveCallLog {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateConferenceCall {
    pub muted: bool,
    pub video_stopped: bool,
    pub join: bool,
    pub random_id: i32,
    pub public_key: Option<[u8; 32]>,
    pub block: Option<Vec<u8>>,
    pub params: Option<crate::enums::DataJSON>,
}
impl crate::Identifiable for CreateConferenceCall {
    const CONSTRUCTOR_ID: u32 = 0x7d0444bb;
}
impl crate::Serializable for CreateConferenceCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.muted { _flag_flags |= 1 << 0; }
        if self.video_stopped { _flag_flags |= 1 << 2; }
        if self.join { _flag_flags |= 1 << 3; }
        if self.public_key.is_some() { _flag_flags |= 1 << 3; }
        if self.block.is_some() { _flag_flags |= 1 << 3; }
        if self.params.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.public_key { v.serialize(buf); }
        if let Some(ref v) = self.block { v.serialize(buf); }
        if let Some(ref v) = self.params { v.serialize(buf); }
    }
}
impl crate::RemoteCall for CreateConferenceCall {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteConferenceCallParticipants {
    pub only_left: bool,
    pub kick: bool,
    pub call: crate::enums::InputGroupCall,
    pub ids: Vec<i64>,
    pub block: Vec<u8>,
}
impl crate::Identifiable for DeleteConferenceCallParticipants {
    const CONSTRUCTOR_ID: u32 = 0x8ca60525;
}
impl crate::Serializable for DeleteConferenceCallParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.only_left { _flag_flags |= 1 << 0; }
        if self.kick { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        self.ids.serialize(buf);
        self.block.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteConferenceCallParticipants {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendConferenceCallBroadcast {
    pub call: crate::enums::InputGroupCall,
    pub block: Vec<u8>,
}
impl crate::Identifiable for SendConferenceCallBroadcast {
    const CONSTRUCTOR_ID: u32 = 0xc6701900;
}
impl crate::Serializable for SendConferenceCallBroadcast {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.block.serialize(buf);
    }
}
impl crate::RemoteCall for SendConferenceCallBroadcast {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct InviteConferenceCallParticipant {
    pub video: bool,
    pub call: crate::enums::InputGroupCall,
    pub user_id: crate::enums::InputUser,
}
impl crate::Identifiable for InviteConferenceCallParticipant {
    const CONSTRUCTOR_ID: u32 = 0xbcf22685;
}
impl crate::Serializable for InviteConferenceCallParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.video { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        self.user_id.serialize(buf);
    }
}
impl crate::RemoteCall for InviteConferenceCallParticipant {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeclineConferenceCallInvite {
    pub msg_id: i32,
}
impl crate::Identifiable for DeclineConferenceCallInvite {
    const CONSTRUCTOR_ID: u32 = 0x3c479971;
}
impl crate::Serializable for DeclineConferenceCallInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeclineConferenceCallInvite {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupCallChainBlocks {
    pub call: crate::enums::InputGroupCall,
    pub sub_chain_id: i32,
    pub offset: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetGroupCallChainBlocks {
    const CONSTRUCTOR_ID: u32 = 0xee9f88a6;
}
impl crate::Serializable for GetGroupCallChainBlocks {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.sub_chain_id.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupCallChainBlocks {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendGroupCallMessage {
    pub call: crate::enums::InputGroupCall,
    pub random_id: i64,
    pub message: crate::enums::TextWithEntities,
    pub allow_paid_stars: Option<i64>,
    pub send_as: Option<crate::enums::InputPeer>,
}
impl crate::Identifiable for SendGroupCallMessage {
    const CONSTRUCTOR_ID: u32 = 0xb1d11410;
}
impl crate::Serializable for SendGroupCallMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.allow_paid_stars.is_some() { _flag_flags |= 1 << 0; }
        if self.send_as.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        self.random_id.serialize(buf);
        self.message.serialize(buf);
        if let Some(ref v) = self.allow_paid_stars { v.serialize(buf); }
        if let Some(ref v) = self.send_as { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendGroupCallMessage {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendGroupCallEncryptedMessage {
    pub call: crate::enums::InputGroupCall,
    pub encrypted_message: Vec<u8>,
}
impl crate::Identifiable for SendGroupCallEncryptedMessage {
    const CONSTRUCTOR_ID: u32 = 0xe5afa56d;
}
impl crate::Serializable for SendGroupCallEncryptedMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.encrypted_message.serialize(buf);
    }
}
impl crate::RemoteCall for SendGroupCallEncryptedMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteGroupCallMessages {
    pub report_spam: bool,
    pub call: crate::enums::InputGroupCall,
    pub messages: Vec<i32>,
}
impl crate::Identifiable for DeleteGroupCallMessages {
    const CONSTRUCTOR_ID: u32 = 0xf64f54f7;
}
impl crate::Serializable for DeleteGroupCallMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.report_spam { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        self.messages.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteGroupCallMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteGroupCallParticipantMessages {
    pub report_spam: bool,
    pub call: crate::enums::InputGroupCall,
    pub participant: crate::enums::InputPeer,
}
impl crate::Identifiable for DeleteGroupCallParticipantMessages {
    const CONSTRUCTOR_ID: u32 = 0x1dbfeca0;
}
impl crate::Serializable for DeleteGroupCallParticipantMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.report_spam { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.call.serialize(buf);
        self.participant.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteGroupCallParticipantMessages {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetGroupCallStars {
    pub call: crate::enums::InputGroupCall,
}
impl crate::Identifiable for GetGroupCallStars {
    const CONSTRUCTOR_ID: u32 = 0x6f636302;
}
impl crate::Serializable for GetGroupCallStars {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
    }
}
impl crate::RemoteCall for GetGroupCallStars {
    type Return = crate::enums::phone::GroupCallStars;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveDefaultSendAs {
    pub call: crate::enums::InputGroupCall,
    pub send_as: crate::enums::InputPeer,
}
impl crate::Identifiable for SaveDefaultSendAs {
    const CONSTRUCTOR_ID: u32 = 0x4167add1;
}
impl crate::Serializable for SaveDefaultSendAs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.send_as.serialize(buf);
    }
}
impl crate::RemoteCall for SaveDefaultSendAs {
    type Return = bool;
}

