#[derive(Clone, Debug, PartialEq)]
pub struct BotInfo {
    pub name: String,
    pub about: String,
    pub description: String,
}
impl crate::Identifiable for BotInfo {
    const CONSTRUCTOR_ID: u32 = 0xe8a775b0;
}
impl crate::Serializable for BotInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.name.serialize(buf);
        self.about.serialize(buf);
        self.description.serialize(buf);
    }
}
impl crate::Deserializable for BotInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let name = <String>::deserialize(buf)?;
        let about = <String>::deserialize(buf)?;
        let description = <String>::deserialize(buf)?;
        Ok(Self {
            name,
            about,
            description,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopularAppBots {
    pub next_offset: Option<String>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PopularAppBots {
    const CONSTRUCTOR_ID: u32 = 0x1991b13b;
}
impl crate::Serializable for PopularAppBots {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PopularAppBots {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            next_offset,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreviewInfo {
    pub media: Vec<crate::enums::BotPreviewMedia>,
    pub lang_codes: Vec<String>,
}
impl crate::Identifiable for PreviewInfo {
    const CONSTRUCTOR_ID: u32 = 0x0ca71d64;
}
impl crate::Serializable for PreviewInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.media.serialize(buf);
        self.lang_codes.serialize(buf);
    }
}
impl crate::Deserializable for PreviewInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let media = <Vec<crate::enums::BotPreviewMedia>>::deserialize(buf)?;
        let lang_codes = <Vec<String>>::deserialize(buf)?;
        Ok(Self {
            media,
            lang_codes,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedBotToken {
    pub token: String,
}
impl crate::Identifiable for ExportedBotToken {
    const CONSTRUCTOR_ID: u32 = 0x3c60b621;
}
impl crate::Serializable for ExportedBotToken {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.token.serialize(buf);
    }
}
impl crate::Deserializable for ExportedBotToken {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let token = <String>::deserialize(buf)?;
        Ok(Self {
            token,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestedButton {
    pub webapp_req_id: String,
}
impl crate::Identifiable for RequestedButton {
    const CONSTRUCTOR_ID: u32 = 0xf13bbcd7;
}
impl crate::Serializable for RequestedButton {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.webapp_req_id.serialize(buf);
    }
}
impl crate::Deserializable for RequestedButton {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let webapp_req_id = <String>::deserialize(buf)?;
        Ok(Self {
            webapp_req_id,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AccessSettings {
    pub restricted: bool,
    pub add_users: Option<Vec<crate::enums::User>>,
}
impl crate::Identifiable for AccessSettings {
    const CONSTRUCTOR_ID: u32 = 0xdd1fbf93;
}
impl crate::Serializable for AccessSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.restricted { _flag_flags |= 1 << 0; }
        if self.add_users.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.add_users { v.serialize(buf); }
    }
}
impl crate::Deserializable for AccessSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let restricted = (_flag_flags & (1 << 0)) != 0;
        let add_users = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<crate::enums::User>>::deserialize(buf)?) } else { None };
        Ok(Self {
            restricted,
            add_users,
        })
    }
}

