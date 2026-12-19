#[derive(Clone, Debug, PartialEq)]
pub struct PeerLinkRequests {
    pub total_count: i32,
    pub requests: Vec<crate::enums::CommunityPeerRequest>,
    pub next_offset: Option<String>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PeerLinkRequests {
    const CONSTRUCTOR_ID: u32 = 0x2244afad;
}
impl crate::Serializable for PeerLinkRequests {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.total_count.serialize(buf);
        self.requests.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PeerLinkRequests {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let total_count = <i32>::deserialize(buf)?;
        let requests = <Vec<crate::enums::CommunityPeerRequest>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            total_count,
            requests,
            next_offset,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParticipantJoinedChats {
    pub creator_chat_ids: Vec<i64>,
    pub joined_chat_ids: Vec<i64>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ParticipantJoinedChats {
    const CONSTRUCTOR_ID: u32 = 0x8d78512a;
}
impl crate::Serializable for ParticipantJoinedChats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.creator_chat_ids.serialize(buf);
        self.joined_chat_ids.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ParticipantJoinedChats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let creator_chat_ids = <Vec<i64>>::deserialize(buf)?;
        let joined_chat_ids = <Vec<i64>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            creator_chat_ids,
            joined_chat_ids,
            chats,
            users,
        })
    }
}

