#[derive(Clone, Debug, PartialEq)]
pub enum Albums {
    AlbumsNotModified,
    Albums(Box<crate::types::stories::Albums>),
}
impl crate::Serializable for Albums {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AlbumsNotModified => 0x564edaebu32.serialize(buf),
            Self::Albums(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Albums {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x564edaeb => Ok(Self::AlbumsNotModified),
            0xc3987a3a => Ok(Self::Albums(Box::new(<crate::types::stories::Albums>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::AlbumsNotModified> for Albums {
    fn from(_: crate::types::stories::AlbumsNotModified) -> Self { Self::AlbumsNotModified }
}
impl From<crate::types::stories::Albums> for Albums {
    fn from(v: crate::types::stories::Albums) -> Self { Self::Albums(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AllStories {
    AllStoriesNotModified(Box<crate::types::stories::AllStoriesNotModified>),
    AllStories(Box<crate::types::stories::AllStories>),
}
impl crate::Serializable for AllStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::AllStoriesNotModified(v) => v.serialize(buf),
            Self::AllStories(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for AllStories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1158fe3e => Ok(Self::AllStoriesNotModified(Box::new(<crate::types::stories::AllStoriesNotModified>::deserialize(buf)?))),
            0x6efc5e81 => Ok(Self::AllStories(Box::new(<crate::types::stories::AllStories>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::AllStoriesNotModified> for AllStories {
    fn from(v: crate::types::stories::AllStoriesNotModified) -> Self { Self::AllStoriesNotModified(Box::new(v)) }
}
impl From<crate::types::stories::AllStories> for AllStories {
    fn from(v: crate::types::stories::AllStories) -> Self { Self::AllStories(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CanSendStoryCount {
    CanSendStoryCount(Box<crate::types::stories::CanSendStoryCount>),
}
impl crate::Serializable for CanSendStoryCount {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CanSendStoryCount(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CanSendStoryCount {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc387c04e => Ok(Self::CanSendStoryCount(Box::new(<crate::types::stories::CanSendStoryCount>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::CanSendStoryCount> for CanSendStoryCount {
    fn from(v: crate::types::stories::CanSendStoryCount) -> Self { Self::CanSendStoryCount(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FoundStories {
    FoundStories(Box<crate::types::stories::FoundStories>),
}
impl crate::Serializable for FoundStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FoundStories(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FoundStories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe2de7737 => Ok(Self::FoundStories(Box::new(<crate::types::stories::FoundStories>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::FoundStories> for FoundStories {
    fn from(v: crate::types::stories::FoundStories) -> Self { Self::FoundStories(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PeerStories {
    PeerStories(Box<crate::types::stories::PeerStories>),
}
impl crate::Serializable for PeerStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PeerStories(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PeerStories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xcae68768 => Ok(Self::PeerStories(Box::new(<crate::types::stories::PeerStories>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::PeerStories> for PeerStories {
    fn from(v: crate::types::stories::PeerStories) -> Self { Self::PeerStories(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stories {
    Stories(Box<crate::types::stories::Stories>),
}
impl crate::Serializable for Stories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Stories(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Stories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x63c3dd0a => Ok(Self::Stories(Box::new(<crate::types::stories::Stories>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::Stories> for Stories {
    fn from(v: crate::types::stories::Stories) -> Self { Self::Stories(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryReactionsList {
    StoryReactionsList(Box<crate::types::stories::StoryReactionsList>),
}
impl crate::Serializable for StoryReactionsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryReactionsList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryReactionsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xaa5f789c => Ok(Self::StoryReactionsList(Box::new(<crate::types::stories::StoryReactionsList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::StoryReactionsList> for StoryReactionsList {
    fn from(v: crate::types::stories::StoryReactionsList) -> Self { Self::StoryReactionsList(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryViews {
    StoryViews(Box<crate::types::stories::StoryViews>),
}
impl crate::Serializable for StoryViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryViews(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryViews {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xde9eed1d => Ok(Self::StoryViews(Box::new(<crate::types::stories::StoryViews>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::StoryViews> for StoryViews {
    fn from(v: crate::types::stories::StoryViews) -> Self { Self::StoryViews(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoryViewsList {
    StoryViewsList(Box<crate::types::stories::StoryViewsList>),
}
impl crate::Serializable for StoryViewsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::StoryViewsList(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for StoryViewsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x59d78fc5 => Ok(Self::StoryViewsList(Box::new(<crate::types::stories::StoryViewsList>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stories::StoryViewsList> for StoryViewsList {
    fn from(v: crate::types::stories::StoryViewsList) -> Self { Self::StoryViewsList(Box::new(v)) }
}

