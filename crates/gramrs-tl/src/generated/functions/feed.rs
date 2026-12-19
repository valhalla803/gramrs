#[derive(Clone, Debug, PartialEq)]
pub struct GetFeed {
    pub offset_to_max_read: bool,
    pub filter_id: i32,
    pub settings: Option<crate::enums::FeedSourcesSettings>,
    pub offset_position: Option<crate::enums::FeedPosition>,
    pub add_offset: i32,
    pub limit: i32,
    pub max_position: Option<crate::enums::FeedPosition>,
    pub min_position: Option<crate::enums::FeedPosition>,
    pub hash: i64,
}
impl crate::Identifiable for GetFeed {
    const CONSTRUCTOR_ID: u32 = 0x9be28f71;
}
impl crate::Serializable for GetFeed {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.offset_to_max_read { _flag_flags |= 1 << 3; }
        if self.settings.is_some() { _flag_flags |= 1 << 4; }
        if self.offset_position.is_some() { _flag_flags |= 1 << 0; }
        if self.max_position.is_some() { _flag_flags |= 1 << 1; }
        if self.min_position.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.filter_id.serialize(buf);
        if let Some(ref v) = self.settings { v.serialize(buf); }
        if let Some(ref v) = self.offset_position { v.serialize(buf); }
        self.add_offset.serialize(buf);
        self.limit.serialize(buf);
        if let Some(ref v) = self.max_position { v.serialize(buf); }
        if let Some(ref v) = self.min_position { v.serialize(buf); }
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetFeed {
    type Return = crate::enums::feed::FeedMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadFeed {
    pub filter_id: i32,
    pub max_position: crate::enums::FeedPosition,
}
impl crate::Identifiable for ReadFeed {
    const CONSTRUCTOR_ID: u32 = 0xb436c1ff;
}
impl crate::Serializable for ReadFeed {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.filter_id.serialize(buf);
        self.max_position.serialize(buf);
    }
}
impl crate::RemoteCall for ReadFeed {
    type Return = crate::enums::Updates;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetForYou {
    pub refresh: bool,
    pub query: Option<String>,
    pub limit: i32,
}
impl crate::Identifiable for GetForYou {
    const CONSTRUCTOR_ID: u32 = 0x33b8e5eb;
}
impl crate::Serializable for GetForYou {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.refresh { _flag_flags |= 1 << 1; }
        if self.query.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.query { v.serialize(buf); }
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetForYou {
    type Return = crate::enums::feed::ForYouFeed;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetInterestCategories {
    pub hash: i64,
}
impl crate::Identifiable for GetInterestCategories {
    const CONSTRUCTOR_ID: u32 = 0xba7a1dba;
}
impl crate::Serializable for GetInterestCategories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.hash.serialize(buf);
    }
}
impl crate::RemoteCall for GetInterestCategories {
    type Return = crate::enums::feed::InterestCategories;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetInterestCategories {
    pub category_ids: Vec<i32>,
}
impl crate::Identifiable for SetInterestCategories {
    const CONSTRUCTOR_ID: u32 = 0x9f2958dc;
}
impl crate::Serializable for SetInterestCategories {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.category_ids.serialize(buf);
    }
}
impl crate::RemoteCall for SetInterestCategories {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct LikePost {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for LikePost {
    const CONSTRUCTOR_ID: u32 = 0x1b4b627e;
}
impl crate::Serializable for LikePost {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for LikePost {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct DislikePost {
    pub peer: crate::enums::InputPeer,
    pub msg_id: i32,
}
impl crate::Identifiable for DislikePost {
    const CONSTRUCTOR_ID: u32 = 0x4d70175c;
}
impl crate::Serializable for DislikePost {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.peer.serialize(buf);
        self.msg_id.serialize(buf);
    }
}
impl crate::RemoteCall for DislikePost {
    type Return = bool;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSponsoredMessages {
    pub for_you: bool,
}
impl crate::Identifiable for GetSponsoredMessages {
    const CONSTRUCTOR_ID: u32 = 0x87af16d4;
}
impl crate::Serializable for GetSponsoredMessages {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.for_you { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
    }
}
impl crate::RemoteCall for GetSponsoredMessages {
    type Return = crate::enums::messages::SponsoredMessages;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetSettings {}
impl crate::Identifiable for GetSettings {
    const CONSTRUCTOR_ID: u32 = 0xc840bdc7;
}
impl crate::Serializable for GetSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
    }
}
impl crate::RemoteCall for GetSettings {
    type Return = crate::enums::FeedSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetSelectedTab {
    pub open_added: bool,
}
impl crate::Identifiable for SetSelectedTab {
    const CONSTRUCTOR_ID: u32 = 0xfc22dbd8;
}
impl crate::Serializable for SetSelectedTab {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.open_added.serialize(buf);
    }
}
impl crate::RemoteCall for SetSelectedTab {
    type Return = crate::enums::FeedSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetExpandedView {
    pub expanded_view: bool,
}
impl crate::Identifiable for SetExpandedView {
    const CONSTRUCTOR_ID: u32 = 0xd09bf9b7;
}
impl crate::Serializable for SetExpandedView {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.expanded_view.serialize(buf);
    }
}
impl crate::RemoteCall for SetExpandedView {
    type Return = crate::enums::FeedSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetForYouSettings {
    pub translate_to_lang: Option<String>,
    pub do_not_translate_langs: Option<Vec<String>>,
}
impl crate::Identifiable for SetForYouSettings {
    const CONSTRUCTOR_ID: u32 = 0xde270467;
}
impl crate::Serializable for SetForYouSettings {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.translate_to_lang.is_some() { _flag_flags |= 1 << 0; }
        if self.do_not_translate_langs.is_some() { _flag_flags |= 1 << 1; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.translate_to_lang { v.serialize(buf); }
        if let Some(ref v) = self.do_not_translate_langs { v.serialize(buf); }
    }
}
impl crate::RemoteCall for SetForYouSettings {
    type Return = crate::enums::FeedSettings;
}

#[derive(Clone, Debug, PartialEq)]
pub struct TranslatePosts {
    pub posts: Vec<crate::enums::InputFeedPost>,
    pub to_lang: String,
}
impl crate::Identifiable for TranslatePosts {
    const CONSTRUCTOR_ID: u32 = 0xe6d7795e;
}
impl crate::Serializable for TranslatePosts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.posts.serialize(buf);
        self.to_lang.serialize(buf);
    }
}
impl crate::RemoteCall for TranslatePosts {
    type Return = crate::enums::messages::TranslatedText;
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetHiddenChannels {
    pub query: Option<String>,
    pub offset: String,
    pub limit: i32,
}
impl crate::Identifiable for GetHiddenChannels {
    const CONSTRUCTOR_ID: u32 = 0xed7bf82b;
}
impl crate::Serializable for GetHiddenChannels {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.query.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        if let Some(ref v) = self.query { v.serialize(buf); }
        self.offset.serialize(buf);
        self.limit.serialize(buf);
    }
}
impl crate::RemoteCall for GetHiddenChannels {
    type Return = crate::enums::feed::HiddenChannels;
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetChannelHidden {
    pub channel: crate::enums::InputChannel,
    pub hidden: bool,
}
impl crate::Identifiable for SetChannelHidden {
    const CONSTRUCTOR_ID: u32 = 0x1e9646f1;
}
impl crate::Serializable for SetChannelHidden {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.channel.serialize(buf);
        self.hidden.serialize(buf);
    }
}
impl crate::RemoteCall for SetChannelHidden {
    type Return = bool;
}

