#[derive(Clone, Debug, PartialEq)]
pub struct Create {
    pub hidden: bool,
    pub title: String,
    pub about: Option<String>,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for Create {
    const CONSTRUCTOR_ID: u32 = 0xa63859ec;
}
impl crate::Serializable for Create {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.hidden { _flag_flags |= 1 << 1; }
        if self.about.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.title.serialize(buf);
        if let Some(ref v) = self.about { v.serialize(buf); }
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for Create {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePeerLink {
    pub visible: bool,
    pub hidden: bool,
    pub deleted: bool,
    pub community: crate::enums::InputChannel,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for TogglePeerLink {
    const CONSTRUCTOR_ID: u32 = 0x736dcfea;
}
impl crate::Serializable for TogglePeerLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.visible { _flag_flags |= 1 << 0; }
        if self.hidden { _flag_flags |= 1 << 1; }
        if self.deleted { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.community.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePeerLink {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetJoinedCommunities {}
impl crate::Identifiable for GetJoinedCommunities {
    const CONSTRUCTOR_ID: u32 = 0xa663e830;
}
impl crate::Serializable for GetJoinedCommunities {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetJoinedCommunities {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleCommunityCollapsedInDialogs {
    pub collapsed: bool,
    pub community: crate::enums::InputChannel,
}
impl crate::Identifiable for ToggleCommunityCollapsedInDialogs {
    const CONSTRUCTOR_ID: u32 = 0xd766e3ea;
}
impl crate::Serializable for ToggleCommunityCollapsedInDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.collapsed { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.community.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleCommunityCollapsedInDialogs {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPeerLinkRequests {
    pub community: crate::enums::InputChannel,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetPeerLinkRequests {
    const CONSTRUCTOR_ID: u32 = 0x93773344;
}
impl crate::Serializable for GetPeerLinkRequests {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.community.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetPeerLinkRequests {
    type Return = crate::enums::communities::PeerLinkRequests;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePeerLinkRequestApproval {
    pub reject: bool,
    pub community: crate::enums::InputChannel,
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for TogglePeerLinkRequestApproval {
    const CONSTRUCTOR_ID: u32 = 0x8c8219a8;
}
impl crate::Serializable for TogglePeerLinkRequestApproval {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.reject { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.community.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePeerLinkRequestApproval {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleAllPeerLinkRequestApproval {
    pub reject: bool,
    pub community: crate::enums::InputChannel,
}
impl crate::Identifiable for ToggleAllPeerLinkRequestApproval {
    const CONSTRUCTOR_ID: u32 = 0xbfe3dd3d;
}
impl crate::Serializable for ToggleAllPeerLinkRequestApproval {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.reject { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.community.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleAllPeerLinkRequestApproval {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleParticipantBanned {
    pub unban: bool,
    pub community: crate::enums::InputChannel,
    pub participant: crate::enums::InputPeer,
}
impl crate::Identifiable for ToggleParticipantBanned {
    const CONSTRUCTOR_ID: u32 = 0x9967ad0f;
}
impl crate::Serializable for ToggleParticipantBanned {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.unban { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.community.serialize(buf);
        self.participant.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleParticipantBanned {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetParticipantJoinedChats {
    pub community: crate::enums::InputChannel,
    pub participant: crate::enums::InputPeer,
}
impl crate::Identifiable for GetParticipantJoinedChats {
    const CONSTRUCTOR_ID: u32 = 0xf87eabab;
}
impl crate::Serializable for GetParticipantJoinedChats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.community.serialize(buf);
        self.participant.serialize(buf);
    }
}
impl crate::RemoteCall for GetParticipantJoinedChats {
    type Return = crate::enums::communities::ParticipantJoinedChats;
}

