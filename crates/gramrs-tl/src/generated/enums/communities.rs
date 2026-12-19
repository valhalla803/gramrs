#[derive(Clone, Debug, PartialEq)]
pub enum ParticipantJoinedChats {
    ParticipantJoinedChats(Box<crate::types::communities::ParticipantJoinedChats>),
}
impl crate::Serializable for ParticipantJoinedChats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ParticipantJoinedChats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ParticipantJoinedChats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8d78512a => Ok(Self::ParticipantJoinedChats(Box::new(<crate::types::communities::ParticipantJoinedChats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::communities::ParticipantJoinedChats> for ParticipantJoinedChats {
    fn from(v: crate::types::communities::ParticipantJoinedChats) -> Self { Self::ParticipantJoinedChats(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerLinkRequests {
    PeerLinkRequests(Box<crate::types::communities::PeerLinkRequests>),
}
impl crate::Serializable for PeerLinkRequests {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerLinkRequests(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerLinkRequests {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2244afad => Ok(Self::PeerLinkRequests(Box::new(<crate::types::communities::PeerLinkRequests>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::communities::PeerLinkRequests> for PeerLinkRequests {
    fn from(v: crate::types::communities::PeerLinkRequests) -> Self { Self::PeerLinkRequests(Box::new(v)) }
}

