#[derive(Clone, Debug, PartialEq)]
pub enum BotInfo {
    BotInfo(Box<crate::types::bots::BotInfo>),
}
impl crate::Serializable for BotInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::BotInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for BotInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe8a775b0 => Ok(Self::BotInfo(Box::new(<crate::types::bots::BotInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::bots::BotInfo> for BotInfo {
    fn from(v: crate::types::bots::BotInfo) -> Self { Self::BotInfo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopularAppBots {
    PopularAppBots(Box<crate::types::bots::PopularAppBots>),
}
impl crate::Serializable for PopularAppBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PopularAppBots(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PopularAppBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x1991b13b => Ok(Self::PopularAppBots(Box::new(<crate::types::bots::PopularAppBots>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::bots::PopularAppBots> for PopularAppBots {
    fn from(v: crate::types::bots::PopularAppBots) -> Self { Self::PopularAppBots(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PreviewInfo {
    PreviewInfo(Box<crate::types::bots::PreviewInfo>),
}
impl crate::Serializable for PreviewInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::PreviewInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for PreviewInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x0ca71d64 => Ok(Self::PreviewInfo(Box::new(<crate::types::bots::PreviewInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::bots::PreviewInfo> for PreviewInfo {
    fn from(v: crate::types::bots::PreviewInfo) -> Self { Self::PreviewInfo(Box::new(v)) }
}

