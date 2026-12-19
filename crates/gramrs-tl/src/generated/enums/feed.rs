#[derive(Clone, Debug, PartialEq)]
pub enum FeedMessages {
    FeedMessagesNotModified(Box<crate::types::feed::FeedMessagesNotModified>),
    FeedMessages(Box<crate::types::feed::FeedMessages>),
}
impl crate::Serializable for FeedMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FeedMessagesNotModified(v) => v.serialize(buf),
            Self::FeedMessages(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for FeedMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc7a196e2 => Ok(Self::FeedMessagesNotModified(Box::new(<crate::types::feed::FeedMessagesNotModified>::deserialize(buf)?))),
            0xb5704d14 => Ok(Self::FeedMessages(Box::new(<crate::types::feed::FeedMessages>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::feed::FeedMessagesNotModified> for FeedMessages {
    fn from(v: crate::types::feed::FeedMessagesNotModified) -> Self { Self::FeedMessagesNotModified(Box::new(v)) }
}
impl From<crate::types::feed::FeedMessages> for FeedMessages {
    fn from(v: crate::types::feed::FeedMessages) -> Self { Self::FeedMessages(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ForYouFeed {
    ForYouFeed(Box<crate::types::feed::ForYouFeed>),
}
impl crate::Serializable for ForYouFeed {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::ForYouFeed(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for ForYouFeed {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xbea16ebd => Ok(Self::ForYouFeed(Box::new(<crate::types::feed::ForYouFeed>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::feed::ForYouFeed> for ForYouFeed {
    fn from(v: crate::types::feed::ForYouFeed) -> Self { Self::ForYouFeed(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HiddenChannel {
    HiddenChannel(Box<crate::types::feed::HiddenChannel>),
}
impl crate::Serializable for HiddenChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::HiddenChannel(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for HiddenChannel {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xb1e5b0c4 => Ok(Self::HiddenChannel(Box::new(<crate::types::feed::HiddenChannel>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::feed::HiddenChannel> for HiddenChannel {
    fn from(v: crate::types::feed::HiddenChannel) -> Self { Self::HiddenChannel(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HiddenChannels {
    HiddenChannels(Box<crate::types::feed::HiddenChannels>),
}
impl crate::Serializable for HiddenChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::HiddenChannels(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for HiddenChannels {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0a5c48fa => Ok(Self::HiddenChannels(Box::new(<crate::types::feed::HiddenChannels>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::feed::HiddenChannels> for HiddenChannels {
    fn from(v: crate::types::feed::HiddenChannels) -> Self { Self::HiddenChannels(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InterestCategories {
    InterestCategoriesNotModified,
    InterestCategories(Box<crate::types::feed::InterestCategories>),
}
impl crate::Serializable for InterestCategories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InterestCategoriesNotModified => 0x79cf2195u32.serialize(buf),
            Self::InterestCategories(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InterestCategories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x79cf2195 => Ok(Self::InterestCategoriesNotModified),
            0xecb62fa0 => Ok(Self::InterestCategories(Box::new(<crate::types::feed::InterestCategories>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::feed::InterestCategoriesNotModified> for InterestCategories {
    fn from(_: crate::types::feed::InterestCategoriesNotModified) -> Self { Self::InterestCategoriesNotModified }
}
impl From<crate::types::feed::InterestCategories> for InterestCategories {
    fn from(v: crate::types::feed::InterestCategories) -> Self { Self::InterestCategories(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InterestCategory {
    InterestCategory(Box<crate::types::feed::InterestCategory>),
}
impl crate::Serializable for InterestCategory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::InterestCategory(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for InterestCategory {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6c4666e3 => Ok(Self::InterestCategory(Box::new(<crate::types::feed::InterestCategory>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::feed::InterestCategory> for InterestCategory {
    fn from(v: crate::types::feed::InterestCategory) -> Self { Self::InterestCategory(Box::new(v)) }
}

