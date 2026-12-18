#[derive(Clone, Debug, PartialEq)]
pub enum FileType {
    FileUnknown,
    FilePartial,
    FileJpeg,
    FileGif,
    FilePng,
    FilePdf,
    FileMp3,
    FileMov,
    FileMp4,
    FileWebp,
}
impl crate::Serializable for FileType {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::FileUnknown => 0xaa963b05u32.serialize(buf),
            Self::FilePartial => 0x40bc6f52u32.serialize(buf),
            Self::FileJpeg => 0x007efe0eu32.serialize(buf),
            Self::FileGif => 0xcae1aadfu32.serialize(buf),
            Self::FilePng => 0x0a4f63c0u32.serialize(buf),
            Self::FilePdf => 0xae1e508du32.serialize(buf),
            Self::FileMp3 => 0x528a0677u32.serialize(buf),
            Self::FileMov => 0x4b09ebbcu32.serialize(buf),
            Self::FileMp4 => 0xb3cea0e4u32.serialize(buf),
            Self::FileWebp => 0x1081464cu32.serialize(buf),
        }
    }
}
impl crate::Deserializable for FileType {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xaa963b05 => Ok(Self::FileUnknown),
            0x40bc6f52 => Ok(Self::FilePartial),
            0x007efe0e => Ok(Self::FileJpeg),
            0xcae1aadf => Ok(Self::FileGif),
            0x0a4f63c0 => Ok(Self::FilePng),
            0xae1e508d => Ok(Self::FilePdf),
            0x528a0677 => Ok(Self::FileMp3),
            0x4b09ebbc => Ok(Self::FileMov),
            0xb3cea0e4 => Ok(Self::FileMp4),
            0x1081464c => Ok(Self::FileWebp),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::storage::FileUnknown> for FileType {
    fn from(_: crate::types::storage::FileUnknown) -> Self { Self::FileUnknown }
}
impl From<crate::types::storage::FilePartial> for FileType {
    fn from(_: crate::types::storage::FilePartial) -> Self { Self::FilePartial }
}
impl From<crate::types::storage::FileJpeg> for FileType {
    fn from(_: crate::types::storage::FileJpeg) -> Self { Self::FileJpeg }
}
impl From<crate::types::storage::FileGif> for FileType {
    fn from(_: crate::types::storage::FileGif) -> Self { Self::FileGif }
}
impl From<crate::types::storage::FilePng> for FileType {
    fn from(_: crate::types::storage::FilePng) -> Self { Self::FilePng }
}
impl From<crate::types::storage::FilePdf> for FileType {
    fn from(_: crate::types::storage::FilePdf) -> Self { Self::FilePdf }
}
impl From<crate::types::storage::FileMp3> for FileType {
    fn from(_: crate::types::storage::FileMp3) -> Self { Self::FileMp3 }
}
impl From<crate::types::storage::FileMov> for FileType {
    fn from(_: crate::types::storage::FileMov) -> Self { Self::FileMov }
}
impl From<crate::types::storage::FileMp4> for FileType {
    fn from(_: crate::types::storage::FileMp4) -> Self { Self::FileMp4 }
}
impl From<crate::types::storage::FileWebp> for FileType {
    fn from(_: crate::types::storage::FileWebp) -> Self { Self::FileWebp }
}

