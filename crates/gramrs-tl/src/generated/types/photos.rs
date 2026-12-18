#[derive(Clone, Debug, PartialEq)]
pub struct Photos {
    pub photos: Vec<crate::enums::Photo>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Photos {
    const CONSTRUCTOR_ID: u32 = 0x8dca6aa5;
}
impl crate::Serializable for Photos {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.photos.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Photos {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let photos = <Vec<crate::enums::Photo>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            photos,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PhotosSlice {
    pub count: i32,
    pub photos: Vec<crate::enums::Photo>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PhotosSlice {
    const CONSTRUCTOR_ID: u32 = 0x15051f54;
}
impl crate::Serializable for PhotosSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.photos.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PhotosSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let photos = <Vec<crate::enums::Photo>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            photos,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Photo {
    pub photo: crate::enums::Photo,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Photo {
    const CONSTRUCTOR_ID: u32 = 0x20212ca8;
}
impl crate::Serializable for Photo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.photo.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Photo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let photo = <crate::enums::Photo>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            photo,
            users,
        })
    }
}

