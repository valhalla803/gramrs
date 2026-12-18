#[derive(Clone, Debug, PartialEq)]
pub struct AllStoriesNotModified {
    pub state: String,
    pub stealth_mode: crate::enums::StoriesStealthMode,
}
impl crate::Identifiable for AllStoriesNotModified {
    const CONSTRUCTOR_ID: u32 = 0x1158fe3e;
}
impl crate::Serializable for AllStoriesNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        (_flag_flags as i32).serialize(buf);
        self.state.serialize(buf);
        self.stealth_mode.serialize(buf);
    }
}
impl crate::Deserializable for AllStoriesNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let state = <String>::deserialize(buf)?;
        let stealth_mode = <crate::enums::StoriesStealthMode>::deserialize(buf)?;
        Ok(Self {
            state,
            stealth_mode,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AllStories {
    pub has_more: bool,
    pub count: i32,
    pub state: String,
    pub peer_stories: Vec<crate::enums::PeerStories>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub stealth_mode: crate::enums::StoriesStealthMode,
}
impl crate::Identifiable for AllStories {
    const CONSTRUCTOR_ID: u32 = 0x6efc5e81;
}
impl crate::Serializable for AllStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.has_more { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.state.serialize(buf);
        self.peer_stories.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        self.stealth_mode.serialize(buf);
    }
}
impl crate::Deserializable for AllStories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let has_more = (_flag_flags & (1 << 0)) != 0;
        let count = <i32>::deserialize(buf)?;
        let state = <String>::deserialize(buf)?;
        let peer_stories = <Vec<crate::enums::PeerStories>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let stealth_mode = <crate::enums::StoriesStealthMode>::deserialize(buf)?;
        Ok(Self {
            has_more,
            count,
            state,
            peer_stories,
            chats,
            users,
            stealth_mode,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stories {
    pub count: i32,
    pub stories: Vec<crate::enums::StoryItem>,
    pub pinned_to_top: Option<Vec<i32>>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for Stories {
    const CONSTRUCTOR_ID: u32 = 0x63c3dd0a;
}
impl crate::Serializable for Stories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pinned_to_top.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.stories.serialize(buf);
        if let Some(ref v) = self.pinned_to_top { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for Stories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let stories = <Vec<crate::enums::StoryItem>>::deserialize(buf)?;
        let pinned_to_top = if (_flag_flags & (1 << 0)) != 0 { Some(<Vec<i32>>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            stories,
            pinned_to_top,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoryViewsList {
    pub count: i32,
    pub views_count: i32,
    pub forwards_count: i32,
    pub reactions_count: i32,
    pub views: Vec<crate::enums::StoryView>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub next_offset: Option<String>,
}
impl crate::Identifiable for StoryViewsList {
    const CONSTRUCTOR_ID: u32 = 0x59d78fc5;
}
impl crate::Serializable for StoryViewsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.views_count.serialize(buf);
        self.forwards_count.serialize(buf);
        self.reactions_count.serialize(buf);
        self.views.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
    }
}
impl crate::Deserializable for StoryViewsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let views_count = <i32>::deserialize(buf)?;
        let forwards_count = <i32>::deserialize(buf)?;
        let reactions_count = <i32>::deserialize(buf)?;
        let views = <Vec<crate::enums::StoryView>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        Ok(Self {
            count,
            views_count,
            forwards_count,
            reactions_count,
            views,
            chats,
            users,
            next_offset,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoryViews {
    pub views: Vec<crate::enums::StoryViews>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for StoryViews {
    const CONSTRUCTOR_ID: u32 = 0xde9eed1d;
}
impl crate::Serializable for StoryViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.views.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for StoryViews {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let views = <Vec<crate::enums::StoryViews>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            views,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeerStories {
    pub stories: crate::enums::PeerStories,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PeerStories {
    const CONSTRUCTOR_ID: u32 = 0xcae68768;
}
impl crate::Serializable for PeerStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.stories.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PeerStories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let stories = <crate::enums::PeerStories>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            stories,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoryReactionsList {
    pub count: i32,
    pub reactions: Vec<crate::enums::StoryReaction>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
    pub next_offset: Option<String>,
}
impl crate::Identifiable for StoryReactionsList {
    const CONSTRUCTOR_ID: u32 = 0xaa5f789c;
}
impl crate::Serializable for StoryReactionsList {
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
impl crate::Deserializable for StoryReactionsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let reactions = <Vec<crate::enums::StoryReaction>>::deserialize(buf)?;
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
pub struct FoundStories {
    pub count: i32,
    pub stories: Vec<crate::enums::FoundStory>,
    pub next_offset: Option<String>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for FoundStories {
    const CONSTRUCTOR_ID: u32 = 0xe2de7737;
}
impl crate::Serializable for FoundStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.stories.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for FoundStories {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let stories = <Vec<crate::enums::FoundStory>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            stories,
            next_offset,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanSendStoryCount {
    pub count_remains: i32,
}
impl crate::Identifiable for CanSendStoryCount {
    const CONSTRUCTOR_ID: u32 = 0xc387c04e;
}
impl crate::Serializable for CanSendStoryCount {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.count_remains.serialize(buf);
    }
}
impl crate::Deserializable for CanSendStoryCount {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let count_remains = <i32>::deserialize(buf)?;
        Ok(Self {
            count_remains,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlbumsNotModified {}
impl crate::Identifiable for AlbumsNotModified {
    const CONSTRUCTOR_ID: u32 = 0x564edaeb;
}
impl crate::Serializable for AlbumsNotModified {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::Deserializable for AlbumsNotModified {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        let _ = buf;
        Ok(Self {})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Albums {
    pub hash: i64,
    pub albums: Vec<crate::enums::StoryAlbum>,
}
impl crate::Identifiable for Albums {
    const CONSTRUCTOR_ID: u32 = 0xc3987a3a;
}
impl crate::Serializable for Albums {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
        self.albums.serialize(buf);
    }
}
impl crate::Deserializable for Albums {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let hash = <i64>::deserialize(buf)?;
        let albums = <Vec<crate::enums::StoryAlbum>>::deserialize(buf)?;
        Ok(Self {
            hash,
            albums,
        })
    }
}

