#[derive(Clone, Debug, PartialEq)]
pub enum Photo {
    Photo(Box<crate::types::photos::Photo>),
}
impl crate::Serializable for Photo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Photo(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Photo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x20212ca8 => Ok(Self::Photo(Box::new(<crate::types::photos::Photo>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::photos::Photo> for Photo {
    fn from(v: crate::types::photos::Photo) -> Self { Self::Photo(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Photos {
    Photos(Box<crate::types::photos::Photos>),
    PhotosSlice(Box<crate::types::photos::PhotosSlice>),
}
impl crate::Serializable for Photos {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Photos(v) => v.serialize(buf),
            Self::PhotosSlice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Photos {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x8dca6aa5 => Ok(Self::Photos(Box::new(<crate::types::photos::Photos>::deserialize(buf)?))),
            0x15051f54 => Ok(Self::PhotosSlice(Box::new(<crate::types::photos::PhotosSlice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::photos::Photos> for Photos {
    fn from(v: crate::types::photos::Photos) -> Self { Self::Photos(Box::new(v)) }
}
impl From<crate::types::photos::PhotosSlice> for Photos {
    fn from(v: crate::types::photos::PhotosSlice) -> Self { Self::PhotosSlice(Box::new(v)) }
}

