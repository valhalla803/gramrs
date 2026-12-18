#[derive(Clone, Debug, PartialEq)]
pub enum CollectibleInfo {
    CollectibleInfo(Box<crate::types::fragment::CollectibleInfo>),
}
impl crate::Serializable for CollectibleInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CollectibleInfo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CollectibleInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x6ebdff91 => Ok(Self::CollectibleInfo(Box::new(<crate::types::fragment::CollectibleInfo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::fragment::CollectibleInfo> for CollectibleInfo {
    fn from(v: crate::types::fragment::CollectibleInfo) -> Self { Self::CollectibleInfo(Box::new(v)) }
}

