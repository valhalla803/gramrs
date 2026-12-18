#[derive(Clone, Debug, PartialEq)]
pub enum SavedMusic {
    SavedMusicNotModified(Box<crate::types::users::SavedMusicNotModified>),
    SavedMusic(Box<crate::types::users::SavedMusic>),
}
impl crate::Serializable for SavedMusic {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::SavedMusicNotModified(v) => v.serialize(buf),
            Self::SavedMusic(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for SavedMusic {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0xe3878aa4 => Ok(Self::SavedMusicNotModified(Box::new(<crate::types::users::SavedMusicNotModified>::deserialize(buf)?))),
            0x34a2f297 => Ok(Self::SavedMusic(Box::new(<crate::types::users::SavedMusic>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::users::SavedMusicNotModified> for SavedMusic {
    fn from(v: crate::types::users::SavedMusicNotModified) -> Self { Self::SavedMusicNotModified(Box::new(v)) }
}
impl From<crate::types::users::SavedMusic> for SavedMusic {
    fn from(v: crate::types::users::SavedMusic) -> Self { Self::SavedMusic(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UserFull {
    UserFull(Box<crate::types::users::UserFull>),
}
impl crate::Serializable for UserFull {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::UserFull(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for UserFull {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x3b6d152e => Ok(Self::UserFull(Box::new(<crate::types::users::UserFull>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::users::UserFull> for UserFull {
    fn from(v: crate::types::users::UserFull) -> Self { Self::UserFull(Box::new(v)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Users {
    Users(Box<crate::types::users::Users>),
    UsersSlice(Box<crate::types::users::UsersSlice>),
}
impl crate::Serializable for Users {
    fn serialize(&self, buf: &mut Vec<u8>) {
        match self {
            Self::Users(v) => v.serialize(buf),
            Self::UsersSlice(v) => v.serialize(buf),
        }
    }
}
impl crate::Deserializable for Users {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = u32::deserialize(buf)?;
        match id {
            0x62d706b8 => Ok(Self::Users(Box::new(<crate::types::users::Users>::deserialize(buf)?))),
            0x315a4974 => Ok(Self::UsersSlice(Box::new(<crate::types::users::UsersSlice>::deserialize(buf)?))),
            other => Err(crate::DeserializeError::UnexpectedConstructor(other)),
        }
    }
}
impl From<crate::types::users::Users> for Users {
    fn from(v: crate::types::users::Users) -> Self { Self::Users(Box::new(v)) }
}
impl From<crate::types::users::UsersSlice> for Users {
    fn from(v: crate::types::users::UsersSlice) -> Self { Self::UsersSlice(Box::new(v)) }
}

