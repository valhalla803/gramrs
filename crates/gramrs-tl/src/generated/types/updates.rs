#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub pts: i32,
    pub qts: i32,
    pub date: i32,
    pub seq: i32,
    pub unread_count: i32,
}
impl crate::Identifiable for State {
    const CONSTRUCTOR_ID: u32 = 0xa56c2a3e;
}
impl crate::Serializable for State {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.pts.serialize(buf);
        self.qts.serialize(buf);
        self.date.serialize(buf);
        self.seq.serialize(buf);
        self.unread_count.serialize(buf);
    }
}
impl crate::Deserializable for State {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let pts = <i32>::deserialize(buf)?;
        let qts = <i32>::deserialize(buf)?;
        let date = <i32>::deserialize(buf)?;
        let seq = <i32>::deserialize(buf)?;
        let unread_count = <i32>::deserialize(buf)?;
        Ok(Self {
            pts,
            qts,
            date,
            seq,
            unread_count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DifferenceEmpty {
    pub date: i32,
    pub seq: i32,
}
impl crate::Identifiable for DifferenceEmpty {
    const CONSTRUCTOR_ID: u32 = 0x5d75a138;
}
impl crate::Serializable for DifferenceEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.date.serialize(buf);
        self.seq.serialize(buf);
    }
}
impl crate::Deserializable for DifferenceEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let date = <i32>::deserialize(buf)?;
        let seq = <i32>::deserialize(buf)?;
        Ok(Self {
            date,
            seq,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub topics: Option<Vec<crate::enums::ForumTopic>>,
    pub new_messages: Vec<crate::enums::Message>,
    pub new_encrypted_messages: Vec<crate::enums::EncryptedMessage>,
    pub other_updates: Vec<crate::enums::Update>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub state: crate::enums::updates::State,
}
impl crate::Identifiable for Difference {
    const CONSTRUCTOR_ID: u32 = 0xb78fca40;
}
impl crate::Serializable for Difference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.topics.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.topics { v.serialize(buf); }
        self.new_messages.serialize(buf);
        self.new_encrypted_messages.serialize(buf);
        self.other_updates.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        self.state.serialize(buf);
    }
}
impl crate::Deserializable for Difference {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let topics = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::ForumTopic>>::deserialize(buf)?) } else { None };
        let new_messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let new_encrypted_messages = <Vec<crate::enums::EncryptedMessage>>::deserialize(buf)?;
        let other_updates = <Vec<crate::enums::Update>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let state = <crate::enums::updates::State>::deserialize(buf)?;
        Ok(Self {
            topics,
            new_messages,
            new_encrypted_messages,
            other_updates,
            chats,
            users,
            state,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DifferenceSlice {
    pub topics: Option<Vec<crate::enums::ForumTopic>>,
    pub new_messages: Vec<crate::enums::Message>,
    pub new_encrypted_messages: Vec<crate::enums::EncryptedMessage>,
    pub other_updates: Vec<crate::enums::Update>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub intermediate_state: crate::enums::updates::State,
}
impl crate::Identifiable for DifferenceSlice {
    const CONSTRUCTOR_ID: u32 = 0x07c52f53;
}
impl crate::Serializable for DifferenceSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.topics.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.topics { v.serialize(buf); }
        self.new_messages.serialize(buf);
        self.new_encrypted_messages.serialize(buf);
        self.other_updates.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        self.intermediate_state.serialize(buf);
    }
}
impl crate::Deserializable for DifferenceSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let topics = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::ForumTopic>>::deserialize(buf)?) } else { None };
        let new_messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let new_encrypted_messages = <Vec<crate::enums::EncryptedMessage>>::deserialize(buf)?;
        let other_updates = <Vec<crate::enums::Update>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let intermediate_state = <crate::enums::updates::State>::deserialize(buf)?;
        Ok(Self {
            topics,
            new_messages,
            new_encrypted_messages,
            other_updates,
            chats,
            users,
            intermediate_state,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DifferenceTooLong {
    pub pts: i32,
}
impl crate::Identifiable for DifferenceTooLong {
    const CONSTRUCTOR_ID: u32 = 0x4afe8f6d;
}
impl crate::Serializable for DifferenceTooLong {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.pts.serialize(buf);
    }
}
impl crate::Deserializable for DifferenceTooLong {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let pts = <i32>::deserialize(buf)?;
        Ok(Self {
            pts,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelDifferenceEmpty {
    pub r#final: bool,
    pub pts: i32,
    pub timeout: Option<i32>,
}
impl crate::Identifiable for ChannelDifferenceEmpty {
    const CONSTRUCTOR_ID: u32 = 0x3e11affb;
}
impl crate::Serializable for ChannelDifferenceEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.r#final { _flag_flags |= 1 << 0; }
        if self.timeout.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.pts.serialize(buf);
        if let Some(ref v) = self.timeout { v.serialize(buf); }
    }
}
impl crate::Deserializable for ChannelDifferenceEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let r#final = (_flag_flags & (1 << 0)) != 0;
        let pts = <i32>::deserialize(buf)?;
        let timeout = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            r#final,
            pts,
            timeout,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelDifferenceTooLong {
    pub r#final: bool,
    pub timeout: Option<i32>,
    pub topics: Option<Vec<crate::enums::ForumTopic>>,
    pub dialog: crate::enums::Dialog,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChannelDifferenceTooLong {
    const CONSTRUCTOR_ID: u32 = 0x15b37781;
}
impl crate::Serializable for ChannelDifferenceTooLong {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.r#final { _flag_flags |= 1 << 0; }
        if self.timeout.is_some() { _flag_flags |= 1 << 1; }
        if self.topics.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.timeout { v.serialize(buf); }
        if let Some(ref v) = self.topics { v.serialize(buf); }
        self.dialog.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChannelDifferenceTooLong {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let r#final = (_flag_flags & (1 << 0)) != 0;
        let timeout = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let topics = if (_flag_flags & (1 << 2)) != 0 { Some(<Vec<crate::enums::ForumTopic>>::deserialize(buf)?) } else { None };
        let dialog = <crate::enums::Dialog>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            r#final,
            timeout,
            topics,
            dialog,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelDifference {
    pub r#final: bool,
    pub pts: i32,
    pub timeout: Option<i32>,
    pub topics: Option<Vec<crate::enums::ForumTopic>>,
    pub new_messages: Vec<crate::enums::Message>,
    pub other_updates: Vec<crate::enums::Update>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChannelDifference {
    const CONSTRUCTOR_ID: u32 = 0xd29de13d;
}
impl crate::Serializable for ChannelDifference {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.r#final { _flag_flags |= 1 << 0; }
        if self.timeout.is_some() { _flag_flags |= 1 << 1; }
        if self.topics.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.pts.serialize(buf);
        if let Some(ref v) = self.timeout { v.serialize(buf); }
        if let Some(ref v) = self.topics { v.serialize(buf); }
        self.new_messages.serialize(buf);
        self.other_updates.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChannelDifference {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let r#final = (_flag_flags & (1 << 0)) != 0;
        let pts = <i32>::deserialize(buf)?;
        let timeout = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let topics = if (_flag_flags & (1 << 2)) != 0 { Some(<Vec<crate::enums::ForumTopic>>::deserialize(buf)?) } else { None };
        let new_messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let other_updates = <Vec<crate::enums::Update>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            r#final,
            pts,
            timeout,
            topics,
            new_messages,
            other_updates,
            chats,
            users,
        })
    }
}

