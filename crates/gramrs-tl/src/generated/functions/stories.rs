#[derive(Clone, Debug, PartialEq)]
pub struct CanSendStory {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for CanSendStory {
    const CONSTRUCTOR_ID: u32 = 0x30eb63f0;
}
impl crate::Serializable for CanSendStory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for CanSendStory {
    type Return = crate::enums::stories::CanSendStoryCount;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendStory {
    pub pinned: bool,
    pub noforwards: bool,
    pub fwd_modified: bool,
    pub peer: crate::enums::InputPeer,
    pub media: crate::enums::InputMedia,
    pub media_areas: Option<Vec<crate::enums::MediaArea>>,
    pub caption: Option<String>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub privacy_rules: Vec<crate::enums::InputPrivacyRule>,
    pub random_id: i64,
    pub period: Option<i32>,
    pub fwd_from_id: Option<crate::enums::InputPeer>,
    pub fwd_from_story: Option<i32>,
    pub albums: Option<Vec<i32>>,
    pub music: Option<crate::enums::InputDocument>,
}
impl crate::Identifiable for SendStory {
    const CONSTRUCTOR_ID: u32 = 0x8f9e6898;
}
impl crate::Serializable for SendStory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pinned { _flag_flags |= 1 << 2; }
        if self.noforwards { _flag_flags |= 1 << 4; }
        if self.fwd_modified { _flag_flags |= 1 << 7; }
        if self.media_areas.is_some() { _flag_flags |= 1 << 5; }
        if self.caption.is_some() { _flag_flags |= 1 << 0; }
        if self.entities.is_some() { _flag_flags |= 1 << 1; }
        if self.period.is_some() { _flag_flags |= 1 << 3; }
        if self.fwd_from_id.is_some() { _flag_flags |= 1 << 6; }
        if self.fwd_from_story.is_some() { _flag_flags |= 1 << 6; }
        if self.albums.is_some() { _flag_flags |= 1 << 8; }
        if self.music.is_some() { _flag_flags |= 1 << 9; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.media.serialize(buf);
        if let Some(ref v) = self.media_areas { v.serialize(buf); }
        if let Some(ref v) = self.caption { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        self.privacy_rules.serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.period { v.serialize(buf); }
        if let Some(ref v) = self.fwd_from_id { v.serialize(buf); }
        if let Some(ref v) = self.fwd_from_story { v.serialize(buf); }
        if let Some(ref v) = self.albums { v.serialize(buf); }
        if let Some(ref v) = self.music { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SendStory {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditStory {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub media: Option<crate::enums::InputMedia>,
    pub media_areas: Option<Vec<crate::enums::MediaArea>>,
    pub caption: Option<String>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub privacy_rules: Option<Vec<crate::enums::InputPrivacyRule>>,
    pub music: Option<crate::enums::InputDocument>,
}
impl crate::Identifiable for EditStory {
    const CONSTRUCTOR_ID: u32 = 0x2c63a72b;
}
impl crate::Serializable for EditStory {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.media.is_some() { _flag_flags |= 1 << 0; }
        if self.media_areas.is_some() { _flag_flags |= 1 << 3; }
        if self.caption.is_some() { _flag_flags |= 1 << 1; }
        if self.entities.is_some() { _flag_flags |= 1 << 1; }
        if self.privacy_rules.is_some() { _flag_flags |= 1 << 2; }
        if self.music.is_some() { _flag_flags |= 1 << 4; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.media { v.serialize(buf); }
        if let Some(ref v) = self.media_areas { v.serialize(buf); }
        if let Some(ref v) = self.caption { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        if let Some(ref v) = self.privacy_rules { v.serialize(buf); }
        if let Some(ref v) = self.music { v.serialize(buf); }
    }
}
impl crate::RemoteCall for EditStory {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteStories {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for DeleteStories {
    const CONSTRUCTOR_ID: u32 = 0xae59db5f;
}
impl crate::Serializable for DeleteStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteStories {
    type Return = Vec<i32>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePinned {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
    pub pinned: bool,
}
impl crate::Identifiable for TogglePinned {
    const CONSTRUCTOR_ID: u32 = 0x9a75a1ef;
}
impl crate::Serializable for TogglePinned {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.pinned.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePinned {
    type Return = Vec<i32>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAllStories {
    pub next: bool,
    pub hidden: bool,
    pub state: Option<String>,
}
impl crate::Identifiable for GetAllStories {
    const CONSTRUCTOR_ID: u32 = 0xeeb0d625;
}
impl crate::Serializable for GetAllStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next { _flag_flags |= 1 << 1; }
        if self.hidden { _flag_flags |= 1 << 2; }
        if self.state.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.state { v.serialize(buf); }
    }
}
impl crate::RemoteCall for GetAllStories {
    type Return = crate::enums::stories::AllStories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPinnedStories {
    pub peer: crate::enums::InputPeer,
    pub offset_id: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetPinnedStories {
    const CONSTRUCTOR_ID: u32 = 0x5821a5dc;
}
impl crate::Serializable for GetPinnedStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.offset_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetPinnedStories {
    type Return = crate::enums::stories::Stories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStoriesArchive {
    pub peer: crate::enums::InputPeer,
    pub offset_id: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetStoriesArchive {
    const CONSTRUCTOR_ID: u32 = 0xb4352016;
}
impl crate::Serializable for GetStoriesArchive {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.offset_id.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetStoriesArchive {
    type Return = crate::enums::stories::Stories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStoriesByID {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for GetStoriesByID {
    const CONSTRUCTOR_ID: u32 = 0x5774ca74;
}
impl crate::Serializable for GetStoriesByID {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetStoriesByID {
    type Return = crate::enums::stories::Stories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleAllStoriesHidden {
    pub hidden: bool,
}
impl crate::Identifiable for ToggleAllStoriesHidden {
    const CONSTRUCTOR_ID: u32 = 0x7c2557c4;
}
impl crate::Serializable for ToggleAllStoriesHidden {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hidden.serialize(buf);
    }
}
impl crate::RemoteCall for ToggleAllStoriesHidden {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadStories {
    pub peer: crate::enums::InputPeer,
    pub max_id: i32,
}
impl crate::Identifiable for ReadStories {
    const CONSTRUCTOR_ID: u32 = 0xa556dac8;
}
impl crate::Serializable for ReadStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.max_id.serialize(buf);
    }
}
impl crate::RemoteCall for ReadStories {
    type Return = Vec<i32>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct IncrementStoryViews {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for IncrementStoryViews {
    const CONSTRUCTOR_ID: u32 = 0xb2028afb;
}
impl crate::Serializable for IncrementStoryViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for IncrementStoryViews {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStoryViewsList {
    pub just_contacts: bool,
    pub reactions_first: bool,
    pub forwards_first: bool,
    pub peer: crate::enums::InputPeer,
    pub q: Option<String>,
    pub id: i32,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetStoryViewsList {
    const CONSTRUCTOR_ID: u32 = 0x7ed23c57;
}
impl crate::Serializable for GetStoryViewsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.just_contacts { _flag_flags |= 1 << 0; }
        if self.reactions_first { _flag_flags |= 1 << 2; }
        if self.forwards_first { _flag_flags |= 1 << 3; }
        if self.q.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.q { v.serialize(buf); }
        self.id.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetStoryViewsList {
    type Return = crate::enums::stories::StoryViewsList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStoriesViews {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for GetStoriesViews {
    const CONSTRUCTOR_ID: u32 = 0x28e16cc8;
}
impl crate::Serializable for GetStoriesViews {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetStoriesViews {
    type Return = crate::enums::stories::StoryViews;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportStoryLink {
    pub peer: crate::enums::InputPeer,
    pub id: i32,
}
impl crate::Identifiable for ExportStoryLink {
    const CONSTRUCTOR_ID: u32 = 0x7b8def20;
}
impl crate::Serializable for ExportStoryLink {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for ExportStoryLink {
    type Return = crate::enums::ExportedStoryLink;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
    pub option: Vec<u8>,
    pub message: String,
}
impl crate::Identifiable for Report {
    const CONSTRUCTOR_ID: u32 = 0x19d8eb45;
}
impl crate::Serializable for Report {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        self.option.serialize(buf);
        self.message.serialize(buf);
    }
}
impl crate::RemoteCall for Report {
    type Return = crate::enums::ReportResult;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActivateStealthMode {
    pub past: bool,
    pub future: bool,
}
impl crate::Identifiable for ActivateStealthMode {
    const CONSTRUCTOR_ID: u32 = 0x57bbd166;
}
impl crate::Serializable for ActivateStealthMode {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.past { _flag_flags |= 1 << 0; }
        if self.future { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for ActivateStealthMode {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SendReaction {
    pub add_to_recent: bool,
    pub peer: crate::enums::InputPeer,
    pub story_id: i32,
    pub reaction: crate::enums::Reaction,
}
impl crate::Identifiable for SendReaction {
    const CONSTRUCTOR_ID: u32 = 0x7fd736b2;
}
impl crate::Serializable for SendReaction {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.add_to_recent { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.story_id.serialize(buf);
        self.reaction.serialize(buf);
    }
}
impl crate::RemoteCall for SendReaction {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPeerStories {
    pub peer: crate::enums::InputPeer,
}
impl crate::Identifiable for GetPeerStories {
    const CONSTRUCTOR_ID: u32 = 0x2c4ada50;
}
impl crate::Serializable for GetPeerStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
    }
}
impl crate::RemoteCall for GetPeerStories {
    type Return = crate::enums::stories::PeerStories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAllReadPeerStories {}
impl crate::Identifiable for GetAllReadPeerStories {
    const CONSTRUCTOR_ID: u32 = 0x9b5ae7f9;
}
impl crate::Serializable for GetAllReadPeerStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetAllReadPeerStories {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetPeerMaxIDs {
    pub id: Vec<crate::enums::InputPeer>,
}
impl crate::Identifiable for GetPeerMaxIDs {
    const CONSTRUCTOR_ID: u32 = 0x78499170;
}
impl crate::Serializable for GetPeerMaxIDs {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for GetPeerMaxIDs {
    type Return = Vec<crate::enums::RecentStory>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetChatsToSend {}
impl crate::Identifiable for GetChatsToSend {
    const CONSTRUCTOR_ID: u32 = 0xa56a8b60;
}
impl crate::Serializable for GetChatsToSend {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetChatsToSend {
    type Return = crate::enums::messages::Chats;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePeerStoriesHidden {
    pub peer: crate::enums::InputPeer,
    pub hidden: bool,
}
impl crate::Identifiable for TogglePeerStoriesHidden {
    const CONSTRUCTOR_ID: u32 = 0xbd0415c4;
}
impl crate::Serializable for TogglePeerStoriesHidden {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.hidden.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePeerStoriesHidden {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStoryReactionsList {
    pub forwards_first: bool,
    pub peer: crate::enums::InputPeer,
    pub id: i32,
    pub reaction: Option<crate::enums::Reaction>,
    pub offset: Option<String>,
    pub limit: i32,
}
impl crate::Identifiable for GetStoryReactionsList {
    const CONSTRUCTOR_ID: u32 = 0xb9b2881f;
}
impl crate::Serializable for GetStoryReactionsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.forwards_first { _flag_flags |= 1 << 2; }
        if self.reaction.is_some() { _flag_flags |= 1 << 0; }
        if self.offset.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
        if let Some(ref v) = self.reaction { v.serialize(buf); }
        if let Some(ref v) = self.offset { v.serialize(buf); }
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetStoryReactionsList {
    type Return = crate::enums::stories::StoryReactionsList;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TogglePinnedToTop {
    pub peer: crate::enums::InputPeer,
    pub id: Vec<i32>,
}
impl crate::Identifiable for TogglePinnedToTop {
    const CONSTRUCTOR_ID: u32 = 0x0b297e9b;
}
impl crate::Serializable for TogglePinnedToTop {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.id.serialize(buf);
    }
}
impl crate::RemoteCall for TogglePinnedToTop {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchPosts {
    pub hashtag: Option<String>,
    pub area: Option<crate::enums::MediaArea>,
    pub peer: Option<crate::enums::InputPeer>,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for SearchPosts {
    const CONSTRUCTOR_ID: u32 = 0xd1810907;
}
impl crate::Serializable for SearchPosts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.hashtag.is_some() { _flag_flags |= 1 << 0; }
        if self.area.is_some() { _flag_flags |= 1 << 1; }
        if self.peer.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.hashtag { v.serialize(buf); }
        if let Some(ref v) = self.area { v.serialize(buf); }
        if let Some(ref v) = self.peer { v.serialize(buf); }
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for SearchPosts {
    type Return = crate::enums::stories::FoundStories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateAlbum {
    pub peer: crate::enums::InputPeer,
    pub title: String,
    pub stories: Vec<i32>,
}
impl crate::Identifiable for CreateAlbum {
    const CONSTRUCTOR_ID: u32 = 0xa36396e5;
}
impl crate::Serializable for CreateAlbum {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.title.serialize(buf);
        self.stories.serialize(buf);
    }
}
impl crate::RemoteCall for CreateAlbum {
    type Return = crate::enums::StoryAlbum;
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateAlbum {
    pub peer: crate::enums::InputPeer,
    pub album_id: i32,
    pub title: Option<String>,
    pub delete_stories: Option<Vec<i32>>,
    pub add_stories: Option<Vec<i32>>,
    pub order: Option<Vec<i32>>,
}
impl crate::Identifiable for UpdateAlbum {
    const CONSTRUCTOR_ID: u32 = 0x5e5259b6;
}
impl crate::Serializable for UpdateAlbum {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.title.is_some() { _flag_flags |= 1 << 0; }
        if self.delete_stories.is_some() { _flag_flags |= 1 << 1; }
        if self.add_stories.is_some() { _flag_flags |= 1 << 2; }
        if self.order.is_some() { _flag_flags |= 1 << 3; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        self.album_id.serialize(buf);
        if let Some(ref v) = self.title { v.serialize(buf); }
        if let Some(ref v) = self.delete_stories { v.serialize(buf); }
        if let Some(ref v) = self.add_stories { v.serialize(buf); }
        if let Some(ref v) = self.order { v.serialize(buf); }
    }
}
impl crate::RemoteCall for UpdateAlbum {
    type Return = crate::enums::StoryAlbum;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReorderAlbums {
    pub peer: crate::enums::InputPeer,
    pub order: Vec<i32>,
}
impl crate::Identifiable for ReorderAlbums {
    const CONSTRUCTOR_ID: u32 = 0x8535fbd9;
}
impl crate::Serializable for ReorderAlbums {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.order.serialize(buf);
    }
}
impl crate::RemoteCall for ReorderAlbums {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteAlbum {
    pub peer: crate::enums::InputPeer,
    pub album_id: i32,
}
impl crate::Identifiable for DeleteAlbum {
    const CONSTRUCTOR_ID: u32 = 0x8d3456d0;
}
impl crate::Serializable for DeleteAlbum {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.album_id.serialize(buf);
    }
}
impl crate::RemoteCall for DeleteAlbum {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAlbums {
    pub peer: crate::enums::InputPeer,
    pub hash: i64,
}
impl crate::Identifiable for GetAlbums {
    const CONSTRUCTOR_ID: u32 = 0x25b3eac7;
}
impl crate::Serializable for GetAlbums {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetAlbums {
    type Return = crate::enums::stories::Albums;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAlbumStories {
    pub peer: crate::enums::InputPeer,
    pub album_id: i32,
    pub offset: i32,
    pub limit: i32,
}
impl crate::Identifiable for GetAlbumStories {
    const CONSTRUCTOR_ID: u32 = 0xac806d61;
}
impl crate::Serializable for GetAlbumStories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.album_id.serialize(buf);
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetAlbumStories {
    type Return = crate::enums::stories::Stories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartLive {
    pub pinned: bool,
    pub noforwards: bool,
    pub rtmp_stream: bool,
    pub peer: crate::enums::InputPeer,
    pub caption: Option<String>,
    pub entities: Option<Vec<crate::enums::MessageEntity>>,
    pub privacy_rules: Vec<crate::enums::InputPrivacyRule>,
    pub random_id: i64,
    pub messages_enabled: Option<bool>,
    pub send_paid_messages_stars: Option<i64>,
}
impl crate::Identifiable for StartLive {
    const CONSTRUCTOR_ID: u32 = 0xd069ccde;
}
impl crate::Serializable for StartLive {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.pinned { _flag_flags |= 1 << 2; }
        if self.noforwards { _flag_flags |= 1 << 4; }
        if self.rtmp_stream { _flag_flags |= 1 << 5; }
        if self.caption.is_some() { _flag_flags |= 1 << 0; }
        if self.entities.is_some() { _flag_flags |= 1 << 1; }
        if self.messages_enabled.is_some() { _flag_flags |= 1 << 6; }
        if self.send_paid_messages_stars.is_some() { _flag_flags |= 1 << 7; }
        (_flag_flags as i32).serialize(buf);
        self.peer.serialize(buf);
        if let Some(ref v) = self.caption { v.serialize(buf); }
        if let Some(ref v) = self.entities { v.serialize(buf); }
        self.privacy_rules.serialize(buf);
        self.random_id.serialize(buf);
        if let Some(ref v) = self.messages_enabled { v.serialize(buf); }
        if let Some(ref v) = self.send_paid_messages_stars { v.serialize(buf); }
    }
}
impl crate::RemoteCall for StartLive {
    type Return = crate::enums::Updates;
}

