#[derive(Clone, Debug, PartialEq)]
pub struct ChannelParticipants {
    pub count: i32,
    pub participants: Vec<crate::enums::ChannelParticipant>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChannelParticipants {
    const CONSTRUCTOR_ID: u32 = 0x9ab0feaf;
}
impl crate::Serializable for ChannelParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.participants.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChannelParticipants {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let participants = <Vec<crate::enums::ChannelParticipant>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            participants,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelParticipantsNotModified {}
impl crate::Identifiable for ChannelParticipantsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xf0173fe9;
}
impl crate::Serializable for ChannelParticipantsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for ChannelParticipantsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelParticipant {
    pub participant: crate::enums::ChannelParticipant,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChannelParticipant {
    const CONSTRUCTOR_ID: u32 = 0xdfb80317;
}
impl crate::Serializable for ChannelParticipant {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.participant.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChannelParticipant {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let participant = <crate::enums::ChannelParticipant>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            participant,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AdminLogResults {
    pub events: Vec<crate::enums::ChannelAdminLogEvent>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for AdminLogResults {
    const CONSTRUCTOR_ID: u32 = 0xed8af74d;
}
impl crate::Serializable for AdminLogResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.events.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for AdminLogResults {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let events = <Vec<crate::enums::ChannelAdminLogEvent>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            events,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendAsPeers {
    pub peers: Vec<crate::enums::SendAsPeer>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for SendAsPeers {
    const CONSTRUCTOR_ID: u32 = 0xf496b0c6;
}
impl crate::Serializable for SendAsPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peers.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for SendAsPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let peers = <Vec<crate::enums::SendAsPeer>>::deserialize(buf)?;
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
pub struct SponsoredMessageReportResultChooseOption {
    pub title: String,
    pub options: Vec<crate::enums::SponsoredMessageReportOption>,
}
impl crate::Identifiable for SponsoredMessageReportResultChooseOption {
    const CONSTRUCTOR_ID: u32 = 0x846f9e42;
}
impl crate::Serializable for SponsoredMessageReportResultChooseOption {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.title.serialize(buf);
        self.options.serialize(buf);
    }
}
impl crate::Deserializable for SponsoredMessageReportResultChooseOption {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let title = <String>::deserialize(buf)?;
        let options = <Vec<crate::enums::SponsoredMessageReportOption>>::deserialize(buf)?;
        Ok(Self {
            title,
            options,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SponsoredMessageReportResultAdsHidden {}
impl crate::Identifiable for SponsoredMessageReportResultAdsHidden {
    const CONSTRUCTOR_ID: u32 = 0x3e3bcf2f;
}
impl crate::Serializable for SponsoredMessageReportResultAdsHidden {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SponsoredMessageReportResultAdsHidden {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SponsoredMessageReportResultReported {}
impl crate::Identifiable for SponsoredMessageReportResultReported {
    const CONSTRUCTOR_ID: u32 = 0xad798849;
}
impl crate::Serializable for SponsoredMessageReportResultReported {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SponsoredMessageReportResultReported {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

