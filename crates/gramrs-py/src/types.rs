use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use gramrs_mtproto::{
    unparse_html, unparse_markdown, BotCommandInfo, ChatInfo, ChatMemberInfo,
    ChatPermissions as CoreChatPermissions, ChatPrivileges as CoreChatPrivileges, DialogInfo,
    ForumTopicInfo, IncomingCallbackQuery, IncomingChatJoinRequest, IncomingChatMemberUpdated,
    IncomingEvent, IncomingInlineQuery, IncomingMessage, IncomingMessageReaction, InviteLinkInfo,
    MediaInfo, PeerRef, PollInfo, PollOptionInfo, ProgressCallback, QrLoginToken, ReactionInput,
    RichMessageInput, SendMediaOptions, SendMessageOptions, SentCodeInfo, TelegramClient, UserInfo,
};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use crate::errors::to_py_err;
use crate::filters::Filter;
use crate::keyboards::{extract_reply_markup, InlineQueryResultArticle, InputMedia};

/// Converts `int | str | User | Chat | Message` into a Rust `PeerRef`.
pub fn extract_peer_ref(obj: &Bound<'_, PyAny>) -> PyResult<PeerRef> {
    if let Ok(id) = obj.extract::<i64>() {
        return Ok(PeerRef::Id(id));
    }
    if let Ok(s) = obj.extract::<String>() {
        return Ok(PeerRef::from_str_or_id(&s));
    }
    if let Ok(u) = obj.extract::<PyRef<'_, User>>() {
        return Ok(PeerRef::Id(u.id));
    }
    if let Ok(c) = obj.extract::<PyRef<'_, Chat>>() {
        return Ok(PeerRef::Id(c.id));
    }
    if let Ok(m) = obj.extract::<PyRef<'_, Message>>() {
        return Ok(PeerRef::Id(m.chat_id));
    }
    Err(PyTypeError::new_err(
        "peer/chat must be int, str, User, Chat, or Message",
    ))
}

/// Converts an optional Python `progress(current, total)` callback into a Rust `ProgressCallback`.
pub fn make_progress_cb(cb: Option<Py<PyAny>>) -> Option<ProgressCallback> {
    cb.map(|py_cb| {
        let cancelled = Arc::new(AtomicBool::new(false));
        Arc::new(move |current: u64, total: u64| -> bool {
            if cancelled.load(Ordering::Relaxed) {
                return false;
            }
            Python::attach(|py| match py_cb.bind(py).call1((current, total)) {
                Ok(_) => true,
                Err(err) => {
                    if err.is_instance_of::<crate::errors::StopTransmission>(py) {
                        cancelled.store(true, Ordering::Relaxed);
                        false
                    } else {
                        true
                    }
                }
            })
        }) as ProgressCallback
    })
}

/// Converts `str | int | list[str | int] | None` into `Vec<ReactionInput>`.
pub fn extract_reactions(obj: Option<&Bound<'_, PyAny>>) -> PyResult<Vec<ReactionInput>> {
    let Some(v) = obj else {
        return Ok(Vec::new());
    };
    if v.is_none() {
        return Ok(Vec::new());
    }
    if let Ok(s) = v.extract::<String>() {
        return Ok(if s.is_empty() {
            Vec::new()
        } else {
            vec![ReactionInput::Emoji(s)]
        });
    }
    if let Ok(id) = v.extract::<i64>() {
        return Ok(vec![ReactionInput::CustomEmoji(id)]);
    }
    if let Ok(list) = v.extract::<Vec<Bound<'_, PyAny>>>() {
        let mut out = Vec::with_capacity(list.len());
        for item in list {
            if let Ok(s) = item.extract::<String>() {
                out.push(ReactionInput::Emoji(s));
            } else if let Ok(id) = item.extract::<i64>() {
                out.push(ReactionInput::CustomEmoji(id));
            } else {
                return Err(PyTypeError::new_err(
                    "reaction items must be emoji str or custom_emoji_id int",
                ));
            }
        }
        return Ok(out);
    }
    Err(PyTypeError::new_err(
        "emoji must be str, int, list[str | int], or None",
    ))
}

// ─── Positive-logic Permissions & Privileges ─────────────────────────────────

#[pyclass(get_all, set_all, from_py_object)]
#[derive(Clone, Debug)]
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

impl ChatPermissions {
    pub fn from_core(p: CoreChatPermissions) -> Self {
        Self {
            can_send_messages: p.can_send_messages,
            can_send_media_messages: p.can_send_media_messages,
            can_send_photos: p.can_send_photos,
            can_send_videos: p.can_send_videos,
            can_send_video_notes: p.can_send_video_notes,
            can_send_voice_notes: p.can_send_voice_notes,
            can_send_audios: p.can_send_audios,
            can_send_documents: p.can_send_documents,
            can_send_polls: p.can_send_polls,
            can_send_other_messages: p.can_send_other_messages,
            can_add_web_page_previews: p.can_add_web_page_previews,
            can_change_info: p.can_change_info,
            can_invite_users: p.can_invite_users,
            can_pin_messages: p.can_pin_messages,
            can_manage_topics: p.can_manage_topics,
        }
    }

    pub fn to_core(&self) -> CoreChatPermissions {
        CoreChatPermissions {
            can_send_messages: self.can_send_messages,
            can_send_media_messages: self.can_send_media_messages,
            can_send_photos: self.can_send_photos,
            can_send_videos: self.can_send_videos,
            can_send_video_notes: self.can_send_video_notes,
            can_send_voice_notes: self.can_send_voice_notes,
            can_send_audios: self.can_send_audios,
            can_send_documents: self.can_send_documents,
            can_send_polls: self.can_send_polls,
            can_send_other_messages: self.can_send_other_messages,
            can_add_web_page_previews: self.can_add_web_page_previews,
            can_change_info: self.can_change_info,
            can_invite_users: self.can_invite_users,
            can_pin_messages: self.can_pin_messages,
            can_manage_topics: self.can_manage_topics,
        }
    }
}

#[pymethods]
impl ChatPermissions {
    #[new]
    #[pyo3(signature = (
        can_send_messages=false,
        can_send_media_messages=false,
        can_send_photos=false,
        can_send_videos=false,
        can_send_video_notes=false,
        can_send_voice_notes=false,
        can_send_audios=false,
        can_send_documents=false,
        can_send_polls=false,
        can_send_other_messages=false,
        can_add_web_page_previews=false,
        can_change_info=false,
        can_invite_users=false,
        can_pin_messages=false,
        can_manage_topics=false
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        can_send_messages: bool,
        can_send_media_messages: bool,
        can_send_photos: bool,
        can_send_videos: bool,
        can_send_video_notes: bool,
        can_send_voice_notes: bool,
        can_send_audios: bool,
        can_send_documents: bool,
        can_send_polls: bool,
        can_send_other_messages: bool,
        can_add_web_page_previews: bool,
        can_change_info: bool,
        can_invite_users: bool,
        can_pin_messages: bool,
        can_manage_topics: bool,
    ) -> Self {
        Self {
            can_send_messages,
            can_send_media_messages,
            can_send_photos,
            can_send_videos,
            can_send_video_notes,
            can_send_voice_notes,
            can_send_audios,
            can_send_documents,
            can_send_polls,
            can_send_other_messages,
            can_add_web_page_previews,
            can_change_info,
            can_invite_users,
            can_pin_messages,
            can_manage_topics,
        }
    }

    #[staticmethod]
    pub fn all() -> Self {
        Self::from_core(CoreChatPermissions::all())
    }

    #[staticmethod]
    pub fn none() -> Self {
        Self::from_core(CoreChatPermissions::none())
    }

    #[staticmethod]
    pub fn read_only() -> Self {
        Self::from_core(CoreChatPermissions::read_only())
    }

    #[staticmethod]
    pub fn text_only() -> Self {
        Self::from_core(CoreChatPermissions::text_only())
    }

    #[staticmethod]
    pub fn media_only() -> Self {
        Self::from_core(CoreChatPermissions::media_only())
    }
}

#[pyclass(get_all, set_all, from_py_object)]
#[derive(Clone, Debug)]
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

impl ChatPrivileges {
    pub fn from_core(p: CoreChatPrivileges) -> Self {
        Self {
            can_manage_chat: p.can_manage_chat,
            can_delete_messages: p.can_delete_messages,
            can_manage_video_chats: p.can_manage_video_chats,
            can_restrict_members: p.can_restrict_members,
            can_promote_members: p.can_promote_members,
            can_change_info: p.can_change_info,
            can_post_messages: p.can_post_messages,
            can_edit_messages: p.can_edit_messages,
            can_invite_users: p.can_invite_users,
            can_pin_messages: p.can_pin_messages,
            can_manage_topics: p.can_manage_topics,
            can_post_stories: p.can_post_stories,
            can_edit_stories: p.can_edit_stories,
            can_delete_stories: p.can_delete_stories,
            is_anonymous: p.is_anonymous,
        }
    }

    pub fn to_core(&self) -> CoreChatPrivileges {
        CoreChatPrivileges {
            can_manage_chat: self.can_manage_chat,
            can_delete_messages: self.can_delete_messages,
            can_manage_video_chats: self.can_manage_video_chats,
            can_restrict_members: self.can_restrict_members,
            can_promote_members: self.can_promote_members,
            can_change_info: self.can_change_info,
            can_post_messages: self.can_post_messages,
            can_edit_messages: self.can_edit_messages,
            can_invite_users: self.can_invite_users,
            can_pin_messages: self.can_pin_messages,
            can_manage_topics: self.can_manage_topics,
            can_post_stories: self.can_post_stories,
            can_edit_stories: self.can_edit_stories,
            can_delete_stories: self.can_delete_stories,
            is_anonymous: self.is_anonymous,
        }
    }
}

#[pymethods]
impl ChatPrivileges {
    #[new]
    #[pyo3(signature = (
        can_manage_chat=false,
        can_delete_messages=false,
        can_manage_video_chats=false,
        can_restrict_members=false,
        can_promote_members=false,
        can_change_info=false,
        can_post_messages=false,
        can_edit_messages=false,
        can_invite_users=false,
        can_pin_messages=false,
        can_manage_topics=false,
        can_post_stories=false,
        can_edit_stories=false,
        can_delete_stories=false,
        is_anonymous=false
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        can_manage_chat: bool,
        can_delete_messages: bool,
        can_manage_video_chats: bool,
        can_restrict_members: bool,
        can_promote_members: bool,
        can_change_info: bool,
        can_post_messages: bool,
        can_edit_messages: bool,
        can_invite_users: bool,
        can_pin_messages: bool,
        can_manage_topics: bool,
        can_post_stories: bool,
        can_edit_stories: bool,
        can_delete_stories: bool,
        is_anonymous: bool,
    ) -> Self {
        Self {
            can_manage_chat,
            can_delete_messages,
            can_manage_video_chats,
            can_restrict_members,
            can_promote_members,
            can_change_info,
            can_post_messages,
            can_edit_messages,
            can_invite_users,
            can_pin_messages,
            can_manage_topics,
            can_post_stories,
            can_edit_stories,
            can_delete_stories,
            is_anonymous,
        }
    }

    #[staticmethod]
    pub fn full_admin() -> Self {
        Self::from_core(CoreChatPrivileges::full_admin())
    }

    #[staticmethod]
    pub fn moderator() -> Self {
        Self::from_core(CoreChatPrivileges::moderator())
    }

    #[staticmethod]
    pub fn none() -> Self {
        Self::from_core(CoreChatPrivileges::none())
    }
}

// ─── Value Types ─────────────────────────────────────────────────────────────

#[pyclass(from_py_object)]
#[derive(Clone, Debug)]
pub struct Media {
    pub inner: MediaInfo,
    #[pyo3(get)]
    pub kind: String,
    #[pyo3(get)]
    pub id: i64,
    #[pyo3(get)]
    pub size: i64,
    #[pyo3(get)]
    pub file_name: Option<String>,
    #[pyo3(get)]
    pub mime_type: Option<String>,
    #[pyo3(get)]
    pub width: Option<i32>,
    #[pyo3(get)]
    pub height: Option<i32>,
    #[pyo3(get)]
    pub duration: Option<f64>,
    #[pyo3(get)]
    pub title: Option<String>,
    #[pyo3(get)]
    pub performer: Option<String>,
    #[pyo3(get)]
    pub dc_id: i32,
    #[pyo3(get)]
    pub file_id: String,
    #[pyo3(get)]
    pub file_unique_id: String,
}

impl Media {
    pub fn from_core(m: MediaInfo) -> Self {
        let file_id = m.file_id();
        let file_unique_id = m.file_unique_id();
        Self {
            kind: m.kind.clone(),
            id: m.id,
            size: m.size,
            file_name: m.file_name.clone(),
            mime_type: m.mime_type.clone(),
            width: m.width,
            height: m.height,
            duration: m.duration,
            title: m.title.clone(),
            performer: m.performer.clone(),
            dc_id: m.dc_id,
            file_id,
            file_unique_id,
            inner: m,
        }
    }
}

#[pymethods]
impl Media {
    #[getter]
    pub fn file_size(&self) -> i64 {
        self.size
    }

    fn __repr__(&self) -> String {
        format!(
            "Media(kind={:?}, id={}, size={}, dc_id={})",
            self.kind, self.id, self.size, self.dc_id
        )
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct PollOption {
    pub text: String,
    pub voter_count: i32,
    pub chosen: bool,
    pub correct: bool,
}

impl PollOption {
    pub fn from_core(o: PollOptionInfo) -> Self {
        Self {
            text: o.text,
            voter_count: o.voter_count,
            chosen: o.chosen,
            correct: o.correct,
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct Poll {
    pub id: i64,
    pub question: String,
    pub options: Vec<PollOption>,
    pub closed: bool,
    pub public_voters: bool,
    pub multiple_choice: bool,
    pub quiz: bool,
    pub total_voters: i32,
}

impl Poll {
    pub fn from_core(p: PollInfo) -> Self {
        Self {
            id: p.id,
            question: p.question,
            options: p.options.into_iter().map(PollOption::from_core).collect(),
            closed: p.closed,
            public_voters: p.public_voters,
            multiple_choice: p.multiple_choice,
            quiz: p.quiz,
            total_voters: p.total_voters,
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ForumTopic {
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

impl ForumTopic {
    pub fn from_core(t: ForumTopicInfo) -> Self {
        Self {
            id: t.id,
            title: t.title,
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

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct InviteLink {
    pub invite_link: String,
    pub title: Option<String>,
    pub expire_date: Option<i32>,
    pub usage_limit: Option<i32>,
    pub usage: Option<i32>,
    pub creates_join_request: bool,
    pub is_revoked: bool,
    pub is_primary: bool,
}

impl InviteLink {
    pub fn from_core(i: InviteLinkInfo) -> Self {
        Self {
            invite_link: i.invite_link,
            title: i.title,
            expire_date: i.expire_date,
            usage_limit: i.usage_limit,
            usage: i.usage,
            creates_join_request: i.creates_join_request,
            is_revoked: i.is_revoked,
            is_primary: i.is_primary,
        }
    }
}

#[pyclass(get_all, set_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct BotCommand {
    pub command: String,
    pub description: String,
}

#[pymethods]
impl BotCommand {
    #[new]
    pub fn new(command: String, description: String) -> Self {
        Self {
            command,
            description,
        }
    }
}

impl BotCommand {
    pub fn from_core(c: BotCommandInfo) -> Self {
        Self {
            command: c.command,
            description: c.description,
        }
    }
    pub fn to_core(&self) -> BotCommandInfo {
        BotCommandInfo {
            command: self.command.clone(),
            description: self.description.clone(),
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct SentCode {
    pub phone_code_hash: String,
    pub code_type: String,
    pub next_type: Option<String>,
    pub timeout: Option<i32>,
}

impl SentCode {
    pub fn from_core(s: SentCodeInfo) -> Self {
        Self {
            phone_code_hash: s.phone_code_hash,
            code_type: s.code_type,
            next_type: s.next_type,
            timeout: s.timeout,
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct QrLogin {
    pub url: String,
    pub expires: i32,
}

impl QrLogin {
    pub fn from_core(q: QrLoginToken) -> Self {
        Self {
            url: q.url,
            expires: q.expires,
        }
    }
}

// ─── Bound Entity Types (Holding Arc<TelegramClient>) ────────────────────────

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct User {
    client: Option<Arc<TelegramClient>>,
    #[pyo3(get)]
    pub id: i64,
    #[pyo3(get)]
    pub is_bot: bool,
    #[pyo3(get)]
    pub first_name: Option<String>,
    #[pyo3(get)]
    pub last_name: Option<String>,
    #[pyo3(get)]
    pub username: Option<String>,
    #[pyo3(get)]
    pub phone: Option<String>,
    #[pyo3(get)]
    pub is_verified: bool,
    #[pyo3(get)]
    pub is_premium: bool,
    #[pyo3(get)]
    pub is_scam: bool,
    #[pyo3(get)]
    pub is_fake: bool,
    #[pyo3(get)]
    pub status: Option<String>,
    #[pyo3(get)]
    pub dc_id: Option<i32>,
}

impl User {
    pub fn from_core(u: UserInfo, client: Option<Arc<TelegramClient>>) -> Self {
        Self {
            client,
            id: u.id,
            is_bot: u.is_bot,
            first_name: u.first_name,
            last_name: u.last_name,
            username: u.username,
            phone: u.phone,
            is_verified: u.is_verified,
            is_premium: u.is_premium,
            is_scam: u.is_scam,
            is_fake: u.is_fake,
            status: u.status,
            dc_id: u.dc_id,
        }
    }
}

#[pymethods]
impl User {
    #[getter]
    pub fn is_self(&self) -> bool {
        self.client.as_ref().is_some_and(|c| c.self_id() == self.id)
    }

    #[getter]
    pub fn is_deleted(&self) -> bool {
        false
    }

    #[getter]
    pub fn full_name(&self) -> String {
        match (&self.first_name, &self.last_name) {
            (Some(f), Some(l)) if !l.is_empty() => format!("{f} {l}"),
            (Some(f), _) => f.clone(),
            (None, Some(l)) => l.clone(),
            (None, None) => String::new(),
        }
    }

    #[getter]
    pub fn mention(&self) -> String {
        let name = self
            .first_name
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("User");
        format!("<a href=\"tg://user?id={}\">{}</a>", self.id, name)
    }

    pub fn block<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("User is not bound to a Client"))?;
        let id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.block_user(&PeerRef::Id(id)).await.map_err(to_py_err)
        })
    }

    pub fn unblock<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("User is not bound to a Client"))?;
        let id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.unblock_user(&PeerRef::Id(id)).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (limit=100))]
    pub fn get_common_chats<'py>(
        &self,
        py: Python<'py>,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("User is not bound to a Client"))?;
        let id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let chats = c
                .get_common_chats(&PeerRef::Id(id), limit)
                .await
                .map_err(to_py_err)?;
            Ok(chats
                .into_iter()
                .map(|ch| Chat::from_core(ch, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "User(id={}, username={:?}, is_bot={})",
            self.id, self.username, self.is_bot
        )
    }
}

#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct Chat {
    client: Option<Arc<TelegramClient>>,
    #[pyo3(get)]
    pub id: i64,
    #[pyo3(get)]
    pub raw_id: i64,
    #[pyo3(get, name = "type")]
    pub kind: String,
    #[pyo3(get)]
    pub title: Option<String>,
    #[pyo3(get)]
    pub username: Option<String>,
    #[pyo3(get)]
    pub description: Option<String>,
    #[pyo3(get)]
    pub members_count: Option<i32>,
    #[pyo3(get)]
    pub is_forum: bool,
    #[pyo3(get)]
    pub is_verified: bool,
    #[pyo3(get)]
    pub is_restricted: bool,
    #[pyo3(get)]
    pub is_scam: bool,
    #[pyo3(get)]
    pub has_protected_content: bool,
    #[pyo3(get)]
    pub dc_id: Option<i32>,
}

impl Chat {
    pub fn from_core(c: ChatInfo, client: Option<Arc<TelegramClient>>) -> Self {
        Self {
            client,
            id: c.id,
            raw_id: c.raw_id,
            kind: c.kind,
            title: c.title,
            username: c.username,
            description: c.description,
            members_count: c.members_count,
            is_forum: c.is_forum,
            is_verified: c.is_verified,
            is_restricted: c.is_restricted,
            is_scam: c.is_scam,
            has_protected_content: c.has_protected_content,
            dc_id: c.dc_id,
        }
    }
}

#[pymethods]
impl Chat {
    #[pyo3(signature = (user, until_date=0))]
    pub fn ban_member<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
        until_date: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        let uref = extract_peer_ref(user)?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.ban_chat_member(&PeerRef::Id(cid), &uref, until_date)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn unban_member<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        let uref = extract_peer_ref(user)?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.unban_chat_member(&PeerRef::Id(cid), &uref)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (user, permissions, until_date=0))]
    pub fn restrict_member<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
        permissions: ChatPermissions,
        until_date: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        let uref = extract_peer_ref(user)?;
        let perms = permissions.to_core();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.restrict_chat_member(&PeerRef::Id(cid), &uref, &perms, until_date)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (user, until_date=0))]
    pub fn mute_member<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
        until_date: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        let uref = extract_peer_ref(user)?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.mute_member(&PeerRef::Id(cid), &uref, until_date)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (user, privileges, title=""))]
    pub fn promote_member<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
        privileges: ChatPrivileges,
        title: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        let uref = extract_peer_ref(user)?;
        let privs = privileges.to_core();
        let rank = title.to_string();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.promote_chat_member(&PeerRef::Id(cid), &uref, &privs, &rank)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn kick_member<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        let uref = extract_peer_ref(user)?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.kick_chat_member(&PeerRef::Id(cid), &uref)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn leave<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.leave_chat(&PeerRef::Id(cid)).await.map_err(to_py_err)
        })
    }

    pub fn export_invite_link<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.export_chat_invite_link(&PeerRef::Id(cid))
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (title, icon_color=None, icon_emoji_id=None))]
    pub fn create_forum_topic<'py>(
        &self,
        py: Python<'py>,
        title: String,
        icon_color: Option<i32>,
        icon_emoji_id: Option<i64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = self
            .client
            .clone()
            .ok_or_else(|| PyTypeError::new_err("Chat is not bound to a Client"))?;
        let cid = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.create_forum_topic(&PeerRef::Id(cid), &title, icon_color, icon_emoji_id)
                .await
                .map_err(to_py_err)
        })
    }

    fn __repr__(&self) -> String {
        format!("Chat(id={}, type={:?}, title={:?})", self.id, self.kind, self.title)
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone)]
pub struct ChatMember {
    pub user: User,
    pub status: String,
    pub custom_title: Option<String>,
    pub until_date: Option<i32>,
    pub joined_date: Option<i32>,
    pub permissions: Option<ChatPermissions>,
    pub privileges: Option<ChatPrivileges>,
}

impl ChatMember {
    pub fn from_core(m: ChatMemberInfo, client: Option<Arc<TelegramClient>>) -> Self {
        Self {
            user: User::from_core(m.user, client),
            status: m.status,
            custom_title: m.custom_title,
            until_date: m.until_date,
            joined_date: m.joined_date,
            permissions: m.permissions.map(ChatPermissions::from_core),
            privileges: m.privileges.map(ChatPrivileges::from_core),
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone)]
pub struct Dialog {
    pub chat: Chat,
    pub top_message_id: i32,
    pub unread_count: i32,
    pub unread_mentions_count: i32,
    pub pinned: bool,
    pub folder_id: Option<i32>,
}

impl Dialog {
    pub fn from_core(d: DialogInfo, client: Option<Arc<TelegramClient>>) -> Self {
        Self {
            chat: Chat::from_core(d.chat, client),
            top_message_id: d.top_message_id,
            unread_count: d.unread_count,
            unread_mentions_count: d.unread_mentions_count,
            pinned: d.pinned,
            folder_id: d.folder_id,
        }
    }
}

// ─── Bound Message ───────────────────────────────────────────────────────────

#[pyclass]
pub struct Message {
    client: Arc<TelegramClient>,
    pub raw_entities: Vec<gramrs_mtproto::MessageEntity>,
    pub id: i32,
    pub chat_id: i64,
    pub sender_id: i64,
    pub text: String,
    pub date: i32,
    pub edit_date: Option<i32>,
    pub outgoing: bool,
    pub chat_type: String,
    pub media: Option<Media>,
    pub reply_to_message_id: Option<i32>,
    pub message_thread_id: Option<i32>,
    pub grouped_id: Option<i64>,
    pub forward_from_id: Option<i64>,
    pub views: Option<i32>,
    pub has_spoiler: bool,
    pub has_rich_message: bool,
    rich_message_data: Option<gramrs_mtproto::RichMessageData>,
    pub is_service: bool,
    pub service_action: Option<String>,
    pub poll: Option<Poll>,
    pub via_bot_id: Option<i64>,
    pub mentioned: bool,
    pub command: Option<String>,
    pub args: String,
    pub matches: Option<Py<PyAny>>,
}

impl Message {
    pub fn from_core(m: IncomingMessage, client: Arc<TelegramClient>) -> Self {
        Self {
            client,
            raw_entities: m.entities,
            id: m.id,
            chat_id: m.chat_id,
            sender_id: m.sender_id,
            text: m.text,
            date: m.date,
            edit_date: m.edit_date,
            outgoing: m.outgoing,
            chat_type: m.chat_type,
            media: m.media.map(Media::from_core),
            reply_to_message_id: m.reply_to_message_id,
            message_thread_id: m.message_thread_id,
            grouped_id: m.grouped_id,
            forward_from_id: m.forward_from_id,
            views: m.views,
            has_spoiler: m.has_spoiler,
            has_rich_message: m.has_rich_message,
            rich_message_data: m.rich_message,
            is_service: m.is_service,
            service_action: m.service_action,
            poll: m.poll.map(Poll::from_core),
            via_bot_id: m.via_bot_id,
            mentioned: m.mentioned,
            command: m.command,
            args: m.args,
            matches: None,
        }
    }

    /// Creates a lightweight bound `Message` returned by `send_*` / `edit_*` / `reply_*`
    /// so Pyrogram idioms like `m = await msg.reply_text("..."); await m.edit_text("...")` work natively.
    pub fn sent_stub(
        client: Arc<TelegramClient>,
        chat_id: i64,
        id: i32,
        text: String,
        chat_type: String,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
    ) -> Self {
        let sender_id = client.self_id();
        Self {
            client,
            raw_entities: Vec::new(),
            id,
            chat_id,
            sender_id,
            text,
            date: 0,
            edit_date: None,
            outgoing: true,
            chat_type,
            media: None,
            reply_to_message_id,
            message_thread_id,
            grouped_id: None,
            forward_from_id: None,
            views: None,
            has_spoiler: false,
            has_rich_message: false,
            rich_message_data: None,
            is_service: false,
            service_action: None,
            poll: None,
            via_bot_id: None,
            mentioned: false,
            command: None,
            args: String::new(),
            matches: None,
        }
    }
}

pub fn peer_ref_chat_id(peer: &PeerRef) -> i64 {
    match peer {
        PeerRef::Id(id) => *id,
        _ => 0,
    }
}

#[pymethods]
impl Message {
    #[getter]
    pub fn id(&self) -> i32 { self.id }
    #[getter]
    pub fn chat_id(&self) -> i64 { self.chat_id }
    #[getter]
    pub fn sender_id(&self) -> i64 { self.sender_id }
    #[getter]
    pub fn text(&self) -> &str { &self.text }
    #[getter]
    pub fn caption(&self) -> Option<&str> {
        if self.media.is_some() && !self.text.is_empty() {
            Some(&self.text)
        } else {
            None
        }
    }
    #[getter]
    pub fn date(&self) -> i32 { self.date }
    #[getter]
    pub fn edit_date(&self) -> Option<i32> { self.edit_date }
    #[getter]
    pub fn outgoing(&self) -> bool { self.outgoing }
    #[getter]
    pub fn chat_type(&self) -> &str { &self.chat_type }
    #[getter]
    pub fn media(&self) -> Option<Media> { self.media.clone() }
    #[getter]
    pub fn reply_to_message_id(&self) -> Option<i32> { self.reply_to_message_id }
    #[getter]
    pub fn message_thread_id(&self) -> Option<i32> { self.message_thread_id }
    #[getter]
    pub fn grouped_id(&self) -> Option<i64> { self.grouped_id }
    #[getter]
    pub fn forward_from_id(&self) -> Option<i64> { self.forward_from_id }
    #[getter]
    pub fn views(&self) -> Option<i32> { self.views }
    #[getter]
    pub fn has_spoiler(&self) -> bool { self.has_spoiler }
    #[getter]
    pub fn has_rich_message(&self) -> bool { self.has_rich_message }
    #[getter]
    pub fn rich_message(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        match &self.rich_message_data {
            Some(rm) => Ok(Some(rich_message_data_to_py(py, rm)?)),
            None => Ok(None),
        }
    }
    #[getter]
    pub fn is_service(&self) -> bool { self.is_service }
    #[getter]
    pub fn service_action(&self) -> Option<String> { self.service_action.clone() }
    #[getter]
    pub fn poll(&self) -> Option<Poll> { self.poll.clone() }
    #[getter]
    pub fn via_bot_id(&self) -> Option<i64> { self.via_bot_id }
    #[getter]
    pub fn mentioned(&self) -> bool { self.mentioned }
    #[getter]
    pub fn chat(&self) -> Chat {
        if let Some(cached) = self.client.get_cached_chat(self.chat_id) {
            return Chat::from_core(cached, Some(Arc::clone(&self.client)));
        }
        let raw_id = if self.chat_id <= -1_000_000_000_000 {
            -1_000_000_000_000 - self.chat_id
        } else if self.chat_id < 0 {
            -self.chat_id
        } else {
            self.chat_id
        };
        Chat {
            client: Some(Arc::clone(&self.client)),
            id: self.chat_id,
            raw_id,
            kind: self.chat_type.clone(),
            title: None,
            username: None,
            description: None,
            members_count: None,
            is_forum: self.chat_type == "forum",
            is_verified: false,
            is_restricted: false,
            is_scam: false,
            has_protected_content: false,
            dc_id: None,
        }
    }

    #[getter]
    pub fn from_user(&self) -> Option<User> {
        if self.sender_id == 0 {
            return None;
        }
        if let Some(cached) = self.client.get_cached_user(self.sender_id) {
            return Some(User::from_core(cached, Some(Arc::clone(&self.client))));
        }
        Some(User {
            client: Some(Arc::clone(&self.client)),
            id: self.sender_id,
            is_bot: false,
            first_name: None,
            last_name: None,
            username: None,
            phone: None,
            is_verified: false,
            is_premium: false,
            is_scam: false,
            is_fake: false,
            status: None,
            dc_id: None,
        })
    }

    #[getter]
    pub fn reply_to_message(&self) -> Option<Message> {
        let rid = self.reply_to_message_id?;
        Some(Message::sent_stub(
            Arc::clone(&self.client),
            self.chat_id,
            rid,
            String::new(),
            self.chat_type.clone(),
            None,
            self.message_thread_id,
        ))
    }

    #[getter]
    pub fn photo(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "photo").cloned()
    }

    #[getter]
    pub fn video(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "video").cloned()
    }

    #[getter]
    pub fn document(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "document").cloned()
    }

    #[getter]
    pub fn audio(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "audio").cloned()
    }

    #[getter]
    pub fn voice(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "voice").cloned()
    }

    #[getter]
    pub fn video_note(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "video_note").cloned()
    }

    #[getter]
    pub fn animation(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "animation").cloned()
    }

    #[getter]
    pub fn sticker(&self) -> Option<Media> {
        self.media.as_ref().filter(|m| m.kind == "sticker").cloned()
    }

    #[getter]
    pub fn media_group_id(&self) -> Option<i64> { self.grouped_id }

    #[getter]
    pub fn service(&self) -> bool { self.is_service }

    #[getter]
    pub fn empty(&self) -> bool { false }

    /// Pyrogram-compatible `message.command` returning `list[str]` (e.g. `["start", "arg1"]`).
    #[getter]
    pub fn command(&self) -> Option<Vec<String>> {
        if let Some(cmd) = &self.command {
            let mut parts = vec![cmd.clone()];
            parts.extend(self.args.split_whitespace().map(|s| s.to_string()));
            return Some(parts);
        }
        let trimmed = self.text.trim();
        if let Some(rest) = trimmed.strip_prefix('/') {
            let mut iter = rest.split_whitespace();
            let first = iter.next()?;
            let cmd = first.split('@').next().unwrap_or(first);
            if cmd.is_empty() {
                return None;
            }
            let mut parts = vec![cmd.to_string()];
            parts.extend(iter.map(|s| s.to_string()));
            return Some(parts);
        }
        None
    }

    #[getter]
    pub fn command_name(&self) -> Option<String> { self.command.clone() }

    #[getter]
    pub fn args(&self) -> &str { &self.args }

    pub fn stop_propagation(&self) -> PyResult<()> {
        Err(crate::errors::StopPropagation::new_err("StopPropagation"))
    }

    pub fn continue_propagation(&self) -> PyResult<()> {
        Err(crate::errors::ContinuePropagation::new_err("ContinuePropagation"))
    }
    #[getter]
    pub fn matches(&self, py: Python<'_>) -> Py<PyAny> {
        match &self.matches {
            Some(m) => m.clone_ref(py),
            None => py.None(),
        }
    }
    #[setter]
    pub fn set_matches(&mut self, val: Py<PyAny>) {
        self.matches = Some(val);
    }

    #[getter]
    pub fn link(&self) -> Option<String> {
        if self.chat_id <= -1_000_000_000_000 {
            let raw = -1_000_000_000_000 - self.chat_id;
            Some(format!("https://t.me/c/{raw}/{}", self.id))
        } else {
            None
        }
    }

    #[getter]
    pub fn html_text(&self) -> String {
        unparse_html(&self.text, &self.raw_entities)
    }

    #[getter]
    pub fn md_text(&self) -> String {
        unparse_markdown(&self.text, &self.raw_entities)
    }

    /// Replies to this message (preserving `message_thread_id` in forums) and returns a bound `Message`.
    #[pyo3(signature = (text, reply_markup=None, buttons=None, parse_mode=None, disable_web_page_preview=false, disable_notification=false, silent=false, protect_content=false, quote=true))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply<'py>(
        &self,
        py: Python<'py>,
        text: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
        disable_web_page_preview: bool,
        disable_notification: bool,
        silent: bool,
        protect_content: bool,
        quote: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let chat_type = self.chat_type.clone();
        let reply_id = if quote { Some(self.id) } else { None };
        let thread_id = self.message_thread_id;
        let is_silent = silent || disable_notification;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_message_opts(
                    &PeerRef::Id(chat_id),
                    &text,
                    SendMessageOptions {
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        parse_mode,
                        reply_markup: markup,
                        disable_web_page_preview,
                        silent: is_silent,
                        protect_content,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, text, chat_type, reply_id, thread_id))
        })
    }

    /// Replies to this message with a Telegram Rich Message (Markdown, HTML, or programmatic `blocks`).
    #[pyo3(signature = (markdown=None, html=None, *, blocks=None, files=None, rtl=false, noautolink=false, reply_markup=None, buttons=None, disable_notification=false, silent=false, protect_content=false, quote=true))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_rich<'py>(
        &self,
        py: Python<'py>,
        markdown: Option<String>,
        html: Option<String>,
        blocks: Option<&Bound<'_, PyAny>>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        disable_notification: bool,
        silent: bool,
        protect_content: bool,
        quote: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let rich = build_rich_input_py(markdown, html, blocks, files, rtl, noautolink, "reply_rich")?;
        let preview = rich.raw_text().to_string();
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let chat_type = self.chat_type.clone();
        let reply_id = if quote { Some(self.id) } else { None };
        let thread_id = self.message_thread_id;
        let is_silent = silent || disable_notification;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_rich_message(
                    &PeerRef::Id(chat_id),
                    rich,
                    SendMessageOptions {
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        parse_mode: None,
                        reply_markup: markup,
                        silent: is_silent,
                        protect_content,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, preview, chat_type, reply_id, thread_id))
        })
    }

    /// Pyrogram exact alias for `reply(...)`.
    #[pyo3(signature = (text, reply_markup=None, buttons=None, parse_mode=None, disable_web_page_preview=false, disable_notification=false, silent=false, protect_content=false, quote=true))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_text<'py>(
        &self,
        py: Python<'py>,
        text: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
        disable_web_page_preview: bool,
        disable_notification: bool,
        silent: bool,
        protect_content: bool,
        quote: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.reply(
            py,
            text,
            reply_markup,
            buttons,
            parse_mode,
            disable_web_page_preview,
            disable_notification,
            silent,
            protect_content,
            quote,
        )
    }

    /// Alias for `reply(..., quote=False)` (aiogram/Kurigram ergonomics).
    #[pyo3(signature = (text, reply_markup=None, buttons=None, parse_mode=None, disable_web_page_preview=false, disable_notification=false, silent=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn answer<'py>(
        &self,
        py: Python<'py>,
        text: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
        disable_web_page_preview: bool,
        disable_notification: bool,
        silent: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.reply(
            py,
            text,
            reply_markup,
            buttons,
            parse_mode,
            disable_web_page_preview,
            disable_notification,
            silent,
            false,
            false,
        )
    }

    #[pyo3(signature = (text, reply_markup=None, buttons=None, parse_mode=None, disable_web_page_preview=false))]
    pub fn edit_text<'py>(
        &self,
        py: Python<'py>,
        text: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
        disable_web_page_preview: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let chat_type = self.chat_type.clone();
        let msg_id = self.id;
        let thread_id = self.message_thread_id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let edited_id = c
                .edit_message_text(
                    &PeerRef::Id(chat_id),
                    msg_id,
                    &text,
                    parse_mode.as_deref(),
                    markup,
                    disable_web_page_preview,
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, edited_id, text, chat_type, None, thread_id))
        })
    }

    /// Pyrogram alias for editing a media message's caption.
    #[pyo3(signature = (caption, reply_markup=None, buttons=None, parse_mode=None))]
    pub fn edit_caption<'py>(
        &self,
        py: Python<'py>,
        caption: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.edit_text(py, caption, reply_markup, buttons, parse_mode, false)
    }

    /// Telethon alias for `edit_text()`.
    #[pyo3(signature = (text, reply_markup=None, buttons=None, parse_mode=None, disable_web_page_preview=false))]
    pub fn edit<'py>(
        &self,
        py: Python<'py>,
        text: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
        disable_web_page_preview: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.edit_text(py, text, reply_markup, buttons, parse_mode, disable_web_page_preview)
    }

    #[pyo3(signature = (reply_markup=None, buttons=None))]
    pub fn edit_reply_markup<'py>(
        &self,
        py: Python<'py>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_message_reply_markup(&PeerRef::Id(chat_id), msg_id, markup)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (revoke=true))]
    pub fn delete<'py>(&self, py: Python<'py>, revoke: bool) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_messages(&PeerRef::Id(chat_id), vec![msg_id], revoke)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, silent=false, drop_author=false, protect_content=false))]
    pub fn forward<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        silent: bool,
        drop_author: bool,
        protect_content: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_ref = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.client);
        let from_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.forward_messages(
                &to_ref,
                &PeerRef::Id(from_id),
                vec![msg_id],
                silent,
                drop_author,
                false,
                protect_content,
                None,
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, silent=false, protect_content=false))]
    pub fn copy<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        silent: bool,
        protect_content: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_ref = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.client);
        let from_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.copy_message(&to_ref, &PeerRef::Id(from_id), msg_id, silent, protect_content, None)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (emoji=None, big=false))]
    pub fn react<'py>(
        &self,
        py: Python<'py>,
        emoji: Option<&Bound<'_, PyAny>>,
        big: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let reactions = extract_reactions(emoji)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_reaction(&PeerRef::Id(chat_id), msg_id, reactions, big)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (disable_notification=false, both_sides=false))]
    pub fn pin<'py>(
        &self,
        py: Python<'py>,
        disable_notification: bool,
        both_sides: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.pin_chat_message(&PeerRef::Id(chat_id), msg_id, disable_notification, both_sides)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn unpin<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.unpin_chat_message(&PeerRef::Id(chat_id), msg_id)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn vote<'py>(&self, py: Python<'py>, options: Vec<u8>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.vote_poll(&PeerRef::Id(chat_id), msg_id, options)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (file_name=".", in_memory=false, workers=None, progress=None))]
    pub fn download<'py>(
        &self,
        py: Python<'py>,
        file_name: &str,
        in_memory: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let Some(media) = self.media.clone() else {
            return Err(PyTypeError::new_err("message has no downloadable media"));
        };
        let c = Arc::clone(&self.client);
        let dest = PathBuf::from(file_name);
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            if in_memory {
                let bytes = c
                    .download_media_bytes(&media.inner, workers, cb)
                    .await
                    .map_err(to_py_err)?;
                Python::attach(|py| Ok(PyBytes::new(py, &bytes).into_any().unbind()))
            } else {
                let saved = c
                    .download_media_to_path(&media.inner, &dest, workers, cb)
                    .await
                    .map_err(to_py_err)?;
                let s = saved.to_string_lossy().into_owned();
                Python::attach(|py| Ok(s.into_pyobject(py)?.into_any().unbind()))
            }
        })
    }

    #[pyo3(signature = (workers=None, progress=None))]
    pub fn download_bytes<'py>(
        &self,
        py: Python<'py>,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let Some(media) = self.media.clone() else {
            return Err(PyTypeError::new_err("message has no downloadable media"));
        };
        let c = Arc::clone(&self.client);
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let bytes = c
                .download_media_bytes(&media.inner, workers, cb)
                .await
                .map_err(to_py_err)?;
            Python::attach(|py| Ok(PyBytes::new(py, &bytes).unbind()))
        })
    }

    #[pyo3(signature = (text, timeout=60, filters=None, reply_markup=None, buttons=None, parse_mode=None))]
    pub fn ask<'py>(
        &self,
        py: Python<'py>,
        text: String,
        timeout: u64,
        filters: Option<Filter>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let user_id = if self.sender_id > 0 {
            Some(self.sender_id)
        } else {
            None
        };
        let f_expr = filters.map(|f| f.expr);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let ev = c
                .ask(&PeerRef::Id(chat_id), &text, timeout, f_expr, user_id, markup, parse_mode)
                .await
                .map_err(to_py_err)?;
            Python::attach(|py| event_to_py(py, ev, Arc::clone(&c)))
        })
    }

    #[pyo3(signature = (photo, caption=None, parse_mode=None, reply_markup=None, buttons=None, spoiler=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_photo<'py>(
        &self,
        py: Python<'py>,
        photo: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        spoiler: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let chat_type = self.chat_type.clone();
        let cap_text = caption.clone().unwrap_or_default();
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_photo(
                    &PeerRef::Id(chat_id),
                    &photo,
                    SendMediaOptions {
                        caption,
                        parse_mode,
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        spoiler,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, cap_text, chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (document, caption=None, parse_mode=None, reply_markup=None, buttons=None, file_name=None, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_document<'py>(
        &self,
        py: Python<'py>,
        document: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        file_name: Option<String>,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let chat_type = self.chat_type.clone();
        let cap_text = caption.clone().unwrap_or_default();
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_document(
                    &PeerRef::Id(chat_id),
                    &document,
                    SendMediaOptions {
                        caption,
                        parse_mode,
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        file_name,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, cap_text, chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (video, caption=None, parse_mode=None, reply_markup=None, buttons=None, duration=None, width=None, height=None, spoiler=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_video<'py>(
        &self,
        py: Python<'py>,
        video: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        width: Option<i32>,
        height: Option<i32>,
        spoiler: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let chat_type = self.chat_type.clone();
        let cap_text = caption.clone().unwrap_or_default();
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_video(
                    &PeerRef::Id(chat_id),
                    &video,
                    SendMediaOptions {
                        caption,
                        parse_mode,
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        duration,
                        width,
                        height,
                        spoiler,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, cap_text, chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (audio, caption=None, parse_mode=None, reply_markup=None, buttons=None, duration=None, title=None, performer=None, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_audio<'py>(
        &self,
        py: Python<'py>,
        audio: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        title: Option<String>,
        performer: Option<String>,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let chat_type = self.chat_type.clone();
        let cap_text = caption.clone().unwrap_or_default();
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_audio(
                    &PeerRef::Id(chat_id),
                    &audio,
                    SendMediaOptions {
                        caption,
                        parse_mode,
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        duration,
                        title,
                        performer,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, cap_text, chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (voice, caption=None, parse_mode=None, reply_markup=None, buttons=None, duration=None, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_voice<'py>(
        &self,
        py: Python<'py>,
        voice: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let chat_type = self.chat_type.clone();
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let cap_text = caption.clone().unwrap_or_default();
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_voice(
                    &PeerRef::Id(chat_id),
                    &voice,
                    SendMediaOptions {
                        caption,
                        parse_mode,
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        duration,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, cap_text, chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (video_note, reply_markup=None, buttons=None, duration=None, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_video_note<'py>(
        &self,
        py: Python<'py>,
        video_note: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let chat_type = self.chat_type.clone();
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_video_note(
                    &PeerRef::Id(chat_id),
                    &video_note,
                    SendMediaOptions {
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        duration,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, String::new(), chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (animation, caption=None, parse_mode=None, reply_markup=None, buttons=None, spoiler=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn reply_animation<'py>(
        &self,
        py: Python<'py>,
        animation: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        spoiler: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let chat_type = self.chat_type.clone();
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let cap_text = caption.clone().unwrap_or_default();
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_animation(
                    &PeerRef::Id(chat_id),
                    &animation,
                    SendMediaOptions {
                        caption,
                        parse_mode,
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        spoiler,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, cap_text, chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (sticker, reply_markup=None, buttons=None, workers=None, progress=None))]
    pub fn reply_sticker<'py>(
        &self,
        py: Python<'py>,
        sticker: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let chat_type = self.chat_type.clone();
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_sticker(
                    &PeerRef::Id(chat_id),
                    &sticker,
                    SendMediaOptions {
                        reply_to_message_id: reply_id,
                        message_thread_id: thread_id,
                        reply_markup: markup,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, chat_id, msg_id, String::new(), chat_type, reply_id, thread_id))
        })
    }

    #[pyo3(signature = (media, silent=false))]
    pub fn reply_media_group<'py>(
        &self,
        py: Python<'py>,
        media: Vec<InputMedia>,
        silent: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let items = media.into_iter().map(|m| m.to_album_item()).collect();
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let reply_id = Some(self.id);
        let thread_id = self.message_thread_id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_media_group(&PeerRef::Id(chat_id), items, reply_id, thread_id, silent)
                .await
                .map_err(to_py_err)
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "Message(id={}, chat_id={}, sender_id={}, text={:?})",
            self.id, self.chat_id, self.sender_id, self.text
        )
    }
}

// ─── Bound CallbackQuery ─────────────────────────────────────────────────────

#[pyclass]
pub struct CallbackQuery {
    client: Arc<TelegramClient>,
    pub id: i64,
    pub user_id: i64,
    pub chat_id: i64,
    pub message_id: i32,
    pub data: String,
    pub chat_type: String,
    pub inline_message_id: Option<Vec<u8>>,
    pub matches: Option<Py<PyAny>>,
}

impl CallbackQuery {
    pub fn from_core(cb: IncomingCallbackQuery, client: Arc<TelegramClient>) -> Self {
        Self {
            client,
            id: cb.id,
            user_id: cb.user_id,
            chat_id: cb.chat_id,
            message_id: cb.message_id,
            data: cb.data,
            chat_type: cb.chat_type,
            inline_message_id: cb.inline_message_id,
            matches: None,
        }
    }
}

#[pymethods]
impl CallbackQuery {
    #[getter]
    pub fn id(&self) -> i64 { self.id }
    #[getter]
    pub fn user_id(&self) -> i64 { self.user_id }
    #[getter]
    pub fn chat_id(&self) -> i64 { self.chat_id }
    #[getter]
    pub fn message_id(&self) -> i32 { self.message_id }
    #[getter]
    pub fn data(&self) -> &str { &self.data }
    #[getter]
    pub fn chat_type(&self) -> &str { &self.chat_type }
    #[getter]
    pub fn from_user(&self) -> User {
        if let Some(cached) = self.client.get_cached_user(self.user_id) {
            return User::from_core(cached, Some(Arc::clone(&self.client)));
        }
        User {
            client: Some(Arc::clone(&self.client)),
            id: self.user_id,
            is_bot: false,
            first_name: None,
            last_name: None,
            username: None,
            phone: None,
            is_verified: false,
            is_premium: false,
            is_scam: false,
            is_fake: false,
            status: None,
            dc_id: None,
        }
    }
    #[getter]
    pub fn message(&self) -> Option<Message> {
        if self.message_id == 0 {
            return None;
        }
        Some(Message::sent_stub(
            Arc::clone(&self.client),
            self.chat_id,
            self.message_id,
            String::new(),
            self.chat_type.clone(),
            None,
            None,
        ))
    }
    pub fn stop_propagation(&self) -> PyResult<()> {
        Err(crate::errors::StopPropagation::new_err("StopPropagation"))
    }
    pub fn continue_propagation(&self) -> PyResult<()> {
        Err(crate::errors::ContinuePropagation::new_err("ContinuePropagation"))
    }
    #[getter]
    pub fn matches(&self, py: Python<'_>) -> Py<PyAny> {
        match &self.matches {
            Some(m) => m.clone_ref(py),
            None => py.None(),
        }
    }
    #[setter]
    pub fn set_matches(&mut self, val: Py<PyAny>) {
        self.matches = Some(val);
    }

    #[pyo3(signature = (text=None, show_alert=false, url=None, cache_time=0))]
    pub fn answer<'py>(
        &self,
        py: Python<'py>,
        text: Option<String>,
        show_alert: bool,
        url: Option<String>,
        cache_time: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.client);
        let qid = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_callback_query(qid, text.as_deref(), show_alert, url.as_deref(), cache_time)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (text, reply_markup=None, buttons=None, parse_mode=None, disable_web_page_preview=false))]
    pub fn edit_message_text<'py>(
        &self,
        py: Python<'py>,
        text: String,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
        disable_web_page_preview: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.message_id;
        let inline_id = self.inline_message_id.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            if let Some(iid) = inline_id {
                c.edit_inline_text(
                    &iid,
                    &text,
                    parse_mode.as_deref(),
                    markup,
                    disable_web_page_preview,
                )
                .await
                .map_err(to_py_err)?;
                Ok(0i32)
            } else {
                c.edit_message_text(
                    &PeerRef::Id(chat_id),
                    msg_id,
                    &text,
                    parse_mode.as_deref(),
                    markup,
                    disable_web_page_preview,
                )
                .await
                .map_err(to_py_err)
            }
        })
    }

    #[pyo3(signature = (reply_markup=None, buttons=None))]
    pub fn edit_message_reply_markup<'py>(
        &self,
        py: Python<'py>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.client);
        let chat_id = self.chat_id;
        let msg_id = self.message_id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_message_reply_markup(&PeerRef::Id(chat_id), msg_id, markup)
                .await
                .map_err(to_py_err)
        })
    }

    fn __repr__(&self) -> String {
        format!(
            "CallbackQuery(id={}, user_id={}, data={:?})",
            self.id, self.user_id, self.data
        )
    }
}

// ─── Bound InlineQuery ───────────────────────────────────────────────────────

#[pyclass]
pub struct InlineQuery {
    client: Arc<TelegramClient>,
    pub id: i64,
    pub user_id: i64,
    pub query: String,
    pub offset: String,
    pub chat_type: Option<String>,
    pub matches: Option<Py<PyAny>>,
}

impl InlineQuery {
    pub fn from_core(iq: IncomingInlineQuery, client: Arc<TelegramClient>) -> Self {
        Self {
            client,
            id: iq.id,
            user_id: iq.user_id,
            query: iq.query,
            offset: iq.offset,
            chat_type: iq.chat_type,
            matches: None,
        }
    }
}

#[pymethods]
impl InlineQuery {
    #[getter]
    pub fn id(&self) -> i64 { self.id }
    #[getter]
    pub fn user_id(&self) -> i64 { self.user_id }
    #[getter]
    pub fn query(&self) -> &str { &self.query }
    #[getter]
    pub fn offset(&self) -> &str { &self.offset }
    #[getter]
    pub fn from_user(&self) -> User {
        if let Some(cached) = self.client.get_cached_user(self.user_id) {
            return User::from_core(cached, Some(Arc::clone(&self.client)));
        }
        User {
            client: Some(Arc::clone(&self.client)),
            id: self.user_id,
            is_bot: false,
            first_name: None,
            last_name: None,
            username: None,
            phone: None,
            is_verified: false,
            is_premium: false,
            is_scam: false,
            is_fake: false,
            status: None,
            dc_id: None,
        }
    }
    pub fn stop_propagation(&self) -> PyResult<()> {
        Err(crate::errors::StopPropagation::new_err("StopPropagation"))
    }
    pub fn continue_propagation(&self) -> PyResult<()> {
        Err(crate::errors::ContinuePropagation::new_err("ContinuePropagation"))
    }
    #[getter]
    pub fn chat_type(&self) -> Option<String> { self.chat_type.clone() }
    #[getter]
    pub fn matches(&self, py: Python<'_>) -> Py<PyAny> {
        match &self.matches {
            Some(m) => m.clone_ref(py),
            None => py.None(),
        }
    }
    #[setter]
    pub fn set_matches(&mut self, val: Py<PyAny>) {
        self.matches = Some(val);
    }

    #[pyo3(signature = (results, cache_time=300, is_gallery=false, is_personal=false, next_offset=None, switch_pm_text=None, switch_pm_parameter=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn answer<'py>(
        &self,
        py: Python<'py>,
        results: Vec<InlineQueryResultArticle>,
        cache_time: i32,
        is_gallery: bool,
        is_personal: bool,
        next_offset: Option<String>,
        switch_pm_text: Option<String>,
        switch_pm_parameter: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let specs = results.into_iter().map(|r| r.to_spec()).collect();
        let c = Arc::clone(&self.client);
        let qid = self.id;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_inline_query(
                qid,
                specs,
                cache_time,
                is_gallery,
                is_personal,
                next_offset,
                switch_pm_text,
                switch_pm_parameter,
            )
            .await
            .map_err(to_py_err)
        })
    }

    fn __repr__(&self) -> String {
        format!("InlineQuery(id={}, user_id={}, query={:?})", self.id, self.user_id, self.query)
    }
}

// ─── Additional Event Types ──────────────────────────────────────────────────

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ChatMemberUpdated {
    pub chat_id: i64,
    pub actor_user_id: i64,
    pub user_id: i64,
    pub date: i32,
    pub old_status: Option<String>,
    pub new_status: Option<String>,
}

impl ChatMemberUpdated {
    pub fn from_core(e: IncomingChatMemberUpdated) -> Self {
        Self {
            chat_id: e.chat_id,
            actor_user_id: e.actor_user_id,
            user_id: e.user_id,
            date: e.date,
            old_status: e.old_status,
            new_status: e.new_status,
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct ChatJoinRequest {
    pub chat_id: i64,
    pub user_id: i64,
    pub date: i32,
    pub bio: String,
    pub invite_link: Option<String>,
}

impl ChatJoinRequest {
    pub fn from_core(e: IncomingChatJoinRequest) -> Self {
        Self {
            chat_id: e.chat_id,
            user_id: e.user_id,
            date: e.date,
            bio: e.bio,
            invite_link: e.invite_link,
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct MessageReaction {
    pub chat_id: i64,
    pub message_id: i32,
    pub user_id: Option<i64>,
    pub date: i32,
    pub old_reactions: Vec<String>,
    pub new_reactions: Vec<String>,
}

impl MessageReaction {
    pub fn from_core(e: IncomingMessageReaction) -> Self {
        Self {
            chat_id: e.chat_id,
            message_id: e.message_id,
            user_id: e.user_id,
            date: e.date,
            old_reactions: e.old_reactions,
            new_reactions: e.new_reactions,
        }
    }
}

#[pyclass(get_all, from_py_object)]
#[derive(Clone, Debug)]
pub struct DeletedMessages {
    pub chat_id: Option<i64>,
    pub message_ids: Vec<i32>,
}

/// Converts a Rust `IncomingEvent` into its corresponding bound Python object.
pub fn event_to_py(
    py: Python<'_>,
    ev: IncomingEvent,
    client: Arc<TelegramClient>,
) -> PyResult<Py<PyAny>> {
    match ev {
        IncomingEvent::Message(m)
        | IncomingEvent::EditedMessage(m)
        | IncomingEvent::BusinessMessage(m)
        | IncomingEvent::EditedBusinessMessage(m) => {
            Ok(Py::new(py, Message::from_core(m, client))?.into_any())
        }
        IncomingEvent::CallbackQuery(cb) => {
            Ok(Py::new(py, CallbackQuery::from_core(cb, client))?.into_any())
        }
        IncomingEvent::InlineQuery(iq) => {
            Ok(Py::new(py, InlineQuery::from_core(iq, client))?.into_any())
        }
        IncomingEvent::DeletedMessages {
            chat_id,
            message_ids,
        } => Ok(Py::new(py, DeletedMessages { chat_id, message_ids })?.into_any()),
        IncomingEvent::ChatMemberUpdated(c) => {
            Ok(Py::new(py, ChatMemberUpdated::from_core(c))?.into_any())
        }
        IncomingEvent::ChatJoinRequest(j) => {
            Ok(Py::new(py, ChatJoinRequest::from_core(j))?.into_any())
        }
        IncomingEvent::MessageReaction(r) => {
            Ok(Py::new(py, MessageReaction::from_core(r))?.into_any())
        }
        IncomingEvent::Poll(p) => Ok(Py::new(py, Poll::from_core(p))?.into_any()),
        IncomingEvent::Raw { bytes, .. } => Ok(PyBytes::new(py, &bytes).unbind().into_any()),
        IncomingEvent::PreCheckoutQuery(q) => {
            Ok(Py::new(py, crate::v3_types::PreCheckoutQuery::from_core(q, client))?.into_any())
        }
        IncomingEvent::ShippingQuery(q) => {
            Ok(Py::new(py, crate::v3_types::ShippingQuery::from_core(q, client))?.into_any())
        }
        IncomingEvent::BusinessConnection(b) => {
            Ok(Py::new(py, crate::v3_types::BusinessConnection::from_core(b))?.into_any())
        }
        IncomingEvent::DeletedBusinessMessages(d) => {
            Ok(Py::new(py, crate::v3_types::DeletedBusinessMessages::from_core(d))?.into_any())
        }
        IncomingEvent::Story(s) => {
            Ok(Py::new(py, crate::v3_types::Story::from_core(s))?.into_any())
        }
        IncomingEvent::ChatBoost(b) => {
            Ok(Py::new(py, crate::v3_types::ChatBoost::from_core(b))?.into_any())
        }
        IncomingEvent::ChosenInlineResult(c) => {
            Ok(Py::new(py, crate::v3_types::ChosenInlineResult::from_core(c))?.into_any())
        }
        _ => Ok(py.None()),
    }
}


/// Emitted when a user presses the Stop button on a streaming draft (`send_rich_message_draft(can_stop=True)`).
#[pyclass(get_all, from_py_object, name = "StoppedMessageGeneration")]
#[derive(Clone, Debug)]
pub struct StoppedMessageGeneration {
    pub user_id: i64,
    pub chat_id: i64,
    pub draft_id: i64,
    pub top_msg_id: Option<i32>,
}

#[pymethods]
impl StoppedMessageGeneration {
    fn __repr__(&self) -> String {
        format!(
            "StoppedMessageGeneration(user_id={}, draft_id={}, top_msg_id={:?})",
            self.user_id, self.draft_id, self.top_msg_id
        )
    }
}

fn rich_block_data_to_py(py: Python<'_>, b: &gramrs_mtproto::RichBlockData) -> PyResult<Py<PyAny>> {
    let d = pyo3::types::PyDict::new(py);
    d.set_item("type", &b.kind)?;
    if let Some(ref text) = b.text {
        d.set_item("text", text)?;
    }
    if let Some(ref lang) = b.language {
        d.set_item("language", lang)?;
    }
    if let Some(ref title) = b.title {
        d.set_item("title", title)?;
    }
    if b.collapsed {
        d.set_item("collapsed", true)?;
    }
    if b.open {
        d.set_item("open", true)?;
    }
    if b.kind == "table" {
        d.set_item("bordered", b.bordered)?;
        d.set_item("striped", b.striped)?;
        d.set_item("compact", b.compact)?;
        d.set_item("rows", &b.rows)?;
    }
    if !b.items.is_empty() {
        let items = pyo3::types::PyList::empty(py);
        for it in &b.items {
            let idict = pyo3::types::PyDict::new(py);
            idict.set_item("text", &it.text)?;
            if it.checkbox {
                idict.set_item("checkbox", true)?;
                idict.set_item("checked", it.checked)?;
            }
            items.append(idict)?;
        }
        d.set_item("items", items)?;
    }
    if !b.blocks.is_empty() {
        let sub = pyo3::types::PyList::empty(py);
        for sb in &b.blocks {
            sub.append(rich_block_data_to_py(py, sb)?)?;
        }
        d.set_item("blocks", sub)?;
    }
    if let Some(id) = b.photo_id { d.set_item("photo_id", id)?; }
    if let Some(id) = b.video_id { d.set_item("video_id", id)?; }
    if let Some(id) = b.audio_id { d.set_item("audio_id", id)?; }
    if let Some(id) = b.document_id { d.set_item("document_id", id)?; }
    if let Some(lat) = b.lat { d.set_item("lat", lat)?; }
    if let Some(long) = b.long { d.set_item("long", long)?; }
    if let Some(zoom) = b.zoom { d.set_item("zoom", zoom)?; }
    Ok(d.into_any().unbind())
}

pub fn rich_message_data_to_py(
    py: Python<'_>,
    rm: &gramrs_mtproto::RichMessageData,
) -> PyResult<Py<PyAny>> {
    let d = pyo3::types::PyDict::new(py);
    d.set_item("rtl", rm.rtl)?;
    d.set_item("part", rm.part)?;
    let blocks = pyo3::types::PyList::empty(py);
    for b in &rm.blocks {
        blocks.append(rich_block_data_to_py(py, b)?)?;
    }
    d.set_item("blocks", blocks)?;
    Ok(d.into_any().unbind())
}

pub fn parse_rich_blocks_py(obj: &Bound<'_, PyAny>) -> PyResult<Vec<gramrs_mtproto::RichBlockSpec>> {
    let seq = obj.try_iter()?;
    let mut out = Vec::new();
    for item in seq {
        let item = item?;
        let d = item.cast::<pyo3::types::PyDict>().map_err(|_| {
            pyo3::exceptions::PyTypeError::new_err("Each rich block must be a dict")
        })?;
        let kind: String = d
            .get_item("type")?
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("Rich block dict missing 'type'"))?
            .extract()?;
        let mut spec = gramrs_mtproto::RichBlockSpec {
            kind,
            ..Default::default()
        };
        if let Some(v) = d.get_item("text")? {
            if !v.is_none() { spec.text = Some(v.extract()?); }
        }
        if let Some(v) = d.get_item("source")? {
            if !v.is_none() { spec.text = Some(v.extract()?); }
        }
        if let Some(v) = d.get_item("language")? {
            if !v.is_none() { spec.language = Some(v.extract()?); }
        }
        if let Some(v) = d.get_item("title")? {
            if !v.is_none() { spec.title = Some(v.extract()?); }
        }
        if let Some(v) = d.get_item("caption")? {
            if !v.is_none() && spec.title.is_none() { spec.title = Some(v.extract()?); }
        }
        if let Some(v) = d.get_item("collapsed")? { spec.collapsed = v.extract()?; }
        if let Some(v) = d.get_item("open")? { spec.open = v.extract()?; }
        if let Some(v) = d.get_item("bordered")? { spec.bordered = v.extract()?; }
        if let Some(v) = d.get_item("striped")? { spec.striped = v.extract()?; }
        if let Some(v) = d.get_item("compact")? { spec.compact = v.extract()?; }
        if let Some(v) = d.get_item("rows")? {
            if !v.is_none() { spec.rows = v.extract()?; }
        }
        if let Some(v) = d.get_item("items")? {
            if !v.is_none() {
                for li in v.try_iter()? {
                    let li = li?;
                    if let Ok(s) = li.extract::<String>() {
                        spec.items.push(gramrs_mtproto::RichListItemSpec {
                            text: s,
                            checkbox: false,
                            checked: false,
                        });
                    } else if let Ok(ld) = li.cast::<pyo3::types::PyDict>() {
                        let text: String = ld
                            .get_item("text")?
                            .map(|x| x.extract())
                            .transpose()?
                            .unwrap_or_default();
                        let checked: bool = ld
                            .get_item("checked")?
                            .map(|x| x.extract())
                            .transpose()?
                            .unwrap_or(false);
                        let checkbox: bool = ld
                            .get_item("checkbox")?
                            .map(|x| x.extract())
                            .transpose()?
                            .unwrap_or(checked);
                        spec.items.push(gramrs_mtproto::RichListItemSpec {
                            text,
                            checkbox,
                            checked,
                        });
                    }
                }
            }
        }
        if let Some(v) = d.get_item("blocks")? {
            if !v.is_none() {
                spec.blocks = parse_rich_blocks_py(&v)?;
            }
        }
        if let Some(v) = d.get_item("lat")? { if !v.is_none() { spec.lat = Some(v.extract()?); } }
        if let Some(v) = d.get_item("long")? { if !v.is_none() { spec.long = Some(v.extract()?); } }
        if let Some(v) = d.get_item("zoom")? { if !v.is_none() { spec.zoom = Some(v.extract()?); } }
        if let Some(v) = d.get_item("w")? { if !v.is_none() { spec.w = Some(v.extract()?); } }
        if let Some(v) = d.get_item("h")? { if !v.is_none() { spec.h = Some(v.extract()?); } }
        out.push(spec);
    }
    Ok(out)
}

pub fn build_rich_input_py(
    markdown: Option<String>,
    html: Option<String>,
    blocks: Option<&Bound<'_, PyAny>>,
    files: Option<std::collections::HashMap<String, String>>,
    rtl: bool,
    noautolink: bool,
    fn_name: &str,
) -> PyResult<gramrs_mtproto::RichMessageInput> {
    let provided = usize::from(markdown.is_some())
        + usize::from(html.is_some())
        + usize::from(blocks.is_some());
    if provided > 1 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "Provide only one of 'markdown', 'html', or 'blocks'",
        ));
    }
    let file_pairs: Vec<(String, String)> = files.unwrap_or_default().into_iter().collect();
    if let Some(md) = markdown {
        Ok(gramrs_mtproto::RichMessageInput::Markdown { text: md, rtl, noautolink, files: file_pairs })
    } else if let Some(h) = html {
        Ok(gramrs_mtproto::RichMessageInput::Html { text: h, rtl, noautolink, files: file_pairs })
    } else if let Some(b) = blocks {
        let parsed = parse_rich_blocks_py(b)?;
        Ok(gramrs_mtproto::RichMessageInput::Blocks { blocks: parsed, rtl, noautolink })
    } else {
        Err(pyo3::exceptions::PyValueError::new_err(format!(
            "One of 'markdown', 'html', or 'blocks' is required for {fn_name}"
        )))
    }
}
