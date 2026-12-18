#[derive(Clone, Debug, PartialEq)]
pub struct UserFull {
    pub full_user: crate::enums::UserFull,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for UserFull {
    const CONSTRUCTOR_ID: u32 = 0x3b6d152e;
}
impl crate::Serializable for UserFull {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.full_user.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for UserFull {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let full_user = <crate::enums::UserFull>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            full_user,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Users {
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Users {
    const CONSTRUCTOR_ID: u32 = 0x62d706b8;
}
impl crate::Serializable for Users {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Users {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UsersSlice {
    pub count: i32,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for UsersSlice {
    const CONSTRUCTOR_ID: u32 = 0x315a4974;
}
impl crate::Serializable for UsersSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for UsersSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedMusicNotModified {
    pub count: i32,
}
impl crate::Identifiable for SavedMusicNotModified {
    const CONSTRUCTOR_ID: u32 = 0xe3878aa4;
}
impl crate::Serializable for SavedMusicNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
    }
}
impl crate::Deserializable for SavedMusicNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        Ok(Self {
            count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedMusic {
    pub count: i32,
    pub documents: Vec<crate::enums::Document>,
}
impl crate::Identifiable for SavedMusic {
    const CONSTRUCTOR_ID: u32 = 0x34a2f297;
}
impl crate::Serializable for SavedMusic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.documents.serialize(buf);
    }
}
impl crate::Deserializable for SavedMusic {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let documents = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            count,
            documents,
        })
    }
}

