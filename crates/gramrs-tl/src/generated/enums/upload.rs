#[derive(Clone, Debug, PartialEq)]
pub enum CdnFile {
    CdnFileReuploadNeeded(Box<crate::types::upload::CdnFileReuploadNeeded>),
    CdnFile(Box<crate::types::upload::CdnFile>),
}
impl crate::Serializable for CdnFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::CdnFileReuploadNeeded(v) => v.serialize(buf),
            Self::CdnFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for CdnFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xeea8e46e => Ok(Self::CdnFileReuploadNeeded(Box::new(<crate::types::upload::CdnFileReuploadNeeded>::deserialize(buf)?))),
            0xa99fca4f => Ok(Self::CdnFile(Box::new(<crate::types::upload::CdnFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::upload::CdnFileReuploadNeeded> for CdnFile {
    fn from(v: crate::types::upload::CdnFileReuploadNeeded) -> Self { Self::CdnFileReuploadNeeded(Box::new(v)) }
}
impl From<crate::types::upload::CdnFile> for CdnFile {
    fn from(v: crate::types::upload::CdnFile) -> Self { Self::CdnFile(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum File {
    File(Box<crate::types::upload::File>),
    FileCdnRedirect(Box<crate::types::upload::FileCdnRedirect>),
}
impl crate::Serializable for File {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::File(v) => v.serialize(buf),
            Self::FileCdnRedirect(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for File {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x096a18d5 => Ok(Self::File(Box::new(<crate::types::upload::File>::deserialize(buf)?))),
            0xf18cda44 => Ok(Self::FileCdnRedirect(Box::new(<crate::types::upload::FileCdnRedirect>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::upload::File> for File {
    fn from(v: crate::types::upload::File) -> Self { Self::File(Box::new(v)) }
}
impl From<crate::types::upload::FileCdnRedirect> for File {
    fn from(v: crate::types::upload::FileCdnRedirect) -> Self { Self::FileCdnRedirect(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WebFile {
    WebFile(Box<crate::types::upload::WebFile>),
}
impl crate::Serializable for WebFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::WebFile(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for WebFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x21e753bc => Ok(Self::WebFile(Box::new(<crate::types::upload::WebFile>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::upload::WebFile> for WebFile {
    fn from(v: crate::types::upload::WebFile) -> Self { Self::WebFile(Box::new(v)) }
}

