#[derive(Clone, Debug, PartialEq)]
pub struct SaveFilePart {
    pub file_id: i64,
    pub file_part: i32,
    pub bytes: Vec<u8>,
}
impl crate::Identifiable for SaveFilePart {
    const CONSTRUCTOR_ID: u32 = 0xb304a621;
}
impl crate::Serializable for SaveFilePart {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.file_id.serialize(buf);
        self.file_part.serialize(buf);
        self.bytes.serialize(buf);
    }
}
impl crate::RemoteCall for SaveFilePart {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFile {
    pub precise: bool,
    pub cdn_supported: bool,
    pub location: crate::enums::InputFileLocation,
    pub offset: i64,
    pub limit: i32,
}
impl crate::Identifiable for GetFile {
    const CONSTRUCTOR_ID: u32 = 0xbe5335be;
}
impl crate::Serializable for GetFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.precise { _flag_flags |= 1 << 0; }
        if self.cdn_supported { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.location.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetFile {
    type Return = crate::enums::upload::File;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveBigFilePart {
    pub file_id: i64,
    pub file_part: i32,
    pub file_total_parts: i32,
    pub bytes: Vec<u8>,
}
impl crate::Identifiable for SaveBigFilePart {
    const CONSTRUCTOR_ID: u32 = 0xde7b673d;
}
impl crate::Serializable for SaveBigFilePart {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.file_id.serialize(buf);
        self.file_part.serialize(buf);
        self.file_total_parts.serialize(buf);
        self.bytes.serialize(buf);
    }
}
impl crate::RemoteCall for SaveBigFilePart {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWebFile {
    pub location: crate::enums::InputWebFileLocation,
    pub offset: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetWebFile {
    const CONSTRUCTOR_ID: u32 = 0x24e6818d;
}
impl crate::Serializable for GetWebFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.location.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetWebFile {
    type Return = crate::enums::upload::WebFile;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCdnFile {
    pub file_token: Vec<u8>,
    pub offset: i64,
    pub limit: i32,
}
impl crate::Identifiable for GetCdnFile {
    const CONSTRUCTOR_ID: u32 = 0x395f69da;
}
impl crate::Serializable for GetCdnFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.file_token.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetCdnFile {
    type Return = crate::enums::upload::CdnFile;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReuploadCdnFile {
    pub file_token: Vec<u8>,
    pub request_token: Vec<u8>,
}
impl crate::Identifiable for ReuploadCdnFile {
    const CONSTRUCTOR_ID: u32 = 0x9b2754a8;
}
impl crate::Serializable for ReuploadCdnFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.file_token.serialize(buf);
        self.request_token.serialize(buf);
    }
}
impl crate::RemoteCall for ReuploadCdnFile {
    type Return = Vec<crate::enums::FileHash>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCdnFileHashes {
    pub file_token: Vec<u8>,
    pub offset: i64,
}
impl crate::Identifiable for GetCdnFileHashes {
    const CONSTRUCTOR_ID: u32 = 0x91dc3f31;
}
impl crate::Serializable for GetCdnFileHashes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.file_token.serialize(buf);
        self.offset.serialize(buf);
    }
}
impl crate::RemoteCall for GetCdnFileHashes {
    type Return = Vec<crate::enums::FileHash>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFileHashes {
    pub location: crate::enums::InputFileLocation,
    pub offset: i64,
}
impl crate::Identifiable for GetFileHashes {
    const CONSTRUCTOR_ID: u32 = 0x9156982a;
}
impl crate::Serializable for GetFileHashes {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.location.serialize(buf);
        self.offset.serialize(buf);
    }
}
impl crate::RemoteCall for GetFileHashes {
    type Return = Vec<crate::enums::FileHash>;
}

