#[derive(Clone, Debug, PartialEq)]
pub struct FeedMessagesNotModified {
    pub settings: crate::enums::FeedSettings,
}
impl crate::Identifiable for FeedMessagesNotModified {
    const CONSTRUCTOR_ID: u32 = 0xc7a196e2;
}
impl crate::Serializable for FeedMessagesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.settings.serialize(buf);
    }
}
impl crate::Deserializable for FeedMessagesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let settings = <crate::enums::FeedSettings>::deserialize(buf)?;
        Ok(Self {
            settings,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeedMessages {
    pub settings: crate::enums::FeedSettings,
    pub max_position: Option<crate::enums::FeedPosition>,
    pub min_position: Option<crate::enums::FeedPosition>,
    pub read_max_position: Option<crate::enums::FeedPosition>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for FeedMessages {
    const CONSTRUCTOR_ID: u32 = 0xb5704d14;
}
impl crate::Serializable for FeedMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.max_position.is_some() { _flag_flags |= 1 << 0; }
        if self.min_position.is_some() { _flag_flags |= 1 << 1; }
        if self.read_max_position.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.settings.serialize(buf);
        if let Some(ref v) = self.max_position { v.serialize(buf); }
        if let Some(ref v) = self.min_position { v.serialize(buf); }
        if let Some(ref v) = self.read_max_position { v.serialize(buf); }
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for FeedMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let settings = <crate::enums::FeedSettings>::deserialize(buf)?;
        let max_position = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::FeedPosition>::deserialize(buf)?) } else { None };
        let min_position = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::FeedPosition>::deserialize(buf)?) } else { None };
        let read_max_position = if (_flag_flags & (1 << 2)) != 0 { Some(<crate::enums::FeedPosition>::deserialize(buf)?) } else { None };
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            settings,
            max_position,
            min_position,
            read_max_position,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForYouFeed {
    pub items: Vec<crate::enums::FeedItem>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub recommendation_id: Option<i64>,
}
impl crate::Identifiable for ForYouFeed {
    const CONSTRUCTOR_ID: u32 = 0xbea16ebd;
}
impl crate::Serializable for ForYouFeed {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.recommendation_id.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.items.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        if let Some(ref v) = self.recommendation_id { v.serialize(buf); }
    }
}
impl crate::Deserializable for ForYouFeed {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let items = <Vec<crate::enums::FeedItem>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let recommendation_id = if (_flag_flags & (1 << 0)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        Ok(Self {
            items,
            chats,
            users,
            recommendation_id,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterestCategory {
    pub id: i32,
    pub title: String,
    pub emoji: Option<String>,
    pub emoji_document_id: Option<i64>,
}
impl crate::Identifiable for InterestCategory {
    const CONSTRUCTOR_ID: u32 = 0x6c4666e3;
}
impl crate::Serializable for InterestCategory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.emoji.is_some() { _flag_flags |= 1 << 0; }
        if self.emoji_document_id.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.id.serialize(buf);
        self.title.serialize(buf);
        if let Some(ref v) = self.emoji { v.serialize(buf); }
        if let Some(ref v) = self.emoji_document_id { v.serialize(buf); }
    }
}
impl crate::Deserializable for InterestCategory {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let id = <i32>::deserialize(buf)?;
        let title = <String>::deserialize(buf)?;
        let emoji = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let emoji_document_id = if (_flag_flags & (1 << 1)) != 0 { Some(<i64>::deserialize(buf)?) } else { None };
        Ok(Self {
            id,
            title,
            emoji,
            emoji_document_id,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterestCategoriesNotModified {}
impl crate::Identifiable for InterestCategoriesNotModified {
    const CONSTRUCTOR_ID: u32 = 0x79cf2195;
}
impl crate::Serializable for InterestCategoriesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for InterestCategoriesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterestCategories {
    pub categories: Vec<crate::enums::feed::InterestCategory>,
    pub selected: Vec<i32>,
}
impl crate::Identifiable for InterestCategories {
    const CONSTRUCTOR_ID: u32 = 0xecb62fa0;
}
impl crate::Serializable for InterestCategories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.categories.serialize(buf);
        self.selected.serialize(buf);
    }
}
impl crate::Deserializable for InterestCategories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let categories = <Vec<crate::enums::feed::InterestCategory>>::deserialize(buf)?;
        let selected = <Vec<i32>>::deserialize(buf)?;
        Ok(Self {
            categories,
            selected,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HiddenChannel {
    pub peer: crate::enums::Peer,
    pub hidden_at: i32,
}
impl crate::Identifiable for HiddenChannel {
    const CONSTRUCTOR_ID: u32 = 0xb1e5b0c4;
}
impl crate::Serializable for HiddenChannel {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.hidden_at.serialize(buf);
    }
}
impl crate::Deserializable for HiddenChannel {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let peer = <crate::enums::Peer>::deserialize(buf)?;
        let hidden_at = <i32>::deserialize(buf)?;
        Ok(Self {
            peer,
            hidden_at,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HiddenChannels {
    pub count: i32,
    pub items: Vec<crate::enums::feed::HiddenChannel>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub next_offset: String,
}
impl crate::Identifiable for HiddenChannels {
    const CONSTRUCTOR_ID: u32 = 0x0a5c48fa;
}
impl crate::Serializable for HiddenChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.items.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        self.next_offset.serialize(buf);
    }
}
impl crate::Deserializable for HiddenChannels {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let items = <Vec<crate::enums::feed::HiddenChannel>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let next_offset = <String>::deserialize(buf)?;
        Ok(Self {
            count,
            items,
            chats,
            users,
            next_offset,
        })
    }
}

