#[derive(Clone, Debug, PartialEq)]
pub enum BroadcastStats {
    BroadcastStats(Box<crate::types::stats::BroadcastStats>),
}
impl crate::Serializable for BroadcastStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BroadcastStats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BroadcastStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x396ca5fc => Ok(Self::BroadcastStats(Box::new(<crate::types::stats::BroadcastStats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stats::BroadcastStats> for BroadcastStats {
    fn from(v: crate::types::stats::BroadcastStats) -> Self { Self::BroadcastStats(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MegagroupStats {
    MegagroupStats(Box<crate::types::stats::MegagroupStats>),
}
impl crate::Serializable for MegagroupStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MegagroupStats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MegagroupStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xef7ff916 => Ok(Self::MegagroupStats(Box::new(<crate::types::stats::MegagroupStats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stats::MegagroupStats> for MegagroupStats {
    fn from(v: crate::types::stats::MegagroupStats) -> Self { Self::MegagroupStats(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageStats {
    MessageStats(Box<crate::types::stats::MessageStats>),
}
impl crate::Serializable for MessageStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::MessageStats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for MessageStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x7fe91c14 => Ok(Self::MessageStats(Box::new(<crate::types::stats::MessageStats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stats::MessageStats> for MessageStats {
    fn from(v: crate::types::stats::MessageStats) -> Self { Self::MessageStats(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PollStats {
    PollStats(Box<crate::types::stats::PollStats>),
}
impl crate::Serializable for PollStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PollStats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PollStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x2999beed => Ok(Self::PollStats(Box::new(<crate::types::stats::PollStats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stats::PollStats> for PollStats {
    fn from(v: crate::types::stats::PollStats) -> Self { Self::PollStats(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PublicForwards {
    PublicForwards(Box<crate::types::stats::PublicForwards>),
}
impl crate::Serializable for PublicForwards {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PublicForwards(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PublicForwards {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x93037e20 => Ok(Self::PublicForwards(Box::new(<crate::types::stats::PublicForwards>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stats::PublicForwards> for PublicForwards {
    fn from(v: crate::types::stats::PublicForwards) -> Self { Self::PublicForwards(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryStats {
    StoryStats(Box<crate::types::stats::StoryStats>),
}
impl crate::Serializable for StoryStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryStats(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x50cd067c => Ok(Self::StoryStats(Box::new(<crate::types::stats::StoryStats>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stats::StoryStats> for StoryStats {
    fn from(v: crate::types::stats::StoryStats) -> Self { Self::StoryStats(Box::new(v)) }
}

