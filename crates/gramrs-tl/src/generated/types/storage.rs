#[derive(Clone, Debug, PartialEq)]
pub struct FileUnknown {}
impl crate::Identifiable for FileUnknown {
    const CONSTRUCTOR_ID: u32 = 0xaa963b05;
}
impl crate::Serializable for FileUnknown {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FileUnknown {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilePartial {}
impl crate::Identifiable for FilePartial {
    const CONSTRUCTOR_ID: u32 = 0x40bc6f52;
}
impl crate::Serializable for FilePartial {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FilePartial {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileJpeg {}
impl crate::Identifiable for FileJpeg {
    const CONSTRUCTOR_ID: u32 = 0x007efe0e;
}
impl crate::Serializable for FileJpeg {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FileJpeg {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileGif {}
impl crate::Identifiable for FileGif {
    const CONSTRUCTOR_ID: u32 = 0xcae1aadf;
}
impl crate::Serializable for FileGif {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FileGif {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilePng {}
impl crate::Identifiable for FilePng {
    const CONSTRUCTOR_ID: u32 = 0x0a4f63c0;
}
impl crate::Serializable for FilePng {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FilePng {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilePdf {}
impl crate::Identifiable for FilePdf {
    const CONSTRUCTOR_ID: u32 = 0xae1e508d;
}
impl crate::Serializable for FilePdf {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FilePdf {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileMp3 {}
impl crate::Identifiable for FileMp3 {
    const CONSTRUCTOR_ID: u32 = 0x528a0677;
}
impl crate::Serializable for FileMp3 {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FileMp3 {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileMov {}
impl crate::Identifiable for FileMov {
    const CONSTRUCTOR_ID: u32 = 0x4b09ebbc;
}
impl crate::Serializable for FileMov {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FileMov {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileMp4 {}
impl crate::Identifiable for FileMp4 {
    const CONSTRUCTOR_ID: u32 = 0xb3cea0e4;
}
impl crate::Serializable for FileMp4 {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FileMp4 {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileWebp {}
impl crate::Identifiable for FileWebp {
    const CONSTRUCTOR_ID: u32 = 0x1081464c;
}
impl crate::Serializable for FileWebp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FileWebp {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

