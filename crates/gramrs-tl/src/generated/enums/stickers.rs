#[derive(Clone, Debug, PartialEq)]
pub enum SuggestedShortName {
    SuggestedShortName(Box<crate::types::stickers::SuggestedShortName>),
}
impl crate::Serializable for SuggestedShortName {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SuggestedShortName(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SuggestedShortName {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x85fea03f => Ok(Self::SuggestedShortName(Box::new(<crate::types::stickers::SuggestedShortName>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::stickers::SuggestedShortName> for SuggestedShortName {
    fn from(v: crate::types::stickers::SuggestedShortName) -> Self { Self::SuggestedShortName(Box::new(v)) }
}

