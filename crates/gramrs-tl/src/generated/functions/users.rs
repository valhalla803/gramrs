#[derive(Clone, Debug, PartialEq)]
pub struct GetUsers {
    pub id: Vec<crate::enums::InputUser>,
}
impl crate::Identifiable for GetUsers {
    const CONSTRUCTOR_ID: u32 = 0x0d91a548;
}
impl crate::Serializable for GetUsers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetUsers {
    type Return = Vec<crate::enums::User>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetFullUser {
    pub id: crate::enums::InputUser,
}
impl crate::Identifiable for GetFullUser {
    const CONSTRUCTOR_ID: u32 = 0xb60f5918;
}
impl crate::Serializable for GetFullUser {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetFullUser {
    type Return = crate::enums::users::UserFull;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetSecureValueErrors {
    pub id: crate::enums::InputUser,
    pub errors: Vec<crate::enums::SecureValueError>,
}
impl crate::Identifiable for SetSecureValueErrors {
    const CONSTRUCTOR_ID: u32 = 0x90c894b5;
}
impl crate::Serializable for SetSecureValueErrors {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.errors.serialize(buf);
    }
}
impl crate::RemoteCall for SetSecureValueErrors {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetRequirementsToContact {
    pub id: Vec<crate::enums::InputUser>,
}
impl crate::Identifiable for GetRequirementsToContact {
    const CONSTRUCTOR_ID: u32 = 0xd89a83a3;
}
impl crate::Serializable for GetRequirementsToContact {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetRequirementsToContact {
    type Return = Vec<crate::enums::RequirementToContact>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedMusic {
    pub id: crate::enums::InputUser,
    pub offset: i32,
    pub limit: i32,
    pub hash: i64,
}
impl crate::Identifiable for GetSavedMusic {
    const CONSTRUCTOR_ID: u32 = 0x788d7fe3;
}
impl crate::Serializable for GetSavedMusic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedMusic {
    type Return = crate::enums::users::SavedMusic;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSavedMusicByID {
    pub id: crate::enums::InputUser,
    pub documents: Vec<crate::enums::InputDocument>,
}
impl crate::Identifiable for GetSavedMusicByID {
    const CONSTRUCTOR_ID: u32 = 0x7573a4e9;
}
impl crate::Serializable for GetSavedMusicByID {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.documents.serialize(buf);
    }
}
impl crate::RemoteCall for GetSavedMusicByID {
    type Return = crate::enums::users::SavedMusic;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SuggestBirthday {
    pub id: crate::enums::InputUser,
    pub birthday: crate::enums::Birthday,
}
impl crate::Identifiable for SuggestBirthday {
    const CONSTRUCTOR_ID: u32 = 0xfc533372;
}
impl crate::Serializable for SuggestBirthday {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.birthday.serialize(buf);
    }
}
impl crate::RemoteCall for SuggestBirthday {
    type Return = crate::enums::Updates;
}

