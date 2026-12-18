#[derive(Clone, Debug, PartialEq)]
pub struct ExportChatlistInvite {
    pub chatlist: crate::enums::InputChatlist,
    pub title: String,
    pub peers: Vec<crate::enums::InputPeer>,
}
impl crate::Identifiable for ExportChatlistInvite {
    const CONSTRUCTOR_ID: u32 = 0x8472478e;
}
impl crate::Serializable for ExportChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
        self.title.serialize(buf);
        self.peers.serialize(buf);
    }
}
impl crate::RemoteCall for ExportChatlistInvite {
    type Return = crate::enums::chatlists::ExportedChatlistInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteExportedInvite {
    pub chatlist: crate::enums::InputChatlist,
    pub slug: String,
}
impl crate::Identifiable for DeleteExportedInvite {
    const CONSTRUCTOR_ID: u32 = 0x719c5c5e;
}
impl crate::Serializable for DeleteExportedInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteExportedInvite {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditExportedInvite {
    pub chatlist: crate::enums::InputChatlist,
    pub slug: String,
    pub title: Option<String>,
    pub peers: Option<Vec<crate::enums::InputPeer>>,
}
impl crate::Identifiable for EditExportedInvite {
    const CONSTRUCTOR_ID: u32 = 0x653db63d;
}
impl crate::Serializable for EditExportedInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.title.is_some() { _flag_flags |= 1 << 1; }
        if self.peers.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.chatlist.serialize(buf);
        self.slug.serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.peers { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditExportedInvite {
    type Return = crate::enums::ExportedChatlistInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetExportedInvites {
    pub chatlist: crate::enums::InputChatlist,
}
impl crate::Identifiable for GetExportedInvites {
    const CONSTRUCTOR_ID: u32 = 0xce03da83;
}
impl crate::Serializable for GetExportedInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
    }
}
impl crate::RemoteCall for GetExportedInvites {
    type Return = crate::enums::chatlists::ExportedInvites;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckChatlistInvite {
    pub slug: String,
}
impl crate::Identifiable for CheckChatlistInvite {
    const CONSTRUCTOR_ID: u32 = 0x41c10fff;
}
impl crate::Serializable for CheckChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
    }
}
impl crate::RemoteCall for CheckChatlistInvite {
    type Return = crate::enums::chatlists::ChatlistInvite;
}

#[derive(Clone, Debug, PartialEq)]
pub struct JoinChatlistInvite {
    pub slug: String,
    pub peers: Vec<crate::enums::InputPeer>,
}
impl crate::Identifiable for JoinChatlistInvite {
    const CONSTRUCTOR_ID: u32 = 0xa6b1e39a;
}
impl crate::Serializable for JoinChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.slug.serialize(buf);
        self.peers.serialize(buf);
    }
}
impl crate::RemoteCall for JoinChatlistInvite {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChatlistUpdates {
    pub chatlist: crate::enums::InputChatlist,
}
impl crate::Identifiable for GetChatlistUpdates {
    const CONSTRUCTOR_ID: u32 = 0x89419521;
}
impl crate::Serializable for GetChatlistUpdates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
    }
}
impl crate::RemoteCall for GetChatlistUpdates {
    type Return = crate::enums::chatlists::ChatlistUpdates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct JoinChatlistUpdates {
    pub chatlist: crate::enums::InputChatlist,
    pub peers: Vec<crate::enums::InputPeer>,
}
impl crate::Identifiable for JoinChatlistUpdates {
    const CONSTRUCTOR_ID: u32 = 0xe089f8f5;
}
impl crate::Serializable for JoinChatlistUpdates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
        self.peers.serialize(buf);
    }
}
impl crate::RemoteCall for JoinChatlistUpdates {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct HideChatlistUpdates {
    pub chatlist: crate::enums::InputChatlist,
}
impl crate::Identifiable for HideChatlistUpdates {
    const CONSTRUCTOR_ID: u32 = 0x66e486fb;
}
impl crate::Serializable for HideChatlistUpdates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
    }
}
impl crate::RemoteCall for HideChatlistUpdates {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetLeaveChatlistSuggestions {
    pub chatlist: crate::enums::InputChatlist,
}
impl crate::Identifiable for GetLeaveChatlistSuggestions {
    const CONSTRUCTOR_ID: u32 = 0xfdbcd714;
}
impl crate::Serializable for GetLeaveChatlistSuggestions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
    }
}
impl crate::RemoteCall for GetLeaveChatlistSuggestions {
    type Return = Vec<crate::enums::Peer>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeaveChatlist {
    pub chatlist: crate::enums::InputChatlist,
    pub peers: Vec<crate::enums::InputPeer>,
}
impl crate::Identifiable for LeaveChatlist {
    const CONSTRUCTOR_ID: u32 = 0x74fae13a;
}
impl crate::Serializable for LeaveChatlist {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chatlist.serialize(buf);
        self.peers.serialize(buf);
    }
}
impl crate::RemoteCall for LeaveChatlist {
    type Return = crate::enums::Updates;
}

