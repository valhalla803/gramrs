#[derive(Clone, Debug, PartialEq)]
pub struct BroadcastStats {
    pub period: crate::enums::StatsDateRangeDays,
    pub followers: crate::enums::StatsAbsValueAndPrev,
    pub views_per_post: crate::enums::StatsAbsValueAndPrev,
    pub shares_per_post: crate::enums::StatsAbsValueAndPrev,
    pub reactions_per_post: crate::enums::StatsAbsValueAndPrev,
    pub views_per_story: crate::enums::StatsAbsValueAndPrev,
    pub shares_per_story: crate::enums::StatsAbsValueAndPrev,
    pub reactions_per_story: crate::enums::StatsAbsValueAndPrev,
    pub enabled_notifications: crate::enums::StatsPercentValue,
    pub growth_graph: crate::enums::StatsGraph,
    pub followers_graph: crate::enums::StatsGraph,
    pub mute_graph: crate::enums::StatsGraph,
    pub top_hours_graph: crate::enums::StatsGraph,
    pub interactions_graph: crate::enums::StatsGraph,
    pub iv_interactions_graph: crate::enums::StatsGraph,
    pub views_by_source_graph: crate::enums::StatsGraph,
    pub new_followers_by_source_graph: crate::enums::StatsGraph,
    pub languages_graph: crate::enums::StatsGraph,
    pub reactions_by_emotion_graph: crate::enums::StatsGraph,
    pub story_interactions_graph: crate::enums::StatsGraph,
    pub story_reactions_by_emotion_graph: crate::enums::StatsGraph,
    pub recent_posts_interactions: Vec<crate::enums::PostInteractionCounters>,
}
impl crate::Identifiable for BroadcastStats {
    const CONSTRUCTOR_ID: u32 = 0x396ca5fc;
}
impl crate::Serializable for BroadcastStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.period.serialize(buf);
        self.followers.serialize(buf);
        self.views_per_post.serialize(buf);
        self.shares_per_post.serialize(buf);
        self.reactions_per_post.serialize(buf);
        self.views_per_story.serialize(buf);
        self.shares_per_story.serialize(buf);
        self.reactions_per_story.serialize(buf);
        self.enabled_notifications.serialize(buf);
        self.growth_graph.serialize(buf);
        self.followers_graph.serialize(buf);
        self.mute_graph.serialize(buf);
        self.top_hours_graph.serialize(buf);
        self.interactions_graph.serialize(buf);
        self.iv_interactions_graph.serialize(buf);
        self.views_by_source_graph.serialize(buf);
        self.new_followers_by_source_graph.serialize(buf);
        self.languages_graph.serialize(buf);
        self.reactions_by_emotion_graph.serialize(buf);
        self.story_interactions_graph.serialize(buf);
        self.story_reactions_by_emotion_graph.serialize(buf);
        self.recent_posts_interactions.serialize(buf);
    }
}
impl crate::Deserializable for BroadcastStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let period = <crate::enums::StatsDateRangeDays>::deserialize(buf)?;
        let followers = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let views_per_post = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let shares_per_post = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let reactions_per_post = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let views_per_story = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let shares_per_story = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let reactions_per_story = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let enabled_notifications = <crate::enums::StatsPercentValue>::deserialize(buf)?;
        let growth_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let followers_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let mute_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let top_hours_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let interactions_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let iv_interactions_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let views_by_source_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let new_followers_by_source_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let languages_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let reactions_by_emotion_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let story_interactions_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let story_reactions_by_emotion_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let recent_posts_interactions = <Vec<crate::enums::PostInteractionCounters>>::deserialize(buf)?;
        Ok(Self {
            period,
            followers,
            views_per_post,
            shares_per_post,
            reactions_per_post,
            views_per_story,
            shares_per_story,
            reactions_per_story,
            enabled_notifications,
            growth_graph,
            followers_graph,
            mute_graph,
            top_hours_graph,
            interactions_graph,
            iv_interactions_graph,
            views_by_source_graph,
            new_followers_by_source_graph,
            languages_graph,
            reactions_by_emotion_graph,
            story_interactions_graph,
            story_reactions_by_emotion_graph,
            recent_posts_interactions,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MegagroupStats {
    pub period: crate::enums::StatsDateRangeDays,
    pub members: crate::enums::StatsAbsValueAndPrev,
    pub messages: crate::enums::StatsAbsValueAndPrev,
    pub viewers: crate::enums::StatsAbsValueAndPrev,
    pub posters: crate::enums::StatsAbsValueAndPrev,
    pub growth_graph: crate::enums::StatsGraph,
    pub members_graph: crate::enums::StatsGraph,
    pub new_members_by_source_graph: crate::enums::StatsGraph,
    pub languages_graph: crate::enums::StatsGraph,
    pub messages_graph: crate::enums::StatsGraph,
    pub actions_graph: crate::enums::StatsGraph,
    pub top_hours_graph: crate::enums::StatsGraph,
    pub weekdays_graph: crate::enums::StatsGraph,
    pub top_posters: Vec<crate::enums::StatsGroupTopPoster>,
    pub top_admins: Vec<crate::enums::StatsGroupTopAdmin>,
    pub top_inviters: Vec<crate::enums::StatsGroupTopInviter>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for MegagroupStats {
    const CONSTRUCTOR_ID: u32 = 0xef7ff916;
}
impl crate::Serializable for MegagroupStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.period.serialize(buf);
        self.members.serialize(buf);
        self.messages.serialize(buf);
        self.viewers.serialize(buf);
        self.posters.serialize(buf);
        self.growth_graph.serialize(buf);
        self.members_graph.serialize(buf);
        self.new_members_by_source_graph.serialize(buf);
        self.languages_graph.serialize(buf);
        self.messages_graph.serialize(buf);
        self.actions_graph.serialize(buf);
        self.top_hours_graph.serialize(buf);
        self.weekdays_graph.serialize(buf);
        self.top_posters.serialize(buf);
        self.top_admins.serialize(buf);
        self.top_inviters.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for MegagroupStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let period = <crate::enums::StatsDateRangeDays>::deserialize(buf)?;
        let members = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let messages = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let viewers = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let posters = <crate::enums::StatsAbsValueAndPrev>::deserialize(buf)?;
        let growth_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let members_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let new_members_by_source_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let languages_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let messages_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let actions_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let top_hours_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let weekdays_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let top_posters = <Vec<crate::enums::StatsGroupTopPoster>>::deserialize(buf)?;
        let top_admins = <Vec<crate::enums::StatsGroupTopAdmin>>::deserialize(buf)?;
        let top_inviters = <Vec<crate::enums::StatsGroupTopInviter>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            period,
            members,
            messages,
            viewers,
            posters,
            growth_graph,
            members_graph,
            new_members_by_source_graph,
            languages_graph,
            messages_graph,
            actions_graph,
            top_hours_graph,
            weekdays_graph,
            top_posters,
            top_admins,
            top_inviters,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MessageStats {
    pub views_graph: crate::enums::StatsGraph,
    pub reactions_by_emotion_graph: crate::enums::StatsGraph,
}
impl crate::Identifiable for MessageStats {
    const CONSTRUCTOR_ID: u32 = 0x7fe91c14;
}
impl crate::Serializable for MessageStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.views_graph.serialize(buf);
        self.reactions_by_emotion_graph.serialize(buf);
    }
}
impl crate::Deserializable for MessageStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let views_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let reactions_by_emotion_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        Ok(Self {
            views_graph,
            reactions_by_emotion_graph,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoryStats {
    pub views_graph: crate::enums::StatsGraph,
    pub reactions_by_emotion_graph: crate::enums::StatsGraph,
}
impl crate::Identifiable for StoryStats {
    const CONSTRUCTOR_ID: u32 = 0x50cd067c;
}
impl crate::Serializable for StoryStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.views_graph.serialize(buf);
        self.reactions_by_emotion_graph.serialize(buf);
    }
}
impl crate::Deserializable for StoryStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let views_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        let reactions_by_emotion_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        Ok(Self {
            views_graph,
            reactions_by_emotion_graph,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PublicForwards {
    pub count: i32,
    pub forwards: Vec<crate::enums::PublicForward>,
    pub next_offset: Option<String>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for PublicForwards {
    const CONSTRUCTOR_ID: u32 = 0x93037e20;
}
impl crate::Serializable for PublicForwards {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.forwards.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for PublicForwards {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let forwards = <Vec<crate::enums::PublicForward>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            forwards,
            next_offset,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PollStats {
    pub votes_graph: crate::enums::StatsGraph,
}
impl crate::Identifiable for PollStats {
    const CONSTRUCTOR_ID: u32 = 0x2999beed;
}
impl crate::Serializable for PollStats {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.votes_graph.serialize(buf);
    }
}
impl crate::Deserializable for PollStats {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let votes_graph = <crate::enums::StatsGraph>::deserialize(buf)?;
        Ok(Self {
            votes_graph,
        })
    }
}

