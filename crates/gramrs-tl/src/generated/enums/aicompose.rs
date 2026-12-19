#[derive(Clone, Debug, PartialEq)]
pub enum Tones {
    TonesNotModified,
    Tones(Box<crate::types::aicompose::Tones>),
}
impl crate::Serializable for Tones {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::TonesNotModified => 0xc1f46103u32.serialize(buf),
            Self::Tones(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Tones {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xc1f46103 => Ok(Self::TonesNotModified),
            0x6c9d0efe => Ok(Self::Tones(Box::new(<crate::types::aicompose::Tones>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::aicompose::TonesNotModified> for Tones {
    fn from(_: crate::types::aicompose::TonesNotModified) -> Self { Self::TonesNotModified }
}
impl From<crate::types::aicompose::Tones> for Tones {
    fn from(v: crate::types::aicompose::Tones) -> Self { Self::Tones(Box::new(v)) }
}

