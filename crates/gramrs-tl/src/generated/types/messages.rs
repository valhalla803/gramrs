#[derive(Clone, Debug, PartialEq)]
pub struct Dialogs {
    pub topics: Option<Vec<crate::enums::ForumTopic>>,
    pub dialogs: Vec<crate::enums::Dialog>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Dialogs {
    const CONSTRUCTOR_ID: u32 = 0x2dfdd993;
}
impl crate::Serializable for Dialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.topics.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.topics { v.serialize(buf); }
        self.dialogs.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Dialogs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let topics = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::ForumTopic>>::deserialize(buf)?) } else { None };
        let dialogs = <Vec<crate::enums::Dialog>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            topics,
            dialogs,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DialogsSlice {
    pub count: i32,
    pub topics: Option<Vec<crate::enums::ForumTopic>>,
    pub dialogs: Vec<crate::enums::Dialog>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for DialogsSlice {
    const CONSTRUCTOR_ID: u32 = 0xd1747044;
}
impl crate::Serializable for DialogsSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.topics.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        if let Some(ref v) = self.topics { v.serialize(buf); }
        self.dialogs.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for DialogsSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let topics = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::ForumTopic>>::deserialize(buf)?) } else { None };
        let dialogs = <Vec<crate::enums::Dialog>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            topics,
            dialogs,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DialogsNotModified {
    pub count: i32,
}
impl crate::Identifiable for DialogsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xf0e3e596;
}
impl crate::Serializable for DialogsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
    }
}
impl crate::Deserializable for DialogsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        Ok(Self {
            count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Messages {
    pub messages: Vec<crate::enums::Message>,
    pub topics: Vec<crate::enums::ForumTopic>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Messages {
    const CONSTRUCTOR_ID: u32 = 0x1d73e7ea;
}
impl crate::Serializable for Messages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.messages.serialize(buf);
        self.topics.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Messages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let topics = <Vec<crate::enums::ForumTopic>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            messages,
            topics,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessagesSlice {
    pub inexact: bool,
    pub count: i32,
    pub next_rate: Option<i32>,
    pub offset_id_offset: Option<i32>,
    pub search_flood: Option<crate::enums::SearchPostsFlood>,
    pub messages: Vec<crate::enums::Message>,
    pub topics: Vec<crate::enums::ForumTopic>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for MessagesSlice {
    const CONSTRUCTOR_ID: u32 = 0x5f206716;
}
impl crate::Serializable for MessagesSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.inexact { _flag_flags |= 1 << 1; }
        if self.next_rate.is_some() { _flag_flags |= 1 << 0; }
        if self.offset_id_offset.is_some() { _flag_flags |= 1 << 2; }
        if self.search_flood.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        if let Some(ref v) = self.next_rate { v.serialize(buf); }
        if let Some(ref v) = self.offset_id_offset { v.serialize(buf); }
        if let Some(ref v) = self.search_flood { v.serialize(buf); }
        self.messages.serialize(buf);
        self.topics.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for MessagesSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let inexact = (_flag_flags & (1 << 1)) != 0;
        let count = <i32>::deserialize(buf)?;
        let next_rate = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let offset_id_offset = if (_flag_flags & (1 << 2)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let search_flood = if (_flag_flags & (1 << 3)) != 0 { Some(<crate::enums::SearchPostsFlood>::deserialize(buf)?) } else { None };
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let topics = <Vec<crate::enums::ForumTopic>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            inexact,
            count,
            next_rate,
            offset_id_offset,
            search_flood,
            messages,
            topics,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelMessages {
    pub inexact: bool,
    pub pts: i32,
    pub count: i32,
    pub offset_id_offset: Option<i32>,
    pub messages: Vec<crate::enums::Message>,
    pub topics: Vec<crate::enums::ForumTopic>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChannelMessages {
    const CONSTRUCTOR_ID: u32 = 0xc776ba4e;
}
impl crate::Serializable for ChannelMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.inexact { _flag_flags |= 1 << 1; }
        if self.offset_id_offset.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.pts.serialize(buf);
        self.count.serialize(buf);
        if let Some(ref v) = self.offset_id_offset { v.serialize(buf); }
        self.messages.serialize(buf);
        self.topics.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChannelMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let inexact = (_flag_flags & (1 << 1)) != 0;
        let pts = <i32>::deserialize(buf)?;
        let count = <i32>::deserialize(buf)?;
        let offset_id_offset = if (_flag_flags & (1 << 2)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let topics = <Vec<crate::enums::ForumTopic>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            inexact,
            pts,
            count,
            offset_id_offset,
            messages,
            topics,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessagesNotModified {
    pub count: i32,
}
impl crate::Identifiable for MessagesNotModified {
    const CONSTRUCTOR_ID: u32 = 0x74535f21;
}
impl crate::Serializable for MessagesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
    }
}
impl crate::Deserializable for MessagesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        Ok(Self {
            count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chats {
    pub chats: Vec<crate::enums::Chat>,
}
impl crate::Identifiable for Chats {
    const CONSTRUCTOR_ID: u32 = 0x64ff9fd5;
}
impl crate::Serializable for Chats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.chats.serialize(buf);
    }
}
impl crate::Deserializable for Chats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        Ok(Self {
            chats,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatsSlice {
    pub count: i32,
    pub chats: Vec<crate::enums::Chat>,
}
impl crate::Identifiable for ChatsSlice {
    const CONSTRUCTOR_ID: u32 = 0x9cd81144;
}
impl crate::Serializable for ChatsSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.chats.serialize(buf);
    }
}
impl crate::Deserializable for ChatsSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        Ok(Self {
            count,
            chats,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatFull {
    pub full_chat: crate::enums::ChatFull,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChatFull {
    const CONSTRUCTOR_ID: u32 = 0xe5d7d19c;
}
impl crate::Serializable for ChatFull {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.full_chat.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChatFull {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let full_chat = <crate::enums::ChatFull>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            full_chat,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AffectedHistory {
    pub pts: i32,
    pub pts_count: i32,
    pub offset: i32,
}
impl crate::Identifiable for AffectedHistory {
    const CONSTRUCTOR_ID: u32 = 0xb45c69d1;
}
impl crate::Serializable for AffectedHistory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.pts.serialize(buf);
        self.pts_count.serialize(buf);
        self.offset.serialize(buf);
    }
}
impl crate::Deserializable for AffectedHistory {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let pts = <i32>::deserialize(buf)?;
        let pts_count = <i32>::deserialize(buf)?;
        let offset = <i32>::deserialize(buf)?;
        Ok(Self {
            pts,
            pts_count,
            offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DhConfigNotModified {
    pub random: Vec<u8>,
}
impl crate::Identifiable for DhConfigNotModified {
    const CONSTRUCTOR_ID: u32 = 0xc0e24635;
}
impl crate::Serializable for DhConfigNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.random.serialize(buf);
    }
}
impl crate::Deserializable for DhConfigNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let random = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            random,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DhConfig {
    pub g: i32,
    pub p: Vec<u8>,
    pub version: i32,
    pub random: Vec<u8>,
}
impl crate::Identifiable for DhConfig {
    const CONSTRUCTOR_ID: u32 = 0x2c221edd;
}
impl crate::Serializable for DhConfig {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.g.serialize(buf);
        self.p.serialize(buf);
        self.version.serialize(buf);
        self.random.serialize(buf);
    }
}
impl crate::Deserializable for DhConfig {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let g = <i32>::deserialize(buf)?;
        let p = <Vec<u8>>::deserialize(buf)?;
        let version = <i32>::deserialize(buf)?;
        let random = <Vec<u8>>::deserialize(buf)?;
        Ok(Self {
            g,
            p,
            version,
            random,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentEncryptedMessage {
    pub date: i32,
}
impl crate::Identifiable for SentEncryptedMessage {
    const CONSTRUCTOR_ID: u32 = 0x560f8935;
}
impl crate::Serializable for SentEncryptedMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.date.serialize(buf);
    }
}
impl crate::Deserializable for SentEncryptedMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let date = <i32>::deserialize(buf)?;
        Ok(Self {
            date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentEncryptedFile {
    pub date: i32,
    pub file: crate::enums::EncryptedFile,
}
impl crate::Identifiable for SentEncryptedFile {
    const CONSTRUCTOR_ID: u32 = 0x9493ff32;
}
impl crate::Serializable for SentEncryptedFile {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.date.serialize(buf);
        self.file.serialize(buf);
    }
}
impl crate::Deserializable for SentEncryptedFile {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let date = <i32>::deserialize(buf)?;
        let file = <crate::enums::EncryptedFile>::deserialize(buf)?;
        Ok(Self {
            date,
            file,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StickersNotModified {}
impl crate::Identifiable for StickersNotModified {
    const CONSTRUCTOR_ID: u32 = 0xf1749a22;
}
impl crate::Serializable for StickersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for StickersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stickers {
    pub hash: i64,
    pub stickers: Vec<crate::enums::Document>,
}
impl crate::Identifiable for Stickers {
    const CONSTRUCTOR_ID: u32 = 0x30a6ec7e;
}
impl crate::Serializable for Stickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.stickers.serialize(buf);
    }
}
impl crate::Deserializable for Stickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let stickers = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            hash,
            stickers,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AllStickersNotModified {}
impl crate::Identifiable for AllStickersNotModified {
    const CONSTRUCTOR_ID: u32 = 0xe86602c3;
}
impl crate::Serializable for AllStickersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for AllStickersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AllStickers {
    pub hash: i64,
    pub sets: Vec<crate::enums::StickerSet>,
}
impl crate::Identifiable for AllStickers {
    const CONSTRUCTOR_ID: u32 = 0xcdbbcebb;
}
impl crate::Serializable for AllStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.sets.serialize(buf);
    }
}
impl crate::Deserializable for AllStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let sets = <Vec<crate::enums::StickerSet>>::deserialize(buf)?;
        Ok(Self {
            hash,
            sets,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AffectedMessages {
    pub pts: i32,
    pub pts_count: i32,
}
impl crate::Identifiable for AffectedMessages {
    const CONSTRUCTOR_ID: u32 = 0x84d19185;
}
impl crate::Serializable for AffectedMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.pts.serialize(buf);
        self.pts_count.serialize(buf);
    }
}
impl crate::Deserializable for AffectedMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let pts = <i32>::deserialize(buf)?;
        let pts_count = <i32>::deserialize(buf)?;
        Ok(Self {
            pts,
            pts_count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StickerSet {
    pub set: crate::enums::StickerSet,
    pub packs: Vec<crate::enums::StickerPack>,
    pub keywords: Vec<crate::enums::StickerKeyword>,
    pub documents: Vec<crate::enums::Document>,
}
impl crate::Identifiable for StickerSet {
    const CONSTRUCTOR_ID: u32 = 0x6e153f16;
}
impl crate::Serializable for StickerSet {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.set.serialize(buf);
        self.packs.serialize(buf);
        self.keywords.serialize(buf);
        self.documents.serialize(buf);
    }
}
impl crate::Deserializable for StickerSet {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let set = <crate::enums::StickerSet>::deserialize(buf)?;
        let packs = <Vec<crate::enums::StickerPack>>::deserialize(buf)?;
        let keywords = <Vec<crate::enums::StickerKeyword>>::deserialize(buf)?;
        let documents = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            set,
            packs,
            keywords,
            documents,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StickerSetNotModified {}
impl crate::Identifiable for StickerSetNotModified {
    const CONSTRUCTOR_ID: u32 = 0xd3f924eb;
}
impl crate::Serializable for StickerSetNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for StickerSetNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedGifsNotModified {}
impl crate::Identifiable for SavedGifsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xe8025ca2;
}
impl crate::Serializable for SavedGifsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SavedGifsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedGifs {
    pub hash: i64,
    pub gifs: Vec<crate::enums::Document>,
}
impl crate::Identifiable for SavedGifs {
    const CONSTRUCTOR_ID: u32 = 0x84a02a0d;
}
impl crate::Serializable for SavedGifs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.gifs.serialize(buf);
    }
}
impl crate::Deserializable for SavedGifs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let gifs = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            hash,
            gifs,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotResults {
    pub gallery: bool,
    pub query_id: i64,
    pub next_offset: Option<String>,
    pub switch_pm: Option<crate::enums::InlineBotSwitchPM>,
    pub switch_webview: Option<crate::enums::InlineBotWebView>,
    pub results: Vec<crate::enums::BotInlineResult>,
    pub cache_time: i32,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for BotResults {
    const CONSTRUCTOR_ID: u32 = 0xe021f2f6;
}
impl crate::Serializable for BotResults {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.gallery { _flag_flags |= 1 << 0; }
        if self.next_offset.is_some() { _flag_flags |= 1 << 1; }
        if self.switch_pm.is_some() { _flag_flags |= 1 << 2; }
        if self.switch_webview.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.query_id.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        if let Some(ref v) = self.switch_pm { v.serialize(buf); }
        if let Some(ref v) = self.switch_webview { v.serialize(buf); }
        self.results.serialize(buf);
        self.cache_time.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for BotResults {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let gallery = (_flag_flags & (1 << 0)) != 0;
        let query_id = <i64>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 1)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let switch_pm = if (_flag_flags & (1 << 2)) != 0 { Some(<crate::enums::InlineBotSwitchPM>::deserialize(buf)?) } else { None };
        let switch_webview = if (_flag_flags & (1 << 3)) != 0 { Some(<crate::enums::InlineBotWebView>::deserialize(buf)?) } else { None };
        let results = <Vec<crate::enums::BotInlineResult>>::deserialize(buf)?;
        let cache_time = <i32>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            gallery,
            query_id,
            next_offset,
            switch_pm,
            switch_webview,
            results,
            cache_time,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotCallbackAnswer {
    pub alert: bool,
    pub has_url: bool,
    pub native_ui: bool,
    pub message: Option<String>,
    pub url: Option<String>,
    pub cache_time: i32,
}
impl crate::Identifiable for BotCallbackAnswer {
    const CONSTRUCTOR_ID: u32 = 0x36585ea4;
}
impl crate::Serializable for BotCallbackAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.alert { _flag_flags |= 1 << 1; }
        if self.has_url { _flag_flags |= 1 << 3; }
        if self.native_ui { _flag_flags |= 1 << 4; }
        if self.message.is_some() { _flag_flags |= 1 << 0; }
        if self.url.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.message { v.serialize(buf); }
        if let Some(ref v) = self.url { v.serialize(buf); }
        self.cache_time.serialize(buf);
    }
}
impl crate::Deserializable for BotCallbackAnswer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let alert = (_flag_flags & (1 << 1)) != 0;
        let has_url = (_flag_flags & (1 << 3)) != 0;
        let native_ui = (_flag_flags & (1 << 4)) != 0;
        let message = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let url = if (_flag_flags & (1 << 2)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let cache_time = <i32>::deserialize(buf)?;
        Ok(Self {
            alert,
            has_url,
            native_ui,
            message,
            url,
            cache_time,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessageEditData {
    pub caption: bool,
}
impl crate::Identifiable for MessageEditData {
    const CONSTRUCTOR_ID: u32 = 0x26b5dde6;
}
impl crate::Serializable for MessageEditData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.caption { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::Deserializable for MessageEditData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let caption = (_flag_flags & (1 << 0)) != 0;
        Ok(Self {
            caption,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerDialogs {
    pub topics: Option<Vec<crate::enums::ForumTopic>>,
    pub dialogs: Vec<crate::enums::Dialog>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub state: crate::enums::updates::State,
}
impl crate::Identifiable for PeerDialogs {
    const CONSTRUCTOR_ID: u32 = 0xa749f3e5;
}
impl crate::Serializable for PeerDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.topics.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.topics { v.serialize(buf); }
        self.dialogs.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        self.state.serialize(buf);
    }
}
impl crate::Deserializable for PeerDialogs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let topics = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<crate::enums::ForumTopic>>::deserialize(buf)?) } else { None };
        let dialogs = <Vec<crate::enums::Dialog>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let state = <crate::enums::updates::State>::deserialize(buf)?;
        Ok(Self {
            topics,
            dialogs,
            messages,
            chats,
            users,
            state,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeaturedStickersNotModified {
    pub count: i32,
}
impl crate::Identifiable for FeaturedStickersNotModified {
    const CONSTRUCTOR_ID: u32 = 0xc6dc0c66;
}
impl crate::Serializable for FeaturedStickersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
    }
}
impl crate::Deserializable for FeaturedStickersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        Ok(Self {
            count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeaturedStickers {
    pub premium: bool,
    pub hash: i64,
    pub count: i32,
    pub sets: Vec<crate::enums::StickerSetCovered>,
    pub unread: Vec<i64>,
}
impl crate::Identifiable for FeaturedStickers {
    const CONSTRUCTOR_ID: u32 = 0xbe382906;
}
impl crate::Serializable for FeaturedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.premium { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.hash.serialize(buf);
        self.count.serialize(buf);
        self.sets.serialize(buf);
        self.unread.serialize(buf);
    }
}
impl crate::Deserializable for FeaturedStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let premium = (_flag_flags & (1 << 0)) != 0;
        let hash = <i64>::deserialize(buf)?;
        let count = <i32>::deserialize(buf)?;
        let sets = <Vec<crate::enums::StickerSetCovered>>::deserialize(buf)?;
        let unread = <Vec<i64>>::deserialize(buf)?;
        Ok(Self {
            premium,
            hash,
            count,
            sets,
            unread,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentStickersNotModified {}
impl crate::Identifiable for RecentStickersNotModified {
    const CONSTRUCTOR_ID: u32 = 0x0b17f890;
}
impl crate::Serializable for RecentStickersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for RecentStickersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentStickers {
    pub hash: i64,
    pub packs: Vec<crate::enums::StickerPack>,
    pub stickers: Vec<crate::enums::Document>,
    pub dates: Vec<i32>,
}
impl crate::Identifiable for RecentStickers {
    const CONSTRUCTOR_ID: u32 = 0x88d37c56;
}
impl crate::Serializable for RecentStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.packs.serialize(buf);
        self.stickers.serialize(buf);
        self.dates.serialize(buf);
    }
}
impl crate::Deserializable for RecentStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let packs = <Vec<crate::enums::StickerPack>>::deserialize(buf)?;
        let stickers = <Vec<crate::enums::Document>>::deserialize(buf)?;
        let dates = <Vec<i32>>::deserialize(buf)?;
        Ok(Self {
            hash,
            packs,
            stickers,
            dates,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArchivedStickers {
    pub count: i32,
    pub sets: Vec<crate::enums::StickerSetCovered>,
}
impl crate::Identifiable for ArchivedStickers {
    const CONSTRUCTOR_ID: u32 = 0x4fcba9c8;
}
impl crate::Serializable for ArchivedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.sets.serialize(buf);
    }
}
impl crate::Deserializable for ArchivedStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let sets = <Vec<crate::enums::StickerSetCovered>>::deserialize(buf)?;
        Ok(Self {
            count,
            sets,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StickerSetInstallResultSuccess {}
impl crate::Identifiable for StickerSetInstallResultSuccess {
    const CONSTRUCTOR_ID: u32 = 0x38641628;
}
impl crate::Serializable for StickerSetInstallResultSuccess {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for StickerSetInstallResultSuccess {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StickerSetInstallResultArchive {
    pub sets: Vec<crate::enums::StickerSetCovered>,
}
impl crate::Identifiable for StickerSetInstallResultArchive {
    const CONSTRUCTOR_ID: u32 = 0x35e410a8;
}
impl crate::Serializable for StickerSetInstallResultArchive {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.sets.serialize(buf);
    }
}
impl crate::Deserializable for StickerSetInstallResultArchive {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let sets = <Vec<crate::enums::StickerSetCovered>>::deserialize(buf)?;
        Ok(Self {
            sets,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HighScores {
    pub scores: Vec<crate::enums::HighScore>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for HighScores {
    const CONSTRUCTOR_ID: u32 = 0x9a3bfd99;
}
impl crate::Serializable for HighScores {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.scores.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for HighScores {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let scores = <Vec<crate::enums::HighScore>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            scores,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FavedStickersNotModified {}
impl crate::Identifiable for FavedStickersNotModified {
    const CONSTRUCTOR_ID: u32 = 0x9e8fa6d3;
}
impl crate::Serializable for FavedStickersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FavedStickersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FavedStickers {
    pub hash: i64,
    pub packs: Vec<crate::enums::StickerPack>,
    pub stickers: Vec<crate::enums::Document>,
}
impl crate::Identifiable for FavedStickers {
    const CONSTRUCTOR_ID: u32 = 0x2cb51097;
}
impl crate::Serializable for FavedStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.packs.serialize(buf);
        self.stickers.serialize(buf);
    }
}
impl crate::Deserializable for FavedStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let packs = <Vec<crate::enums::StickerPack>>::deserialize(buf)?;
        let stickers = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            hash,
            packs,
            stickers,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundStickerSetsNotModified {}
impl crate::Identifiable for FoundStickerSetsNotModified {
    const CONSTRUCTOR_ID: u32 = 0x0d54b65d;
}
impl crate::Serializable for FoundStickerSetsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for FoundStickerSetsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundStickerSets {
    pub hash: i64,
    pub sets: Vec<crate::enums::StickerSetCovered>,
}
impl crate::Identifiable for FoundStickerSets {
    const CONSTRUCTOR_ID: u32 = 0x8af09dd2;
}
impl crate::Serializable for FoundStickerSets {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.sets.serialize(buf);
    }
}
impl crate::Deserializable for FoundStickerSets {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let sets = <Vec<crate::enums::StickerSetCovered>>::deserialize(buf)?;
        Ok(Self {
            hash,
            sets,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchCounter {
    pub inexact: bool,
    pub filter: crate::enums::MessagesFilter,
    pub count: i32,
}
impl crate::Identifiable for SearchCounter {
    const CONSTRUCTOR_ID: u32 = 0xe844ebff;
}
impl crate::Serializable for SearchCounter {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.inexact { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.filter.serialize(buf);
        self.count.serialize(buf);
    }
}
impl crate::Deserializable for SearchCounter {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let inexact = (_flag_flags & (1 << 1)) != 0;
        let filter = <crate::enums::MessagesFilter>::deserialize(buf)?;
        let count = <i32>::deserialize(buf)?;
        Ok(Self {
            inexact,
            filter,
            count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InactiveChats {
    pub dates: Vec<i32>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for InactiveChats {
    const CONSTRUCTOR_ID: u32 = 0xa927fec5;
}
impl crate::Serializable for InactiveChats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.dates.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for InactiveChats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let dates = <Vec<i32>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            dates,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VotesList {
    pub count: i32,
    pub votes: Vec<crate::enums::MessagePeerVote>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub next_offset: Option<String>,
}
impl crate::Identifiable for VotesList {
    const CONSTRUCTOR_ID: u32 = 0x4899484e;
}
impl crate::Serializable for VotesList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.votes.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
    }
}
impl crate::Deserializable for VotesList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let votes = <Vec<crate::enums::MessagePeerVote>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            count,
            votes,
            chats,
            users,
            next_offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessageViews {
    pub views: Vec<crate::enums::MessageViews>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for MessageViews {
    const CONSTRUCTOR_ID: u32 = 0xb6c4f543;
}
impl crate::Serializable for MessageViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.views.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for MessageViews {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let views = <Vec<crate::enums::MessageViews>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            views,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiscussionMessage {
    pub messages: Vec<crate::enums::Message>,
    pub max_id: Option<i32>,
    pub read_inbox_max_id: Option<i32>,
    pub read_outbox_max_id: Option<i32>,
    pub unread_count: i32,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for DiscussionMessage {
    const CONSTRUCTOR_ID: u32 = 0xa6341782;
}
impl crate::Serializable for DiscussionMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.max_id.is_some() { _flag_flags |= 1 << 0; }
        if self.read_inbox_max_id.is_some() { _flag_flags |= 1 << 1; }
        if self.read_outbox_max_id.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.messages.serialize(buf);
        if let Some(ref v) = self.max_id { v.serialize(buf); }
        if let Some(ref v) = self.read_inbox_max_id { v.serialize(buf); }
        if let Some(ref v) = self.read_outbox_max_id { v.serialize(buf); }
        self.unread_count.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for DiscussionMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let max_id = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let read_inbox_max_id = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let read_outbox_max_id = if (_flag_flags & (1 << 2)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let unread_count = <i32>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            messages,
            max_id,
            read_inbox_max_id,
            read_outbox_max_id,
            unread_count,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryImport {
    pub id: i64,
}
impl crate::Identifiable for HistoryImport {
    const CONSTRUCTOR_ID: u32 = 0x1662af0b;
}
impl crate::Serializable for HistoryImport {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::Deserializable for HistoryImport {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = <i64>::deserialize(buf)?;
        Ok(Self {
            id,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryImportParsed {
    pub pm: bool,
    pub group: bool,
    pub title: Option<String>,
}
impl crate::Identifiable for HistoryImportParsed {
    const CONSTRUCTOR_ID: u32 = 0x5e0fb7b9;
}
impl crate::Serializable for HistoryImportParsed {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pm { _flag_flags |= 1 << 0; }
        if self.group { _flag_flags |= 1 << 1; }
        if self.title.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
    }
}
impl crate::Deserializable for HistoryImportParsed {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let pm = (_flag_flags & (1 << 0)) != 0;
        let group = (_flag_flags & (1 << 1)) != 0;
        let title = if (_flag_flags & (1 << 2)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            pm,
            group,
            title,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AffectedFoundMessages {
    pub pts: i32,
    pub pts_count: i32,
    pub offset: i32,
    pub messages: Vec<i32>,
}
impl crate::Identifiable for AffectedFoundMessages {
    const CONSTRUCTOR_ID: u32 = 0xef8d3e6c;
}
impl crate::Serializable for AffectedFoundMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.pts.serialize(buf);
        self.pts_count.serialize(buf);
        self.offset.serialize(buf);
        self.messages.serialize(buf);
    }
}
impl crate::Deserializable for AffectedFoundMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let pts = <i32>::deserialize(buf)?;
        let pts_count = <i32>::deserialize(buf)?;
        let offset = <i32>::deserialize(buf)?;
        let messages = <Vec<i32>>::deserialize(buf)?;
        Ok(Self {
            pts,
            pts_count,
            offset,
            messages,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedChatInvites {
    pub count: i32,
    pub invites: Vec<crate::enums::ExportedChatInvite>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ExportedChatInvites {
    const CONSTRUCTOR_ID: u32 = 0xbdc62dcc;
}
impl crate::Serializable for ExportedChatInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.invites.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ExportedChatInvites {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let invites = <Vec<crate::enums::ExportedChatInvite>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            invites,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedChatInvite {
    pub invite: crate::enums::ExportedChatInvite,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ExportedChatInvite {
    const CONSTRUCTOR_ID: u32 = 0x1871be50;
}
impl crate::Serializable for ExportedChatInvite {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.invite.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ExportedChatInvite {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let invite = <crate::enums::ExportedChatInvite>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            invite,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportedChatInviteReplaced {
    pub invite: crate::enums::ExportedChatInvite,
    pub new_invite: crate::enums::ExportedChatInvite,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ExportedChatInviteReplaced {
    const CONSTRUCTOR_ID: u32 = 0x222600ef;
}
impl crate::Serializable for ExportedChatInviteReplaced {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.invite.serialize(buf);
        self.new_invite.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ExportedChatInviteReplaced {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let invite = <crate::enums::ExportedChatInvite>::deserialize(buf)?;
        let new_invite = <crate::enums::ExportedChatInvite>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            invite,
            new_invite,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatInviteImporters {
    pub count: i32,
    pub importers: Vec<crate::enums::ChatInviteImporter>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChatInviteImporters {
    const CONSTRUCTOR_ID: u32 = 0x81b6b00a;
}
impl crate::Serializable for ChatInviteImporters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.importers.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChatInviteImporters {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let importers = <Vec<crate::enums::ChatInviteImporter>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            importers,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatAdminsWithInvites {
    pub admins: Vec<crate::enums::ChatAdminWithInvites>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChatAdminsWithInvites {
    const CONSTRUCTOR_ID: u32 = 0xb69b72d7;
}
impl crate::Serializable for ChatAdminsWithInvites {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.admins.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChatAdminsWithInvites {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let admins = <Vec<crate::enums::ChatAdminWithInvites>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            admins,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckedHistoryImportPeer {
    pub confirm_text: String,
}
impl crate::Identifiable for CheckedHistoryImportPeer {
    const CONSTRUCTOR_ID: u32 = 0xa24de717;
}
impl crate::Serializable for CheckedHistoryImportPeer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.confirm_text.serialize(buf);
    }
}
impl crate::Deserializable for CheckedHistoryImportPeer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let confirm_text = <String>::deserialize(buf)?;
        Ok(Self {
            confirm_text,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SponsoredMessages {
    pub posts_between: Option<i32>,
    pub start_delay: Option<i32>,
    pub between_delay: Option<i32>,
    pub first_after_posts: Option<i32>,
    pub messages: Vec<crate::enums::SponsoredMessage>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for SponsoredMessages {
    const CONSTRUCTOR_ID: u32 = 0x9aa4ce9f;
}
impl crate::Serializable for SponsoredMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.posts_between.is_some() { _flag_flags |= 1 << 0; }
        if self.start_delay.is_some() { _flag_flags |= 1 << 1; }
        if self.between_delay.is_some() { _flag_flags |= 1 << 2; }
        if self.first_after_posts.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.posts_between { v.serialize(buf); }
        if let Some(ref v) = self.start_delay { v.serialize(buf); }
        if let Some(ref v) = self.between_delay { v.serialize(buf); }
        if let Some(ref v) = self.first_after_posts { v.serialize(buf); }
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for SponsoredMessages {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let posts_between = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let start_delay = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let between_delay = if (_flag_flags & (1 << 2)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let first_after_posts = if (_flag_flags & (1 << 3)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let messages = <Vec<crate::enums::SponsoredMessage>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            posts_between,
            start_delay,
            between_delay,
            first_after_posts,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SponsoredMessagesEmpty {}
impl crate::Identifiable for SponsoredMessagesEmpty {
    const CONSTRUCTOR_ID: u32 = 0x1839490f;
}
impl crate::Serializable for SponsoredMessagesEmpty {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SponsoredMessagesEmpty {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchResultsCalendar {
    pub inexact: bool,
    pub count: i32,
    pub min_date: i32,
    pub min_msg_id: i32,
    pub offset_id_offset: Option<i32>,
    pub periods: Vec<crate::enums::SearchResultsCalendarPeriod>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for SearchResultsCalendar {
    const CONSTRUCTOR_ID: u32 = 0x147ee23c;
}
impl crate::Serializable for SearchResultsCalendar {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.inexact { _flag_flags |= 1 << 0; }
        if self.offset_id_offset.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.min_date.serialize(buf);
        self.min_msg_id.serialize(buf);
        if let Some(ref v) = self.offset_id_offset { v.serialize(buf); }
        self.periods.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for SearchResultsCalendar {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let inexact = (_flag_flags & (1 << 0)) != 0;
        let count = <i32>::deserialize(buf)?;
        let min_date = <i32>::deserialize(buf)?;
        let min_msg_id = <i32>::deserialize(buf)?;
        let offset_id_offset = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let periods = <Vec<crate::enums::SearchResultsCalendarPeriod>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            inexact,
            count,
            min_date,
            min_msg_id,
            offset_id_offset,
            periods,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchResultsPositions {
    pub count: i32,
    pub positions: Vec<crate::enums::SearchResultsPosition>,
}
impl crate::Identifiable for SearchResultsPositions {
    const CONSTRUCTOR_ID: u32 = 0x53b22baf;
}
impl crate::Serializable for SearchResultsPositions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.positions.serialize(buf);
    }
}
impl crate::Deserializable for SearchResultsPositions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let positions = <Vec<crate::enums::SearchResultsPosition>>::deserialize(buf)?;
        Ok(Self {
            count,
            positions,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerSettings {
    pub settings: crate::enums::PeerSettings,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PeerSettings {
    const CONSTRUCTOR_ID: u32 = 0x6880b94d;
}
impl crate::Serializable for PeerSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.settings.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PeerSettings {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let settings = <crate::enums::PeerSettings>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            settings,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessageReactionsList {
    pub count: i32,
    pub reactions: Vec<crate::enums::MessagePeerReaction>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub next_offset: Option<String>,
}
impl crate::Identifiable for MessageReactionsList {
    const CONSTRUCTOR_ID: u32 = 0x31bd492d;
}
impl crate::Serializable for MessageReactionsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.reactions.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
    }
}
impl crate::Deserializable for MessageReactionsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let reactions = <Vec<crate::enums::MessagePeerReaction>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            count,
            reactions,
            chats,
            users,
            next_offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AvailableReactionsNotModified {}
impl crate::Identifiable for AvailableReactionsNotModified {
    const CONSTRUCTOR_ID: u32 = 0x9f071957;
}
impl crate::Serializable for AvailableReactionsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for AvailableReactionsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AvailableReactions {
    pub hash: i32,
    pub reactions: Vec<crate::enums::AvailableReaction>,
}
impl crate::Identifiable for AvailableReactions {
    const CONSTRUCTOR_ID: u32 = 0x768e3aad;
}
impl crate::Serializable for AvailableReactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.reactions.serialize(buf);
    }
}
impl crate::Deserializable for AvailableReactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i32>::deserialize(buf)?;
        let reactions = <Vec<crate::enums::AvailableReaction>>::deserialize(buf)?;
        Ok(Self {
            hash,
            reactions,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranscribedAudio {
    pub pending: bool,
    pub transcription_id: i64,
    pub text: String,
    pub trial_remains_num: Option<i32>,
    pub trial_remains_until_date: Option<i32>,
}
impl crate::Identifiable for TranscribedAudio {
    const CONSTRUCTOR_ID: u32 = 0xcfb9d957;
}
impl crate::Serializable for TranscribedAudio {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pending { _flag_flags |= 1 << 0; }
        if self.trial_remains_num.is_some() { _flag_flags |= 1 << 1; }
        if self.trial_remains_until_date.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.transcription_id.serialize(buf);
        self.text.serialize(buf);
        if let Some(ref v) = self.trial_remains_num { v.serialize(buf); }
        if let Some(ref v) = self.trial_remains_until_date { v.serialize(buf); }
    }
}
impl crate::Deserializable for TranscribedAudio {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let pending = (_flag_flags & (1 << 0)) != 0;
        let transcription_id = <i64>::deserialize(buf)?;
        let text = <String>::deserialize(buf)?;
        let trial_remains_num = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let trial_remains_until_date = if (_flag_flags & (1 << 1)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            pending,
            transcription_id,
            text,
            trial_remains_num,
            trial_remains_until_date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReactionsNotModified {}
impl crate::Identifiable for ReactionsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xb06fdbdf;
}
impl crate::Serializable for ReactionsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for ReactionsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reactions {
    pub hash: i64,
    pub reactions: Vec<crate::enums::Reaction>,
}
impl crate::Identifiable for Reactions {
    const CONSTRUCTOR_ID: u32 = 0xeafdf716;
}
impl crate::Serializable for Reactions {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.reactions.serialize(buf);
    }
}
impl crate::Deserializable for Reactions {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let reactions = <Vec<crate::enums::Reaction>>::deserialize(buf)?;
        Ok(Self {
            hash,
            reactions,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ForumTopics {
    pub order_by_create_date: bool,
    pub top_icons: Option<Vec<i64>>,
    pub count: i32,
    pub topics: Vec<crate::enums::ForumTopic>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub pts: i32,
}
impl crate::Identifiable for ForumTopics {
    const CONSTRUCTOR_ID: u32 = 0xa9ce6e95;
}
impl crate::Serializable for ForumTopics {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.order_by_create_date { _flag_flags |= 1 << 0; }
        if self.top_icons.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.top_icons { v.serialize(buf); }
        self.count.serialize(buf);
        self.topics.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        self.pts.serialize(buf);
    }
}
impl crate::Deserializable for ForumTopics {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let order_by_create_date = (_flag_flags & (1 << 0)) != 0;
        let top_icons = if (_flag_flags & (1 << 1)) != 0 { Some(<Vec<i64>>::deserialize(buf)?) } else { None };
        let count = <i32>::deserialize(buf)?;
        let topics = <Vec<crate::enums::ForumTopic>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let pts = <i32>::deserialize(buf)?;
        Ok(Self {
            order_by_create_date,
            top_icons,
            count,
            topics,
            messages,
            chats,
            users,
            pts,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmojiGroupsNotModified {}
impl crate::Identifiable for EmojiGroupsNotModified {
    const CONSTRUCTOR_ID: u32 = 0x6fb4ad87;
}
impl crate::Serializable for EmojiGroupsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for EmojiGroupsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmojiGroups {
    pub hash: i32,
    pub groups: Vec<crate::enums::EmojiGroup>,
}
impl crate::Identifiable for EmojiGroups {
    const CONSTRUCTOR_ID: u32 = 0x881fb94b;
}
impl crate::Serializable for EmojiGroups {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.groups.serialize(buf);
    }
}
impl crate::Deserializable for EmojiGroups {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i32>::deserialize(buf)?;
        let groups = <Vec<crate::enums::EmojiGroup>>::deserialize(buf)?;
        Ok(Self {
            hash,
            groups,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranslateResult {
    pub result: Vec<crate::enums::TextWithEntities>,
}
impl crate::Identifiable for TranslateResult {
    const CONSTRUCTOR_ID: u32 = 0x33db32f8;
}
impl crate::Serializable for TranslateResult {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.result.serialize(buf);
    }
}
impl crate::Deserializable for TranslateResult {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let result = <Vec<crate::enums::TextWithEntities>>::deserialize(buf)?;
        Ok(Self {
            result,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotApp {
    pub inactive: bool,
    pub request_write_access: bool,
    pub has_settings: bool,
    pub app: crate::enums::BotApp,
}
impl crate::Identifiable for BotApp {
    const CONSTRUCTOR_ID: u32 = 0xeb50adf5;
}
impl crate::Serializable for BotApp {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.inactive { _flag_flags |= 1 << 0; }
        if self.request_write_access { _flag_flags |= 1 << 1; }
        if self.has_settings { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.app.serialize(buf);
    }
}
impl crate::Deserializable for BotApp {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let inactive = (_flag_flags & (1 << 0)) != 0;
        let request_write_access = (_flag_flags & (1 << 1)) != 0;
        let has_settings = (_flag_flags & (1 << 2)) != 0;
        let app = <crate::enums::BotApp>::deserialize(buf)?;
        Ok(Self {
            inactive,
            request_write_access,
            has_settings,
            app,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WebPage {
    pub webpage: crate::enums::WebPage,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for WebPage {
    const CONSTRUCTOR_ID: u32 = 0xfd5e12bd;
}
impl crate::Serializable for WebPage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.webpage.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for WebPage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let webpage = <crate::enums::WebPage>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            webpage,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedDialogs {
    pub dialogs: Vec<crate::enums::SavedDialog>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for SavedDialogs {
    const CONSTRUCTOR_ID: u32 = 0xf83ae221;
}
impl crate::Serializable for SavedDialogs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.dialogs.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for SavedDialogs {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let dialogs = <Vec<crate::enums::SavedDialog>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            dialogs,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedDialogsSlice {
    pub count: i32,
    pub dialogs: Vec<crate::enums::SavedDialog>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for SavedDialogsSlice {
    const CONSTRUCTOR_ID: u32 = 0x44ba9dd9;
}
impl crate::Serializable for SavedDialogsSlice {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.dialogs.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for SavedDialogsSlice {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let dialogs = <Vec<crate::enums::SavedDialog>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            dialogs,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedDialogsNotModified {
    pub count: i32,
}
impl crate::Identifiable for SavedDialogsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xc01f6fe8;
}
impl crate::Serializable for SavedDialogsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
    }
}
impl crate::Deserializable for SavedDialogsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        Ok(Self {
            count,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedReactionTagsNotModified {}
impl crate::Identifiable for SavedReactionTagsNotModified {
    const CONSTRUCTOR_ID: u32 = 0x889b59ef;
}
impl crate::Serializable for SavedReactionTagsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for SavedReactionTagsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedReactionTags {
    pub tags: Vec<crate::enums::SavedReactionTag>,
    pub hash: i64,
}
impl crate::Identifiable for SavedReactionTags {
    const CONSTRUCTOR_ID: u32 = 0x3259950a;
}
impl crate::Serializable for SavedReactionTags {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.tags.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::Deserializable for SavedReactionTags {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let tags = <Vec<crate::enums::SavedReactionTag>>::deserialize(buf)?;
        let hash = <i64>::deserialize(buf)?;
        Ok(Self {
            tags,
            hash,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuickReplies {
    pub quick_replies: Vec<crate::enums::QuickReply>,
    pub messages: Vec<crate::enums::Message>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for QuickReplies {
    const CONSTRUCTOR_ID: u32 = 0xc68d6695;
}
impl crate::Serializable for QuickReplies {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.quick_replies.serialize(buf);
        self.messages.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for QuickReplies {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let quick_replies = <Vec<crate::enums::QuickReply>>::deserialize(buf)?;
        let messages = <Vec<crate::enums::Message>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            quick_replies,
            messages,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuickRepliesNotModified {}
impl crate::Identifiable for QuickRepliesNotModified {
    const CONSTRUCTOR_ID: u32 = 0x5f91eb5b;
}
impl crate::Serializable for QuickRepliesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for QuickRepliesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DialogFilters {
    pub tags_enabled: bool,
    pub filters: Vec<crate::enums::DialogFilter>,
}
impl crate::Identifiable for DialogFilters {
    const CONSTRUCTOR_ID: u32 = 0x2ad93719;
}
impl crate::Serializable for DialogFilters {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.tags_enabled { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.filters.serialize(buf);
    }
}
impl crate::Deserializable for DialogFilters {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let tags_enabled = (_flag_flags & (1 << 0)) != 0;
        let filters = <Vec<crate::enums::DialogFilter>>::deserialize(buf)?;
        Ok(Self {
            tags_enabled,
            filters,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MyStickers {
    pub count: i32,
    pub sets: Vec<crate::enums::StickerSetCovered>,
}
impl crate::Identifiable for MyStickers {
    const CONSTRUCTOR_ID: u32 = 0xfaff629d;
}
impl crate::Serializable for MyStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count.serialize(buf);
        self.sets.serialize(buf);
    }
}
impl crate::Deserializable for MyStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count = <i32>::deserialize(buf)?;
        let sets = <Vec<crate::enums::StickerSetCovered>>::deserialize(buf)?;
        Ok(Self {
            count,
            sets,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InvitedUsers {
    pub updates: crate::enums::Updates,
    pub missing_invitees: Vec<crate::enums::MissingInvitee>,
}
impl crate::Identifiable for InvitedUsers {
    const CONSTRUCTOR_ID: u32 = 0x7f5defa6;
}
impl crate::Serializable for InvitedUsers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.updates.serialize(buf);
        self.missing_invitees.serialize(buf);
    }
}
impl crate::Deserializable for InvitedUsers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let updates = <crate::enums::Updates>::deserialize(buf)?;
        let missing_invitees = <Vec<crate::enums::MissingInvitee>>::deserialize(buf)?;
        Ok(Self {
            updates,
            missing_invitees,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AvailableEffectsNotModified {}
impl crate::Identifiable for AvailableEffectsNotModified {
    const CONSTRUCTOR_ID: u32 = 0xd1ed9a5b;
}
impl crate::Serializable for AvailableEffectsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for AvailableEffectsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AvailableEffects {
    pub hash: i32,
    pub effects: Vec<crate::enums::AvailableEffect>,
    pub documents: Vec<crate::enums::Document>,
}
impl crate::Identifiable for AvailableEffects {
    const CONSTRUCTOR_ID: u32 = 0xbddb616e;
}
impl crate::Serializable for AvailableEffects {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.effects.serialize(buf);
        self.documents.serialize(buf);
    }
}
impl crate::Deserializable for AvailableEffects {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i32>::deserialize(buf)?;
        let effects = <Vec<crate::enums::AvailableEffect>>::deserialize(buf)?;
        let documents = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            hash,
            effects,
            documents,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotPreparedInlineMessage {
    pub id: String,
    pub expire_date: i32,
}
impl crate::Identifiable for BotPreparedInlineMessage {
    const CONSTRUCTOR_ID: u32 = 0x8ecf0511;
}
impl crate::Serializable for BotPreparedInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
        self.expire_date.serialize(buf);
    }
}
impl crate::Deserializable for BotPreparedInlineMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let id = <String>::deserialize(buf)?;
        let expire_date = <i32>::deserialize(buf)?;
        Ok(Self {
            id,
            expire_date,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedInlineMessage {
    pub query_id: i64,
    pub result: crate::enums::BotInlineResult,
    pub peer_types: Vec<crate::enums::InlineQueryPeerType>,
    pub cache_time: i32,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PreparedInlineMessage {
    const CONSTRUCTOR_ID: u32 = 0xff57708d;
}
impl crate::Serializable for PreparedInlineMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.query_id.serialize(buf);
        self.result.serialize(buf);
        self.peer_types.serialize(buf);
        self.cache_time.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PreparedInlineMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let query_id = <i64>::deserialize(buf)?;
        let result = <crate::enums::BotInlineResult>::deserialize(buf)?;
        let peer_types = <Vec<crate::enums::InlineQueryPeerType>>::deserialize(buf)?;
        let cache_time = <i32>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            query_id,
            result,
            peer_types,
            cache_time,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundStickersNotModified {
    pub next_offset: Option<i32>,
}
impl crate::Identifiable for FoundStickersNotModified {
    const CONSTRUCTOR_ID: u32 = 0x6010c534;
}
impl crate::Serializable for FoundStickersNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
    }
}
impl crate::Deserializable for FoundStickersNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            next_offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundStickers {
    pub next_offset: Option<i32>,
    pub hash: i64,
    pub stickers: Vec<crate::enums::Document>,
}
impl crate::Identifiable for FoundStickers {
    const CONSTRUCTOR_ID: u32 = 0x82c9e290;
}
impl crate::Serializable for FoundStickers {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.hash.serialize(buf);
        self.stickers.serialize(buf);
    }
}
impl crate::Deserializable for FoundStickers {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let hash = <i64>::deserialize(buf)?;
        let stickers = <Vec<crate::enums::Document>>::deserialize(buf)?;
        Ok(Self {
            next_offset,
            hash,
            stickers,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WebPagePreview {
    pub media: crate::enums::MessageMedia,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for WebPagePreview {
    const CONSTRUCTOR_ID: u32 = 0x8c9a88ac;
}
impl crate::Serializable for WebPagePreview {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.media.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for WebPagePreview {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let media = <crate::enums::MessageMedia>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            media,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmojiGameOutcome {
    pub seed: Vec<u8>,
    pub stake_ton_amount: i64,
    pub ton_amount: i64,
}
impl crate::Identifiable for EmojiGameOutcome {
    const CONSTRUCTOR_ID: u32 = 0xda2ad647;
}
impl crate::Serializable for EmojiGameOutcome {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.seed.serialize(buf);
        self.stake_ton_amount.serialize(buf);
        self.ton_amount.serialize(buf);
    }
}
impl crate::Deserializable for EmojiGameOutcome {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let seed = <Vec<u8>>::deserialize(buf)?;
        let stake_ton_amount = <i64>::deserialize(buf)?;
        let ton_amount = <i64>::deserialize(buf)?;
        Ok(Self {
            seed,
            stake_ton_amount,
            ton_amount,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmojiGameUnavailable {}
impl crate::Identifiable for EmojiGameUnavailable {
    const CONSTRUCTOR_ID: u32 = 0x59e65335;
}
impl crate::Serializable for EmojiGameUnavailable {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for EmojiGameUnavailable {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmojiGameDiceInfo {
    pub game_hash: String,
    pub prev_stake: i64,
    pub current_streak: i32,
    pub params: Vec<i32>,
    pub plays_left: Option<i32>,
}
impl crate::Identifiable for EmojiGameDiceInfo {
    const CONSTRUCTOR_ID: u32 = 0x44e56023;
}
impl crate::Serializable for EmojiGameDiceInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.plays_left.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.game_hash.serialize(buf);
        self.prev_stake.serialize(buf);
        self.current_streak.serialize(buf);
        self.params.serialize(buf);
        if let Some(ref v) = self.plays_left { v.serialize(buf); }
    }
}
impl crate::Deserializable for EmojiGameDiceInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let game_hash = <String>::deserialize(buf)?;
        let prev_stake = <i64>::deserialize(buf)?;
        let current_streak = <i32>::deserialize(buf)?;
        let params = <Vec<i32>>::deserialize(buf)?;
        let plays_left = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        Ok(Self {
            game_hash,
            prev_stake,
            current_streak,
            params,
            plays_left,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComposedMessageWithAI {
    pub result_text: crate::enums::TextWithEntities,
    pub diff_text: Option<crate::enums::TextWithEntities>,
}
impl crate::Identifiable for ComposedMessageWithAI {
    const CONSTRUCTOR_ID: u32 = 0x90d7adfa;
}
impl crate::Serializable for ComposedMessageWithAI {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.diff_text.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.result_text.serialize(buf);
        if let Some(ref v) = self.diff_text { v.serialize(buf); }
    }
}
impl crate::Deserializable for ComposedMessageWithAI {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let result_text = <crate::enums::TextWithEntities>::deserialize(buf)?;
        let diff_text = if (_flag_flags & (1 << 0)) != 0 { Some(<crate::enums::TextWithEntities>::deserialize(buf)?) } else { None };
        Ok(Self {
            result_text,
            diff_text,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatInviteJoinResultOk {
    pub updates: crate::enums::Updates,
}
impl crate::Identifiable for ChatInviteJoinResultOk {
    const CONSTRUCTOR_ID: u32 = 0x445663a7;
}
impl crate::Serializable for ChatInviteJoinResultOk {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.updates.serialize(buf);
    }
}
impl crate::Deserializable for ChatInviteJoinResultOk {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let updates = <crate::enums::Updates>::deserialize(buf)?;
        Ok(Self {
            updates,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatInviteJoinResultWebView {
    pub bot_id: i64,
    pub query_id: i64,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for ChatInviteJoinResultWebView {
    const CONSTRUCTOR_ID: u32 = 0x61ca29d3;
}
impl crate::Serializable for ChatInviteJoinResultWebView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.bot_id.serialize(buf);
        self.query_id.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for ChatInviteJoinResultWebView {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let bot_id = <i64>::deserialize(buf)?;
        let query_id = <i64>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            bot_id,
            query_id,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranslatedRichMessage {
    pub result: Vec<crate::enums::RichMessage>,
}
impl crate::Identifiable for TranslatedRichMessage {
    const CONSTRUCTOR_ID: u32 = 0x4203998f;
}
impl crate::Serializable for TranslatedRichMessage {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.result.serialize(buf);
    }
}
impl crate::Deserializable for TranslatedRichMessage {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let result = <Vec<crate::enums::RichMessage>>::deserialize(buf)?;
        Ok(Self {
            result,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComposedRichMessageWithAI {
    pub result: crate::enums::RichMessage,
}
impl crate::Identifiable for ComposedRichMessageWithAI {
    const CONSTRUCTOR_ID: u32 = 0x4c4537c8;
}
impl crate::Serializable for ComposedRichMessageWithAI {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.result.serialize(buf);
    }
}
impl crate::Deserializable for ComposedRichMessageWithAI {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let result = <crate::enums::RichMessage>::deserialize(buf)?;
        Ok(Self {
            result,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BotWidgetQueryAnswer {
    pub result: Option<String>,
}
impl crate::Identifiable for BotWidgetQueryAnswer {
    const CONSTRUCTOR_ID: u32 = 0x95b73023;
}
impl crate::Serializable for BotWidgetQueryAnswer {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.result.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.result { v.serialize(buf); }
    }
}
impl crate::Deserializable for BotWidgetQueryAnswer {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let result = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            result,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WidgetPublicDataNotModified {
    pub period: i32,
}
impl crate::Identifiable for WidgetPublicDataNotModified {
    const CONSTRUCTOR_ID: u32 = 0xb9196e57;
}
impl crate::Serializable for WidgetPublicDataNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.period.serialize(buf);
    }
}
impl crate::Deserializable for WidgetPublicDataNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let period = <i32>::deserialize(buf)?;
        Ok(Self {
            period,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WidgetPublicData {
    pub hash: i64,
    pub data: String,
    pub period: i32,
}
impl crate::Identifiable for WidgetPublicData {
    const CONSTRUCTOR_ID: u32 = 0x04493bff;
}
impl crate::Serializable for WidgetPublicData {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.data.serialize(buf);
        self.period.serialize(buf);
    }
}
impl crate::Deserializable for WidgetPublicData {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let data = <String>::deserialize(buf)?;
        let period = <i32>::deserialize(buf)?;
        Ok(Self {
            hash,
            data,
            period,
        })
    }
}

