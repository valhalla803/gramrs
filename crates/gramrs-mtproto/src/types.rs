use crate::media::MediaInfo;
use gramrs_tl::{enums, types};

/// Unified peer reference accepted by all high-level client methods.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerRef {
    /// Bot-API marked ID (`-100...` for supergroups/channels, `-chat_id` for basic groups, positive for users).
    Id(i64),
    /// Public username (with or without leading `@` or `t.me/` prefix).
    Username(String),
    /// The authenticated account itself (`"me"` / `"self"`).
    SelfPeer,
}

impl PeerRef {
    /// Parses a string into `SelfPeer`, numeric `Id`, or `Username`.
    pub fn from_str_or_id(raw: &str) -> Self {
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("me") || trimmed.eq_ignore_ascii_case("self") {
            return Self::SelfPeer;
        }
        if let Ok(id) = trimmed.parse::<i64>() {
            return Self::Id(id);
        }
        let cleaned = trimmed
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("t.me/")
            .trim_start_matches("telegram.me/")
            .trim_start_matches('@')
            .trim_end_matches('/');
        Self::Username(cleaned.to_string())
    }
}

impl From<i64> for PeerRef {
    fn from(id: i64) -> Self {
        Self::Id(id)
    }
}

impl From<&str> for PeerRef {
    fn from(s: &str) -> Self {
        Self::from_str_or_id(s)
    }
}

impl From<String> for PeerRef {
    fn from(s: String) -> Self {
        Self::from_str_or_id(&s)
    }
}

/// Information returned after `auth.sendCode` / `auth.resendCode`.
#[derive(Clone, Debug)]
pub struct SentCodeInfo {
    pub phone_code_hash: String,
    pub code_type: String,
    pub next_type: Option<String>,
    pub timeout: Option<i32>,
}

/// Information returned by `qr_login_start`.
#[derive(Clone, Debug)]
pub struct QrLoginToken {
    pub token: Vec<u8>,
    pub url: String,
    pub expires: i32,
}

/// Rich Telegram user model.
#[derive(Clone, Debug, Default)]
pub struct UserInfo {
    pub id: i64,
    pub access_hash: i64,
    pub is_bot: bool,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub username: Option<String>,
    pub phone: Option<String>,
    pub is_verified: bool,
    pub is_premium: bool,
    pub is_scam: bool,
    pub is_fake: bool,
    pub status: Option<String>,
    pub dc_id: Option<i32>,
}

impl UserInfo {
    pub fn from_tl(u: &types::User) -> Self {
        let status = u.status.as_ref().map(|s| match s {
            enums::UserStatus::UserStatusEmpty => "empty".to_string(),
            enums::UserStatus::UserStatusOnline(_) => "online".to_string(),
            enums::UserStatus::UserStatusOffline(_) => "offline".to_string(),
            enums::UserStatus::UserStatusRecently(_) => "recently".to_string(),
            enums::UserStatus::UserStatusLastWeek(_) => "last_week".to_string(),
            enums::UserStatus::UserStatusLastMonth(_) => "last_month".to_string(),
        });
        let dc_id = u.photo.as_ref().and_then(|p| match p {
            enums::UserProfilePhoto::UserProfilePhoto(ph) => Some(ph.dc_id),
            enums::UserProfilePhoto::UserProfilePhotoEmpty => None,
        });
        Self {
            id: u.id,
            access_hash: u.access_hash.unwrap_or(0),
            is_bot: u.bot,
            first_name: u.first_name.clone(),
            last_name: u.last_name.clone(),
            username: u.username.clone(),
            phone: u.phone.clone(),
            is_verified: u.verified,
            is_premium: u.premium,
            is_scam: u.scam,
            is_fake: u.fake,
            status,
            dc_id,
        }
    }

    pub fn full_name(&self) -> String {
        match (&self.first_name, &self.last_name) {
            (Some(f), Some(l)) if !l.is_empty() => format!("{f} {l}"),
            (Some(f), _) => f.clone(),
            (None, Some(l)) => l.clone(),
            (None, None) => String::new(),
        }
    }
}

/// Rich Telegram chat / group / supergroup / channel / forum model.
#[derive(Clone, Debug, Default)]
pub struct ChatInfo {
    /// Bot-API marked chat ID (`-100...` for channels/supergroups, `-id` for basic groups, positive for users).
    pub id: i64,
    /// Raw MTProto positive ID.
    pub raw_id: i64,
    pub access_hash: i64,
    /// `"private"`, `"group"`, `"supergroup"`, `"channel"`, or `"forum"`.
    pub kind: String,
    pub title: Option<String>,
    pub username: Option<String>,
    pub description: Option<String>,
    pub members_count: Option<i32>,
    pub is_forum: bool,
    pub is_verified: bool,
    pub is_restricted: bool,
    pub is_scam: bool,
    pub has_protected_content: bool,
    pub dc_id: Option<i32>,
}

impl ChatInfo {
    pub fn from_tl_channel(ch: &types::Channel) -> Self {
        let kind = if ch.forum {
            "forum"
        } else if ch.megagroup {
            "supergroup"
        } else {
            "channel"
        };
        let dc_id = match &ch.photo {
            enums::ChatPhoto::ChatPhoto(p) => Some(p.dc_id),
            enums::ChatPhoto::ChatPhotoEmpty => None,
        };
        Self {
            id: -1_000_000_000_000 - ch.id,
            raw_id: ch.id,
            access_hash: ch.access_hash.unwrap_or(0),
            kind: kind.to_string(),
            title: Some(ch.title.clone()),
            username: ch.username.clone(),
            description: None,
            members_count: ch.participants_count,
            is_forum: ch.forum,
            is_verified: ch.verified,
            is_restricted: ch.restricted,
            is_scam: ch.scam,
            has_protected_content: ch.noforwards,
            dc_id,
        }
    }

    pub fn from_tl_chat(c: &types::Chat) -> Self {
        let dc_id = match &c.photo {
            enums::ChatPhoto::ChatPhoto(p) => Some(p.dc_id),
            enums::ChatPhoto::ChatPhotoEmpty => None,
        };
        Self {
            id: -c.id,
            raw_id: c.id,
            access_hash: 0,
            kind: "group".to_string(),
            title: Some(c.title.clone()),
            username: None,
            description: None,
            members_count: Some(c.participants_count),
            is_forum: false,
            is_verified: false,
            is_restricted: false,
            is_scam: false,
            has_protected_content: c.noforwards,
            dc_id,
        }
    }

    pub fn from_tl_user(u: &types::User) -> Self {
        let info = UserInfo::from_tl(u);
        Self {
            id: info.id,
            raw_id: info.id,
            access_hash: info.access_hash,
            kind: "private".to_string(),
            title: Some(info.full_name()),
            username: info.username,
            description: None,
            members_count: None,
            is_forum: false,
            is_verified: info.is_verified,
            is_restricted: false,
            is_scam: info.is_scam,
            has_protected_content: false,
            dc_id: info.dc_id,
        }
    }
}

/// Positive-logic chat permissions (automatically inverted when converting to MTProto `ChatBannedRights`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatPermissions {
    pub can_send_messages: bool,
    pub can_send_media_messages: bool,
    pub can_send_photos: bool,
    pub can_send_videos: bool,
    pub can_send_video_notes: bool,
    pub can_send_voice_notes: bool,
    pub can_send_audios: bool,
    pub can_send_documents: bool,
    pub can_send_polls: bool,
    pub can_send_other_messages: bool,
    pub can_add_web_page_previews: bool,
    pub can_change_info: bool,
    pub can_invite_users: bool,
    pub can_pin_messages: bool,
    pub can_manage_topics: bool,
}

impl Default for ChatPermissions {
    fn default() -> Self {
        Self::none()
    }
}

impl ChatPermissions {
    pub fn all() -> Self {
        Self {
            can_send_messages: true,
            can_send_media_messages: true,
            can_send_photos: true,
            can_send_videos: true,
            can_send_video_notes: true,
            can_send_voice_notes: true,
            can_send_audios: true,
            can_send_documents: true,
            can_send_polls: true,
            can_send_other_messages: true,
            can_add_web_page_previews: true,
            can_change_info: true,
            can_invite_users: true,
            can_pin_messages: true,
            can_manage_topics: true,
        }
    }

    pub fn none() -> Self {
        Self {
            can_send_messages: false,
            can_send_media_messages: false,
            can_send_photos: false,
            can_send_videos: false,
            can_send_video_notes: false,
            can_send_voice_notes: false,
            can_send_audios: false,
            can_send_documents: false,
            can_send_polls: false,
            can_send_other_messages: false,
            can_add_web_page_previews: false,
            can_change_info: false,
            can_invite_users: false,
            can_pin_messages: false,
            can_manage_topics: false,
        }
    }

    pub fn read_only() -> Self {
        Self::none()
    }

    pub fn text_only() -> Self {
        let mut p = Self::none();
        p.can_send_messages = true;
        p
    }

    pub fn media_only() -> Self {
        let mut p = Self::none();
        p.can_send_media_messages = true;
        p.can_send_photos = true;
        p.can_send_videos = true;
        p.can_send_video_notes = true;
        p.can_send_voice_notes = true;
        p.can_send_audios = true;
        p.can_send_documents = true;
        p
    }

    /// Converts positive-logic permissions into MTProto `ChatBannedRights` (where `true` means forbidden).
    pub fn into_tl_banned_rights(&self, until_date: i32) -> types::ChatBannedRights {
        let media = self.can_send_media_messages;
        types::ChatBannedRights {
            view_messages: false,
            send_messages: !self.can_send_messages,
            send_media: !media,
            send_stickers: !self.can_send_other_messages,
            send_gifs: !self.can_send_other_messages,
            send_games: !self.can_send_other_messages,
            send_inline: !self.can_send_other_messages,
            embed_links: !self.can_add_web_page_previews,
            send_polls: !self.can_send_polls,
            change_info: !self.can_change_info,
            invite_users: !self.can_invite_users,
            pin_messages: !self.can_pin_messages,
            manage_topics: !self.can_manage_topics,
            send_photos: !(self.can_send_photos || media),
            send_videos: !(self.can_send_videos || media),
            send_roundvideos: !(self.can_send_video_notes || media),
            send_audios: !(self.can_send_audios || media),
            send_voices: !(self.can_send_voice_notes || media),
            send_docs: !(self.can_send_documents || media),
            send_plain: !self.can_send_messages,
            edit_rank: false,
            send_reactions: false,
            manage_linked_peers: false,
            until_date,
        }
    }

    pub fn from_tl_banned_rights(r: &types::ChatBannedRights) -> Self {
        Self {
            can_send_messages: !(r.send_messages || r.send_plain),
            can_send_media_messages: !r.send_media,
            can_send_photos: !r.send_photos,
            can_send_videos: !r.send_videos,
            can_send_video_notes: !r.send_roundvideos,
            can_send_voice_notes: !r.send_voices,
            can_send_audios: !r.send_audios,
            can_send_documents: !r.send_docs,
            can_send_polls: !r.send_polls,
            can_send_other_messages: !(r.send_stickers && r.send_gifs && r.send_games && r.send_inline),
            can_add_web_page_previews: !r.embed_links,
            can_change_info: !r.change_info,
            can_invite_users: !r.invite_users,
            can_pin_messages: !r.pin_messages,
            can_manage_topics: !r.manage_topics,
        }
    }
}

/// Positive-logic administrator privileges matching Layer 222 `ChatAdminRights`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatPrivileges {
    pub can_manage_chat: bool,
    pub can_delete_messages: bool,
    pub can_manage_video_chats: bool,
    pub can_restrict_members: bool,
    pub can_promote_members: bool,
    pub can_change_info: bool,
    pub can_post_messages: bool,
    pub can_edit_messages: bool,
    pub can_invite_users: bool,
    pub can_pin_messages: bool,
    pub can_manage_topics: bool,
    pub can_post_stories: bool,
    pub can_edit_stories: bool,
    pub can_delete_stories: bool,
    pub is_anonymous: bool,
}

impl Default for ChatPrivileges {
    fn default() -> Self {
        Self::none()
    }
}

impl ChatPrivileges {
    pub fn none() -> Self {
        Self {
            can_manage_chat: false,
            can_delete_messages: false,
            can_manage_video_chats: false,
            can_restrict_members: false,
            can_promote_members: false,
            can_change_info: false,
            can_post_messages: false,
            can_edit_messages: false,
            can_invite_users: false,
            can_pin_messages: false,
            can_manage_topics: false,
            can_post_stories: false,
            can_edit_stories: false,
            can_delete_stories: false,
            is_anonymous: false,
        }
    }

    pub fn full_admin() -> Self {
        Self {
            can_manage_chat: true,
            can_delete_messages: true,
            can_manage_video_chats: true,
            can_restrict_members: true,
            can_promote_members: true,
            can_change_info: true,
            can_post_messages: true,
            can_edit_messages: true,
            can_invite_users: true,
            can_pin_messages: true,
            can_manage_topics: true,
            can_post_stories: true,
            can_edit_stories: true,
            can_delete_stories: true,
            is_anonymous: false,
        }
    }

    pub fn moderator() -> Self {
        Self {
            can_manage_chat: true,
            can_delete_messages: true,
            can_restrict_members: true,
            can_pin_messages: true,
            can_invite_users: true,
            ..Self::none()
        }
    }

    pub fn into_tl_admin_rights(&self) -> types::ChatAdminRights {
        types::ChatAdminRights {
            change_info: self.can_change_info,
            post_messages: self.can_post_messages,
            edit_messages: self.can_edit_messages,
            delete_messages: self.can_delete_messages,
            ban_users: self.can_restrict_members,
            invite_users: self.can_invite_users,
            pin_messages: self.can_pin_messages,
            add_admins: self.can_promote_members,
            anonymous: self.is_anonymous,
            manage_call: self.can_manage_video_chats,
            other: self.can_manage_chat,
            manage_topics: self.can_manage_topics,
            post_stories: self.can_post_stories,
            edit_stories: self.can_edit_stories,
            delete_stories: self.can_delete_stories,
            manage_direct_messages: false,
            manage_ranks: false,
            manage_linked_peers: false,
            manage_welcome_messages: false,
        }
    }

    pub fn from_tl_admin_rights(r: &types::ChatAdminRights) -> Self {
        Self {
            can_manage_chat: r.other,
            can_delete_messages: r.delete_messages,
            can_manage_video_chats: r.manage_call,
            can_restrict_members: r.ban_users,
            can_promote_members: r.add_admins,
            can_change_info: r.change_info,
            can_post_messages: r.post_messages,
            can_edit_messages: r.edit_messages,
            can_invite_users: r.invite_users,
            can_pin_messages: r.pin_messages,
            can_manage_topics: r.manage_topics,
            can_post_stories: r.post_stories,
            can_edit_stories: r.edit_stories,
            can_delete_stories: r.delete_stories,
            is_anonymous: r.anonymous,
        }
    }
}

/// Chat member details.
#[derive(Clone, Debug)]
pub struct ChatMemberInfo {
    pub user: UserInfo,
    /// `"owner"`, `"administrator"`, `"member"`, `"restricted"`, `"left"`, or `"banned"`.
    pub status: String,
    pub custom_title: Option<String>,
    pub until_date: Option<i32>,
    pub joined_date: Option<i32>,
    pub permissions: Option<ChatPermissions>,
    pub privileges: Option<ChatPrivileges>,
}

/// Forum topic details (Layer 222 `messages.*` forum API).
#[derive(Clone, Debug)]
pub struct ForumTopicInfo {
    pub id: i32,
    pub title: String,
    pub icon_color: i32,
    pub icon_emoji_id: Option<i64>,
    pub date: i32,
    pub closed: bool,
    pub pinned: bool,
    pub unread_count: i32,
    pub top_message: i32,
}

impl ForumTopicInfo {
    pub fn from_tl(t: &types::ForumTopic) -> Self {
        Self {
            id: t.id,
            title: t.title.clone(),
            icon_color: t.icon_color,
            icon_emoji_id: t.icon_emoji_id,
            date: t.date,
            closed: t.closed,
            pinned: t.pinned,
            unread_count: t.unread_count,
            top_message: t.top_message,
        }
    }
}

/// Poll option info.
#[derive(Clone, Debug)]
pub struct PollOptionInfo {
    pub text: String,
    pub data: Vec<u8>,
    pub voter_count: i32,
    pub chosen: bool,
    pub correct: bool,
}

/// Poll details.
#[derive(Clone, Debug)]
pub struct PollInfo {
    pub id: i64,
    pub question: String,
    pub options: Vec<PollOptionInfo>,
    pub closed: bool,
    pub public_voters: bool,
    pub multiple_choice: bool,
    pub quiz: bool,
    pub total_voters: i32,
}

impl PollInfo {
    pub fn from_tl(poll: &types::Poll, results: Option<&types::PollResults>) -> Self {
        let enums::TextWithEntities::TextWithEntities(q) = &poll.question;
        let total_voters = results.and_then(|r| r.total_voters).unwrap_or(0);
        let voter_list = results.and_then(|r| r.results.as_ref());

        let options = poll
            .answers
            .iter()
            .filter_map(|ans| {
                let enums::PollAnswer::PollAnswer(a) = ans else {
                    return None;
                };
                let enums::TextWithEntities::TextWithEntities(at) = &a.text;
                let mut voter_count = 0;
                let mut chosen = false;
                let mut correct = false;
                if let Some(vlist) = voter_list {
                    for v in vlist {
                        let enums::PollAnswerVoters::PollAnswerVoters(vv) = v;
                        if vv.option == a.option {
                            voter_count = vv.voters.unwrap_or(0);
                            chosen = vv.chosen;
                            correct = vv.correct;
                            break;
                        }
                    }
                }
                Some(PollOptionInfo {
                    text: at.text.clone(),
                    data: a.option.clone(),
                    voter_count,
                    chosen,
                    correct,
                })
            })
            .collect();

        Self {
            id: poll.id,
            question: q.text.clone(),
            options,
            closed: poll.closed,
            public_voters: poll.public_voters,
            multiple_choice: poll.multiple_choice,
            quiz: poll.quiz,
            total_voters,
        }
    }
}

/// Dialog list entry.
#[derive(Clone, Debug)]
pub struct DialogInfo {
    pub chat: ChatInfo,
    pub top_message_id: i32,
    pub unread_count: i32,
    pub unread_mentions_count: i32,
    pub pinned: bool,
    pub folder_id: Option<i32>,
}

/// Invite link details.
#[derive(Clone, Debug)]
pub struct InviteLinkInfo {
    pub invite_link: String,
    pub title: Option<String>,
    pub expire_date: Option<i32>,
    pub usage_limit: Option<i32>,
    pub usage: Option<i32>,
    pub creates_join_request: bool,
    pub is_revoked: bool,
    pub is_primary: bool,
}

/// Reaction input: either a standard Unicode emoji or a custom emoji document ID.
#[derive(Clone, Debug)]
pub enum ReactionInput {
    Emoji(String),
    CustomEmoji(i64),
}

impl ReactionInput {
    pub fn into_tl(&self) -> enums::Reaction {
        match self {
            Self::Emoji(e) => enums::Reaction::ReactionEmoji(Box::new(types::ReactionEmoji {
                emoticon: e.clone(),
            })),
            Self::CustomEmoji(id) => {
                enums::Reaction::ReactionCustomEmoji(Box::new(types::ReactionCustomEmoji {
                    document_id: *id,
                }))
            }
        }
    }
}

/// Bot command entry (`command`, `description`).
#[derive(Clone, Debug)]
pub struct BotCommandInfo {
    pub command: String,
    pub description: String,
}

/// Structured list item for programmatic Rich Messages (`blocks=[...]`).
#[derive(Clone, Debug, Default)]
pub struct RichListItemSpec {
    pub text: String,
    pub checkbox: bool,
    pub checked: bool,
}

/// Programmatic block specification for `InputRichMessage` (`blocks=[...]`).
#[derive(Clone, Debug, Default)]
pub struct RichBlockSpec {
    pub kind: String,
    pub text: Option<String>,
    pub language: Option<String>,
    pub title: Option<String>,
    pub collapsed: bool,
    pub open: bool,
    pub bordered: bool,
    pub striped: bool,
    pub compact: bool,
    pub rows: Vec<Vec<String>>,
    pub items: Vec<RichListItemSpec>,
    pub blocks: Vec<RichBlockSpec>,
    pub lat: Option<f64>,
    pub long: Option<f64>,
    pub zoom: Option<i32>,
    pub w: Option<i32>,
    pub h: Option<i32>,
}

/// Structured list item parsed from an incoming `RichMessage`.
#[derive(Clone, Debug, Default)]
pub struct RichListItemData {
    pub text: String,
    pub checkbox: bool,
    pub checked: bool,
}

/// Structured block parsed from an incoming `RichMessage`.
#[derive(Clone, Debug, Default)]
pub struct RichBlockData {
    pub kind: String,
    pub text: Option<String>,
    pub language: Option<String>,
    pub title: Option<String>,
    pub collapsed: bool,
    pub open: bool,
    pub bordered: bool,
    pub striped: bool,
    pub compact: bool,
    pub rows: Vec<Vec<String>>,
    pub items: Vec<RichListItemData>,
    pub blocks: Vec<RichBlockData>,
    pub photo_id: Option<i64>,
    pub video_id: Option<i64>,
    pub audio_id: Option<i64>,
    pub document_id: Option<i64>,
    pub lat: Option<f64>,
    pub long: Option<f64>,
    pub zoom: Option<i32>,
}

/// Structured incoming Telegram `RichMessage`.
#[derive(Clone, Debug, Default)]
pub struct RichMessageData {
    pub rtl: bool,
    pub part: bool,
    pub blocks: Vec<RichBlockData>,
}

/// Emitted when a user clicks Stop on a `send_rich_message_draft(can_stop=True)` stream.
#[derive(Clone, Debug)]
pub struct StoppedMessageGenerationUpdate {
    pub user_id: i64,
    pub draft_id: i64,
    pub top_msg_id: Option<i32>,
}

/// Inline query article result specification.
#[derive(Clone, Debug)]
pub struct InlineResultArticleSpec {
    pub id: String,
    pub title: String,
    pub message_text: String,
    pub parse_mode: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub thumb_url: Option<String>,
    pub reply_markup: Option<ReplyMarkupInput>,
    pub rich_message: Option<crate::messages::RichMessageInput>,
}

/// Single item in a media album (`send_media_group`).
#[derive(Clone, Debug)]
pub struct InputAlbumItem {
    /// `"photo"`, `"video"`, `"document"`, or `"audio"`.
    pub kind: String,
    /// Local file path or `file_id`.
    pub source: String,
    pub caption: Option<String>,
    pub parse_mode: Option<String>,
}

/// Specification for a single inline keyboard button.
#[derive(Clone, Debug)]
pub struct InlineButtonSpec {
    pub text: String,
    pub callback_data: Option<Vec<u8>>,
    pub url: Option<String>,
    pub switch_inline_query: Option<String>,
    pub switch_inline_query_current_chat: Option<String>,
    pub web_app_url: Option<String>,
    pub copy_text: Option<String>,
    /// Optional button color style: `"primary"`, `"danger"`, or `"success"`.
    pub style: Option<String>,
    /// Optional custom emoji document ID displayed as the button icon.
    pub icon_custom_emoji_id: Option<i64>,
}

impl InlineButtonSpec {
    pub fn callback(text: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self {
            text: text.into(),
            callback_data: Some(data.into()),
            url: None,
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            web_app_url: None,
            copy_text: None,
            style: None,
            icon_custom_emoji_id: None,
        }
    }

    pub fn url(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            callback_data: None,
            url: Some(url.into()),
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            web_app_url: None,
            copy_text: None,
            style: None,
            icon_custom_emoji_id: None,
        }
    }

    fn tl_style(&self) -> Option<enums::KeyboardButtonStyle> {
        let s = self.style.as_deref().map(|v| v.trim().to_ascii_lowercase());
        let bg_primary = matches!(s.as_deref(), Some("primary" | "blue"));
        let bg_danger = matches!(s.as_deref(), Some("danger" | "destructive" | "red"));
        let bg_success = matches!(s.as_deref(), Some("success" | "green"));
        if bg_primary || bg_danger || bg_success || self.icon_custom_emoji_id.is_some() {
            Some(enums::KeyboardButtonStyle::KeyboardButtonStyle(Box::new(
                types::KeyboardButtonStyle {
                    bg_primary,
                    bg_danger,
                    bg_success,
                    icon: self.icon_custom_emoji_id,
                },
            )))
        } else {
            None
        }
    }

    pub fn into_tl(&self) -> enums::KeyboardInlineButton {
        let btn_type = if let Some(copy) = &self.copy_text {
            enums::InlineButtonType::InlineButtonTypeCopy(Box::new(types::InlineButtonTypeCopy {
                copy_text: copy.clone(),
            }))
        } else if let Some(web_url) = &self.web_app_url {
            enums::InlineButtonType::InlineButtonTypeWebView(Box::new(
                types::InlineButtonTypeWebView {
                    url: web_url.clone(),
                },
            ))
        } else if let Some(q) = &self.switch_inline_query_current_chat {
            enums::InlineButtonType::InlineButtonTypeSwitchInline(Box::new(
                types::InlineButtonTypeSwitchInline {
                    same_peer: true,
                    query: q.clone(),
                    peer_types: None,
                },
            ))
        } else if let Some(q) = &self.switch_inline_query {
            enums::InlineButtonType::InlineButtonTypeSwitchInline(Box::new(
                types::InlineButtonTypeSwitchInline {
                    same_peer: false,
                    query: q.clone(),
                    peer_types: None,
                },
            ))
        } else if let Some(url) = &self.url {
            enums::InlineButtonType::InlineButtonTypeUrl(Box::new(types::InlineButtonTypeUrl {
                url: url.clone(),
            }))
        } else if let Some(data) = &self.callback_data {
            enums::InlineButtonType::InlineButtonTypeCallback(Box::new(
                types::InlineButtonTypeCallback {
                    requires_password: false,
                    data: data.clone(),
                },
            ))
        } else {
            enums::InlineButtonType::InlineButtonTypeDisabled
        };

        enums::KeyboardInlineButton::KeyboardInlineButton(Box::new(types::KeyboardInlineButton {
            style: self.tl_style(),
            text: self.text.clone(),
            r#type: btn_type,
        }))
    }
}

/// Specification for a single reply keyboard button.
#[derive(Clone, Debug)]
pub struct ReplyButtonSpec {
    pub text: String,
    pub request_contact: bool,
    pub request_location: bool,
    pub request_poll: Option<bool>,
    pub web_app_url: Option<String>,
}

impl ReplyButtonSpec {
    pub fn into_tl(&self) -> enums::KeyboardButton {
        let btn_type = if let Some(url) = &self.web_app_url {
            enums::ButtonType::ButtonTypeSimpleWebView(Box::new(types::ButtonTypeSimpleWebView {
                url: url.clone(),
            }))
        } else if self.request_contact {
            enums::ButtonType::ButtonTypeRequestPhone
        } else if self.request_location {
            enums::ButtonType::ButtonTypeRequestGeoLocation
        } else if let Some(quiz) = self.request_poll {
            enums::ButtonType::ButtonTypeRequestPoll(Box::new(types::ButtonTypeRequestPoll {
                quiz: Some(quiz),
            }))
        } else {
            enums::ButtonType::ButtonTypeDefault
        };

        enums::KeyboardButton::KeyboardButton(Box::new(types::KeyboardButton {
            style: None,
            text: self.text.clone(),
            r#type: btn_type,
        }))
    }
}

/// Unified reply markup input accepted by send/edit methods.
#[derive(Clone, Debug)]
pub enum ReplyMarkupInput {
    Inline {
        rows: Vec<Vec<InlineButtonSpec>>,
    },
    Keyboard {
        rows: Vec<Vec<ReplyButtonSpec>>,
        resize: bool,
        single_use: bool,
        selective: bool,
        persistent: bool,
        placeholder: Option<String>,
    },
    Remove {
        selective: bool,
    },
    ForceReply {
        single_use: bool,
        selective: bool,
        placeholder: Option<String>,
    },
}

impl ReplyMarkupInput {
    pub fn into_tl(&self) -> enums::ReplyMarkup {
        match self {
            Self::Inline { rows } => {
                let tl_rows = rows
                    .iter()
                    .map(|row| {
                        enums::KeyboardInlineButtonRow::KeyboardInlineButtonRow(Box::new(
                            types::KeyboardInlineButtonRow {
                                buttons: row.iter().map(|b| b.into_tl()).collect(),
                            },
                        ))
                    })
                    .collect();
                enums::ReplyMarkup::ReplyInlineMarkup(Box::new(types::ReplyInlineMarkup {
                    force_reply: false,
                    rows: tl_rows,
                }))
            }
            Self::Keyboard {
                rows,
                resize,
                single_use,
                selective,
                persistent,
                placeholder,
            } => {
                let tl_rows = rows
                    .iter()
                    .map(|row| {
                        enums::KeyboardButtonRow::KeyboardButtonRow(Box::new(
                            types::KeyboardButtonRow {
                                buttons: row.iter().map(|b| b.into_tl()).collect(),
                            },
                        ))
                    })
                    .collect();
                enums::ReplyMarkup::ReplyKeyboardMarkup(Box::new(types::ReplyKeyboardMarkup {
                    resize: *resize,
                    single_use: *single_use,
                    selective: *selective,
                    persistent: *persistent,
                    force_reply: false,
                    rows: tl_rows,
                    placeholder: placeholder.clone(),
                }))
            }
            Self::Remove { selective } => {
                enums::ReplyMarkup::ReplyKeyboardHide(Box::new(types::ReplyKeyboardHide {
                    selective: *selective,
                }))
            }
            Self::ForceReply {
                single_use,
                selective,
                placeholder,
            } => enums::ReplyMarkup::ReplyKeyboardForceReply(Box::new(
                types::ReplyKeyboardForceReply {
                    single_use: *single_use,
                    selective: *selective,
                    placeholder: placeholder.clone(),
                },
            )),
        }
    }
}

/// Rich incoming or fetched Telegram message.
#[derive(Clone, Debug, Default)]
pub struct IncomingMessage {
    pub id: i32,
    pub chat_id: i64,
    pub sender_id: i64,
    pub text: String,
    pub date: i32,
    pub edit_date: Option<i32>,
    pub outgoing: bool,
    /// `"private"`, `"group"`, `"supergroup"`, `"channel"`, or `"forum"`.
    pub chat_type: String,
    pub media: Option<MediaInfo>,
    pub reply_to_message_id: Option<i32>,
    pub message_thread_id: Option<i32>,
    pub grouped_id: Option<i64>,
    pub forward_from_id: Option<i64>,
    pub entities: Vec<enums::MessageEntity>,
    pub views: Option<i32>,
    pub has_spoiler: bool,
    pub has_rich_message: bool,
    pub rich_message: Option<RichMessageData>,
    pub is_service: bool,
    pub service_action: Option<String>,
    pub poll: Option<PollInfo>,
    pub via_bot_id: Option<i64>,
    pub mentioned: bool,
    /// Populated automatically in Rust when matched by a `FilterExpr::Command`.
    pub command: Option<String>,
    /// Populated automatically in Rust when matched by a `FilterExpr::Command`.
    pub args: String,
    /// Automatically populated from the in-memory entity cache (zero extra RPCs).
    pub sender: Option<UserInfo>,
    /// Automatically populated from the in-memory entity cache (zero extra RPCs).
    pub chat: Option<ChatInfo>,
}

/// Incoming inline button callback query.
#[derive(Clone, Debug)]
pub struct IncomingCallbackQuery {
    pub id: i64,
    pub user_id: i64,
    pub chat_id: i64,
    pub message_id: i32,
    pub data: String,
    pub chat_type: String,
    pub chat_instance: i64,
    pub inline_message_id: Option<Vec<u8>>,
}

/// Incoming inline bot query (`@bot query`).
#[derive(Clone, Debug)]
pub struct IncomingInlineQuery {
    pub id: i64,
    pub user_id: i64,
    pub query: String,
    pub offset: String,
    pub chat_type: Option<String>,
}

/// Incoming chosen inline result event.
#[derive(Clone, Debug)]
pub struct IncomingChosenInlineResult {
    pub result_id: String,
    pub user_id: i64,
    pub query: String,
    pub inline_message_id: Option<Vec<u8>>,
}

/// Incoming chat member join / leave / promotion / ban event.
#[derive(Clone, Debug)]
pub struct IncomingChatMemberUpdated {
    pub chat_id: i64,
    pub actor_user_id: i64,
    pub user_id: i64,
    pub date: i32,
    pub old_status: Option<String>,
    pub new_status: Option<String>,
}

/// Incoming chat join request event.
#[derive(Clone, Debug)]
pub struct IncomingChatJoinRequest {
    pub chat_id: i64,
    pub user_id: i64,
    pub date: i32,
    pub bio: String,
    pub invite_link: Option<String>,
}

/// Incoming message reaction update.
#[derive(Clone, Debug)]
pub struct IncomingMessageReaction {
    pub chat_id: i64,
    pub message_id: i32,
    pub user_id: Option<i64>,
    pub date: i32,
    pub old_reactions: Vec<String>,
    pub new_reactions: Vec<String>,
}

/// Unified event emitted by the Rust MTProto update loop.
#[derive(Clone, Debug)]
pub enum IncomingEvent {
    Message(IncomingMessage),
    EditedMessage(IncomingMessage),
    DeletedMessages {
        chat_id: Option<i64>,
        message_ids: Vec<i32>,
    },
    CallbackQuery(IncomingCallbackQuery),
    InlineQuery(IncomingInlineQuery),
    ChosenInlineResult(IncomingChosenInlineResult),
    StoppedMessageGeneration(StoppedMessageGenerationUpdate),
    ChatMemberUpdated(IncomingChatMemberUpdated),
    ChatJoinRequest(IncomingChatJoinRequest),
    MessageReaction(IncomingMessageReaction),
    Poll(PollInfo),
    UserStatus {
        user_id: i64,
        status: String,
        was_online: Option<i32>,
    },
    PreCheckoutQuery(IncomingPreCheckoutQuery),
    ShippingQuery(IncomingShippingQuery),
    BusinessConnection(BusinessConnectionInfo),
    BusinessMessage(IncomingMessage),
    EditedBusinessMessage(IncomingMessage),
    DeletedBusinessMessages(IncomingDeletedBusinessMessages),
    Story(StoryInfo),
    ChatBoost(IncomingChatBoost),
    LoginToken,
    Raw {
        constructor_id: u32,
        bytes: Vec<u8>,
    },
}


// =============================================================================
// GramRs v3 Complete Domain Types (Account, Stories, Payments/Stars/Gifts,
// Boosts, Folders/Chatlists, Business, Stickers, Translate/Transcribe, AdminLog)
// =============================================================================

#[derive(Clone, Debug, Default)]
pub struct AuthorizationInfo {
    pub hash: i64,
    pub current: bool,
    pub official_app: bool,
    pub password_pending: bool,
    pub unconfirmed: bool,
    pub device_model: String,
    pub platform: String,
    pub system_version: String,
    pub api_id: i32,
    pub app_name: String,
    pub app_version: String,
    pub date_created: i32,
    pub date_active: i32,
    pub ip: String,
    pub country: String,
    pub region: String,
}

#[derive(Clone, Debug, Default)]
pub struct EmojiStatusInfo {
    pub custom_emoji_id: Option<i64>,
    pub until_date: Option<i32>,
    pub collectible_id: Option<i64>,
    pub title: Option<String>,
    pub slug: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BirthdayInfo {
    pub day: i32,
    pub month: i32,
    pub year: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct PhotoInfo {
    pub id: i64,
    pub access_hash: i64,
    pub file_reference: Vec<u8>,
    pub date: i32,
    pub dc_id: i32,
    pub has_video: bool,
    pub file_id: String,
    pub file_unique_id: String,
}

#[derive(Clone, Debug, Default)]
pub struct StoryInfo {
    pub id: i32,
    pub chat_id: i64,
    pub from_id: Option<i64>,
    pub date: i32,
    pub expire_date: i32,
    pub caption: Option<String>,
    pub pinned: bool,
    pub public: bool,
    pub close_friends: bool,
    pub contacts: bool,
    pub selected_contacts: bool,
    pub noforwards: bool,
    pub edited: bool,
    pub outgoing: bool,
    pub views_count: Option<i32>,
    pub forwards_count: Option<i32>,
    pub reactions_count: Option<i32>,
    pub media: Option<MediaInfo>,
    pub albums: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct StoryAlbumInfo {
    pub album_id: i32,
    pub title: String,
}

#[derive(Clone, Debug, Default)]
pub struct StarsBalanceInfo {
    pub amount: i64,
    pub nanos: i32,
    pub is_ton: bool,
}

#[derive(Clone, Debug, Default)]
pub struct StarsTransactionInfo {
    pub id: String,
    pub amount: i64,
    pub nanos: i32,
    pub is_ton: bool,
    pub date: i32,
    pub peer_type: String,
    pub peer_id: Option<i64>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub msg_id: Option<i32>,
    pub refund: bool,
    pub pending: bool,
    pub failed: bool,
    pub is_gift: bool,
    pub is_reaction: bool,
    pub is_stargift_upgrade: bool,
}

#[derive(Clone, Debug, Default)]
pub struct StarGiftInfo {
    pub id: i64,
    pub title: Option<String>,
    pub stars: i64,
    pub convert_stars: i64,
    pub upgrade_stars: Option<i64>,
    pub limited: bool,
    pub sold_out: bool,
    pub birthday: bool,
    pub require_premium: bool,
    pub availability_remains: Option<i32>,
    pub availability_total: Option<i32>,
    pub is_unique: bool,
    pub slug: Option<String>,
    pub num: Option<i32>,
    pub sticker_document_id: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct SavedStarGiftInfo {
    pub gift: StarGiftInfo,
    pub from_id: Option<i64>,
    pub date: i32,
    pub msg_id: Option<i32>,
    pub saved_id: Option<i64>,
    pub message: Option<String>,
    pub name_hidden: bool,
    pub unsaved: bool,
    pub refunded: bool,
    pub can_upgrade: bool,
    pub pinned_to_top: bool,
    pub convert_stars: Option<i64>,
    pub upgrade_stars: Option<i64>,
    pub transfer_stars: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct GiftCodeInfo {
    pub slug: String,
    pub via_giveaway: bool,
    pub from_id: Option<i64>,
    pub to_id: Option<i64>,
    pub giveaway_msg_id: Option<i32>,
    pub date: i32,
    pub days: i32,
    pub used_date: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct BoostInfo {
    pub id: String,
    pub user_id: Option<i64>,
    pub date: i32,
    pub expires: i32,
    pub gift: bool,
    pub giveaway: bool,
    pub unclaimed: bool,
    pub giveaway_msg_id: Option<i32>,
    pub used_gift_slug: Option<String>,
    pub multiplier: Option<i32>,
    pub stars: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct MyBoostInfo {
    pub slot: i32,
    pub peer_id: Option<i64>,
    pub date: i32,
    pub expires: i32,
    pub cooldown_until_date: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct BoostsStatusInfo {
    pub my_boost: bool,
    pub level: i32,
    pub current_level_boosts: i32,
    pub boosts: i32,
    pub gift_boosts: Option<i32>,
    pub next_level_boosts: Option<i32>,
    pub boost_url: String,
    pub my_boost_slots: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct DialogFilterInfo {
    pub id: i32,
    pub title: String,
    pub emoticon: Option<String>,
    pub color: Option<i32>,
    pub is_chatlist: bool,
    pub contacts: bool,
    pub non_contacts: bool,
    pub groups: bool,
    pub broadcasts: bool,
    pub bots: bool,
    pub exclude_muted: bool,
    pub exclude_read: bool,
    pub exclude_archived: bool,
    pub pinned_peer_ids: Vec<i64>,
    pub include_peer_ids: Vec<i64>,
    pub exclude_peer_ids: Vec<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct ChatlistInviteInfo {
    pub title: String,
    pub emoticon: Option<String>,
    pub already_joined: bool,
    pub filter_id: Option<i32>,
    pub peer_ids: Vec<i64>,
    pub missing_peer_ids: Vec<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct BusinessConnectionInfo {
    pub connection_id: String,
    pub user_id: i64,
    pub dc_id: i32,
    pub date: i32,
    pub disabled: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BusinessChatLinkInfo {
    pub link: String,
    pub message: String,
    pub title: Option<String>,
    pub views: i32,
}

#[derive(Clone, Debug, Default)]
pub struct QuickReplyInfo {
    pub shortcut_id: i32,
    pub shortcut: String,
    pub top_message: i32,
    pub count: i32,
}

#[derive(Clone, Debug, Default)]
pub struct StickerSetInfo {
    pub id: i64,
    pub access_hash: i64,
    pub title: String,
    pub short_name: String,
    pub count: i32,
    pub official: bool,
    pub masks: bool,
    pub emojis: bool,
    pub archived: bool,
    pub stickers: Vec<MediaInfo>,
}

#[derive(Clone, Debug, Default)]
pub struct TranscribedAudioInfo {
    pub transcription_id: i64,
    pub text: String,
    pub pending: bool,
    pub trial_remains_num: Option<i32>,
    pub trial_remains_until_date: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct AvailableEffectInfo {
    pub id: i64,
    pub emoticon: String,
    pub premium_required: bool,
    pub effect_sticker_id: i64,
    pub effect_animation_id: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct ReadParticipantInfo {
    pub user_id: i64,
    pub date: i32,
}

#[derive(Clone, Debug, Default)]
pub struct MessageViewsInfo {
    pub views: Option<i32>,
    pub forwards: Option<i32>,
    pub replies_count: Option<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct AdminLogEventInfo {
    pub id: i64,
    pub date: i32,
    pub user_id: i64,
    pub action: String,
}

#[derive(Clone, Debug, Default)]
pub struct BotInfoResult {
    pub name: String,
    pub about: String,
    pub description: String,
}

#[derive(Clone, Debug, Default)]
pub struct InlineBotResultItem {
    pub id: String,
    pub result_type: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct InlineBotResultsInfo {
    pub query_id: i64,
    pub gallery: bool,
    pub next_offset: Option<String>,
    pub cache_time: i32,
    pub results: Vec<InlineBotResultItem>,
}

#[derive(Clone, Debug, Default)]
pub struct FoundContactsInfo {
    pub users: Vec<UserInfo>,
    pub chats: Vec<ChatInfo>,
}

#[derive(Clone, Debug, Default)]
pub struct ShippingOptionInput {
    pub id: String,
    pub title: String,
    pub prices: Vec<(String, i64)>,
}


// =============================================================================
// GramRs v4 Zero-Gaps Domain & Event Types
// =============================================================================

#[derive(Clone, Debug, Default)]
pub struct IncomingPreCheckoutQuery {
    pub id: i64,
    pub user_id: i64,
    pub currency: String,
    pub total_amount: i64,
    pub payload: Vec<u8>,
    pub shipping_option_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct IncomingShippingQuery {
    pub id: i64,
    pub user_id: i64,
    pub payload: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct IncomingDeletedBusinessMessages {
    pub connection_id: String,
    pub chat_id: i64,
    pub message_ids: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct IncomingChatBoost {
    pub chat_id: i64,
    pub boost: BoostInfo,
}

#[derive(Clone, Debug, Default)]
pub struct PrivacyRuleInfo {
    pub kind: String,
    pub users: Vec<i64>,
    pub chats: Vec<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct GlobalPrivacySettingsInfo {
    pub archive_and_mute_new_noncontact_peers: bool,
    pub keep_archived_unmuted: bool,
    pub keep_archived_folders: bool,
    pub hide_read_marks: bool,
    pub new_noncontact_peers_require_premium: bool,
    pub display_gifts_button: bool,
    pub noncontact_peers_paid_stars: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct ChatInviteImporterInfo {
    pub user_id: i64,
    pub date: i32,
    pub requested: bool,
    pub via_chatlist: bool,
    pub about: Option<String>,
    pub approved_by: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct StoryViewInfo {
    pub user_id: i64,
    pub date: i32,
    pub blocked: bool,
    pub blocked_my_stories_from: bool,
    pub reaction: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct StarGiftCollectionInfo {
    pub collection_id: i32,
    pub title: String,
    pub gifts_count: i32,
}

#[derive(Clone, Debug, Default)]
pub struct PaymentFormInfo {
    pub form_id: i64,
    pub bot_id: i64,
    pub title: String,
    pub description: String,
    pub currency: String,
    pub is_stars: bool,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct UploadedFileInfo {
    pub id: i64,
    pub parts: i32,
    pub name: String,
    pub is_big: bool,
}
