#[derive(Clone, Debug, PartialEq)]
pub struct UpdateProfilePhoto {
    pub fallback: bool,
    pub bot: Option<crate::enums::InputUser>,
    pub id: crate::enums::InputPhoto,
}
impl crate::Identifiable for UpdateProfilePhoto {
    const CONSTRUCTOR_ID: u32 = 0x09e82039;
}
impl crate::Serializable for UpdateProfilePhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.fallback { _flag_flags |= 1 << 0; }
        if self.bot.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.bot { v.serialize(buf); }
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for UpdateProfilePhoto {
    type Return = crate::enums::photos::Photo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadProfilePhoto {
    pub fallback: bool,
    pub bot: Option<crate::enums::InputUser>,
    pub file: Option<crate::enums::InputFile>,
    pub video: Option<crate::enums::InputFile>,
    pub video_start_ts: Option<f64>,
    pub video_emoji_markup: Option<crate::enums::VideoSize>,
}
impl crate::Identifiable for UploadProfilePhoto {
    const CONSTRUCTOR_ID: u32 = 0x0388a3b5;
}
impl crate::Serializable for UploadProfilePhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.fallback { _flag_flags |= 1 << 3; }
        if self.bot.is_some() { _flag_flags |= 1 << 5; }
        if self.file.is_some() { _flag_flags |= 1 << 0; }
        if self.video.is_some() { _flag_flags |= 1 << 1; }
        if self.video_start_ts.is_some() { _flag_flags |= 1 << 2; }
        if self.video_emoji_markup.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.bot { v.serialize(buf); }
        if let Some(ref v) = self.file { v.serialize(buf); }
        if let Some(ref v) = self.video { v.serialize(buf); }
        if let Some(ref v) = self.video_start_ts { v.serialize(buf); }
        if let Some(ref v) = self.video_emoji_markup { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UploadProfilePhoto {
    type Return = crate::enums::photos::Photo;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeletePhotos {
    pub id: Vec<crate::enums::InputPhoto>,
}
impl crate::Identifiable for DeletePhotos {
    const CONSTRUCTOR_ID: u32 = 0x87cf7f2f;
}
impl crate::Serializable for DeletePhotos {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeletePhotos {
    type Return = Vec<i64>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetUserPhotos {
    pub user_id: crate::enums::InputUser,
    pub offset: i32,
    pub max_id: i64,
    pub limit: i32,
}
impl crate::Identifiable for GetUserPhotos {
    const CONSTRUCTOR_ID: u32 = 0x91cd32a8;
}
impl crate::Serializable for GetUserPhotos {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.user_id.serialize(buf);
        self.offset.serialize(buf);
        self.max_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetUserPhotos {
    type Return = crate::enums::photos::Photos;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UploadContactProfilePhoto {
    pub suggest: bool,
    pub save: bool,
    pub user_id: crate::enums::InputUser,
    pub file: Option<crate::enums::InputFile>,
    pub video: Option<crate::enums::InputFile>,
    pub video_start_ts: Option<f64>,
    pub video_emoji_markup: Option<crate::enums::VideoSize>,
}
impl crate::Identifiable for UploadContactProfilePhoto {
    const CONSTRUCTOR_ID: u32 = 0xe14c4a71;
}
impl crate::Serializable for UploadContactProfilePhoto {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.suggest { _flag_flags |= 1 << 3; }
        if self.save { _flag_flags |= 1 << 4; }
        if self.file.is_some() { _flag_flags |= 1 << 0; }
        if self.video.is_some() { _flag_flags |= 1 << 1; }
        if self.video_start_ts.is_some() { _flag_flags |= 1 << 2; }
        if self.video_emoji_markup.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        self.user_id.serialize(buf);
        if let Some(ref v) = self.file { v.serialize(buf); }
        if let Some(ref v) = self.video { v.serialize(buf); }
        if let Some(ref v) = self.video_start_ts { v.serialize(buf); }
        if let Some(ref v) = self.video_emoji_markup { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UploadContactProfilePhoto {
    type Return = crate::enums::photos::Photo;
}

