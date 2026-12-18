#[derive(Clone, Debug, PartialEq)]
pub struct PhoneCall {
    pub phone_call: crate::enums::PhoneCall,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PhoneCall {
    const CONSTRUCTOR_ID: u32 = 0xec82e140;
}
impl crate::Serializable for PhoneCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.phone_call.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PhoneCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let phone_call = <crate::enums::PhoneCall>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            phone_call,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupCall {
    pub call: crate::enums::GroupCall,
    pub participants: Vec<crate::enums::GroupCallParticipant>,
    pub participants_next_offset: String,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for GroupCall {
    const CONSTRUCTOR_ID: u32 = 0x9e727aad;
}
impl crate::Serializable for GroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.call.serialize(buf);
        self.participants.serialize(buf);
        self.participants_next_offset.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for GroupCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let call = <crate::enums::GroupCall>::deserialize(buf)?;
        let participants = <Vec<crate::enums::GroupCallParticipant>>::deserialize(buf)?;
        let participants_next_offset = <String>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            call,
            participants,
            participants_next_offset,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupParticipants {
    pub count: i32,
    pub participants: Vec<crate::enums::GroupCallParticipant>,
    pub next_offset: String,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub version: i32,
}
impl crate::Identifiable for GroupParticipants {
    const CONSTRUCTOR_ID: u32 = 0xf47751b6;
}
impl crate::Serializable for GroupParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.participants.serialize(buf);
        self.next_offset.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        self.version.serialize(buf);
    }
}
impl crate::Deserializable for GroupParticipants {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let participants = <Vec<crate::enums::GroupCallParticipant>>::deserialize(buf)?;
        let next_offset = <String>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let version = <i32>::deserialize(buf)?;
        Ok(Self {
            count,
            participants,
            next_offset,
            chats,
            users,
            version,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct JoinAsPeers {
    pub peers: Vec<crate::enums::Peer>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for JoinAsPeers {
    const CONSTRUCTOR_ID: u32 = 0xafe5623f;
}
impl crate::Serializable for JoinAsPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peers.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for JoinAsPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let peers = <Vec<crate::enums::Peer>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            peers,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedGroupCallInvite {
    pub link: String,
}
impl crate::Identifiable for ExportedGroupCallInvite {
    const CONSTRUCTOR_ID: u32 = 0x204bd158;
}
impl crate::Serializable for ExportedGroupCallInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.link.serialize(buf);
    }
}
impl crate::Deserializable for ExportedGroupCallInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let link = <String>::deserialize(buf)?;
        Ok(Self {
            link,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupCallStreamChannels {
    pub channels: Vec<crate::enums::GroupCallStreamChannel>,
}
impl crate::Identifiable for GroupCallStreamChannels {
    const CONSTRUCTOR_ID: u32 = 0xd0e482b2;
}
impl crate::Serializable for GroupCallStreamChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channels.serialize(buf);
    }
}
impl crate::Deserializable for GroupCallStreamChannels {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let channels = <Vec<crate::enums::GroupCallStreamChannel>>::deserialize(buf)?;
        Ok(Self {
            channels,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupCallStreamRtmpUrl {
    pub url: String,
    pub key: String,
}
impl crate::Identifiable for GroupCallStreamRtmpUrl {
    const CONSTRUCTOR_ID: u32 = 0x2dbf3432;
}
impl crate::Serializable for GroupCallStreamRtmpUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.url.serialize(buf);
        self.key.serialize(buf);
    }
}
impl crate::Deserializable for GroupCallStreamRtmpUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let url = <String>::deserialize(buf)?;
        let key = <String>::deserialize(buf)?;
        Ok(Self {
            url,
            key,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupCallStars {
    pub total_stars: i64,
    pub top_donors: Vec<crate::enums::GroupCallDonor>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for GroupCallStars {
    const CONSTRUCTOR_ID: u32 = 0x9d1dbd26;
}
impl crate::Serializable for GroupCallStars {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.total_stars.serialize(buf);
        self.top_donors.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for GroupCallStars {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let total_stars = <i64>::deserialize(buf)?;
        let top_donors = <Vec<crate::enums::GroupCallDonor>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            total_stars,
            top_donors,
            chats,
            users,
        })
    }
}

