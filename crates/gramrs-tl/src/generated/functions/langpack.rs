#[derive(Clone, Debug, PartialEq)]
pub struct GetLangPack {
    pub lang_pack: String,
    pub lang_code: String,
}
impl crate::Identifiable for GetLangPack {
    const CONSTRUCTOR_ID: u32 = 0xf2f2330a;
}
impl crate::Serializable for GetLangPack {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_pack.serialize(buf);
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for GetLangPack {
    type Return = crate::enums::LangPackDifference;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStrings {
    pub lang_pack: String,
    pub lang_code: String,
    pub keys: Vec<String>,
}
impl crate::Identifiable for GetStrings {
    const CONSTRUCTOR_ID: u32 = 0xefea3803;
}
impl crate::Serializable for GetStrings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_pack.serialize(buf);
        self.lang_code.serialize(buf);
        self.keys.serialize(buf);
    }
}
impl crate::RemoteCall for GetStrings {
    type Return = Vec<crate::enums::LangPackString>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDifference {
    pub lang_pack: String,
    pub lang_code: String,
    pub from_version: i32,
}
impl crate::Identifiable for GetDifference {
    const CONSTRUCTOR_ID: u32 = 0xcd984aa5;
}
impl crate::Serializable for GetDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_pack.serialize(buf);
        self.lang_code.serialize(buf);
        self.from_version.serialize(buf);
    }
}
impl crate::RemoteCall for GetDifference {
    type Return = crate::enums::LangPackDifference;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetLanguages {
    pub lang_pack: String,
}
impl crate::Identifiable for GetLanguages {
    const CONSTRUCTOR_ID: u32 = 0x42c6978f;
}
impl crate::Serializable for GetLanguages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_pack.serialize(buf);
    }
}
impl crate::RemoteCall for GetLanguages {
    type Return = Vec<crate::enums::LangPackLanguage>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetLanguage {
    pub lang_pack: String,
    pub lang_code: String,
}
impl crate::Identifiable for GetLanguage {
    const CONSTRUCTOR_ID: u32 = 0x6a596502;
}
impl crate::Serializable for GetLanguage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.lang_pack.serialize(buf);
        self.lang_code.serialize(buf);
    }
}
impl crate::RemoteCall for GetLanguage {
    type Return = crate::enums::LangPackLanguage;
}

