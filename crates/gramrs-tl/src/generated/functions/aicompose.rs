#[derive(Clone, Debug, PartialEq)]
pub struct CreateTone {
    pub display_author: bool,
    pub emoji_id: i64,
    pub title: String,
    pub prompt: String,
}
impl crate::Identifiable for CreateTone {
    const CONSTRUCTOR_ID: u32 = 0x4aa83913;
}
impl crate::Serializable for CreateTone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.display_author { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.emoji_id.serialize(buf);
        self.title.serialize(buf);
        self.prompt.serialize(buf);
    }
}
impl crate::RemoteCall for CreateTone {
    type Return = crate::enums::AiComposeTone;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateTone {
    pub tone: crate::enums::InputAiComposeTone,
    pub display_author: Option<bool>,
    pub emoji_id: Option<i64>,
    pub title: Option<String>,
    pub prompt: Option<String>,
}
impl crate::Identifiable for UpdateTone {
    const CONSTRUCTOR_ID: u32 = 0x903bcf59;
}
impl crate::Serializable for UpdateTone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.display_author.is_some() { _flag_flags |= 1 << 0; }
        if self.emoji_id.is_some() { _flag_flags |= 1 << 1; }
        if self.title.is_some() { _flag_flags |= 1 << 2; }
        if self.prompt.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.tone.serialize(buf);
        if let Some(ref v) = self.display_author { v.serialize(buf); }
        if let Some(ref v) = self.emoji_id { v.serialize(buf); }
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.prompt { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateTone {
    type Return = crate::enums::AiComposeTone;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveTone {
    pub tone: crate::enums::InputAiComposeTone,
    pub unsave: bool,
}
impl crate::Identifiable for SaveTone {
    const CONSTRUCTOR_ID: u32 = 0x1782cbb1;
}
impl crate::Serializable for SaveTone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.tone.serialize(buf);
        self.unsave.serialize(buf);
    }
}
impl crate::RemoteCall for SaveTone {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteTone {
    pub tone: crate::enums::InputAiComposeTone,
}
impl crate::Identifiable for DeleteTone {
    const CONSTRUCTOR_ID: u32 = 0xdd39316a;
}
impl crate::Serializable for DeleteTone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.tone.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteTone {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTone {
    pub tone: crate::enums::InputAiComposeTone,
}
impl crate::Identifiable for GetTone {
    const CONSTRUCTOR_ID: u32 = 0xb2e8ba03;
}
impl crate::Serializable for GetTone {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.tone.serialize(buf);
    }
}
impl crate::RemoteCall for GetTone {
    type Return = crate::enums::aicompose::Tones;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTones {
    pub hash: i64,
}
impl crate::Identifiable for GetTones {
    const CONSTRUCTOR_ID: u32 = 0xabd59201;
}
impl crate::Serializable for GetTones {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetTones {
    type Return = crate::enums::aicompose::Tones;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetToneExample {
    pub tone: crate::enums::InputAiComposeTone,
    pub num: i32,
}
impl crate::Identifiable for GetToneExample {
    const CONSTRUCTOR_ID: u32 = 0xd1b4ab14;
}
impl crate::Serializable for GetToneExample {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.tone.serialize(buf);
        self.num.serialize(buf);
    }
}
impl crate::RemoteCall for GetToneExample {
    type Return = crate::enums::AiComposeToneExample;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetChatStyle {
    pub peer: crate::enums::InputPeer,
    pub style: Option<crate::enums::InputAiComposeStyle>,
}
impl crate::Identifiable for SetChatStyle {
    const CONSTRUCTOR_ID: u32 = 0x5d9939c0;
}
impl crate::Serializable for SetChatStyle {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.style.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.style { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetChatStyle {
    type Return = bool;
}

