use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gramrs_mtproto::{
    BirthdayInfo, FilterExpr, PeerRef, ProxyConfig, ReactionInput, SendMediaOptions,
    RichMessageInput, SendMessageOptions, ShippingOptionInput, TelegramClient, WaiterKind,
    WaiterSpec,
};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict};

use crate::dispatcher::{Dispatcher, EventKind};
use crate::errors::{to_py_err, StopTransmission};
use crate::filters::Filter;
use crate::keyboards::{extract_reply_markup, InlineQueryResultArticle, InputMedia};
use crate::types::{
    event_to_py, extract_peer_ref, extract_reactions, make_progress_cb, peer_ref_chat_id,
    BotCommand, Chat, ChatMember, ChatPermissions, ChatPrivileges, Dialog, ForumTopic, InviteLink,
    Media, Message, QrLogin, SentCode, User,
};
use crate::v3_types::{
    AdminLogEvent, Authorization, AvailableEffect, Birthday, Boost, BoostsStatus, BotInfo,
    BusinessChatLink, BusinessConnection, EmojiStatus, Folder, FolderInvite, FoundContacts,
    GiftCode, InlineBotResults, MessageViews, MyBoost, Photo, QuickReply, ReadParticipant,
    ChatInviteImporter, GlobalPrivacySettings, PaymentForm, PrivacyRule, SavedStarGift, StarGift,
    StarGiftCollection, StarsBalance, StarsTransaction, StickerSet, Story, StoryAlbum, StoryView,
    TranscribedAudio, UploadedFileInfo,
};

/// Internal decorator object returned by `@app.on_message(...)` etc., registering handlers directly in Rust.
#[pyclass]
pub struct HandlerDecorator {
    dispatcher: Arc<Dispatcher>,
    kind: EventKind,
    filter: Option<FilterExpr>,
    group: i32,
}

#[pymethods]
impl HandlerDecorator {
    fn __call__(&self, py: Python<'_>, func: Py<PyAny>) -> Py<PyAny> {
        self.dispatcher.add_handler(
            py,
            self.kind,
            self.filter.clone(),
            func.clone_ref(py),
            self.group,
        );
        func
    }
}

/// Primary Rust-native Telegram MTProto 2.0 Client (`#[pyclass]`).
#[pyclass(subclass)]
pub struct Client {
    pub inner: Arc<TelegramClient>,
    pub dispatcher: Arc<Dispatcher>,
    pub calls_mgr: Arc<crate::calls::CallRegistry>,
    name: String,
    bot_token: Option<String>,
    phone_number: Option<String>,
    password: Option<String>,
    plugins: Option<Py<PyAny>>,
}

impl Client {
    fn make_decorator(
        &self,
        kind: EventKind,
        filters: Option<Filter>,
        group: i32,
    ) -> HandlerDecorator {
        HandlerDecorator {
            dispatcher: Arc::clone(&self.dispatcher),
            kind,
            filter: filters.map(|f| f.expr),
            group,
        }
    }
}

#[pymethods]
impl Client {
    #[new]
    #[pyo3(signature = (
        name="gramrs".to_string(),
        api_id=0,
        api_hash="".to_string(),
        bot_token=None,
        phone_number=None,
        password=None,
        phone_code=None,
        session_string=None,
        in_memory=false,
        workdir=".".to_string(),
        workers=None,
        sleep_threshold=None,
        flood_sleep_threshold=60,
        parse_mode=None,
        plugins=None,
        dc_id=2,
        test_mode=false,
        addr=None,
        no_updates=false,
        takeout=false,
        ipv6=false,
        proxy=None,
        app_version=None,
        device_model=None,
        system_version=None,
        lang_code=None,
        hide_password=false,
        max_concurrent_transmissions=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        py: Python<'_>,
        name: String,
        api_id: i32,
        api_hash: String,
        bot_token: Option<String>,
        phone_number: Option<String>,
        password: Option<String>,
        phone_code: Option<String>,
        session_string: Option<String>,
        in_memory: bool,
        workdir: String,
        workers: Option<usize>,
        sleep_threshold: Option<u64>,
        flood_sleep_threshold: u64,
        parse_mode: Option<String>,
        plugins: Option<Py<PyAny>>,
        dc_id: i32,
        test_mode: bool,
        addr: Option<String>,
        no_updates: bool,
        takeout: bool,
        ipv6: bool,
        proxy: Option<Py<PyAny>>,
        app_version: Option<String>,
        device_model: Option<String>,
        system_version: Option<String>,
        lang_code: Option<String>,
        hide_password: bool,
        max_concurrent_transmissions: Option<usize>,
    ) -> PyResult<Self> {
        let _ = (
            phone_code,
            workers,
            no_updates,
            takeout,
            ipv6,
            app_version,
            device_model,
            system_version,
            lang_code,
            hide_password,
            max_concurrent_transmissions,
        );
        let file_name = if name.ends_with(".gramrs") {
            name.clone()
        } else {
            format!("{name}.gramrs")
        };
        let session_path = if workdir == "." || workdir.is_empty() {
            PathBuf::from(&file_name)
        } else {
            PathBuf::from(&workdir).join(&file_name)
        };

        let effective_threshold = sleep_threshold.unwrap_or(flood_sleep_threshold);
        let effective_in_memory = in_memory || session_string.is_some();

        let parsed_proxy = match proxy {
            Some(ref p) => extract_proxy_config(p.bind(py))?,
            None => None,
        };

        let inner = TelegramClient::new(
            session_path,
            api_id,
            api_hash,
            dc_id,
            test_mode,
            addr,
            None,
            effective_in_memory,
            session_string,
            effective_threshold,
            parse_mode,
        )
        .map_err(to_py_err)?;
        if parsed_proxy.is_some() {
            inner.set_proxy(parsed_proxy);
        }

        Ok(Self {
            inner: Arc::new(inner),
            dispatcher: Arc::new(Dispatcher::new()),
            calls_mgr: Arc::new(crate::calls::CallRegistry::new()),
            name,
            bot_token,
            phone_number,
            password,
            plugins,
        })
    }

    #[getter]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[getter]
    pub fn bot_token(&self) -> Option<&str> {
        self.bot_token.as_deref()
    }

    #[getter]
    pub fn phone_number(&self) -> Option<&str> {
        self.phone_number.as_deref()
    }

    #[getter]
    pub fn password(&self) -> Option<&str> {
        self.password.as_deref()
    }

    #[getter]
    pub fn plugins(&self, py: Python<'_>) -> Py<PyAny> {
        match &self.plugins {
            Some(p) => p.clone_ref(py),
            None => py.None(),
        }
    }

    /// Returns registered lifecycle callbacks for `"connect"` or `"disconnect"`.
    pub fn _lifecycle_handlers(
        &self,
        py: Python<'_>,
        kind: &str,
    ) -> PyResult<Vec<(Py<PyAny>, bool)>> {
        let ek = match kind {
            "connect" => EventKind::Connect,
            "disconnect" => EventKind::Disconnect,
            _ => return Err(PyTypeError::new_err(format!("unknown lifecycle kind: {kind}"))),
        };
        Ok(self.dispatcher.lifecycle_handlers(py, ek))
    }

    /// Registers a handler directly into the Rust Dispatcher by kind name (used by `add_handler`).
    #[pyo3(signature = (kind, callback, filters=None, group=0))]
    pub fn _register_handler(
        &self,
        py: Python<'_>,
        kind: &str,
        callback: Py<PyAny>,
        filters: Option<Filter>,
        group: i32,
    ) -> PyResult<()> {
        let ek = match kind {
            "message" => EventKind::Message,
            "edited_message" => EventKind::EditedMessage,
            "deleted_messages" => EventKind::DeletedMessages,
            "callback_query" => EventKind::CallbackQuery,
            "inline_query" => EventKind::InlineQuery,
            "chat_member_updated" => EventKind::ChatMemberUpdated,
            "chat_join_request" => EventKind::ChatJoinRequest,
            "message_reaction" => EventKind::MessageReaction,
            "poll" => EventKind::Poll,
            "raw_update" => EventKind::Raw,
            "pre_checkout_query" => EventKind::PreCheckoutQuery,
            "shipping_query" => EventKind::ShippingQuery,
            "business_connection" => EventKind::BusinessConnection,
            "business_message" => EventKind::BusinessMessage,
            "edited_business_message" => EventKind::EditedBusinessMessage,
            "deleted_business_messages" => EventKind::DeletedBusinessMessages,
            "story" => EventKind::Story,
            "chat_boost" => EventKind::ChatBoost,
            "chosen_inline_result" => EventKind::ChosenInlineResult,
            "message_reaction_count" => EventKind::MessageReactionCount,
            "connect" => EventKind::Connect,
            "disconnect" => EventKind::Disconnect,
            _ => return Err(PyTypeError::new_err(format!("unknown handler kind: {kind}"))),
        };
        self.dispatcher
            .add_handler(py, ek, filters.map(|f| f.expr), callback, group);
        Ok(())
    }

    // ─── Properties ──────────────────────────────────────────────────────

    #[getter]
    pub fn parse_mode(&self) -> Option<String> {
        self.inner.default_parse_mode()
    }

    #[setter]
    pub fn set_parse_mode(&self, mode: Option<String>) {
        self.inner.set_default_parse_mode(mode);
    }

    #[getter]
    pub fn flood_sleep_threshold(&self) -> u64 {
        self.inner.flood_sleep_threshold()
    }

    #[setter]
    pub fn set_flood_sleep_threshold(&self, seconds: u64) {
        self.inner.set_flood_sleep_threshold(seconds);
    }

    #[getter]
    pub fn self_id(&self) -> i64 {
        self.inner.self_id()
    }

    // ─── Lifecycle & Context Manager ─────────────────────────────────────

    pub fn connect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.connect().await.map_err(to_py_err)
        })
    }

    pub fn disconnect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.disconnect().await;
            Ok(())
        })
    }

    /// Connects and signs in (automatically signs in with `bot_token` if configured).
    pub fn start<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        let token = self.bot_token.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.connect().await.map_err(to_py_err)?;
            if let Some(tok) = token {
                let u = c.sign_in_bot(&tok).await.map_err(to_py_err)?;
                return Ok(Some(User::from_core(u, Some(c))));
            }
            if c.self_id() != 0 {
                if let Ok(u) = c.get_me().await {
                    return Ok(Some(User::from_core(u, Some(c))));
                }
            }
            Ok(None)
        })
    }

    pub fn stop<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.disconnect(py)
    }

    pub fn __aenter__<'py>(slf: Py<Self>, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&slf.borrow(py).inner);
        let token = slf.borrow(py).bot_token.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.connect().await.map_err(to_py_err)?;
            if let Some(tok) = token {
                let _ = c.sign_in_bot(&tok).await.map_err(to_py_err)?;
            }
            Ok(slf)
        })
    }

    #[pyo3(signature = (_exc_type=None, _exc_val=None, _exc_tb=None))]
    pub fn __aexit__<'py>(
        &self,
        py: Python<'py>,
        _exc_type: Option<&Bound<'_, PyAny>>,
        _exc_val: Option<&Bound<'_, PyAny>>,
        _exc_tb: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.disconnect().await;
            Ok(false)
        })
    }

    pub fn ping<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.ping().await.map_err(to_py_err)
        })
    }

    /// Pure-Rust Group Voice Chat engine (`await app.calls.play(chat_id, path)`).
    #[getter]
    pub fn calls(&self) -> crate::calls::CallManager {
        crate::calls::CallManager {
            client: Arc::clone(&self.inner),
            registry: Arc::clone(&self.calls_mgr),
        }
    }

    /// Full Layer 222 high-level Rust API namespace (`await app.api.<namespace>.<method>(**kwargs)`).
    #[getter]
    pub fn api(&self) -> crate::tl_api::ApiRoot {
        crate::tl_api::ApiRoot {
            client: Arc::clone(&self.inner),
        }
    }

    pub fn invoke_raw<'py>(
        &self,
        py: Python<'py>,
        payload: Vec<u8>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let out = c.invoke_raw(&payload).await.map_err(to_py_err)?;
            Python::attach(|py| Ok(PyBytes::new(py, &out).unbind()))
        })
    }

    pub fn export_session_string<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.export_session_string().await.map_err(to_py_err)
        })
    }

    // ─── Auth (Userbot, 2FA SRP, Bot, QR Login) ──────────────────────────

    pub fn send_code<'py>(
        &self,
        py: Python<'py>,
        phone_number: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let sc = c.send_code(&phone_number).await.map_err(to_py_err)?;
            Ok(SentCode::from_core(sc))
        })
    }

    pub fn resend_code<'py>(
        &self,
        py: Python<'py>,
        phone_number: String,
        phone_code_hash: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let sc = c
                .resend_code(&phone_number, &phone_code_hash)
                .await
                .map_err(to_py_err)?;
            Ok(SentCode::from_core(sc))
        })
    }

    pub fn sign_in<'py>(
        &self,
        py: Python<'py>,
        phone_number: String,
        phone_code_hash: String,
        phone_code: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = c
                .sign_in(&phone_number, &phone_code_hash, &phone_code)
                .await
                .map_err(to_py_err)?;
            Ok(User::from_core(u, Some(c)))
        })
    }

    pub fn check_password<'py>(
        &self,
        py: Python<'py>,
        password: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = c.check_password(&password).await.map_err(to_py_err)?;
            Ok(User::from_core(u, Some(c)))
        })
    }

    pub fn sign_in_bot<'py>(
        &self,
        py: Python<'py>,
        bot_token: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = c.sign_in_bot(&bot_token).await.map_err(to_py_err)?;
            Ok(User::from_core(u, Some(c)))
        })
    }

    #[pyo3(signature = (except_ids=None))]
    pub fn qr_login_start<'py>(
        &self,
        py: Python<'py>,
        except_ids: Option<Vec<i64>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let qr = c
                .qr_login_start(except_ids.unwrap_or_default())
                .await
                .map_err(to_py_err)?;
            Ok(QrLogin::from_core(qr))
        })
    }

    #[pyo3(signature = (timeout=60))]
    pub fn qr_login_wait<'py>(&self, py: Python<'py>, timeout: u64) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = c.qr_login_wait(timeout).await.map_err(to_py_err)?;
            Ok(User::from_core(u, Some(c)))
        })
    }

    pub fn log_out<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.log_out().await.map_err(to_py_err)
        })
    }

    // ─── Event Handler Decorators & Rust Dispatcher ──────────────────────

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_message(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::Message, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_edited_message(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::EditedMessage, filters, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_deleted_messages(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::DeletedMessages, None, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_callback_query(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::CallbackQuery, filters, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_inline_query(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::InlineQuery, None, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_chat_member_updated(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::ChatMemberUpdated, None, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_chat_join_request(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::ChatJoinRequest, None, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_message_reaction(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::MessageReaction, None, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_poll(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::Poll, None, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_raw_update(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::Raw, None, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_pre_checkout_query(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::PreCheckoutQuery, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_shipping_query(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::ShippingQuery, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_business_connection(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::BusinessConnection, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_business_message(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::BusinessMessage, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_edited_business_message(
        &self,
        filters: Option<Filter>,
        group: i32,
    ) -> HandlerDecorator {
        self.make_decorator(EventKind::EditedBusinessMessage, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_deleted_business_messages(
        &self,
        filters: Option<Filter>,
        group: i32,
    ) -> HandlerDecorator {
        self.make_decorator(EventKind::DeletedBusinessMessages, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_story(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::Story, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_chat_boost(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::ChatBoost, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_chosen_inline_result(&self, filters: Option<Filter>, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::ChosenInlineResult, filters, group)
    }

    #[pyo3(signature = (filters=None, group=0))]
    pub fn on_message_reaction_count(
        &self,
        filters: Option<Filter>,
        group: i32,
    ) -> HandlerDecorator {
        self.make_decorator(EventKind::MessageReactionCount, filters, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_connect(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::Connect, None, group)
    }

    #[pyo3(signature = (group=0))]
    pub fn on_disconnect(&self, group: i32) -> HandlerDecorator {
        self.make_decorator(EventKind::Disconnect, None, group)
    }

    #[pyo3(signature = (callback, group=0))]
    pub fn remove_handler(
        &self,
        py: Python<'_>,
        callback: &Bound<'_, PyAny>,
        group: i32,
    ) -> bool {
        self.dispatcher.remove_handler(py, callback, group)
    }

    /// Awaits the next incoming MTProto event, filters it off-GIL in Rust, and returns
    /// matched `(callback, event_obj, takes_client)` tuples for asyncio execution.
    pub fn next_dispatch_batch<'py>(
        slf: Py<Self>,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&slf.borrow(py).inner);
        let disp = Arc::clone(&slf.borrow(py).dispatcher);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            loop {
                let ev = c.next_event().await.map_err(to_py_err)?;
                let matched = Python::attach(|py| {
                    let client_bound = slf.bind(py).as_any();
                    disp.match_event(py, client_bound, &c, ev)
                })?;
                if !matched.is_empty() {
                    return Ok(matched);
                }
            }
        })
    }

    // ─── Waiter / Conversation Primitives ────────────────────────────────

    #[pyo3(signature = (chat, text, timeout=60, filters=None, user_id=None, reply_markup=None, buttons=None, parse_mode=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn ask<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        text: String,
        timeout: u64,
        filters: Option<Filter>,
        user_id: Option<i64>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        parse_mode: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        let f_expr = filters.map(|f| f.expr);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let ev = c
                .ask(&peer, &text, timeout, f_expr, user_id, markup, parse_mode)
                .await
                .map_err(to_py_err)?;
            Python::attach(|py| event_to_py(py, ev, Arc::clone(&c)))
        })
    }

    #[pyo3(signature = (chat=None, user_id=None, filters=None, timeout=60, kind="message_or_callback", exclusive=true))]
    pub fn wait_for<'py>(
        &self,
        py: Python<'py>,
        chat: Option<&Bound<'_, PyAny>>,
        user_id: Option<i64>,
        filters: Option<Filter>,
        timeout: u64,
        kind: &str,
        exclusive: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let chat_id = match chat {
            Some(obj) if !obj.is_none() => match extract_peer_ref(obj)? {
                PeerRef::Id(id) => Some(id),
                _ => None,
            },
            _ => None,
        };
        let wk = match kind.trim().to_ascii_lowercase().as_str() {
            "message" => WaiterKind::Message,
            "callback" | "callback_query" => WaiterKind::CallbackQuery,
            _ => WaiterKind::MessageOrCallback,
        };
        let c = Arc::clone(&self.inner);
        let spec = WaiterSpec {
            chat_id,
            user_id,
            kind: wk,
            filter: filters.map(|f| f.expr),
            exclusive,
        };
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let ev = c
                .waiters()
                .wait_for(spec, Duration::from_secs(timeout))
                .await
                .map_err(to_py_err)?;
            Python::attach(|py| event_to_py(py, ev, Arc::clone(&c)))
        })
    }

    // ─── Messaging & Media ───────────────────────────────────────────────

    #[pyo3(signature = (
        chat_id,
        text,
        reply_to_message_id=None,
        message_thread_id=None,
        quote_text=None,
        parse_mode=None,
        reply_markup=None,
        buttons=None,
        disable_web_page_preview=false,
        disable_notification=false,
        silent=false,
        protect_content=false,
        invert_media=false,
        schedule_date=None,
        effect_id=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        text: String,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        quote_text: Option<String>,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        disable_web_page_preview: bool,
        disable_notification: bool,
        silent: bool,
        protect_content: bool,
        invert_media: bool,
        schedule_date: Option<i32>,
        effect_id: Option<i64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let is_silent = silent || disable_notification;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_message_opts(
                    &peer,
                    &text,
                    SendMessageOptions {
                        reply_to_message_id,
                        message_thread_id,
                        quote_text,
                        parse_mode,
                        reply_markup: markup,
                        disable_web_page_preview,
                        silent: is_silent,
                        protect_content,
                        invert_media,
                        schedule_date,
                        effect_id,
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, text, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    /// Sends a Telegram Rich Message (Markdown or HTML parsed server-side into structured blocks).
    #[pyo3(signature = (
        chat_id,
        markdown=None,
        html=None,
        *,
        files=None,
        rtl=false,
        noautolink=false,
        reply_to_message_id=None,
        message_thread_id=None,
        quote_text=None,
        reply_markup=None,
        buttons=None,
        disable_web_page_preview=false,
        disable_notification=false,
        silent=false,
        protect_content=false,
        invert_media=false,
        schedule_date=None,
        effect_id=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_rich_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        markdown: Option<String>,
        html: Option<String>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        quote_text: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        disable_web_page_preview: bool,
        disable_notification: bool,
        silent: bool,
        protect_content: bool,
        invert_media: bool,
        schedule_date: Option<i32>,
        effect_id: Option<i64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let file_pairs: Vec<(String, String)> = files.unwrap_or_default().into_iter().collect();
        let rich = match (markdown, html) {
            (Some(md), None) => RichMessageInput::Markdown { text: md, rtl, noautolink, files: file_pairs },
            (None, Some(h)) => RichMessageInput::Html { text: h, rtl, noautolink, files: file_pairs },
            (Some(_), Some(_)) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Provide either 'markdown' or 'html', not both",
                ));
            }
            (None, None) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Either 'markdown' or 'html' is required for send_rich_message",
                ));
            }
        };
        let preview = rich.raw_text().to_string();
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let is_silent = silent || disable_notification;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_rich_message(
                    &peer,
                    rich,
                    SendMessageOptions {
                        reply_to_message_id,
                        message_thread_id,
                        quote_text,
                        parse_mode: None,
                        reply_markup: markup,
                        disable_web_page_preview,
                        silent: is_silent,
                        protect_content,
                        invert_media,
                        schedule_date,
                        effect_id,
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, preview, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    /// Edits an existing message with new Rich Message content (Markdown or HTML).
    #[pyo3(signature = (
        chat_id,
        message_id,
        markdown=None,
        html=None,
        *,
        files=None,
        rtl=false,
        noautolink=false,
        reply_markup=None,
        buttons=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn edit_rich_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
        markdown: Option<String>,
        html: Option<String>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let file_pairs: Vec<(String, String)> = files.unwrap_or_default().into_iter().collect();
        let rich = match (markdown, html) {
            (Some(md), None) => RichMessageInput::Markdown { text: md, rtl, noautolink, files: file_pairs },
            (None, Some(h)) => RichMessageInput::Html { text: h, rtl, noautolink, files: file_pairs },
            (Some(_), Some(_)) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Provide either 'markdown' or 'html', not both",
                ));
            }
            (None, None) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Either 'markdown' or 'html' is required for edit_rich_message",
                ));
            }
        };
        let preview = rich.raw_text().to_string();
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let edited_id = c
                .edit_rich_message(&peer, message_id, rich, markup)
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, edited_id, preview, "private".to_string(), None, None))
        })
    }

    /// Streams a live Rich Message draft (e.g. incremental AI response streaming).
    #[pyo3(signature = (
        chat_id,
        random_id,
        markdown=None,
        html=None,
        *,
        files=None,
        rtl=false,
        noautolink=false,
        can_stop=false,
        keep_on_stop=true,
        message_thread_id=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_rich_message_draft<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        random_id: i64,
        markdown: Option<String>,
        html: Option<String>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
        can_stop: bool,
        keep_on_stop: bool,
        message_thread_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let file_pairs: Vec<(String, String)> = files.unwrap_or_default().into_iter().collect();
        let rich = match (markdown, html) {
            (Some(md), None) => RichMessageInput::Markdown { text: md, rtl, noautolink, files: file_pairs },
            (None, Some(h)) => RichMessageInput::Html { text: h, rtl, noautolink, files: file_pairs },
            (Some(_), Some(_)) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Provide either 'markdown' or 'html', not both",
                ));
            }
            (None, None) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Either 'markdown' or 'html' is required for send_rich_message_draft",
                ));
            }
        };
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_rich_message_draft(&peer, random_id, rich, can_stop, keep_on_stop, message_thread_id)
                .await
                .map_err(to_py_err)
        })
    }

    /// Sends an ephemeral message visible only to `user_id` inside `chat_id` (plain text or Rich Message).
    #[pyo3(signature = (
        chat_id,
        user_id,
        text=None,
        *,
        markdown=None,
        html=None,
        files=None,
        rtl=false,
        noautolink=false,
        parse_mode=None,
        reply_to_message_id=None,
        reply_markup=None,
        buttons=None,
        protect_content=false,
        invert_media=false
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_ephemeral_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        user_id: &Bound<'_, PyAny>,
        text: Option<String>,
        markdown: Option<String>,
        html: Option<String>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        protect_content: bool,
        invert_media: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let file_pairs: Vec<(String, String)> = files.unwrap_or_default().into_iter().collect();
        let rich = match (markdown, html) {
            (Some(md), None) => Some(RichMessageInput::Markdown { text: md, rtl, noautolink, files: file_pairs }),
            (None, Some(h)) => Some(RichMessageInput::Html { text: h, rtl, noautolink, files: file_pairs }),
            (Some(_), Some(_)) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Provide either 'markdown' or 'html', not both",
                ));
            }
            (None, None) => None,
        };
        if rich.is_none() && text.is_none() {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "Provide 'text', 'markdown', or 'html' for send_ephemeral_message",
            ));
        }
        let preview = rich
            .as_ref()
            .map(|r| r.raw_text().to_string())
            .or_else(|| text.clone())
            .unwrap_or_default();
        let peer = extract_peer_ref(chat_id)?;
        let receiver = extract_peer_ref(user_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_ephemeral_message(
                    &peer,
                    &receiver,
                    text.as_deref(),
                    parse_mode.as_deref(),
                    rich,
                    reply_to_message_id,
                    markup,
                    protect_content,
                    invert_media,
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, preview, "group".to_string(), reply_to_message_id, None))
        })
    }

    /// Edits an ephemeral message visible only to `user_id` inside `chat_id` (plain text or Rich Message).
    #[pyo3(signature = (
        chat_id,
        user_id,
        message_id,
        text=None,
        *,
        markdown=None,
        html=None,
        files=None,
        rtl=false,
        noautolink=false,
        parse_mode=None,
        reply_markup=None,
        buttons=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn edit_ephemeral_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        user_id: &Bound<'_, PyAny>,
        message_id: i32,
        text: Option<String>,
        markdown: Option<String>,
        html: Option<String>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let file_pairs: Vec<(String, String)> = files.unwrap_or_default().into_iter().collect();
        let rich = match (markdown, html) {
            (Some(md), None) => Some(RichMessageInput::Markdown { text: md, rtl, noautolink, files: file_pairs }),
            (None, Some(h)) => Some(RichMessageInput::Html { text: h, rtl, noautolink, files: file_pairs }),
            (Some(_), Some(_)) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Provide either 'markdown' or 'html', not both",
                ));
            }
            (None, None) => None,
        };
        let preview = rich
            .as_ref()
            .map(|r| r.raw_text().to_string())
            .or_else(|| text.clone())
            .unwrap_or_default();
        let peer = extract_peer_ref(chat_id)?;
        let receiver = extract_peer_ref(user_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let edited_id = c
                .edit_ephemeral_message(
                    &peer,
                    &receiver,
                    message_id,
                    text.as_deref(),
                    parse_mode.as_deref(),
                    rich,
                    markup,
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, edited_id, preview, "group".to_string(), None, None))
        })
    }

    /// Edits an inline bot message with Rich Message content (Markdown or HTML).
    #[pyo3(signature = (
        inline_message_id,
        markdown=None,
        html=None,
        *,
        files=None,
        rtl=false,
        noautolink=false,
        reply_markup=None,
        buttons=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn edit_inline_rich_message<'py>(
        &self,
        py: Python<'py>,
        inline_message_id: Vec<u8>,
        markdown: Option<String>,
        html: Option<String>,
        files: Option<std::collections::HashMap<String, String>>,
        rtl: bool,
        noautolink: bool,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let file_pairs: Vec<(String, String)> = files.unwrap_or_default().into_iter().collect();
        let rich = match (markdown, html) {
            (Some(md), None) => RichMessageInput::Markdown { text: md, rtl, noautolink, files: file_pairs },
            (None, Some(h)) => RichMessageInput::Html { text: h, rtl, noautolink, files: file_pairs },
            (Some(_), Some(_)) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Provide either 'markdown' or 'html', not both",
                ));
            }
            (None, None) => {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "Either 'markdown' or 'html' is required for edit_inline_rich_message",
                ));
            }
        };
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_inline_rich_message(&inline_message_id, rich, markup)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, message_id, text, parse_mode=None, reply_markup=None, buttons=None, disable_web_page_preview=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn edit_message_text<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
        text: String,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        disable_web_page_preview: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let edited_id = c
                .edit_message_text(
                    &peer,
                    message_id,
                    &text,
                    parse_mode.as_deref(),
                    markup,
                    disable_web_page_preview,
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, edited_id, text, "private".to_string(), None, None))
        })
    }

    #[pyo3(signature = (chat, message_id, reply_markup=None, buttons=None))]
    pub fn edit_message_reply_markup<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_id: i32,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_message_reply_markup(&peer, message_id, markup)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, message_ids, revoke=true))]
    pub fn delete_messages<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_ids: &Bound<'_, PyAny>,
        revoke: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let ids: Vec<i32> = if let Ok(id) = message_ids.extract::<i32>() {
            vec![id]
        } else {
            message_ids.extract::<Vec<i32>>()?
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_messages(&peer, ids, revoke)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, from_chat, message_ids, silent=false, drop_author=false, drop_media_captions=false, protect_content=false, message_thread_id=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn forward_messages<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        from_chat: &Bound<'_, PyAny>,
        message_ids: &Bound<'_, PyAny>,
        silent: bool,
        drop_author: bool,
        drop_media_captions: bool,
        protect_content: bool,
        message_thread_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_peer = extract_peer_ref(chat)?;
        let from_peer = extract_peer_ref(from_chat)?;
        let ids: Vec<i32> = if let Ok(id) = message_ids.extract::<i32>() {
            vec![id]
        } else {
            message_ids.extract::<Vec<i32>>()?
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.forward_messages(
                &to_peer,
                &from_peer,
                ids,
                silent,
                drop_author,
                drop_media_captions,
                protect_content,
                message_thread_id,
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, from_chat, message_id, silent=false, protect_content=false, message_thread_id=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn copy_message<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        from_chat: &Bound<'_, PyAny>,
        message_id: i32,
        silent: bool,
        protect_content: bool,
        message_thread_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_peer = extract_peer_ref(chat)?;
        let from_peer = extract_peer_ref(from_chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.copy_message(
                &to_peer,
                &from_peer,
                message_id,
                silent,
                protect_content,
                message_thread_id,
            )
            .await
            .map_err(to_py_err)
        })
    }

    pub fn get_messages<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_ids: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let ids: Vec<i32> = if let Ok(id) = message_ids.extract::<i32>() {
            vec![id]
        } else {
            message_ids.extract::<Vec<i32>>()?
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msgs = c.get_messages(&peer, ids).await.map_err(to_py_err)?;
            Ok(msgs
                .into_iter()
                .map(|m| Message::from_core(m, Arc::clone(&c)))
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat, limit=20, offset_id=0, offset_date=0, max_id=0, min_id=0))]
    pub fn get_chat_history<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        limit: i32,
        offset_id: i32,
        offset_date: i32,
        max_id: i32,
        min_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msgs = c
                .get_chat_history(&peer, limit, offset_id, offset_date, max_id, min_id)
                .await
                .map_err(to_py_err)?;
            Ok(msgs
                .into_iter()
                .map(|m| Message::from_core(m, Arc::clone(&c)))
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat, query, limit=20, offset_id=0, from_user=None))]
    pub fn search_messages<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        query: String,
        limit: i32,
        offset_id: i32,
        from_user: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let from_ref = match from_user {
            Some(u) if !u.is_none() => Some(extract_peer_ref(u)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msgs = c
                .search_messages(&peer, &query, limit, offset_id, from_ref.as_ref())
                .await
                .map_err(to_py_err)?;
            Ok(msgs
                .into_iter()
                .map(|m| Message::from_core(m, Arc::clone(&c)))
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (query, limit=20))]
    pub fn search_global<'py>(
        &self,
        py: Python<'py>,
        query: String,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msgs = c.search_global(&query, limit).await.map_err(to_py_err)?;
            Ok(msgs
                .into_iter()
                .map(|m| Message::from_core(m, Arc::clone(&c)))
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat, max_id=0))]
    pub fn read_chat_history<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        max_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.read_chat_history(&peer, max_id).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, message_id, disable_notification=false, both_sides=false))]
    pub fn pin_chat_message<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_id: i32,
        disable_notification: bool,
        both_sides: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.pin_chat_message(&peer, message_id, disable_notification, both_sides)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn unpin_chat_message<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.unpin_chat_message(&peer, message_id)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, message_thread_id=None))]
    pub fn unpin_all_chat_messages<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_thread_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.unpin_all_chat_messages(&peer, message_thread_id)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, action="typing", message_thread_id=None))]
    pub fn send_chat_action<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        action: &str,
        message_thread_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let act = action.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_chat_action(&peer, &act, message_thread_id)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, message_id, emoji=None, big=false))]
    pub fn send_reaction<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_id: i32,
        emoji: Option<&Bound<'_, PyAny>>,
        big: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let reactions = extract_reactions(emoji)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_reaction(&peer, message_id, reactions, big)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, question, options, is_anonymous=true, is_quiz=false, allows_multiple_answers=false, correct_option_id=None, explanation=None, close_period=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_poll<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        question: String,
        options: Vec<String>,
        is_anonymous: bool,
        is_quiz: bool,
        allows_multiple_answers: bool,
        correct_option_id: Option<usize>,
        explanation: Option<String>,
        close_period: Option<i32>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_poll(
                &peer,
                &question,
                options,
                is_anonymous,
                is_quiz,
                allows_multiple_answers,
                correct_option_id,
                explanation,
                close_period,
                reply_to_message_id,
                message_thread_id,
                markup,
            )
            .await
            .map_err(to_py_err)
        })
    }

    pub fn vote_poll<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_id: i32,
        options: Vec<u8>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.vote_poll(&peer, message_id, options)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, latitude, longitude, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_location<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        latitude: f64,
        longitude: f64,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_location(
                &peer,
                latitude,
                longitude,
                reply_to_message_id,
                message_thread_id,
                markup,
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, latitude, longitude, title, address, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_venue<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        latitude: f64,
        longitude: f64,
        title: String,
        address: String,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_venue(
                &peer,
                latitude,
                longitude,
                &title,
                &address,
                reply_to_message_id,
                message_thread_id,
                markup,
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, phone_number, first_name, last_name=None, vcard=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_contact<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        phone_number: String,
        first_name: String,
        last_name: Option<String>,
        vcard: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_contact(
                &peer,
                &phone_number,
                &first_name,
                last_name.as_deref(),
                vcard.as_deref(),
                reply_to_message_id,
                message_thread_id,
                markup,
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, emoji="🎲", reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_dice<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        emoji: &str,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let em = emoji.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_dice(&peer, &em, reply_to_message_id, message_thread_id, markup)
                .await
                .map_err(to_py_err)
        })
    }

    // ─── Media Upload/Download/Albums ────────────────────────────────────

    #[pyo3(signature = (chat_id, photo, caption=None, parse_mode=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, has_spoiler=false, spoiler=false, disable_notification=false, silent=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_photo<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        photo: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        has_spoiler: bool,
        spoiler: bool,
        disable_notification: bool,
        silent: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let cb = make_progress_cb(progress);
        let cap_text = caption.clone().unwrap_or_default();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c
                .send_photo(
                    &peer,
                    &photo,
                    SendMediaOptions {
                        caption,
                        parse_mode,
                        reply_to_message_id,
                        message_thread_id,
                        reply_markup: markup,
                        spoiler: spoiler || has_spoiler,
                        silent: silent || disable_notification,
                        workers,
                        progress: cb,
                        ..Default::default()
                    },
                )
                .await
                .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, cap_text, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat_id, document, caption=None, parse_mode=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, file_name=None, mime_type=None, silent=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_document<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        document: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        file_name: Option<String>,
        mime_type: Option<String>,
        silent: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let cb = make_progress_cb(progress);
        let cap_text = caption.clone().unwrap_or_default();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c.send_document(
                &peer,
                &document,
                SendMediaOptions {
                    caption,
                    parse_mode,
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    file_name,
                    mime_type,
                    silent,
                    workers,
                    progress: cb,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, cap_text, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat_id, video, caption=None, parse_mode=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, duration=None, width=None, height=None, spoiler=false, silent=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_video<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        video: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        width: Option<i32>,
        height: Option<i32>,
        spoiler: bool,
        silent: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let cb = make_progress_cb(progress);
        let cap_text = caption.clone().unwrap_or_default();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c.send_video(
                &peer,
                &video,
                SendMediaOptions {
                    caption,
                    parse_mode,
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    duration,
                    width,
                    height,
                    spoiler,
                    silent,
                    workers,
                    progress: cb,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, cap_text, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat_id, audio, caption=None, parse_mode=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, duration=None, title=None, performer=None, silent=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_audio<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        audio: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        title: Option<String>,
        performer: Option<String>,
        silent: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let cb = make_progress_cb(progress);
        let cap_text = caption.clone().unwrap_or_default();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c.send_audio(
                &peer,
                &audio,
                SendMediaOptions {
                    caption,
                    parse_mode,
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    duration,
                    title,
                    performer,
                    silent,
                    workers,
                    progress: cb,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, cap_text, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat_id, voice, caption=None, parse_mode=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, duration=None, silent=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_voice<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        voice: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        silent: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let cb = make_progress_cb(progress);
        let cap_text = caption.clone().unwrap_or_default();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c.send_voice(
                &peer,
                &voice,
                SendMediaOptions {
                    caption,
                    parse_mode,
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    duration,
                    silent,
                    workers,
                    progress: cb,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, cap_text, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat_id, video_note, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, duration=None, silent=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_video_note<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        video_note: String,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        duration: Option<f64>,
        silent: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let cb = make_progress_cb(progress);
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c.send_video_note(
                &peer,
                &video_note,
                SendMediaOptions {
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    duration,
                    silent,
                    workers,
                    progress: cb,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, String::new(), "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat_id, animation, caption=None, parse_mode=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, spoiler=false, silent=false, workers=None, progress=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_animation<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        animation: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        spoiler: bool,
        silent: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let cb = make_progress_cb(progress);
        let cap_text = caption.clone().unwrap_or_default();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c.send_animation(
                &peer,
                &animation,
                SendMediaOptions {
                    caption,
                    parse_mode,
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    spoiler,
                    silent,
                    workers,
                    progress: cb,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, cap_text, "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat_id, sticker, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, silent=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_sticker<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        sticker: String,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        silent: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let cid = peer_ref_chat_id(&peer);
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg_id = c.send_sticker(
                &peer,
                &sticker,
                SendMediaOptions {
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    silent,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)?;
            Ok(Message::sent_stub(c, cid, msg_id, String::new(), "private".to_string(), reply_to_message_id, message_thread_id))
        })
    }

    #[pyo3(signature = (chat, file_id, caption=None, parse_mode=None, reply_to_message_id=None, message_thread_id=None, reply_markup=None, buttons=None, spoiler=false, silent=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_cached_media<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        file_id: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        reply_markup: Option<&Bound<'_, PyAny>>,
        buttons: Option<&Bound<'_, PyAny>>,
        spoiler: bool,
        silent: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_cached_media(
                &peer,
                &file_id,
                SendMediaOptions {
                    caption,
                    parse_mode,
                    reply_to_message_id,
                    message_thread_id,
                    reply_markup: markup,
                    spoiler,
                    silent,
                    ..Default::default()
                },
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, media, reply_to_message_id=None, message_thread_id=None, silent=false))]
    pub fn send_media_group<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        media: Vec<InputMedia>,
        reply_to_message_id: Option<i32>,
        message_thread_id: Option<i32>,
        silent: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let items = media.into_iter().map(|m| m.to_album_item()).collect();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_media_group(&peer, items, reply_to_message_id, message_thread_id, silent)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (message, file_name=".", in_memory=false, workers=None, progress=None))]
    pub fn download_media<'py>(
        &self,
        py: Python<'py>,
        message: &Bound<'_, PyAny>,
        file_name: &str,
        in_memory: bool,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let info = extract_media_info(message)?;
        let c = Arc::clone(&self.inner);
        let dest = PathBuf::from(file_name);
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            if in_memory {
                let bytes = c
                    .download_media_bytes(&info, workers, cb)
                    .await
                    .map_err(to_py_err)?;
                Python::attach(|py| Ok(PyBytes::new(py, &bytes).into_any().unbind()))
            } else {
                let path = c
                    .download_media_to_path(&info, &dest, workers, cb)
                    .await
                    .map_err(to_py_err)?;
                let out = path.to_string_lossy().into_owned();
                Python::attach(|py| Ok(out.into_pyobject(py)?.into_any().unbind()))
            }
        })
    }

    #[pyo3(signature = (target, workers=None, progress=None))]
    pub fn download_media_bytes<'py>(
        &self,
        py: Python<'py>,
        target: &Bound<'_, PyAny>,
        workers: Option<usize>,
        progress: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let info = extract_media_info(target)?;
        let c = Arc::clone(&self.inner);
        let cb = make_progress_cb(progress);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let bytes = c
                .download_media_bytes(&info, workers, cb)
                .await
                .map_err(to_py_err)?;
            Python::attach(|py| Ok(PyBytes::new(py, &bytes).unbind()))
        })
    }

    // ─── Chats, Moderation, Invite Links & Forum Topics ──────────────────

    pub fn get_chat<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c.get_chat(&peer).await.map_err(to_py_err)?;
            Ok(Chat::from_core(info, Some(c)))
        })
    }

    #[pyo3(signature = (limit=50, offset_date=0, folder_id=None))]
    pub fn get_dialogs<'py>(
        &self,
        py: Python<'py>,
        limit: i32,
        offset_date: i32,
        folder_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let dlgs = c
                .get_dialogs(limit, offset_date, folder_id)
                .await
                .map_err(to_py_err)?;
            Ok(dlgs
                .into_iter()
                .map(|d| Dialog::from_core(d, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    pub fn join_chat<'py>(
        &self,
        py: Python<'py>,
        chat_or_invite: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.join_chat(&chat_or_invite).await.map_err(to_py_err)
        })
    }

    pub fn leave_chat<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.leave_chat(&peer).await.map_err(to_py_err)
        })
    }

    pub fn create_group<'py>(
        &self,
        py: Python<'py>,
        title: String,
        users: Vec<Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut refs = Vec::with_capacity(users.len());
        for u in &users {
            refs.push(extract_peer_ref(u)?);
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.create_group(&title, refs).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (title, description="", forum=false))]
    pub fn create_supergroup<'py>(
        &self,
        py: Python<'py>,
        title: String,
        description: &str,
        forum: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let desc = description.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.create_supergroup(&title, &desc, forum)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (title, description=""))]
    pub fn create_channel<'py>(
        &self,
        py: Python<'py>,
        title: String,
        description: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let desc = description.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.create_channel(&title, &desc).await.map_err(to_py_err)
        })
    }

    pub fn archive_chats<'py>(
        &self,
        py: Python<'py>,
        chats: Vec<Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut refs = Vec::with_capacity(chats.len());
        for ch in &chats {
            refs.push(extract_peer_ref(ch)?);
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chats_folder(refs, 1).await.map_err(to_py_err)
        })
    }

    pub fn unarchive_chats<'py>(
        &self,
        py: Python<'py>,
        chats: Vec<Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut refs = Vec::with_capacity(chats.len());
        for ch in &chats {
            refs.push(extract_peer_ref(ch)?);
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chats_folder(refs, 0).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, unread=true))]
    pub fn mark_chat_unread<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        unread: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.mark_chat_unread(&peer, unread).await.map_err(to_py_err)
        })
    }

    pub fn set_chat_title<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        title: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_title(&peer, &title).await.map_err(to_py_err)
        })
    }

    pub fn set_chat_description<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        description: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_description(&peer, &description)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn set_chat_username<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        username: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_username(&peer, &username)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn set_chat_permissions<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        permissions: ChatPermissions,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let perms = permissions.to_core();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_permissions(&peer, &perms)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn set_slow_mode<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        seconds: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_slow_mode(&peer, seconds).await.map_err(to_py_err)
        })
    }

    pub fn get_chat_member<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let m = c.get_chat_member(&cpeer, &upeer).await.map_err(to_py_err)?;
            Ok(ChatMember::from_core(m, Some(c)))
        })
    }

    #[pyo3(signature = (chat, filter="recent", query="", limit=100, offset=0))]
    pub fn get_chat_members<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        filter: &str,
        query: &str,
        limit: i32,
        offset: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let f = filter.to_string();
        let q = query.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_chat_members(&cpeer, &f, &q, limit, offset)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|m| ChatMember::from_core(m, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    pub fn add_chat_members<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        users: Vec<Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let mut refs = Vec::with_capacity(users.len());
        for u in &users {
            refs.push(extract_peer_ref(u)?);
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.add_chat_members(&cpeer, refs).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, user, until_date=0))]
    pub fn ban_chat_member<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
        until_date: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.ban_chat_member(&cpeer, &upeer, until_date)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn unban_chat_member<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.unban_chat_member(&cpeer, &upeer)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, user, permissions, until_date=0))]
    pub fn restrict_chat_member<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
        permissions: ChatPermissions,
        until_date: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let perms = permissions.to_core();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.restrict_chat_member(&cpeer, &upeer, &perms, until_date)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, user, until_date=0))]
    pub fn mute_member<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
        until_date: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.mute_member(&cpeer, &upeer, until_date)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn kick_chat_member<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.kick_chat_member(&cpeer, &upeer).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, user, privileges, title=""))]
    pub fn promote_chat_member<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
        privileges: ChatPrivileges,
        title: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let privs = privileges.to_core();
        let rank = title.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.promote_chat_member(&cpeer, &upeer, &privs, &rank)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn delete_user_history<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_user_history(&cpeer, &upeer)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn export_chat_invite_link<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.export_chat_invite_link(&peer).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, name=None, expire_date=None, member_limit=None, creates_join_request=false))]
    pub fn create_chat_invite_link<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        name: Option<String>,
        expire_date: Option<i32>,
        member_limit: Option<i32>,
        creates_join_request: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let inv = c
                .create_chat_invite_link(&peer, name, expire_date, member_limit, creates_join_request)
                .await
                .map_err(to_py_err)?;
            Ok(InviteLink::from_core(inv))
        })
    }

    pub fn revoke_chat_invite_link<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        invite_link: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.revoke_chat_invite_link(&peer, &invite_link)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn approve_chat_join_request<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.approve_chat_join_request(&cpeer, &upeer)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn decline_chat_join_request<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.decline_chat_join_request(&cpeer, &upeer)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, invite_link=None))]
    pub fn approve_all_chat_join_requests<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        invite_link: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.approve_all_chat_join_requests(&cpeer, invite_link)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, invite_link=None))]
    pub fn decline_all_chat_join_requests<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        invite_link: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let cpeer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.decline_all_chat_join_requests(&cpeer, invite_link)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, enabled, tabs=false))]
    pub fn toggle_forum_topics<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        enabled: bool,
        tabs: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.toggle_forum_topics(&peer, enabled, tabs)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, title, icon_color=None, icon_emoji_id=None))]
    pub fn create_forum_topic<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        title: String,
        icon_color: Option<i32>,
        icon_emoji_id: Option<i64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.create_forum_topic(&peer, &title, icon_color, icon_emoji_id)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, topic_id, title=None, icon_emoji_id=None, closed=None, hidden=None))]
    pub fn edit_forum_topic<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        topic_id: i32,
        title: Option<String>,
        icon_emoji_id: Option<i64>,
        closed: Option<bool>,
        hidden: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_forum_topic(&peer, topic_id, title, icon_emoji_id, closed, hidden)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, topic_id, pinned=true))]
    pub fn pin_forum_topic<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        topic_id: i32,
        pinned: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.pin_forum_topic(&peer, topic_id, pinned)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn delete_forum_topic<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        topic_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_forum_topic(&peer, topic_id)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat, query=None, limit=50))]
    pub fn get_forum_topics<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        query: Option<String>,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_forum_topics(&peer, query, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(ForumTopic::from_core).collect::<Vec<_>>())
        })
    }

    // ─── Users & Contacts ────────────────────────────────────────────────

    pub fn get_me<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = c.get_me().await.map_err(to_py_err)?;
            Ok(User::from_core(u, Some(c)))
        })
    }

    pub fn get_users<'py>(
        &self,
        py: Python<'py>,
        users: Vec<Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut refs = Vec::with_capacity(users.len());
        for u in &users {
            refs.push(extract_peer_ref(u)?);
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_users(refs).await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|u| User::from_core(u, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (user, limit=100))]
    pub fn get_common_chats<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let upeer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_common_chats(&upeer, limit).await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|ch| Chat::from_core(ch, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (first_name=None, last_name=None, bio=None))]
    pub fn update_profile<'py>(
        &self,
        py: Python<'py>,
        first_name: Option<String>,
        last_name: Option<String>,
        bio: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = c
                .update_profile(first_name, last_name, bio)
                .await
                .map_err(to_py_err)?;
            Ok(User::from_core(u, Some(c)))
        })
    }

    pub fn set_username<'py>(
        &self,
        py: Python<'py>,
        username: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let u = c.set_username(&username).await.map_err(to_py_err)?;
            Ok(User::from_core(u, Some(c)))
        })
    }

    pub fn block_user<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.block_user(&peer).await.map_err(to_py_err)
        })
    }

    pub fn unblock_user<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(user)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.unblock_user(&peer).await.map_err(to_py_err)
        })
    }

    pub fn get_contacts<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_contacts().await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|u| User::from_core(u, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (user, first_name, last_name="", phone=""))]
    pub fn add_contact<'py>(
        &self,
        py: Python<'py>,
        user: &Bound<'_, PyAny>,
        first_name: String,
        last_name: &str,
        phone: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(user)?;
        let ln = last_name.to_string();
        let ph = phone.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.add_contact(&peer, &first_name, &ln, &ph)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn delete_contacts<'py>(
        &self,
        py: Python<'py>,
        users: Vec<Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut refs = Vec::with_capacity(users.len());
        for u in &users {
            refs.push(extract_peer_ref(u)?);
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_contacts(refs).await.map_err(to_py_err)
        })
    }

    // ─── Bots & Inline ───────────────────────────────────────────────────

    #[pyo3(signature = (query_id, text=None, show_alert=false, url=None, cache_time=0))]
    pub fn answer_callback_query<'py>(
        &self,
        py: Python<'py>,
        query_id: i64,
        text: Option<String>,
        show_alert: bool,
        url: Option<String>,
        cache_time: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_callback_query(
                query_id,
                text.as_deref(),
                show_alert,
                url.as_deref(),
                cache_time,
            )
            .await
            .map_err(to_py_err)
        })
    }

    pub fn request_callback_answer<'py>(
        &self,
        py: Python<'py>,
        chat: &Bound<'_, PyAny>,
        message_id: i32,
        callback_data: Vec<u8>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.request_callback_answer(&peer, message_id, callback_data)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (query_id, results, cache_time=300, is_gallery=false, is_personal=false, next_offset=None, switch_pm_text=None, switch_pm_parameter=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn answer_inline_query<'py>(
        &self,
        py: Python<'py>,
        query_id: i64,
        results: Vec<InlineQueryResultArticle>,
        cache_time: i32,
        is_gallery: bool,
        is_personal: bool,
        next_offset: Option<String>,
        switch_pm_text: Option<String>,
        switch_pm_parameter: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let specs = results.into_iter().map(|r| r.to_spec()).collect();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_inline_query(
                query_id,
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

    #[pyo3(signature = (commands, lang_code=""))]
    pub fn set_bot_commands<'py>(
        &self,
        py: Python<'py>,
        commands: Vec<BotCommand>,
        lang_code: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let list = commands.into_iter().map(|c| c.to_core()).collect();
        let lc = lang_code.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_bot_commands(list, &lc).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (lang_code=""))]
    pub fn get_bot_commands<'py>(
        &self,
        py: Python<'py>,
        lang_code: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let lc = lang_code.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_bot_commands(&lc).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(BotCommand::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (lang_code=""))]
    pub fn delete_bot_commands<'py>(
        &self,
        py: Python<'py>,
        lang_code: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let lc = lang_code.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_bot_commands(&lc).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (user=None, kind="default", text=None, web_app_url=None))]
    pub fn set_chat_menu_button<'py>(
        &self,
        py: Python<'py>,
        user: Option<&Bound<'_, PyAny>>,
        kind: &str,
        text: Option<String>,
        web_app_url: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let uref = match user {
            Some(u) if !u.is_none() => Some(extract_peer_ref(u)?),
            _ => None,
        };
        let k = kind.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_menu_button(uref.as_ref(), &k, text.as_deref(), web_app_url.as_deref())
                .await
                .map_err(to_py_err)
        })
    }

    pub fn answer_web_app_query<'py>(
        &self,
        py: Python<'py>,
        web_app_query_id: String,
        result: InlineQueryResultArticle,
    ) -> PyResult<Bound<'py, PyAny>> {
        let spec = result.to_spec();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_web_app_query(&web_app_query_id, spec)
                .await
                .map_err(to_py_err)
        })
    }
    // =========================================================================
    // GramRs v3 Complete: Streaming, Gap Recovery, Proxy, Account, Stories,
    // Payments/Stars/Gifts/Boosts, Folders/Chatlists, Business, Stickers,
    // Translate/Transcribe, Checklists, Advanced Chats, Bot Payments & Inline
    // =========================================================================

    pub fn set_proxy(&self, proxy: Option<&Bound<'_, PyAny>>) -> PyResult<()> {
        let parsed = match proxy {
            Some(p) => extract_proxy_config(p)?,
            None => None,
        };
        self.inner.set_proxy(parsed);
        Ok(())
    }

    pub fn recover_gaps<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.recover_gaps().await.map_err(to_py_err)?;
            Ok(true)
        })
    }

    #[pyo3(signature = (media, offset=0, limit=524288))]
    pub fn download_media_chunk<'py>(
        &self,
        py: Python<'py>,
        media: &Bound<'_, PyAny>,
        offset: i64,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let info = extract_media_info(media)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let bytes = c
                .download_media_chunk(&info, offset, limit)
                .await
                .map_err(to_py_err)?;
            Python::attach(|py| Ok(PyBytes::new(py, &bytes).unbind()))
        })
    }

    // ─── Account, Sessions, 2FA, Emoji Status, Birthday, Profile Photos ──────

    pub fn get_active_sessions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_active_sessions().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Authorization::from_core).collect::<Vec<_>>())
        })
    }

    pub fn reset_session<'py>(
        &self,
        py: Python<'py>,
        session_hash: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.reset_session(session_hash).await.map_err(to_py_err)
        })
    }

    pub fn reset_sessions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.reset_sessions().await.map_err(to_py_err)
        })
    }

    pub fn get_account_ttl<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_account_ttl().await.map_err(to_py_err)
        })
    }

    pub fn set_account_ttl<'py>(&self, py: Python<'py>, days: i32) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_account_ttl(days).await.map_err(to_py_err)
        })
    }

    pub fn set_session_ttl<'py>(&self, py: Python<'py>, days: i32) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_session_ttl(days).await.map_err(to_py_err)
        })
    }

    pub fn update_status<'py>(
        &self,
        py: Python<'py>,
        offline: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.update_status(offline).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (emoji_status=None, until_date=None))]
    pub fn set_emoji_status<'py>(
        &self,
        py: Python<'py>,
        emoji_status: Option<&Bound<'_, PyAny>>,
        until_date: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (doc_id, until) = match emoji_status {
            None => (None, until_date),
            Some(obj) if obj.is_none() => (None, until_date),
            Some(obj) => {
                if let Ok(es) = obj.extract::<PyRef<'_, EmojiStatus>>() {
                    (es.custom_emoji_id, es.until_date.or(until_date))
                } else if let Ok(id) = obj.extract::<i64>() {
                    (Some(id), until_date)
                } else {
                    return Err(PyTypeError::new_err(
                        "emoji_status must be EmojiStatus, int, or None",
                    ));
                }
            }
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_emoji_status(doc_id, until).await.map_err(to_py_err)
        })
    }

    pub fn get_default_emoji_statuses<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_default_emoji_statuses().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(EmojiStatus::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (day=None, month=None, year=None, birthday=None))]
    pub fn update_birthday<'py>(
        &self,
        py: Python<'py>,
        day: Option<i32>,
        month: Option<i32>,
        year: Option<i32>,
        birthday: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let bday = if let Some(obj) = birthday {
            if obj.is_none() {
                None
            } else {
                let b = obj.extract::<PyRef<'_, Birthday>>()?;
                Some(BirthdayInfo {
                    day: b.day,
                    month: b.month,
                    year: b.year,
                })
            }
        } else if let (Some(d), Some(m)) = (day, month) {
            Some(BirthdayInfo {
                day: d,
                month: m,
                year,
            })
        } else {
            None
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.update_birthday(bday).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (channel=None))]
    pub fn update_personal_channel<'py>(
        &self,
        py: Python<'py>,
        channel: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match channel {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.update_personal_channel(peer.as_ref())
                .await
                .map_err(to_py_err)
        })
    }

    pub fn check_username<'py>(
        &self,
        py: Python<'py>,
        username: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.check_username(&username).await.map_err(to_py_err)
        })
    }

    pub fn get_password_hint<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_password_hint().await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (password, hint=None, email=None))]
    pub fn enable_cloud_password<'py>(
        &self,
        py: Python<'py>,
        password: String,
        hint: Option<String>,
        email: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.enable_cloud_password(&password, hint, email)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (current_password, new_password, hint=None))]
    pub fn change_cloud_password<'py>(
        &self,
        py: Python<'py>,
        current_password: String,
        new_password: String,
        hint: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.change_cloud_password(&current_password, &new_password, hint)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn remove_cloud_password<'py>(
        &self,
        py: Python<'py>,
        current_password: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.remove_cloud_password(&current_password)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (photo=None, video=None, video_start_ts=None, fallback=false))]
    pub fn set_profile_photo<'py>(
        &self,
        py: Python<'py>,
        photo: Option<String>,
        video: Option<String>,
        video_start_ts: Option<f64>,
        fallback: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let p = c
                .set_profile_photo(photo.as_deref(), video.as_deref(), video_start_ts, fallback)
                .await
                .map_err(to_py_err)?;
            Ok(p.map(Photo::from_core))
        })
    }

    pub fn delete_profile_photos<'py>(
        &self,
        py: Python<'py>,
        photos: Vec<PyRef<'_, Photo>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let tuples: Vec<(i64, i64, Vec<u8>)> = photos
            .iter()
            .map(|p| (p.id, p.access_hash, p.file_reference.clone()))
            .collect();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_profile_photos(tuples).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, offset=0, limit=50))]
    pub fn get_chat_photos<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        offset: i32,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_chat_photos(&peer, offset, limit).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Photo::from_core).collect::<Vec<_>>())
        })
    }

    pub fn get_app_config<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_app_config().await.map_err(to_py_err)
        })
    }

    // ─── Stories & Layer 222 Story Albums ────────────────────────────────────

    #[pyo3(signature = (chat_id=None))]
    pub fn can_post_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => extract_peer_ref(obj)?,
            _ => PeerRef::SelfPeer,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.can_post_stories(&peer).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, media, caption=None, parse_mode=None, privacy="public".to_string(), period=None, pinned=false, protect_content=false, albums=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_story<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        media: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        privacy: String,
        period: Option<i32>,
        pinned: bool,
        protect_content: bool,
        albums: Option<Vec<i32>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_story(
                &peer,
                &media,
                caption,
                parse_mode,
                &privacy,
                period,
                pinned,
                protect_content,
                albums,
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, story_id, caption, parse_mode=None))]
    pub fn edit_story_caption<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_id: i32,
        caption: String,
        parse_mode: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_story_caption(&peer, story_id, &caption, parse_mode)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn delete_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_ids: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_stories(&peer, story_ids).await.map_err(to_py_err)
        })
    }

    pub fn pin_chat_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_ids: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.pin_chat_stories(&peer, story_ids, true)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn unpin_chat_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_ids: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.pin_chat_stories(&peer, story_ids, false)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (hidden=false))]
    pub fn get_all_stories<'py>(
        &self,
        py: Python<'py>,
        hidden: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_all_stories(hidden).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Story::from_core).collect::<Vec<_>>())
        })
    }

    pub fn get_chat_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_chat_stories(&peer).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Story::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat_id, offset_id=0, limit=50))]
    pub fn get_pinned_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        offset_id: i32,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_pinned_stories(&peer, offset_id, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(Story::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat_id, offset_id=0, limit=50))]
    pub fn get_archived_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        offset_id: i32,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_archived_stories(&peer, offset_id, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(Story::from_core).collect::<Vec<_>>())
        })
    }

    pub fn get_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_ids: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_stories(&peer, story_ids).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Story::from_core).collect::<Vec<_>>())
        })
    }

    pub fn read_chat_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        max_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.read_chat_stories(&peer, max_id).await.map_err(to_py_err)
        })
    }

    pub fn view_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_ids: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.view_stories(&peer, story_ids).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, story_id, emoji=None, add_to_recent=true))]
    pub fn send_story_reaction<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_id: i32,
        emoji: Option<&Bound<'_, PyAny>>,
        add_to_recent: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let mut list = extract_reactions(emoji)?;
        let reaction = list.pop().unwrap_or(ReactionInput::Emoji(String::new()));
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_story_reaction(&peer, story_id, reaction, add_to_recent)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn export_story_link<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        story_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.export_story_link(&peer, story_id).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (past=true, future=true))]
    pub fn enable_stealth_mode<'py>(
        &self,
        py: Python<'py>,
        past: bool,
        future: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.enable_stealth_mode(past, future).await.map_err(to_py_err)
        })
    }

    pub fn hide_chat_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.toggle_peer_stories_hidden(&peer, true)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn show_chat_stories<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.toggle_peer_stories_hidden(&peer, false)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn create_story_album<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        title: String,
        story_ids: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let a = c
                .create_story_album(&peer, &title, story_ids)
                .await
                .map_err(to_py_err)?;
            Ok(StoryAlbum::from_core(a))
        })
    }

    pub fn delete_story_album<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        album_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_story_album(&peer, album_id).await.map_err(to_py_err)
        })
    }

    pub fn get_story_albums<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_story_albums(&peer).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(StoryAlbum::from_core).collect::<Vec<_>>())
        })
    }

    // ─── Payments, Telegram Stars, Star Gifts, Premium Boosts ────────────────

    #[pyo3(signature = (chat_id=None, ton=false))]
    pub fn get_stars_balance<'py>(
        &self,
        py: Python<'py>,
        chat_id: Option<&Bound<'_, PyAny>>,
        ton: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => extract_peer_ref(obj)?,
            _ => PeerRef::SelfPeer,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let bal = c.get_stars_balance(&peer, ton).await.map_err(to_py_err)?;
            Ok(StarsBalance::from_core(bal))
        })
    }

    #[pyo3(signature = (chat_id=None, inbound=false, outbound=false, ascending=false, ton=false, offset="".to_string(), limit=50))]
    #[allow(clippy::too_many_arguments)]
    pub fn get_stars_transactions<'py>(
        &self,
        py: Python<'py>,
        chat_id: Option<&Bound<'_, PyAny>>,
        inbound: bool,
        outbound: bool,
        ascending: bool,
        ton: bool,
        offset: String,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => extract_peer_ref(obj)?,
            _ => PeerRef::SelfPeer,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_stars_transactions(&peer, inbound, outbound, ascending, ton, &offset, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(StarsTransaction::from_core)
                .collect::<Vec<_>>())
        })
    }

    pub fn refund_star_payment<'py>(
        &self,
        py: Python<'py>,
        user_id: &Bound<'_, PyAny>,
        telegram_payment_charge_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(user_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.refund_star_payment(&peer, &telegram_payment_charge_id)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn get_available_gifts<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_available_gifts().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(StarGift::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat_id, offset="".to_string(), limit=50))]
    pub fn get_chat_gifts<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        offset: String,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_chat_gifts(&peer, &offset, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(SavedStarGift::from_core)
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (msg_id=None, chat_id=None, saved_id=None, slug=None))]
    pub fn save_gift<'py>(
        &self,
        py: Python<'py>,
        msg_id: Option<i32>,
        chat_id: Option<&Bound<'_, PyAny>>,
        saved_id: Option<i64>,
        slug: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.save_gift(false, msg_id, peer.as_ref(), saved_id, slug.as_deref())
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (msg_id=None, chat_id=None, saved_id=None, slug=None))]
    pub fn hide_gift<'py>(
        &self,
        py: Python<'py>,
        msg_id: Option<i32>,
        chat_id: Option<&Bound<'_, PyAny>>,
        saved_id: Option<i64>,
        slug: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.save_gift(true, msg_id, peer.as_ref(), saved_id, slug.as_deref())
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (msg_id=None, chat_id=None, saved_id=None, slug=None))]
    pub fn convert_gift_to_stars<'py>(
        &self,
        py: Python<'py>,
        msg_id: Option<i32>,
        chat_id: Option<&Bound<'_, PyAny>>,
        saved_id: Option<i64>,
        slug: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.convert_gift_to_stars(msg_id, peer.as_ref(), saved_id, slug.as_deref())
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (keep_original_details=false, msg_id=None, chat_id=None, saved_id=None, slug=None))]
    pub fn upgrade_gift<'py>(
        &self,
        py: Python<'py>,
        keep_original_details: bool,
        msg_id: Option<i32>,
        chat_id: Option<&Bound<'_, PyAny>>,
        saved_id: Option<i64>,
        slug: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.upgrade_gift(
                keep_original_details,
                msg_id,
                peer.as_ref(),
                saved_id,
                slug.as_deref(),
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (to_chat_id, msg_id=None, chat_id=None, saved_id=None, slug=None))]
    pub fn transfer_gift<'py>(
        &self,
        py: Python<'py>,
        to_chat_id: &Bound<'_, PyAny>,
        msg_id: Option<i32>,
        chat_id: Option<&Bound<'_, PyAny>>,
        saved_id: Option<i64>,
        slug: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_peer = extract_peer_ref(to_chat_id)?;
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.transfer_gift(&to_peer, msg_id, peer.as_ref(), saved_id, slug.as_deref())
                .await
                .map_err(to_py_err)
        })
    }

    pub fn check_gift_code<'py>(
        &self,
        py: Python<'py>,
        slug: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c.check_gift_code(&slug).await.map_err(to_py_err)?;
            Ok(GiftCode::from_core(info))
        })
    }

    pub fn apply_gift_code<'py>(
        &self,
        py: Python<'py>,
        slug: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.apply_gift_code(&slug).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, slots=None))]
    pub fn apply_boost<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        slots: Option<Vec<i32>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.apply_boost(&peer, slots).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(MyBoost::from_core).collect::<Vec<_>>())
        })
    }

    pub fn get_my_boosts<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_my_boosts().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(MyBoost::from_core).collect::<Vec<_>>())
        })
    }

    pub fn get_boosts_status<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let st = c.get_boosts_status(&peer).await.map_err(to_py_err)?;
            Ok(BoostsStatus::from_core(st))
        })
    }

    #[pyo3(signature = (chat_id, gifts_only=false, offset="".to_string(), limit=50))]
    pub fn get_boosts<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        gifts_only: bool,
        offset: String,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_boosts(&peer, gifts_only, &offset, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(Boost::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat_id, message_id, count=1, anonymous=false))]
    pub fn send_paid_reaction<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
        count: i32,
        anonymous: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_paid_reaction(&peer, message_id, count, anonymous)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (user_id, parent_chat_id=None))]
    pub fn get_paid_messages_revenue<'py>(
        &self,
        py: Python<'py>,
        user_id: &Bound<'_, PyAny>,
        parent_chat_id: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let upeer = extract_peer_ref(user_id)?;
        let ppeer = match parent_chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_paid_messages_revenue(&upeer, ppeer.as_ref())
                .await
                .map_err(to_py_err)
        })
    }

    // ─── Folders & Shareable Chatlists ───────────────────────────────────────

    pub fn get_folders<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_folders().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Folder::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (folder_id, title, emoticon=None, color=None, contacts=false, non_contacts=false, groups=false, broadcasts=false, bots=false, exclude_muted=false, exclude_read=false, exclude_archived=false, include_chats=None, exclude_chats=None, pinned_chats=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn update_folder<'py>(
        &self,
        py: Python<'py>,
        folder_id: i32,
        title: String,
        emoticon: Option<String>,
        color: Option<i32>,
        contacts: bool,
        non_contacts: bool,
        groups: bool,
        broadcasts: bool,
        bots: bool,
        exclude_muted: bool,
        exclude_read: bool,
        exclude_archived: bool,
        include_chats: Option<Vec<Bound<'_, PyAny>>>,
        exclude_chats: Option<Vec<Bound<'_, PyAny>>>,
        pinned_chats: Option<Vec<Bound<'_, PyAny>>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut inc = Vec::new();
        if let Some(list) = include_chats {
            for item in &list {
                inc.push(extract_peer_ref(item)?);
            }
        }
        let mut exc = Vec::new();
        if let Some(list) = exclude_chats {
            for item in &list {
                exc.push(extract_peer_ref(item)?);
            }
        }
        let mut pin = Vec::new();
        if let Some(list) = pinned_chats {
            for item in &list {
                pin.push(extract_peer_ref(item)?);
            }
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.update_folder(
                folder_id,
                &title,
                emoticon,
                color,
                contacts,
                non_contacts,
                groups,
                broadcasts,
                bots,
                exclude_muted,
                exclude_read,
                exclude_archived,
                inc,
                exc,
                pin,
            )
            .await
            .map_err(to_py_err)
        })
    }

    pub fn delete_folder<'py>(
        &self,
        py: Python<'py>,
        folder_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_folder(folder_id).await.map_err(to_py_err)
        })
    }

    pub fn reorder_folders<'py>(
        &self,
        py: Python<'py>,
        order: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.reorder_folders(order).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (folder_id, title="".to_string(), chats=None))]
    pub fn export_folder_link<'py>(
        &self,
        py: Python<'py>,
        folder_id: i32,
        title: String,
        chats: Option<Vec<Bound<'_, PyAny>>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut peers = Vec::new();
        if let Some(list) = chats {
            for item in &list {
                peers.push(extract_peer_ref(item)?);
            }
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.export_folder_link(folder_id, &title, peers)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn delete_folder_link<'py>(
        &self,
        py: Python<'py>,
        folder_id: i32,
        slug: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_folder_link(folder_id, &slug)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn check_folder_invite<'py>(
        &self,
        py: Python<'py>,
        slug: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c.check_folder_invite(&slug).await.map_err(to_py_err)?;
            Ok(FolderInvite::from_core(info))
        })
    }

    #[pyo3(signature = (slug, chats=None))]
    pub fn join_folder<'py>(
        &self,
        py: Python<'py>,
        slug: String,
        chats: Option<Vec<Bound<'_, PyAny>>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut peers = Vec::new();
        if let Some(list) = chats {
            for item in &list {
                peers.push(extract_peer_ref(item)?);
            }
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.join_folder(&slug, peers).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (folder_id, chats=None))]
    pub fn leave_folder<'py>(
        &self,
        py: Python<'py>,
        folder_id: i32,
        chats: Option<Vec<Bound<'_, PyAny>>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut peers = Vec::new();
        if let Some(list) = chats {
            for item in &list {
                peers.push(extract_peer_ref(item)?);
            }
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.leave_folder(folder_id, peers).await.map_err(to_py_err)
        })
    }

    // ─── Telegram Business ───────────────────────────────────────────────────

    pub fn get_business_connection<'py>(
        &self,
        py: Python<'py>,
        connection_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c
                .get_business_connection(&connection_id)
                .await
                .map_err(to_py_err)?;
            Ok(BusinessConnection::from_core(info))
        })
    }

    pub fn get_business_chat_links<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_business_chat_links().await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(BusinessChatLink::from_core)
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (message, title=None, parse_mode=None))]
    pub fn create_business_chat_link<'py>(
        &self,
        py: Python<'py>,
        message: String,
        title: Option<String>,
        parse_mode: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c
                .create_business_chat_link(&message, title, parse_mode)
                .await
                .map_err(to_py_err)?;
            Ok(BusinessChatLink::from_core(info))
        })
    }

    pub fn delete_business_chat_link<'py>(
        &self,
        py: Python<'py>,
        slug: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_business_chat_link(&slug).await.map_err(to_py_err)
        })
    }

    pub fn get_quick_replies<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_quick_replies().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(QuickReply::from_core).collect::<Vec<_>>())
        })
    }

    // ─── Stickers & Custom Emoji ─────────────────────────────────────────────

    pub fn get_sticker_set<'py>(
        &self,
        py: Python<'py>,
        short_name: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let ss = c.get_sticker_set(&short_name).await.map_err(to_py_err)?;
            Ok(StickerSet::from_core(ss))
        })
    }

    pub fn get_custom_emoji_stickers<'py>(
        &self,
        py: Python<'py>,
        custom_emoji_ids: Vec<i64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_custom_emoji_stickers(custom_emoji_ids)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(Media::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (query, exclude_featured=false))]
    pub fn search_sticker_sets<'py>(
        &self,
        py: Python<'py>,
        query: String,
        exclude_featured: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .search_sticker_sets(&query, exclude_featured)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(StickerSet::from_core).collect::<Vec<_>>())
        })
    }

    pub fn get_faved_stickers<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_faved_stickers().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Media::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (attached=false))]
    pub fn get_recent_stickers<'py>(
        &self,
        py: Python<'py>,
        attached: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_recent_stickers(attached).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Media::from_core).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (attached=false))]
    pub fn clear_recent_stickers<'py>(
        &self,
        py: Python<'py>,
        attached: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.clear_recent_stickers(attached).await.map_err(to_py_err)
        })
    }

    // ─── Advanced Messages, Translate, Transcribe & Layer 222 Checklists ─────

    pub fn translate_text<'py>(
        &self,
        py: Python<'py>,
        text: String,
        to_language_code: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.translate_text(&text, &to_language_code)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn translate_message_text<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
        to_language_code: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.translate_message_text(&peer, message_id, &to_language_code)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn transcribe_audio<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c
                .transcribe_audio(&peer, message_id)
                .await
                .map_err(to_py_err)?;
            Ok(TranscribedAudio::from_core(info))
        })
    }

    #[pyo3(signature = (chat_id, text, reply_to_message_id=None, no_webpage=false, parse_mode=None))]
    pub fn save_draft<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        text: String,
        reply_to_message_id: Option<i32>,
        no_webpage: bool,
        parse_mode: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.save_draft(&peer, &text, reply_to_message_id, no_webpage, parse_mode)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn get_scheduled_messages<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_scheduled_messages(&peer).await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|m| Message::from_core(m, Arc::clone(&c)))
                .collect::<Vec<_>>())
        })
    }

    pub fn delete_scheduled_messages<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_ids: Vec<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_scheduled_messages(&peer, message_ids)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn get_available_effects<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_available_effects().await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(AvailableEffect::from_core)
                .collect::<Vec<_>>())
        })
    }

    pub fn get_message_read_participants<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_message_read_participants(&peer, message_id)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(ReadParticipant::from_core)
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat_id, just_clear=false, revoke=false, max_id=0))]
    pub fn delete_chat_history<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        just_clear: bool,
        revoke: bool,
        max_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_chat_history(&peer, just_clear, revoke, max_id)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, message_ids, increment=true))]
    pub fn view_messages<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_ids: Vec<i32>,
        increment: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .view_messages(&peer, message_ids, increment)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(MessageViews::from_core)
                .collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (chat_id, top_msg_id=None))]
    pub fn read_mentions<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        top_msg_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.read_mentions(&peer, top_msg_id).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, top_msg_id=None))]
    pub fn read_reactions<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        top_msg_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.read_reactions(&peer, top_msg_id).await.map_err(to_py_err)
        })
    }

    pub fn get_discussion_message<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let msg = c
                .get_discussion_message(&peer, message_id)
                .await
                .map_err(to_py_err)?;
            Ok(msg.map(|m| Message::from_core(m, Arc::clone(&c))))
        })
    }

    #[pyo3(signature = (chat_id, message_id, offset_id=0, limit=50))]
    pub fn get_discussion_replies<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
        offset_id: i32,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_discussion_replies(&peer, message_id, offset_id, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|m| Message::from_core(m, Arc::clone(&c)))
                .collect::<Vec<_>>())
        })
    }

    pub fn get_media_group<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_media_group(&peer, message_id)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|m| Message::from_core(m, Arc::clone(&c)))
                .collect::<Vec<_>>())
        })
    }

    pub fn send_screenshot_notification<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_screenshot_notification(&peer, message_id)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, message_id, marked_as_done=None, marked_as_not_done=None))]
    pub fn mark_checklist_tasks_as_done<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
        marked_as_done: Option<Vec<i32>>,
        marked_as_not_done: Option<Vec<i32>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.mark_checklist_tasks_as_done(
                &peer,
                message_id,
                marked_as_done.unwrap_or_default(),
                marked_as_not_done.unwrap_or_default(),
            )
            .await
            .map_err(to_py_err)
        })
    }

    pub fn add_checklist_tasks<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        message_id: i32,
        tasks: Vec<(i32, String)>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.add_checklist_tasks(&peer, message_id, tasks)
                .await
                .map_err(to_py_err)
        })
    }

    // ─── Advanced Chats & Admin Log ──────────────────────────────────────────

    pub fn get_chat_online_count<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_chat_online_count(&peer).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id=None))]
    pub fn get_similar_channels<'py>(
        &self,
        py: Python<'py>,
        chat_id: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_similar_channels(peer.as_ref())
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|ch| Chat::from_core(ch, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    pub fn get_send_as_chats<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_send_as_chats(&peer).await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(|ch| Chat::from_core(ch, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    pub fn set_send_as_chat<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        send_as_chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let sa = extract_peer_ref(send_as_chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_send_as_chat(&peer, &sa).await.map_err(to_py_err)
        })
    }

    pub fn delete_channel<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_channel(&peer).await.map_err(to_py_err)
        })
    }

    pub fn set_chat_protected_content<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        enabled: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_protected_content(&peer, enabled)
                .await
                .map_err(to_py_err)
        })
    }

    pub fn set_chat_ttl<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        ttl_seconds: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_ttl(&peer, ttl_seconds).await.map_err(to_py_err)
        })
    }

    pub fn close_forum_topic<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        topic_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.close_forum_topic(&peer, topic_id).await.map_err(to_py_err)
        })
    }

    pub fn reopen_forum_topic<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        topic_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.reopen_forum_topic(&peer, topic_id).await.map_err(to_py_err)
        })
    }

    #[pyo3(signature = (chat_id, query="".to_string(), limit=50, max_id=0, min_id=0))]
    pub fn get_chat_event_log<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        query: String,
        limit: i32,
        max_id: i64,
        min_id: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_chat_event_log(&peer, &query, limit, max_id, min_id)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(AdminLogEvent::from_core)
                .collect::<Vec<_>>())
        })
    }

    // ─── Bot Payments, Bot Info, Inline Bot Results & Contacts Search ────────

    #[pyo3(signature = (pre_checkout_query_id, ok, error_message=None))]
    pub fn answer_pre_checkout_query<'py>(
        &self,
        py: Python<'py>,
        pre_checkout_query_id: i64,
        ok: bool,
        error_message: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_pre_checkout_query(pre_checkout_query_id, ok, error_message)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (shipping_query_id, shipping_options=None, error_message=None))]
    pub fn answer_shipping_query<'py>(
        &self,
        py: Python<'py>,
        shipping_query_id: i64,
        shipping_options: Option<Vec<(String, String, Vec<(String, i64)>)>>,
        error_message: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let opts = shipping_options.map(|list| {
            list.into_iter()
                .map(|(id, title, prices)| ShippingOptionInput { id, title, prices })
                .collect()
        });
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.answer_shipping_query(shipping_query_id, opts, error_message)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (bot=None, language_code="".to_string()))]
    pub fn get_bot_info<'py>(
        &self,
        py: Python<'py>,
        bot: Option<&Bound<'_, PyAny>>,
        language_code: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match bot {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c
                .get_bot_info(peer.as_ref(), &language_code)
                .await
                .map_err(to_py_err)?;
            Ok(BotInfo::from_core(info))
        })
    }

    #[pyo3(signature = (bot=None, language_code="".to_string(), name=None, about=None, description=None))]
    pub fn set_bot_info<'py>(
        &self,
        py: Python<'py>,
        bot: Option<&Bound<'_, PyAny>>,
        language_code: String,
        name: Option<String>,
        about: Option<String>,
        description: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match bot {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_bot_info(peer.as_ref(), &language_code, name, about, description)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (bot=None, language_code="".to_string()))]
    pub fn get_bot_name<'py>(
        &self,
        py: Python<'py>,
        bot: Option<&Bound<'_, PyAny>>,
        language_code: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match bot {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c
                .get_bot_info(peer.as_ref(), &language_code)
                .await
                .map_err(to_py_err)?;
            Ok(info.name)
        })
    }

    #[pyo3(signature = (name, bot=None, language_code="".to_string()))]
    pub fn set_bot_name<'py>(
        &self,
        py: Python<'py>,
        name: String,
        bot: Option<&Bound<'_, PyAny>>,
        language_code: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match bot {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_bot_info(peer.as_ref(), &language_code, Some(name), None, None)
                .await
                .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (bot, query="", offset="", chat_id=None))]
    pub fn get_inline_bot_results<'py>(
        &self,
        py: Python<'py>,
        bot: &Bound<'_, PyAny>,
        query: &str,
        offset: &str,
        chat_id: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let bot_peer = extract_peer_ref(bot)?;
        let chat_peer = match chat_id {
            Some(obj) if !obj.is_none() => extract_peer_ref(obj)?,
            _ => PeerRef::SelfPeer,
        };
        let q = query.to_string();
        let off = offset.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let res = c
                .get_inline_bot_results(&bot_peer, &chat_peer, &q, &off)
                .await
                .map_err(to_py_err)?;
            Ok(InlineBotResults::from_core(res))
        })
    }

    #[pyo3(signature = (chat_id, query_id, result_id, reply_to_message_id=None, disable_notification=false, hide_via=false))]
    pub fn send_inline_bot_result<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'_, PyAny>,
        query_id: i64,
        result_id: String,
        reply_to_message_id: Option<i32>,
        disable_notification: bool,
        hide_via: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_inline_bot_result(
                &peer,
                query_id,
                &result_id,
                reply_to_message_id,
                disable_notification,
                hide_via,
            )
            .await
            .map_err(to_py_err)
        })
    }

    #[pyo3(signature = (query, limit=20))]
    pub fn search_contacts<'py>(
        &self,
        py: Python<'py>,
        query: String,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let res = c.search_contacts(&query, limit).await.map_err(to_py_err)?;
            Ok(FoundContacts::from_core(res))
        })
    }

    // =========================================================================
    // GramRs v4 Zero-Gaps Complete Methods (Pyrogram + Pyrogram + Layer 222)
    // =========================================================================

    /// Edits the caption of an existing media message.
    #[pyo3(signature = (chat_id, message_id, caption, parse_mode=None, reply_markup=None, buttons=None))]
    pub fn edit_message_caption<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        message_id: i32,
        caption: String,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_message_caption(&peer, message_id, &caption, parse_mode, markup)
                .await
                .map_err(to_py_err)
        })
    }

    /// Replaces the media of an existing message (accepts local path or `file_id`).
    #[pyo3(signature = (chat_id, message_id, media, caption=None, parse_mode=None, has_spoiler=false, reply_markup=None, buttons=None))]
    pub fn edit_message_media<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        message_id: i32,
        media: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        has_spoiler: bool,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_message_media(&peer, message_id, &media, caption, parse_mode, has_spoiler, markup)
                .await
                .map_err(to_py_err)
        })
    }

    /// Edits the text of an inline bot message identified by base64url `inline_message_id`.
    #[pyo3(signature = (inline_message_id, text, parse_mode=None, disable_web_page_preview=false, reply_markup=None, buttons=None))]
    pub fn edit_inline_text<'py>(
        &self,
        py: Python<'py>,
        inline_message_id: String,
        text: String,
        parse_mode: Option<String>,
        disable_web_page_preview: bool,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_inline_text_str(
                &inline_message_id,
                &text,
                parse_mode,
                disable_web_page_preview,
                markup,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Edits the caption of an inline bot message.
    #[pyo3(signature = (inline_message_id, caption, parse_mode=None, reply_markup=None, buttons=None))]
    pub fn edit_inline_caption<'py>(
        &self,
        py: Python<'py>,
        inline_message_id: String,
        caption: String,
        parse_mode: Option<String>,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_inline_caption(&inline_message_id, &caption, parse_mode, markup)
                .await
                .map_err(to_py_err)
        })
    }

    /// Replaces the media of an inline bot message.
    #[pyo3(signature = (inline_message_id, media, caption=None, parse_mode=None, has_spoiler=false, reply_markup=None, buttons=None))]
    pub fn edit_inline_media<'py>(
        &self,
        py: Python<'py>,
        inline_message_id: String,
        media: String,
        caption: Option<String>,
        parse_mode: Option<String>,
        has_spoiler: bool,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_inline_media(
                &inline_message_id,
                &media,
                caption,
                parse_mode,
                has_spoiler,
                markup,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Edits only the inline keyboard of an inline bot message.
    #[pyo3(signature = (inline_message_id, reply_markup=None, buttons=None))]
    pub fn edit_inline_reply_markup<'py>(
        &self,
        py: Python<'py>,
        inline_message_id: String,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_inline_reply_markup(&inline_message_id, markup)
                .await
                .map_err(to_py_err)
        })
    }

    /// Copies an entire media group (album) without a forwarded-from header.
    #[pyo3(signature = (chat_id, from_chat_id, message_id, captions=None, disable_notification=false))]
    pub fn copy_media_group<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        from_chat_id: &Bound<'py, PyAny>,
        message_id: i32,
        captions: Option<Vec<String>>,
        disable_notification: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_peer = extract_peer_ref(chat_id)?;
        let from_peer = extract_peer_ref(from_chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.copy_media_group(&to_peer, &from_peer, message_id, captions, disable_notification)
                .await
                .map_err(to_py_err)
        })
    }

    /// Sends Telegram Stars paid media (`inputMediaPaidMedia`).
    #[pyo3(signature = (chat_id, stars_amount, media, caption=None, parse_mode=None, payload=None, reply_to_message_id=None, disable_notification=false))]
    pub fn send_paid_media<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        stars_amount: i64,
        media: Vec<String>,
        caption: Option<String>,
        parse_mode: Option<String>,
        payload: Option<String>,
        reply_to_message_id: Option<i32>,
        disable_notification: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_paid_media(
                &peer,
                stars_amount,
                media,
                caption,
                parse_mode,
                payload,
                reply_to_message_id,
                disable_notification,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Sends a Telegram Payments or Telegram Stars (`currency="XTR"`) invoice.
    #[pyo3(signature = (chat_id, title, description, payload, currency, prices, provider_token=None, start_parameter=None, reply_to_message_id=None, reply_markup=None, buttons=None, disable_notification=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn send_invoice<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        title: String,
        description: String,
        payload: Vec<u8>,
        currency: String,
        prices: Vec<(String, i64)>,
        provider_token: Option<String>,
        start_parameter: Option<String>,
        reply_to_message_id: Option<i32>,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
        disable_notification: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_invoice(
                &peer,
                &title,
                &description,
                payload,
                &currency,
                prices,
                provider_token,
                start_parameter,
                reply_to_message_id,
                markup,
                disable_notification,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Sends a Telegram Layer 222 interactive checklist (`inputMediaTodo`).
    #[pyo3(signature = (chat_id, title, tasks, others_can_add_tasks=false, others_can_mark_tasks_as_done=true, reply_to_message_id=None, disable_notification=false))]
    pub fn send_checklist<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        title: String,
        tasks: Vec<String>,
        others_can_add_tasks: bool,
        others_can_mark_tasks_as_done: bool,
        reply_to_message_id: Option<i32>,
        disable_notification: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_checklist(
                &peer,
                &title,
                tasks,
                others_can_add_tasks,
                others_can_mark_tasks_as_done,
                reply_to_message_id,
                disable_notification,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Sends a Bot API HTML5 game (`inputMediaGame`).
    #[pyo3(signature = (chat_id, game_short_name, reply_to_message_id=None, reply_markup=None, buttons=None, disable_notification=false))]
    pub fn send_game<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        game_short_name: String,
        reply_to_message_id: Option<i32>,
        reply_markup: Option<&Bound<'py, PyAny>>,
        buttons: Option<&Bound<'py, PyAny>>,
        disable_notification: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let markup = extract_reply_markup(reply_markup, buttons)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_game(
                &peer,
                &game_short_name,
                reply_to_message_id,
                markup,
                disable_notification,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Sets a chat's profile photo or animated video photo.
    #[pyo3(signature = (chat_id, photo=None, video=None, video_start_ts=None))]
    pub fn set_chat_photo<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        photo: Option<String>,
        video: Option<String>,
        video_start_ts: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_chat_photo(&peer, photo.as_deref(), video.as_deref(), video_start_ts)
                .await
                .map_err(to_py_err)
        })
    }

    /// Deletes a chat's profile photo.
    pub fn delete_chat_photo<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_chat_photo(&peer).await.map_err(to_py_err)
        })
    }

    /// Returns the total member count of a group, supergroup, or channel.
    pub fn get_chat_members_count<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_chat_members_count(&peer).await.map_err(to_py_err)
        })
    }

    /// Returns the total number of dialogs (optionally filtered by folder ID).
    #[pyo3(signature = (folder_id=None))]
    pub fn get_dialogs_count<'py>(
        &self,
        py: Python<'py>,
        folder_id: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_dialogs_count(folder_id).await.map_err(to_py_err)
        })
    }

    /// Returns the total number of messages in a chat's history.
    pub fn get_chat_history_count<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_chat_history_count(&peer).await.map_err(to_py_err)
        })
    }

    /// Retrieves details about a specific chat invite link.
    pub fn get_chat_invite_link<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        invite_link: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let opt = c
                .get_chat_invite_link(&peer, &invite_link)
                .await
                .map_err(to_py_err)?;
            Ok(opt.map(InviteLink::from_core))
        })
    }

    /// Edits an existing chat invite link's title, expiration, usage limit, or approval flag.
    #[pyo3(signature = (chat_id, invite_link, name=None, expire_date=None, member_limit=None, creates_join_request=None))]
    pub fn edit_chat_invite_link<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        invite_link: String,
        name: Option<String>,
        expire_date: Option<i32>,
        member_limit: Option<i32>,
        creates_join_request: Option<bool>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let opt = c
                .edit_chat_invite_link(
                    &peer,
                    &invite_link,
                    name,
                    expire_date,
                    member_limit,
                    creates_join_request,
                )
                .await
                .map_err(to_py_err)?;
            Ok(opt.map(InviteLink::from_core))
        })
    }

    /// Permanently deletes a revoked chat invite link.
    pub fn delete_chat_invite_link<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        invite_link: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_chat_invite_link(&peer, &invite_link)
                .await
                .map_err(to_py_err)
        })
    }

    /// Lists invite links created by an administrator in a chat.
    #[pyo3(signature = (chat_id, admin_id=None, revoked=false, limit=100))]
    pub fn get_chat_admin_invite_links<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        admin_id: Option<&Bound<'py, PyAny>>,
        revoked: bool,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let admin_peer = match admin_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_chat_admin_invite_links(&peer, admin_peer.as_ref(), revoked, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(InviteLink::from_core).collect::<Vec<_>>())
        })
    }

    /// Lists pending join requests for a chat.
    #[pyo3(signature = (chat_id, invite_link=None, query=None, limit=100))]
    pub fn get_chat_join_requests<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        invite_link: Option<String>,
        query: Option<String>,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_chat_join_requests(&peer, invite_link, query, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(ChatInviteImporter::from_core)
                .collect::<Vec<_>>())
        })
    }

    /// Fetches the user's privacy rules for a given privacy key (e.g., `"status"`, `"phone_number"`, `"forwards"`).
    pub fn get_privacy<'py>(&self, py: Python<'py>, key: String) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_privacy(&key).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(PrivacyRule::from_core).collect::<Vec<_>>())
        })
    }

    /// Sets privacy rules for a given privacy key (`allow`: `"all"`, `"contacts"`, or `"nobody"`).
    #[pyo3(signature = (key, allow="contacts", allow_users=None, disallow_users=None))]
    pub fn set_privacy<'py>(
        &self,
        py: Python<'py>,
        key: String,
        allow: &str,
        allow_users: Option<Vec<Bound<'py, PyAny>>>,
        disallow_users: Option<Vec<Bound<'py, PyAny>>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let allow_s = allow.to_string();
        let mut a_peers = Vec::new();
        if let Some(items) = allow_users {
            for item in items {
                a_peers.push(extract_peer_ref(&item)?);
            }
        }
        let mut d_peers = Vec::new();
        if let Some(items) = disallow_users {
            for item in items {
                d_peers.push(extract_peer_ref(&item)?);
            }
        }
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .set_privacy(&key, &allow_s, a_peers, d_peers)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(PrivacyRule::from_core).collect::<Vec<_>>())
        })
    }

    /// Fetches account global privacy settings (read marks, paid messages, archive new chats).
    pub fn get_global_privacy_settings<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let s = c.get_global_privacy_settings().await.map_err(to_py_err)?;
            Ok(GlobalPrivacySettings::from_core(s))
        })
    }

    /// Updates account global privacy settings.
    #[pyo3(signature = (archive_and_mute_new_noncontact_peers=false, keep_archived_unmuted=false, keep_archived_folders=false, hide_read_marks=false, new_noncontact_peers_require_premium=false, display_gifts_button=true, noncontact_peers_paid_stars=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn set_global_privacy_settings<'py>(
        &self,
        py: Python<'py>,
        archive_and_mute_new_noncontact_peers: bool,
        keep_archived_unmuted: bool,
        keep_archived_folders: bool,
        hide_read_marks: bool,
        new_noncontact_peers_require_premium: bool,
        display_gifts_button: bool,
        noncontact_peers_paid_stars: Option<i64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let s = c
                .set_global_privacy_settings(
                    archive_and_mute_new_noncontact_peers,
                    keep_archived_unmuted,
                    keep_archived_folders,
                    hide_read_marks,
                    new_noncontact_peers_require_premium,
                    display_gifts_button,
                    noncontact_peers_paid_stars,
                )
                .await
                .map_err(to_py_err)?;
            Ok(GlobalPrivacySettings::from_core(s))
        })
    }

    /// Imports contacts by `(phone, first_name, last_name)` tuples.
    pub fn import_contacts<'py>(
        &self,
        py: Python<'py>,
        contacts: Vec<(String, String, String)>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let users = c.import_contacts(contacts).await.map_err(to_py_err)?;
            Ok(users
                .into_iter()
                .map(|u| User::from_core(u, Some(Arc::clone(&c))))
                .collect::<Vec<_>>())
        })
    }

    /// Returns the number of contacts in the user's address book.
    pub fn get_contacts_count<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.get_contacts_count().await.map_err(to_py_err)
        })
    }

    /// Resolves a peer (ID, username, or `"me"`) into `(kind, id, access_hash)`.
    pub fn resolve_peer<'py>(
        &self,
        py: Python<'py>,
        peer_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(peer_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.resolve_peer_info(&peer).await.map_err(to_py_err)
        })
    }

    /// Uploads a local file to Telegram servers and returns `UploadedFileInfo`.
    pub fn save_file<'py>(&self, py: Python<'py>, path: String) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = c.save_file(&path).await.map_err(to_py_err)?;
            Ok(UploadedFileInfo::from_core(info))
        })
    }

    /// Creates a new sticker set with `(file_id, emoji)` items.
    #[pyo3(signature = (user_id, title, short_name, stickers, masks=false, emojis=false))]
    pub fn create_new_sticker_set<'py>(
        &self,
        py: Python<'py>,
        user_id: &Bound<'py, PyAny>,
        title: String,
        short_name: String,
        stickers: Vec<(String, String)>,
        masks: bool,
        emojis: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let user = extract_peer_ref(user_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let set = c
                .create_new_sticker_set(&user, &title, &short_name, stickers, masks, emojis)
                .await
                .map_err(to_py_err)?;
            Ok(StickerSet::from_core(set))
        })
    }

    /// Adds a sticker (`file_id`, `emoji`) to an existing sticker set.
    pub fn add_sticker_to_set<'py>(
        &self,
        py: Python<'py>,
        short_name: String,
        file_id: String,
        emoji: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let set = c
                .add_sticker_to_set(&short_name, &file_id, &emoji)
                .await
                .map_err(to_py_err)?;
            Ok(StickerSet::from_core(set))
        })
    }

    /// Removes a sticker from its sticker set by `file_id`.
    pub fn delete_sticker_from_set<'py>(
        &self,
        py: Python<'py>,
        file_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let set = c
                .delete_sticker_from_set(&file_id)
                .await
                .map_err(to_py_err)?;
            Ok(StickerSet::from_core(set))
        })
    }

    /// Deletes an entire sticker set by `short_name`.
    pub fn delete_sticker_set<'py>(
        &self,
        py: Python<'py>,
        short_name: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_sticker_set(&short_name).await.map_err(to_py_err)
        })
    }

    /// Adds a sticker to the user's favorite stickers.
    pub fn add_favorite_sticker<'py>(
        &self,
        py: Python<'py>,
        file_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.fave_sticker(&file_id, false).await.map_err(to_py_err)
        })
    }

    /// Removes a sticker from the user's favorite stickers.
    pub fn remove_favorite_sticker<'py>(
        &self,
        py: Python<'py>,
        file_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.fave_sticker(&file_id, true).await.map_err(to_py_err)
        })
    }

    /// Searches stickers matching an emoji.
    pub fn search_stickers<'py>(
        &self,
        py: Python<'py>,
        emoticon: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.search_stickers(&emoticon).await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Media::from_core).collect::<Vec<_>>())
        })
    }

    /// Creates a shareable Telegram Payments / Stars invoice link (`payments.exportInvoice`).
    #[pyo3(signature = (title, description, payload, currency, prices, provider_token=None, subscription_period=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn create_invoice_link<'py>(
        &self,
        py: Python<'py>,
        title: String,
        description: String,
        payload: Vec<u8>,
        currency: String,
        prices: Vec<(String, i64)>,
        provider_token: Option<String>,
        subscription_period: Option<i32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.create_invoice_link(
                &title,
                &description,
                payload,
                &currency,
                prices,
                provider_token,
                subscription_period,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Sends a Telegram Star Gift to a user or channel using Telegram Stars.
    #[pyo3(signature = (chat_id, gift_id, text=None, hide_my_name=false, pay_for_upgrade=false))]
    pub fn send_gift<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        gift_id: i64,
        text: Option<String>,
        hide_my_name: bool,
        pay_for_upgrade: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.send_gift(&peer, gift_id, text, hide_my_name, pay_for_upgrade)
                .await
                .map_err(to_py_err)
        })
    }

    /// Retrieves a payment form for an invoice message.
    pub fn get_payment_form<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        message_id: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let form = c
                .get_payment_form(&peer, message_id)
                .await
                .map_err(to_py_err)?;
            Ok(PaymentForm::from_core(form))
        })
    }

    /// Creates a Telegram Star Gift collection on a profile or channel.
    #[pyo3(signature = (peer_id, title, msg_ids=None))]
    pub fn create_gift_collection<'py>(
        &self,
        py: Python<'py>,
        peer_id: &Bound<'py, PyAny>,
        title: String,
        msg_ids: Option<Vec<i32>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(peer_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let col = c
                .create_gift_collection(&peer, &title, msg_ids.unwrap_or_default())
                .await
                .map_err(to_py_err)?;
            Ok(StarGiftCollection::from_core(col))
        })
    }

    /// Lists Star Gift collections on a profile or channel.
    pub fn get_gift_collections<'py>(
        &self,
        py: Python<'py>,
        peer_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(peer_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_gift_collections(&peer).await.map_err(to_py_err)?;
            Ok(list
                .into_iter()
                .map(StarGiftCollection::from_core)
                .collect::<Vec<_>>())
        })
    }

    /// Replaces the media of an existing story.
    pub fn edit_story_media<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        story_id: i32,
        media: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_story_media(&peer, story_id, &media)
                .await
                .map_err(to_py_err)
        })
    }

    /// Updates privacy rules of an existing story (`"public"`, `"contacts"`, `"close_friends"`, `"nobody"`).
    pub fn edit_story_privacy<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        story_id: i32,
        privacy: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.edit_story_privacy(&peer, story_id, &privacy)
                .await
                .map_err(to_py_err)
        })
    }

    /// Forwards a story into a chat (`inputMediaStory`).
    #[pyo3(signature = (chat_id, from_chat_id, story_id, caption=None, parse_mode=None, disable_notification=false))]
    pub fn forward_story<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        from_chat_id: &Bound<'py, PyAny>,
        story_id: i32,
        caption: Option<String>,
        parse_mode: Option<String>,
        disable_notification: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_peer = extract_peer_ref(chat_id)?;
        let from_peer = extract_peer_ref(from_chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.forward_story(
                &to_peer,
                &from_peer,
                story_id,
                caption,
                parse_mode,
                disable_notification,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Copies a story into a chat (`inputMediaStory`).
    #[pyo3(signature = (chat_id, from_chat_id, story_id, caption=None, parse_mode=None, disable_notification=false))]
    pub fn copy_story<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        from_chat_id: &Bound<'py, PyAny>,
        story_id: i32,
        caption: Option<String>,
        parse_mode: Option<String>,
        disable_notification: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let to_peer = extract_peer_ref(chat_id)?;
        let from_peer = extract_peer_ref(from_chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.copy_story(
                &to_peer,
                &from_peer,
                story_id,
                caption,
                parse_mode,
                disable_notification,
            )
            .await
            .map_err(to_py_err)
        })
    }

    /// Lists viewers and reactions for a story (`stories.getStoryViewsList`).
    #[pyo3(signature = (chat_id, story_id, query=None, offset="", limit=100))]
    pub fn get_story_views<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        story_id: i32,
        query: Option<String>,
        offset: &str,
        limit: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let off = offset.to_string();
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c
                .get_story_views(&peer, story_id, query, &off, limit)
                .await
                .map_err(to_py_err)?;
            Ok(list.into_iter().map(StoryView::from_core).collect::<Vec<_>>())
        })
    }

    // ─── Pyrogram / Pyrogram Drop-In Aliases ─────────────────────────────

    /// Alias for `set_session_ttl` (Pyrogram naming).
    pub fn set_inactive_session_ttl<'py>(
        &self,
        py: Python<'py>,
        days: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.set_session_ttl(days).await.map_err(to_py_err)
        })
    }

    /// Alias for `update_personal_channel` (Pyrogram naming).
    #[pyo3(signature = (chat_id=None))]
    pub fn set_personal_channel<'py>(
        &self,
        py: Python<'py>,
        chat_id: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = match chat_id {
            Some(obj) if !obj.is_none() => Some(extract_peer_ref(obj)?),
            _ => None,
        };
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.update_personal_channel(peer.as_ref())
                .await
                .map_err(to_py_err)
        })
    }

    /// Alias for `get_faved_stickers` (Pyrogram naming).
    pub fn get_favorite_stickers<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let list = c.get_faved_stickers().await.map_err(to_py_err)?;
            Ok(list.into_iter().map(Media::from_core).collect::<Vec<_>>())
        })
    }

    /// Alias for `delete_channel` (Pyrogram naming).
    pub fn delete_supergroup<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let c = Arc::clone(&self.inner);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            c.delete_channel(&peer).await.map_err(to_py_err)
        })
    }

    /// Raises `StopTransmission` to abort an active download or upload from a progress callback.
    pub fn stop_transmission(&self) -> PyResult<()> {
        Err(StopTransmission::new_err("Transmission stopped by user"))
    }

}

fn extract_proxy_config(obj: &Bound<'_, PyAny>) -> PyResult<Option<ProxyConfig>> {
    if obj.is_none() {
        return Ok(None);
    }
    let dict = obj.cast::<PyDict>().map_err(|_| {
        PyTypeError::new_err(
            "proxy must be a dict like {'scheme': 'socks5', 'hostname': '127.0.0.1', 'port': 1080}",
        )
    })?;
    let scheme: String = dict
        .get_item("scheme")?
        .map(|v| v.extract::<String>())
        .transpose()?
        .unwrap_or_else(|| "socks5".to_string());
    let host: String = dict
        .get_item("hostname")?
        .or(dict.get_item("host")?)
        .ok_or_else(|| PyTypeError::new_err("proxy dict must contain 'hostname' (or 'host')"))?
        .extract()?;
    let port: u16 = dict
        .get_item("port")?
        .ok_or_else(|| PyTypeError::new_err("proxy dict must contain 'port'"))?
        .extract()?;
    let username: Option<String> = dict
        .get_item("username")?
        .filter(|v| !v.is_none())
        .map(|v| v.extract::<String>())
        .transpose()?;
    let password: Option<String> = dict
        .get_item("password")?
        .filter(|v| !v.is_none())
        .map(|v| v.extract::<String>())
        .transpose()?;
    ProxyConfig::from_parts(&scheme, host, port, username, password)
        .map(Some)
        .map_err(pyo3::exceptions::PyValueError::new_err)
}


fn extract_media_info(obj: &Bound<'_, PyAny>) -> PyResult<gramrs_mtproto::MediaInfo> {
    if let Ok(m) = obj.extract::<PyRef<'_, Media>>() {
        return Ok(m.inner.clone());
    }
    if let Ok(msg) = obj.extract::<PyRef<'_, Message>>() {
        if let Some(m) = &msg.media {
            return Ok(m.inner.clone());
        }
        return Err(PyTypeError::new_err("Message has no downloadable media"));
    }
    if let Ok(fid) = obj.extract::<String>() {
        return gramrs_mtproto::decode_file_id(&fid).map_err(to_py_err);
    }
    Err(PyTypeError::new_err(
        "download target must be Message, Media, or file_id str",
    ))
}
