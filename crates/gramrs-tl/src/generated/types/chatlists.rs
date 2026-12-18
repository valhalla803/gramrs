#[derive(Clone, Debug, PartialEq)]
pub struct ExportedChatlistInvite {
    pub filter: crate::enums::DialogFilter,
    pub invite: crate::enums::ExportedChatlistInvite,
}
impl crate::Identifiable for ExportedChatlistInvite {
    const CONSTRUCTOR_ID: u32 = 0x10e6e3a6;
}
impl crate::Serializable for ExportedChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.filter.serialize(buf);
        self.invite.serialize(buf);
    }
}
impl crate::Deserializable for ExportedChatlistInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let filter = <crate::enums::DialogFilter>::deserialize(buf)?;
        let invite = <crate::enums::ExportedChatlistInvite>::deserialize(buf)?;
        Ok(Self {
            filter,
            invite,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedInvites {
    pub invites: Vec<crate::enums::ExportedChatlistInvite>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ExportedInvites {
    const CONSTRUCTOR_ID: u32 = 0x10ab6dc7;
}
impl crate::Serializable for ExportedInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.invites.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ExportedInvites {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let invites = <Vec<crate::enums::ExportedChatlistInvite>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            invites,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatlistInviteAlready {
    pub filter_id: i32,
    pub missing_peers: Vec<crate::enums::Peer>,
    pub already_peers: Vec<crate::enums::Peer>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChatlistInviteAlready {
    const CONSTRUCTOR_ID: u32 = 0xfa87f659;
}
impl crate::Serializable for ChatlistInviteAlready {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.filter_id.serialize(buf);
        self.missing_peers.serialize(buf);
        self.already_peers.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChatlistInviteAlready {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let filter_id = <i32>::deserialize(buf)?;
        let missing_peers = <Vec<crate::enums::Peer>>::deserialize(buf)?;
        let already_peers = <Vec<crate::enums::Peer>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            filter_id,
            missing_peers,
            already_peers,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatlistInvite {
    pub title_noanimate: bool,
    pub title: crate::enums::TextWithEntities,
    pub emoticon: Option<String>,
    pub peers: Vec<crate::enums::Peer>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChatlistInvite {
    const CONSTRUCTOR_ID: u32 = 0xf10ece2f;
}
impl crate::Serializable for ChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.title_noanimate { _flag_flags |= 1 << 1; }
        if self.emoticon.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.title.serialize(buf);
        if let Some(ref v) = self.emoticon { v.serialize(buf); }
        self.peers.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChatlistInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let title_noanimate = (_flag_flags & (1 << 1)) != 0;
        let title = <crate::enums::TextWithEntities>::deserialize(buf)?;
        let emoticon = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let peers = <Vec<crate::enums::Peer>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            title_noanimate,
            title,
            emoticon,
            peers,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatlistUpdates {
    pub missing_peers: Vec<crate::enums::Peer>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChatlistUpdates {
    const CONSTRUCTOR_ID: u32 = 0x93bd878d;
}
impl crate::Serializable for ChatlistUpdates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.missing_peers.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChatlistUpdates {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let missing_peers = <Vec<crate::enums::Peer>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            missing_peers,
            chats,
            users,
        })
    }
}

