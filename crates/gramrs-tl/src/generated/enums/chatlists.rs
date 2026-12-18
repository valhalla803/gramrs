#[derive(Clone, Debug, PartialEq)]
pub enum ChatlistInvite {
    ChatlistInviteAlready(Box<crate::types::chatlists::ChatlistInviteAlready>),
    ChatlistInvite(Box<crate::types::chatlists::ChatlistInvite>),
}
impl crate::Serializable for ChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatlistInviteAlready(v) => v.serialize(buf),
            Self::ChatlistInvite(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatlistInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xfa87f659 => Ok(Self::ChatlistInviteAlready(Box::new(<crate::types::chatlists::ChatlistInviteAlready>::deserialize(buf)?))),
            0xf10ece2f => Ok(Self::ChatlistInvite(Box::new(<crate::types::chatlists::ChatlistInvite>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::chatlists::ChatlistInviteAlready> for ChatlistInvite {
    fn from(v: crate::types::chatlists::ChatlistInviteAlready) -> Self { Self::ChatlistInviteAlready(Box::new(v)) }
}
impl From<crate::types::chatlists::ChatlistInvite> for ChatlistInvite {
    fn from(v: crate::types::chatlists::ChatlistInvite) -> Self { Self::ChatlistInvite(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatlistUpdates {
    ChatlistUpdates(Box<crate::types::chatlists::ChatlistUpdates>),
}
impl crate::Serializable for ChatlistUpdates {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ChatlistUpdates(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ChatlistUpdates {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x93bd878d => Ok(Self::ChatlistUpdates(Box::new(<crate::types::chatlists::ChatlistUpdates>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::chatlists::ChatlistUpdates> for ChatlistUpdates {
    fn from(v: crate::types::chatlists::ChatlistUpdates) -> Self { Self::ChatlistUpdates(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedChatlistInvite {
    ExportedChatlistInvite(Box<crate::types::chatlists::ExportedChatlistInvite>),
}
impl crate::Serializable for ExportedChatlistInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedChatlistInvite(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedChatlistInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x10e6e3a6 => Ok(Self::ExportedChatlistInvite(Box::new(<crate::types::chatlists::ExportedChatlistInvite>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::chatlists::ExportedChatlistInvite> for ExportedChatlistInvite {
    fn from(v: crate::types::chatlists::ExportedChatlistInvite) -> Self { Self::ExportedChatlistInvite(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExportedInvites {
    ExportedInvites(Box<crate::types::chatlists::ExportedInvites>),
}
impl crate::Serializable for ExportedInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ExportedInvites(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ExportedInvites {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x10ab6dc7 => Ok(Self::ExportedInvites(Box::new(<crate::types::chatlists::ExportedInvites>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::chatlists::ExportedInvites> for ExportedInvites {
    fn from(v: crate::types::chatlists::ExportedInvites) -> Self { Self::ExportedInvites(Box::new(v)) }
}

