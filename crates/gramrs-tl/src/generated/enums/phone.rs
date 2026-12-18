#[derive(Clone, Debug, PartialEq)]
pub enum ExportedGroupCallInvite {
    ExportedGroupCallInvite(Box<crate::types::phone::ExportedGroupCallInvite>),
}
impl crate::Serializable for ExportedGroupCallInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedGroupCallInvite(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedGroupCallInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x204bd158 => Ok(Self::ExportedGroupCallInvite(Box::new(<crate::types::phone::ExportedGroupCallInvite>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::ExportedGroupCallInvite> for ExportedGroupCallInvite {
    fn from(v: crate::types::phone::ExportedGroupCallInvite) -> Self { Self::ExportedGroupCallInvite(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCall {
    GroupCall(Box<crate::types::phone::GroupCall>),
}
impl crate::Serializable for GroupCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCall(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9e727aad => Ok(Self::GroupCall(Box::new(<crate::types::phone::GroupCall>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::GroupCall> for GroupCall {
    fn from(v: crate::types::phone::GroupCall) -> Self { Self::GroupCall(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallStars {
    GroupCallStars(Box<crate::types::phone::GroupCallStars>),
}
impl crate::Serializable for GroupCallStars {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallStars(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallStars {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x9d1dbd26 => Ok(Self::GroupCallStars(Box::new(<crate::types::phone::GroupCallStars>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::GroupCallStars> for GroupCallStars {
    fn from(v: crate::types::phone::GroupCallStars) -> Self { Self::GroupCallStars(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallStreamChannels {
    GroupCallStreamChannels(Box<crate::types::phone::GroupCallStreamChannels>),
}
impl crate::Serializable for GroupCallStreamChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallStreamChannels(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallStreamChannels {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xd0e482b2 => Ok(Self::GroupCallStreamChannels(Box::new(<crate::types::phone::GroupCallStreamChannels>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::GroupCallStreamChannels> for GroupCallStreamChannels {
    fn from(v: crate::types::phone::GroupCallStreamChannels) -> Self { Self::GroupCallStreamChannels(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupCallStreamRtmpUrl {
    GroupCallStreamRtmpUrl(Box<crate::types::phone::GroupCallStreamRtmpUrl>),
}
impl crate::Serializable for GroupCallStreamRtmpUrl {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupCallStreamRtmpUrl(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupCallStreamRtmpUrl {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2dbf3432 => Ok(Self::GroupCallStreamRtmpUrl(Box::new(<crate::types::phone::GroupCallStreamRtmpUrl>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::GroupCallStreamRtmpUrl> for GroupCallStreamRtmpUrl {
    fn from(v: crate::types::phone::GroupCallStreamRtmpUrl) -> Self { Self::GroupCallStreamRtmpUrl(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GroupParticipants {
    GroupParticipants(Box<crate::types::phone::GroupParticipants>),
}
impl crate::Serializable for GroupParticipants {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::GroupParticipants(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for GroupParticipants {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xf47751b6 => Ok(Self::GroupParticipants(Box::new(<crate::types::phone::GroupParticipants>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::GroupParticipants> for GroupParticipants {
    fn from(v: crate::types::phone::GroupParticipants) -> Self { Self::GroupParticipants(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum JoinAsPeers {
    JoinAsPeers(Box<crate::types::phone::JoinAsPeers>),
}
impl crate::Serializable for JoinAsPeers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::JoinAsPeers(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for JoinAsPeers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xafe5623f => Ok(Self::JoinAsPeers(Box::new(<crate::types::phone::JoinAsPeers>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::JoinAsPeers> for JoinAsPeers {
    fn from(v: crate::types::phone::JoinAsPeers) -> Self { Self::JoinAsPeers(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PhoneCall {
    PhoneCall(Box<crate::types::phone::PhoneCall>),
}
impl crate::Serializable for PhoneCall {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PhoneCall(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PhoneCall {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xec82e140 => Ok(Self::PhoneCall(Box::new(<crate::types::phone::PhoneCall>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::phone::PhoneCall> for PhoneCall {
    fn from(v: crate::types::phone::PhoneCall) -> Self { Self::PhoneCall(Box::new(v)) }
}

