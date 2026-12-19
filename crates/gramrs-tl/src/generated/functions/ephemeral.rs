#[derive(Clone, Debug, PartialEq)]
pub struct SendMessage {
    pub invert_media: bool,
    pub welcome: bool,
    pub anchor: bool,
    pub noforwards: bool,
    pub peer: Option<crate::enums::InputPeer>,
    pub receiver_id: crate::enums::InputUser,
    pub query_id: Option<i64>,
    pub message: String,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub media: Option<crate::enums::InputMedia>,
    pub reply_markup: Option<crate::enums::ReplyMarkup>,
    pub rich_message: Option<crate::enums::InputRichMessage>,
    pub random_id: i64,
    pub reply_to: Option<crate::enums::InputReplyTo>,
}
impl crate::Identifiable for SendMessage {
    const CONSTRUCTOR_ID: u32 = 0xba8d5f35;
}
impl crate::Serializable for SendMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.invert_media { _flag_flags |= 1 << 6; }
        if self.welcome { _flag_flags |= 1 << 7; }
        if self.anchor { _flag_flags |= 1 << 9; }
        if self.noforwards { _flag_flags |= 1 << 10; }
        if self.peer.is_some() { _flag_flags |= 1 << 8; }
        if self.query_id.is_some() { _flag_flags |= 1 << 0; }
        if self.entities.is_some() { _flag_flags |= 1 << 1; }
        if self.media.is_some() { _flag_flags |= 1 << 2; }
        if self.reply_markup.is_some() { _flag_flags |= 1 << 3; }
        if self.rich_message.is_some() { _flag_flags |= 1 << 4; }
        if self.reply_to.is_some() { _flag_flags |= 1 << 5; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        self.receiver_id.serialize(buf);
        if let Some(ref v) = self.query_id { v.serialize(buf); }
        self.message.serialize(buf);
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.media { v.serialize(buf); }
        if let Some(ref v) = self.reply_markup { v.serialize(buf); }
        if let Some(ref v) = self.rich_message { v.serialize(buf); }
        self.random_id.serialize(buf);
        if let Some(ref v) = self.reply_to { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendMessage {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteMessage {
    pub peer: Option<crate::enums::InputPeer>,
    pub receiver_id: crate::enums::InputUser,
    pub id: i32,
}
impl crate::Identifiable for DeleteMessage {
    const CONSTRUCTOR_ID: u32 = 0x92f6e797;
}
impl crate::Serializable for DeleteMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.peer.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        self.receiver_id.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReportMessage {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub option: Vec<u8>,
    pub message: String,
}
impl crate::Identifiable for ReportMessage {
    const CONSTRUCTOR_ID: u32 = 0x8704f2bf;
}
impl crate::Serializable for ReportMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.option.serialize(buf);
        self.message.serialize(buf);
    }
}
impl crate::RemoteCall for ReportMessage {
    type Return = crate::enums::ReportResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCallbackAnswer {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub data: Option<Vec<u8>>,
}
impl crate::Identifiable for GetCallbackAnswer {
    const CONSTRUCTOR_ID: u32 = 0x3fa464c8;
}
impl crate::Serializable for GetCallbackAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.data.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.data { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetCallbackAnswer {
    type Return = crate::enums::messages::BotCallbackAnswer;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditMessage {
    pub invert_media: bool,
    pub welcome: bool,
    pub peer: Option<crate::enums::InputPeer>,
    pub receiver_id: crate::enums::InputUser,
    pub id: i32,
    pub message: Option<String>,
    pub media: Option<crate::enums::InputMedia>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub reply_markup: Option<crate::enums::ReplyMarkup>,
    pub rich_message: Option<crate::enums::InputRichMessage>,
}
impl crate::Identifiable for EditMessage {
    const CONSTRUCTOR_ID: u32 = 0xcf9c725b;
}
impl crate::Serializable for EditMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.invert_media { _flag_flags |= 1 << 5; }
        if self.welcome { _flag_flags |= 1 << 6; }
        if self.peer.is_some() { _flag_flags |= 1 << 7; }
        if self.message.is_some() { _flag_flags |= 1 << 0; }
        if self.media.is_some() { _flag_flags |= 1 << 3; }
        if self.entities.is_some() { _flag_flags |= 1 << 1; }
        if self.reply_markup.is_some() { _flag_flags |= 1 << 2; }
        if self.rich_message.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.peer { v.serialize(buf); }
        self.receiver_id.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.message { v.serialize(buf); }
        if let Some(ref v) = self.media { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.reply_markup { v.serialize(buf); }
        if let Some(ref v) = self.rich_message { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditMessage {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteWelcomeMessage {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
}
impl crate::Identifiable for DeleteWelcomeMessage {
    const CONSTRUCTOR_ID: u32 = 0xe882a9e1;
}
impl crate::Serializable for DeleteWelcomeMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteWelcomeMessage {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteAllWelcomeMessages {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for DeleteAllWelcomeMessages {
    const CONSTRUCTOR_ID: u32 = 0x734f9721;
}
impl crate::Serializable for DeleteAllWelcomeMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteAllWelcomeMessages {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetWelcomeMessages {
    pub peer: crate::enums::InputPeer,
    pub hash: i64,
}
impl crate::Identifiable for GetWelcomeMessages {
    const CONSTRUCTOR_ID: u32 = 0xdb9ac18d;
}
impl crate::Serializable for GetWelcomeMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetWelcomeMessages {
    type Return = crate::enums::ephemeral::WelcomeMessages;
}

