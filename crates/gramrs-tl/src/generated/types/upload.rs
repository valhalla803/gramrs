#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub r#type: crate::enums::storage::FileType,
    pub mtime: i32,
    pub bytes: Vec<u8>,
}
impl crate::Identifiable for File {
    const CONSTRUCTOR_ID: u32 = 0x096a18d5;
}
impl crate::Serializable for File {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.r#type.serialize(buf);
        self.mtime.serialize(buf);
        self.bytes.serialize(buf);
    }
}
impl crate::Deserializable for File {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let r#type = <crate::enums::storage::FileType>::deserialize(buf)?;
        let mtime = <i32>::deserialize(buf)?;
        let bytes = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            r#type,
            mtime,
            bytes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileCdnRedirect {
    pub dc_id: i32,
    pub file_token: Vec<u8>,
    pub encryption_key: Vec<u8>,
    pub encryption_iv: Vec<u8>,
    pub file_hashes: Vec<crate::enums::FileHash>,
}
impl crate::Identifiable for FileCdnRedirect {
    const CONSTRUCTOR_ID: u32 = 0xf18cda44;
}
impl crate::Serializable for FileCdnRedirect {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.dc_id.serialize(buf);
        self.file_token.serialize(buf);
        self.encryption_key.serialize(buf);
        self.encryption_iv.serialize(buf);
        self.file_hashes.serialize(buf);
    }
}
impl crate::Deserializable for FileCdnRedirect {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let dc_id = <i32>::deserialize(buf)?;
        let file_token = <Vec<u8>>::deserialize(buf)?;
        let encryption_key = <Vec<u8>>::deserialize(buf)?;
        let encryption_iv = <Vec<u8>>::deserialize(buf)?;
        let file_hashes = <Vec<crate::enums::FileHash>>::deserialize(buf)?;
        Ok(Self {
            dc_id,
            file_token,
            encryption_key,
            encryption_iv,
            file_hashes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WebFile {
    pub size: i32,
    pub mime_type: String,
    pub file_type: crate::enums::storage::FileType,
    pub mtime: i32,
    pub bytes: Vec<u8>,
}
impl crate::Identifiable for WebFile {
    const CONSTRUCTOR_ID: u32 = 0x21e753bc;
}
impl crate::Serializable for WebFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.size.serialize(buf);
        self.mime_type.serialize(buf);
        self.file_type.serialize(buf);
        self.mtime.serialize(buf);
        self.bytes.serialize(buf);
    }
}
impl crate::Deserializable for WebFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let size = <i32>::deserialize(buf)?;
        let mime_type = <String>::deserialize(buf)?;
        let file_type = <crate::enums::storage::FileType>::deserialize(buf)?;
        let mtime = <i32>::deserialize(buf)?;
        let bytes = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            size,
            mime_type,
            file_type,
            mtime,
            bytes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CdnFileReuploadNeeded {
    pub request_token: Vec<u8>,
}
impl crate::Identifiable for CdnFileReuploadNeeded {
    const CONSTRUCTOR_ID: u32 = 0xeea8e46e;
}
impl crate::Serializable for CdnFileReuploadNeeded {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.request_token.serialize(buf);
    }
}
impl crate::Deserializable for CdnFileReuploadNeeded {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let request_token = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            request_token,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CdnFile {
    pub bytes: Vec<u8>,
}
impl crate::Identifiable for CdnFile {
    const CONSTRUCTOR_ID: u32 = 0xa99fca4f;
}
impl crate::Serializable for CdnFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bytes.serialize(buf);
    }
}
impl crate::Deserializable for CdnFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let bytes = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            bytes,
        })
    }
}

