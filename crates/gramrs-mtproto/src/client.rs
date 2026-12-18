use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use gramrs_tl::{enums, functions, types, Identifiable, RemoteCall};
use rand::RngExt;
use tokio::sync::{broadcast, Mutex, RwLock};
use tokio::task::JoinSet;

use crate::connection::Connection;
use crate::dc;
use crate::errors::{GramError, GramResult, MigrateKind};
use crate::flood::FloodController;
use crate::media::{self, DownloadFailure, MediaInfo, ProgressCallback, UploadedFile};
use crate::mtproto;
use crate::session::{PeerEntry, PeerKind, SessionData, SessionLock};
use crate::transport::{IntermediateTransport, ProxyConfig};
use crate::types::{ChatInfo, IncomingEvent, IncomingMessage, PeerRef, UserInfo};
use crate::updates::{extract_incoming_events, UpdateState};
use crate::waiter::WaiterRegistry;

/// High-level async Telegram MTProto 2.0 client handling auth, DC migration,
/// coalesced FloodWait throttling, peer resolution, gap-recovering updates,
/// waiter interception, multi-TCP media pools, and typed domain APIs entirely in Rust.
pub struct TelegramClient {
    session_path: PathBuf,
    in_memory: bool,
    initial_session_string: Option<String>,
    api_id: i32,
    api_hash: String,
    wire_dc_id: i32,
    addr: String,
    test_mode: bool,
    rsa_n_be: Option<Vec<u8>>,
    request_retries: usize,
    auto_resolve_dialogs: bool,

    proxy: StdMutex<Option<ProxyConfig>>,
    default_parse_mode: StdMutex<Option<String>>,
    self_id: AtomicI64,
    self_username: StdMutex<Option<String>>,
    user_cache: StdMutex<HashMap<i64, UserInfo>>,
    chat_cache: StdMutex<HashMap<i64, ChatInfo>>,

    flood: FloodController,
    waiters: WaiterRegistry,
    session_lock: StdMutex<Option<SessionLock>>,

    conn: RwLock<Option<Arc<Connection>>>,
    media_pools: Mutex<HashMap<i32, Vec<Arc<Connection>>>>,
    updates_rx: Mutex<Option<broadcast::Receiver<Vec<u8>>>>,
    event_queue: Mutex<VecDeque<IncomingEvent>>,
    update_state: Mutex<UpdateState>,
}

impl TelegramClient {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        session_path: PathBuf,
        api_id: i32,
        api_hash: String,
        dc_id: i32,
        test_mode: bool,
        addr: Option<String>,
        rsa_n_be: Option<Vec<u8>>,
        in_memory: bool,
        session_string: Option<String>,
        flood_sleep_threshold: u64,
        parse_mode: Option<String>,
    ) -> GramResult<Self> {
        let (wire_dc_id, resolved_addr) = match addr {
            Some(custom_addr) => {
                let wire = if test_mode && dc_id < 10000 {
                    10000 + dc_id
                } else {
                    dc_id
                };
                (wire, custom_addr)
            }
            None => {
                let (wire, default_addr) =
                    dc::resolve_dc(dc_id, test_mode).map_err(GramError::InvalidArgument)?;
                (wire, default_addr.to_string())
            }
        };

        Ok(Self {
            session_path,
            in_memory,
            initial_session_string: session_string,
            api_id,
            api_hash,
            wire_dc_id,
            addr: resolved_addr,
            test_mode,
            rsa_n_be,
            request_retries: 5,
            auto_resolve_dialogs: true,
            proxy: StdMutex::new(None),
            default_parse_mode: StdMutex::new(parse_mode),
            self_id: AtomicI64::new(0),
            self_username: StdMutex::new(None),
            user_cache: StdMutex::new(HashMap::new()),
            chat_cache: StdMutex::new(HashMap::new()),
            flood: FloodController::new(flood_sleep_threshold),
            waiters: WaiterRegistry::new(),
            session_lock: StdMutex::new(None),
            conn: RwLock::new(None),
            media_pools: Mutex::new(HashMap::new()),
            updates_rx: Mutex::new(None),
            event_queue: Mutex::new(VecDeque::new()),
            update_state: Mutex::new(UpdateState::default()),
        })
    }

    pub fn api_id(&self) -> i32 {
        self.api_id
    }

    pub fn api_hash(&self) -> &str {
        &self.api_hash
    }

    pub fn self_id(&self) -> i64 {
        self.self_id.load(Ordering::Relaxed)
    }

    pub fn self_username(&self) -> Option<String> {
        self.self_username
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn waiters(&self) -> &WaiterRegistry {
        &self.waiters
    }

    pub fn flood_sleep_threshold(&self) -> u64 {
        self.flood.sleep_threshold()
    }

    pub fn set_flood_sleep_threshold(&self, seconds: u64) {
        self.flood.set_sleep_threshold(seconds);
    }

    pub fn default_parse_mode(&self) -> Option<String> {
        self.default_parse_mode
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn set_default_parse_mode(&self, mode: Option<String>) {
        *self
            .default_parse_mode
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = mode;
    }

    pub fn set_proxy(&self, proxy: Option<ProxyConfig>) {
        *self.proxy.lock().unwrap_or_else(|e| e.into_inner()) = proxy;
    }

    pub fn proxy(&self) -> Option<ProxyConfig> {
        self.proxy.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Returns a cached `UserInfo` by user ID (zero network RPCs).
    pub fn get_cached_user(&self, id: i64) -> Option<UserInfo> {
        self.user_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&id)
            .cloned()
    }

    /// Returns a cached `ChatInfo` by marked chat ID (zero network RPCs).
    pub fn get_cached_chat(&self, id: i64) -> Option<ChatInfo> {
        self.chat_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&id)
            .cloned()
    }

    /// Enriches an `IncomingMessage` with cached `sender` and `chat` metadata (zero RPCs).
    pub(crate) fn enrich_message(&self, msg: &mut IncomingMessage) {
        if msg.sender.is_none() && msg.sender_id > 0 {
            msg.sender = self.get_cached_user(msg.sender_id);
        }
        if msg.chat.is_none() && msg.chat_id != 0 {
            msg.chat = self.get_cached_chat(msg.chat_id);
        }
    }

    /// Enriches an `IncomingEvent` with cached entity metadata before dispatching.
    pub(crate) fn enrich_event(&self, ev: &mut IncomingEvent) {
        match ev {
            IncomingEvent::Message(m) | IncomingEvent::EditedMessage(m) | IncomingEvent::BusinessMessage(m) | IncomingEvent::EditedBusinessMessage(m) => {
                self.enrich_message(m);
            }
            _ => {}
        }
    }

    pub(crate) fn effective_parse_mode(&self, explicit: Option<&str>) -> Option<String> {
        match explicit {
            Some(s) => Some(s.to_string()),
            None => self.default_parse_mode(),
        }
    }

    pub async fn is_connected(&self) -> bool {
        self.conn.read().await.is_some()
    }

    pub(crate) async fn get_conn(&self) -> GramResult<Arc<Connection>> {
        self.conn
            .read()
            .await
            .as_ref()
            .cloned()
            .ok_or_else(|| GramError::Connection("client is not connected".to_string()))
    }

    async fn attach_connection(&self, conn: Arc<Connection>) {
        let rx = conn.subscribe_updates();
        *self.updates_rx.lock().await = Some(rx);
        self.event_queue.lock().await.clear();

        let snap = conn.session_snapshot().await;
        if snap.user_id != 0 {
            self.self_id.store(snap.user_id, Ordering::Relaxed);
        }
        *self.update_state.lock().await = UpdateState::new(
            snap.pts,
            snap.qts,
            snap.date,
            snap.seq,
            snap.channel_pts.clone(),
        );

        let old = self.conn.write().await.replace(conn);
        if let Some(prev) = old {
            prev.close().await;
        }
    }

    /// Connects to Telegram DC. Acquires an exclusive PID lockfile (unless `in_memory`),
    /// loads any saved session (or `session_string`), or performs a fresh DH handshake.
    pub async fn connect(&self) -> GramResult<bool> {
        if !self.in_memory && self.initial_session_string.is_none() {
            let mut lock_guard = self
                .session_lock
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if lock_guard.is_none() {
                *lock_guard = Some(SessionLock::acquire(&self.session_path)?);
            }
        }

        let existing = if let Some(ref sstr) = self.initial_session_string {
            Some(SessionData::from_session_string(sstr)?)
        } else if self.in_memory {
            None
        } else {
            SessionData::load(&self.session_path).map_err(GramError::Protocol)?
        };

        let (transport, session, loaded_from_existing) = match existing {
            Some(saved) => {
                let transport = IntermediateTransport::connect_with_proxy(&saved.addr, self.proxy().as_ref())
                    .await
                    .map_err(|e| {
                        GramError::Connection(format!("failed to connect to {}: {e}", saved.addr))
                    })?;
                (transport, saved, true)
            }
            None => {
                let mut transport = IntermediateTransport::connect_with_proxy(&self.addr, self.proxy().as_ref())
                    .await
                    .map_err(|e| {
                        GramError::Connection(format!("failed to connect to {}: {e}", self.addr))
                    })?;

                let (auth_key, salt, time_offset) = mtproto::create_auth_key(
                    &mut transport,
                    self.wire_dc_id,
                    self.test_mode,
                    self.rsa_n_be.as_deref(),
                )
                .await
                .map_err(GramError::Protocol)?;

                let session = SessionData::new(
                    self.wire_dc_id,
                    self.addr.clone(),
                    auth_key,
                    salt,
                    time_offset,
                );
                if !self.in_memory {
                    session
                        .save(&self.session_path)
                        .map_err(GramError::Protocol)?;
                }
                (transport, session, false)
            }
        };

        let conn = if self.in_memory {
            Connection::start_ephemeral_with_proxy(transport, session, self.proxy())
        } else {
            Connection::start_with_proxy(transport, session, self.session_path.clone(), self.proxy())
        };
        self.attach_connection(Arc::clone(&conn)).await;

        if self.api_id > 0 {
            let _ = conn
                .invoke_with_init(self.api_id, &functions::help::GetConfig {})
                .await
                .map_err(|e| GramError::from_conn_err(e, "help.getConfig"))?;
        }

        // Sync initial update state if authorized and state is uninitialized.
        if self.self_id() != 0 {
            let need_state = self.update_state.lock().await.pts == 0;
            if need_state {
                if let Ok(enums::updates::State::State(st)) =
                    self.invoke_typed(&functions::updates::GetState {}).await
                {
                    let mut us = self.update_state.lock().await;
                    us.pts = st.pts;
                    us.qts = st.qts;
                    us.date = st.date;
                    us.seq = st.seq;
                }
            }
        }

        Ok(loaded_from_existing)
    }

    /// Switches to a different Telegram DC (automatically invoked on `PHONE_MIGRATE_X` / `USER_MIGRATE_X` / `NETWORK_MIGRATE_X`).
    pub(crate) async fn migrate_to_dc(&self, target_dc: i32) -> GramResult<Arc<Connection>> {
        let (wire_dc_id, addr) =
            dc::resolve_dc(target_dc, self.test_mode).map_err(GramError::InvalidArgument)?;
        let mut transport = IntermediateTransport::connect_with_proxy(addr, self.proxy().as_ref()).await.map_err(|e| {
            GramError::Connection(format!(
                "failed to connect to migrated DC{target_dc} ({addr}): {e}"
            ))
        })?;

        let (auth_key, salt, time_offset) = mtproto::create_auth_key(
            &mut transport,
            wire_dc_id,
            self.test_mode,
            self.rsa_n_be.as_deref(),
        )
        .await
        .map_err(GramError::Protocol)?;

        let session = SessionData::new(
            wire_dc_id,
            addr.to_string(),
            auth_key,
            salt,
            time_offset,
        );
        if !self.in_memory {
            session
                .save(&self.session_path)
                .map_err(GramError::Protocol)?;
        }

        let conn = if self.in_memory {
            Connection::start_ephemeral_with_proxy(transport, session, self.proxy())
        } else {
            Connection::start_with_proxy(transport, session, self.session_path.clone(), self.proxy())
        };
        self.attach_connection(Arc::clone(&conn)).await;

        if self.api_id > 0 {
            let _ = conn
                .invoke_with_init(self.api_id, &functions::help::GetConfig {})
                .await
                .map_err(|e| GramError::from_conn_err(e, "help.getConfig"))?;
        }

        Ok(conn)
    }

    /// Typed RPC invocation pipeline with:
    /// 1. Coalesced `FloodController` preflight wait.
    /// 2. Automatic `FloodWait` sleep & retry when `seconds <= flood_sleep_threshold`.
    /// 3. Automatic exponential-backoff retry on transient `500`/`503` server errors.
    /// 4. Automatic DC migration on `PHONE_MIGRATE_X`/`USER_MIGRATE_X`/`NETWORK_MIGRATE_X`.
    pub async fn invoke_typed<R: RemoteCall + Identifiable>(&self, req: &R) -> GramResult<R::Return> {
        let ctor_id = R::CONSTRUCTOR_ID;
        let method = gramrs_tl::name_for_id(ctor_id);
        let mut attempt = 0usize;

        loop {
            self.flood.preflight_wait(ctor_id, None, method).await?;
            let conn = self.get_conn().await?;

            match conn.invoke(req).await {
                Ok(val) => return Ok(val),
                Err(raw_err) => {
                    let err = GramError::from_conn_err(raw_err, method);
                    match err {
                        GramError::FloodWait { seconds, .. } => {
                            if let Some(sleep_for) = self.flood.record_and_decide(ctor_id, None, seconds)
                                && attempt < self.request_retries
                            {
                                attempt += 1;
                                tokio::time::sleep(sleep_for).await;
                                continue;
                            }
                            return Err(GramError::FloodWait {
                                seconds,
                                method: method.to_string(),
                            });
                        }
                        GramError::Migrate { dc_id, kind }
                            if matches!(
                                kind,
                                MigrateKind::Phone | MigrateKind::User | MigrateKind::Network
                            ) && attempt < 2 =>
                        {
                            attempt += 1;
                            let _ = self.migrate_to_dc(dc_id).await?;
                            continue;
                        }
                        ref other if other.is_transient_server_error() && attempt < self.request_retries => {
                            attempt += 1;
                            let backoff_ms = (500u64 << attempt.min(3)).min(4000);
                            tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                            continue;
                        }
                        other => return Err(other),
                    }
                }
            }
        }
    }

    /// Invokes a raw serialized TL request and returns raw TL response bytes.
    pub async fn invoke_raw(&self, payload: &[u8]) -> GramResult<Vec<u8>> {
        let conn = self.get_conn().await?;
        conn.invoke_raw(payload.to_vec())
            .await
            .map_err(|e| GramError::from_conn_err(e, "invoke_raw"))
    }

    /// Sends a lightweight `ping` RPC and returns the round-trip latency in milliseconds.
    pub async fn ping(&self) -> GramResult<f64> {
        let conn = self.get_conn().await?;
        conn.ping()
            .await
            .map(|(_, rtt_ms)| rtt_ms)
            .map_err(|e| GramError::from_conn_err(e, "ping"))
    }

    /// Signs in as a Telegram bot using `bot_token`, automatically handling DC migration.
    pub async fn sign_in_bot(&self, bot_token: &str) -> GramResult<UserInfo> {
        if self.api_id <= 0 || self.api_hash.is_empty() {
            return Err(GramError::InvalidArgument(
                "api_id and api_hash are required for bot sign-in".to_string(),
            ));
        }

        let conn = self.get_conn().await?;
        let snap = conn.session_snapshot().await;
        if snap.user_id != 0 {
            if let Ok(me) = self.get_me().await {
                return Ok(me);
            }
        }

        let req = functions::auth::ImportBotAuthorization {
            flags: 0,
            api_id: self.api_id,
            api_hash: self.api_hash.clone(),
            bot_auth_token: bot_token.to_string(),
        };
        let auth = self.invoke_typed(&req).await?;
        self.store_authorization(&auth)
    }

    pub(crate) fn store_authorization(
        &self,
        auth: &enums::auth::Authorization,
    ) -> GramResult<UserInfo> {
        match auth {
            enums::auth::Authorization::Authorization(a) => match &a.user {
                enums::User::User(u) => {
                    let info = UserInfo::from_tl(u);
                    self.self_id.store(info.id, Ordering::Relaxed);
                    *self
                        .self_username
                        .lock()
                        .unwrap_or_else(|e| e.into_inner()) = info.username.clone();
                    let uid = info.id;
                    let is_bot = info.is_bot;
                    let access_hash = info.access_hash;
                    let username = info.username.clone();
                    if let Ok(conn) = self.conn.try_read().map(|g| g.clone()).unwrap_or(None).ok_or(()) {
                        tokio::spawn(async move {
                            let _ = conn
                                .update_session(|s| {
                                    s.user_id = uid;
                                    s.is_bot = is_bot;
                                    s.upsert_peer(PeerEntry {
                                        id: uid,
                                        access_hash,
                                        kind: PeerKind::User,
                                        username,
                                    });
                                })
                                .await;
                        });
                    }
                    Ok(info)
                }
                enums::User::UserEmpty(_) => Err(GramError::Protocol(
                    "authorization returned UserEmpty".to_string(),
                )),
            },
            enums::auth::Authorization::AuthorizationSignUpRequired(_) => Err(GramError::Protocol(
                "account is not registered; sign-up is required".to_string(),
            )),
        }
    }

    pub(crate) fn clear_local_auth(&self) {
        self.self_id.store(0, Ordering::Relaxed);
        *self
            .self_username
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub(crate) async fn session_string_snapshot(&self) -> GramResult<String> {
        let conn = self.get_conn().await?;
        let snap = conn.session_snapshot().await;
        snap.to_session_string().map_err(GramError::Protocol)
    }

    /// Gracefully closes all connections (main + media pools), flushes update state to session, and releases lockfile.
    pub async fn disconnect(&self) {
        if let Some(conn) = self.conn.write().await.take() {
            let st = self.update_state.lock().await.clone();
            let _ = conn
                .update_session(|s| {
                    s.pts = st.pts;
                    s.qts = st.qts;
                    s.date = st.date;
                    s.seq = st.seq;
                    s.channel_pts = st.channel_pts;
                })
                .await;
            conn.close().await;
        }
        let pools: Vec<Arc<Connection>> = {
            let mut guard = self.media_pools.lock().await;
            guard.drain().flat_map(|(_, v)| v).collect()
        };
        for c in pools {
            c.close().await;
        }
        *self.updates_rx.lock().await = None;
        self.event_queue.lock().await.clear();
        let _ = self
            .session_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
    }

    /// Caches users and chats from any TL response into the persistent session peer table.
    pub(crate) async fn cache_users_and_chats(
        &self,
        users: &[enums::User],
        chats: &[enums::Chat],
    ) {
        let Ok(conn) = self.get_conn().await else {
            return;
        };
        let mut entries = Vec::with_capacity(users.len() + chats.len());
        {
            let mut ucache = self.user_cache.lock().unwrap_or_else(|e| e.into_inner());
            let mut ccache = self.chat_cache.lock().unwrap_or_else(|e| e.into_inner());
            for u in users {
                if let enums::User::User(user) = u {
                    let uinfo = UserInfo::from_tl(user);
                    let cinfo = ChatInfo::from_tl_user(user);
                    ucache.insert(user.id, uinfo);
                    ccache.insert(user.id, cinfo);
                    entries.push(PeerEntry {
                        id: user.id,
                        access_hash: user.access_hash.unwrap_or(0),
                        kind: PeerKind::User,
                        username: user.username.clone(),
                    });
                }
            }
            for c in chats {
                match c {
                    enums::Chat::Chat(ch) => {
                        let cid = -ch.id;
                        ccache.insert(cid, ChatInfo::from_tl_chat(ch));
                        entries.push(PeerEntry {
                            id: cid,
                            access_hash: 0,
                            kind: PeerKind::Chat,
                            username: None,
                        });
                    }
                    enums::Chat::Channel(ch) => {
                        let cid = -1_000_000_000_000 - ch.id;
                        ccache.insert(cid, ChatInfo::from_tl_channel(ch));
                        entries.push(PeerEntry {
                            id: cid,
                            access_hash: ch.access_hash.unwrap_or(0),
                            kind: PeerKind::Channel,
                            username: ch.username.clone(),
                        });
                    }
                    _ => {}
                }
            }
        }
        if entries.is_empty() {
            return;
        }
        let _ = conn
            .update_session(|s| {
                for e in entries {
                    s.upsert_peer(e);
                }
            })
            .await;
    }

    pub(crate) async fn ingest_updates_entities(&self, updates: &enums::Updates) {
        match updates {
            enums::Updates::Updates(u) => self.cache_users_and_chats(&u.users, &u.chats).await,
            enums::Updates::UpdatesCombined(u) => {
                self.cache_users_and_chats(&u.users, &u.chats).await
            }
            _ => {}
        }
    }

    /// Multi-stage peer resolver eliminating `PeerIdInvalid` errors:
    /// 1. `"me"` / `"self"` -> `InputPeerSelf`
    /// 2. Session peer cache lookup (by marked ID, raw ID, or username)
    /// 3. Username -> `contacts.resolveUsername`
    /// 4. Numeric cold-start fallback -> `users.getUsers` / `channels.getChannels` / bounded `messages.getDialogs` warm-up.
    pub async fn resolve_peer_ref(&self, peer: &PeerRef) -> GramResult<enums::InputPeer> {
        match peer {
            PeerRef::SelfPeer => Ok(enums::InputPeer::InputPeerSelf),
            PeerRef::Username(uname) => {
                let lower = uname.trim_start_matches('@').to_ascii_lowercase();
                if lower.is_empty() {
                    return Err(GramError::PeerIdInvalid("empty username".to_string()));
                }
                let conn = self.get_conn().await?;
                let snap = conn.session_snapshot().await;
                if let Some(entry) = snap.get_peer_by_username(&lower) {
                    return Ok(entry_to_input_peer(entry));
                }

                let resolved = self
                    .invoke_typed(&functions::contacts::ResolveUsername {
                        username: lower.clone(),
                        referer: None,
                    })
                    .await?;
                let enums::contacts::ResolvedPeer::ResolvedPeer(rp) = resolved;
                self.cache_users_and_chats(&rp.users, &rp.chats).await;
                let (marked, _) = crate::updates::peer_to_marked_id(&rp.peer, &snap.peers);
                let snap2 = conn.session_snapshot().await;
                if let Some(entry) = snap2.peers.get(&marked) {
                    return Ok(entry_to_input_peer(entry));
                }
                Err(GramError::PeerIdInvalid(format!(
                    "could not resolve username '@{lower}'"
                )))
            }
            PeerRef::Id(id) => {
                let cid = *id;
                if cid == 0 {
                    return Err(GramError::PeerIdInvalid("peer_id cannot be 0".to_string()));
                }
                if cid == self.self_id() {
                    return Ok(enums::InputPeer::InputPeerSelf);
                }

                // Basic group IDs (`-chat_id` where > -1_000_000_000_000) need no access_hash!
                if cid < 0 && cid > -1_000_000_000_000 {
                    return Ok(enums::InputPeer::InputPeerChat(Box::new(
                        types::InputPeerChat { chat_id: -cid },
                    )));
                }

                let conn = self.get_conn().await?;
                let snap = conn.session_snapshot().await;
                if let Some(entry) = snap.peers.get(&cid) {
                    return Ok(entry_to_input_peer(entry));
                }

                // Cold-start fallback 1: try direct lookup with access_hash = 0
                if cid > 0 {
                    if let Ok(users) = self
                        .invoke_typed(&functions::users::GetUsers {
                            id: vec![enums::InputUser::InputUser(Box::new(types::InputUser {
                                user_id: cid,
                                access_hash: 0,
                            }))],
                        })
                        .await
                    {
                        self.cache_users_and_chats(&users, &[]).await;
                        let snap2 = conn.session_snapshot().await;
                        if let Some(entry) = snap2.peers.get(&cid) {
                            return Ok(entry_to_input_peer(entry));
                        }
                    }
                } else if cid <= -1_000_000_000_000 {
                    let raw_ch = -1_000_000_000_000 - cid;
                    if let Ok(chats_res) = self
                        .invoke_typed(&functions::channels::GetChannels {
                            id: vec![enums::InputChannel::InputChannel(Box::new(
                                types::InputChannel {
                                    channel_id: raw_ch,
                                    access_hash: 0,
                                },
                            ))],
                        })
                        .await
                    {
                        let chats = match chats_res {
                            enums::messages::Chats::Chats(c) => c.chats,
                            enums::messages::Chats::ChatsSlice(c) => c.chats,
                        };
                        self.cache_users_and_chats(&[], &chats).await;
                        let snap2 = conn.session_snapshot().await;
                        if let Some(entry) = snap2.peers.get(&cid) {
                            return Ok(entry_to_input_peer(entry));
                        }
                    }
                }

                // Cold-start fallback 2: warm up peer cache from recent dialogs (userbots)
                if self.auto_resolve_dialogs {
                    if let Ok(dialogs_res) = self
                        .invoke_typed(&functions::messages::GetDialogs {
                            exclude_pinned: false,
                            folder_id: None,
                            offset_date: 0,
                            offset_id: 0,
                            offset_peer: enums::InputPeer::InputPeerEmpty,
                            limit: 100,
                            hash: 0,
                        })
                        .await
                    {
                        match dialogs_res {
                            enums::messages::Dialogs::Dialogs(d) => {
                                self.cache_users_and_chats(&d.users, &d.chats).await;
                            }
                            enums::messages::Dialogs::DialogsSlice(d) => {
                                self.cache_users_and_chats(&d.users, &d.chats).await;
                            }
                            _ => {}
                        }
                        let snap3 = conn.session_snapshot().await;
                        if let Some(entry) = snap3.peers.get(&cid) {
                            return Ok(entry_to_input_peer(entry));
                        }
                    }
                }

                Err(GramError::PeerIdInvalid(format!(
                    "peer {cid} not found in session cache or Telegram dialogs"
                )))
            }
        }
    }

    pub(crate) async fn resolve_input_user(&self, peer: &PeerRef) -> GramResult<enums::InputUser> {
        match self.resolve_peer_ref(peer).await? {
            enums::InputPeer::InputPeerSelf => Ok(enums::InputUser::InputUserSelf),
            enums::InputPeer::InputPeerUser(u) => Ok(enums::InputUser::InputUser(Box::new(
                types::InputUser {
                    user_id: u.user_id,
                    access_hash: u.access_hash,
                },
            ))),
            _ => Err(GramError::InvalidArgument(
                "expected a user peer, got a group or channel".to_string(),
            )),
        }
    }

    pub(crate) async fn resolve_input_channel(
        &self,
        peer: &PeerRef,
    ) -> GramResult<enums::InputChannel> {
        match self.resolve_peer_ref(peer).await? {
            enums::InputPeer::InputPeerChannel(ch) => {
                Ok(enums::InputChannel::InputChannel(Box::new(
                    types::InputChannel {
                        channel_id: ch.channel_id,
                        access_hash: ch.access_hash,
                    },
                )))
            }
            _ => Err(GramError::InvalidArgument(
                "expected a supergroup or channel peer".to_string(),
            )),
        }
    }

    /// Awaits the next incoming event from Telegram.
    /// Automatically intercepts events matching active `WaiterRegistry` entries and
    /// recovers missed updates via `updates.getDifference` on `UpdatesTooLong`.
    pub async fn next_event(&self) -> GramResult<IncomingEvent> {
        loop {
            if let Some(ev) = self.event_queue.lock().await.pop_front() {
                if !self.waiters.intercept(
                    &ev,
                    self.self_id(),
                    self.self_username().as_deref(),
                ) {
                    return Ok(ev);
                }
                continue;
            }

            let raw = {
                let mut rx_guard = self.updates_rx.lock().await;
                let rx = rx_guard.as_mut().ok_or_else(|| {
                    GramError::Connection("client is not connected".to_string())
                })?;
                match rx.recv().await {
                    Ok(bytes) => bytes,
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        // Trigger gap recovery on broadcast lag
                        let _ = self.recover_difference().await;
                        continue;
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        return Err(GramError::Connection(
                            "update stream closed".to_string(),
                        ));
                    }
                }
            };

            let Ok(updates) = <enums::Updates as gramrs_tl::Deserializable>::from_bytes(&raw) else {
                if raw.len() >= 4 {
                    let ctor = u32::from_le_bytes(raw[0..4].try_into().unwrap());
                    return Ok(IncomingEvent::Raw {
                        constructor_id: ctor,
                        bytes: raw,
                    });
                }
                continue;
            };

            self.ingest_updates_entities(&updates).await;

            let peers = self
                .get_conn()
                .await
                .map(|c| c)
                .ok();
            let peer_map = match peers {
                Some(c) => c.session_snapshot().await.peers,
                None => HashMap::new(),
            };

            let extracted = {
                let mut st = self.update_state.lock().await;
                extract_incoming_events(&updates, &peer_map, self.self_id(), &mut st)
            };

            {
                let mut q = self.event_queue.lock().await;
                for mut ev in extracted.events {
                    self.enrich_event(&mut ev);
                    q.push_back(ev);
                }
            }

            if extracted.need_difference {
                let _ = self.recover_difference().await;
            }
        }
    }

    /// Explicitly recovers missed updates via `updates.getDifference`.
    pub async fn recover_gaps(&self) -> GramResult<()> {
        self.recover_difference().await
    }

    /// Downloads a single aligned chunk of media bytes (for async `stream_media` iteration).
    pub async fn download_media_chunk(
        &self,
        media: &MediaInfo,
        offset: i64,
        limit: i32,
    ) -> GramResult<Vec<u8>> {
        let mut target_dc = media.dc_id;
        let mut current_media = media.clone();
        for _attempt in 0..3 {
            let conns = self.get_media_pool(target_dc, 1).await?;
            match media::download_chunk(&conns[0], &current_media, offset, limit).await {
                Ok(bytes) => return Ok(bytes),
                Err(DownloadFailure::MigrateDc(new_dc)) => {
                    target_dc = new_dc;
                }
                Err(DownloadFailure::FileReferenceExpired) => {
                    current_media = self.refresh_media_reference(&current_media).await?;
                }
                Err(DownloadFailure::Stopped) => return Err(GramError::TransmissionStopped),
                Err(DownloadFailure::Err(e)) => return Err(GramError::Protocol(e)),
            }
        }
        Err(GramError::Protocol(
            "download_media_chunk failed after migration/reference refresh retries".to_string(),
        ))
    }

    async fn recover_difference(&self) -> GramResult<()> {
        let (pts, qts, date) = {
            let st = self.update_state.lock().await;
            if st.pts == 0 {
                return Ok(());
            }
            (st.pts, st.qts, st.date)
        };

        let diff = self
            .invoke_typed(&functions::updates::GetDifference {
                pts,
                pts_limit: Some(100),
                pts_total_limit: None,
                date,
                qts,
                qts_limit: Some(100),
            })
            .await?;

        let conn = self.get_conn().await?;
        match diff {
            enums::updates::Difference::Difference(d) => {
                self.cache_users_and_chats(&d.users, &d.chats).await;
                let peers = conn.session_snapshot().await.peers;
                let mut st = self.update_state.lock().await;
                let enums::updates::State::State(new_st) = d.state;
                st.pts = new_st.pts;
                st.qts = new_st.qts;
                st.date = new_st.date;
                st.seq = new_st.seq;
                let mut q = self.event_queue.lock().await;
                for m in &d.new_messages {
                    if let enums::Message::Message(msg) = m {
                        let im = crate::updates::message_from_tl(msg, &peers);
                        if st.mark_seen(im.chat_id, im.id) {
                            q.push_back(IncomingEvent::Message(im));
                        }
                    }
                }
            }
            enums::updates::Difference::DifferenceSlice(d) => {
                self.cache_users_and_chats(&d.users, &d.chats).await;
                let peers = conn.session_snapshot().await.peers;
                let mut st = self.update_state.lock().await;
                let enums::updates::State::State(new_st) = d.intermediate_state;
                st.pts = new_st.pts;
                st.qts = new_st.qts;
                st.date = new_st.date;
                st.seq = new_st.seq;
                let mut q = self.event_queue.lock().await;
                for m in &d.new_messages {
                    if let enums::Message::Message(msg) = m {
                        let im = crate::updates::message_from_tl(msg, &peers);
                        if st.mark_seen(im.chat_id, im.id) {
                            q.push_back(IncomingEvent::Message(im));
                        }
                    }
                }
            }
            enums::updates::Difference::DifferenceTooLong(tl) => {
                let mut st = self.update_state.lock().await;
                st.pts = tl.pts;
            }
            enums::updates::Difference::DifferenceEmpty(e) => {
                let mut st = self.update_state.lock().await;
                st.date = e.date;
                st.seq = e.seq;
            }
        }
        Ok(())
    }

    // ─── Multi-TCP Media Pool & Auto File-Reference Refresh ──────────────

    pub(crate) async fn get_media_pool(
        &self,
        target_dc: i32,
        desired_count: usize,
    ) -> GramResult<Vec<Arc<Connection>>> {
        let main_conn = self.get_conn().await?;
        let main_snap = main_conn.session_snapshot().await;
        let main_dc = normalize_dc_id(main_snap.dc_id);
        let dc_id = if target_dc <= 0 {
            main_dc
        } else {
            normalize_dc_id(target_dc)
        };
        let count = desired_count.clamp(1, media::MAX_MEDIA_CONNS);

        if dc_id == main_dc && count == 1 {
            return Ok(vec![main_conn]);
        }

        let existing = {
            let guard = self.media_pools.lock().await;
            guard.get(&dc_id).cloned().unwrap_or_default()
        };
        if existing.len() >= count {
            return Ok(existing[..count].to_vec());
        }

        let mut pool = existing;
        let base_session = if dc_id == main_dc {
            main_snap.clone()
        } else if let Some(first) = pool.first() {
            first.session_snapshot().await
        } else {
            let primary = self
                .connect_foreign_media_dc(&main_conn, &main_snap, dc_id)
                .await?;
            let snap = primary.session_snapshot().await;
            pool.push(primary);
            snap
        };

        let needed = count.saturating_sub(pool.len());
        if needed > 0 {
            let api_id = self.api_id;
            let mut join_set: JoinSet<Result<Arc<Connection>, String>> = JoinSet::new();

            for _ in 0..needed {
                let sess = base_session.clone();
                let proxy = self.proxy();
                join_set.spawn(async move {
                    let transport = IntermediateTransport::connect_with_proxy(&sess.addr, proxy.as_ref())
                        .await
                        .map_err(|e| {
                            format!("failed to open media pool socket to {}: {e}", sess.addr)
                        })?;
                    let conn = Connection::start_ephemeral_with_proxy(transport, sess, proxy);
                    if api_id > 0 {
                        let _ = conn
                            .invoke_with_init(api_id, &functions::help::GetConfig {})
                            .await?;
                    }
                    Ok(conn)
                });
            }

            while let Some(res) = join_set.join_next().await {
                match res {
                    Ok(Ok(conn)) => pool.push(conn),
                    Ok(Err(e)) => {
                        if pool.is_empty() {
                            return Err(GramError::Connection(e));
                        }
                    }
                    Err(e) => {
                        if pool.is_empty() {
                            return Err(GramError::Connection(format!(
                                "media pool spawn error: {e}"
                            )));
                        }
                    }
                }
            }
        }

        if pool.is_empty() {
            return Ok(vec![main_conn]);
        }

        {
            let mut guard = self.media_pools.lock().await;
            guard.insert(dc_id, pool.clone());
        }

        Ok(pool.into_iter().take(count).collect())
    }

    async fn connect_foreign_media_dc(
        &self,
        main_conn: &Arc<Connection>,
        main_snap: &SessionData,
        dc_id: i32,
    ) -> GramResult<Arc<Connection>> {
        let (wire_dc_id, addr) =
            dc::resolve_dc(dc_id, self.test_mode).map_err(GramError::InvalidArgument)?;
        let dc_session_path = media_session_path(&self.session_path, dc_id);
        let existing = if self.in_memory {
            None
        } else {
            SessionData::load(&dc_session_path).map_err(GramError::Protocol)?
        };

        let (transport, session, already_authorized) = match existing {
            Some(saved) => {
                let transport = IntermediateTransport::connect_with_proxy(&saved.addr, self.proxy().as_ref())
                    .await
                    .map_err(|e| {
                        GramError::Connection(format!(
                            "failed to connect to media DC{dc_id} ({}): {e}",
                            saved.addr
                        ))
                    })?;
                let authed = saved.user_id != 0;
                (transport, saved, authed)
            }
            None => {
                let mut transport = IntermediateTransport::connect_with_proxy(addr, self.proxy().as_ref()).await.map_err(|e| {
                    GramError::Connection(format!(
                        "failed to connect to media DC{dc_id} ({addr}): {e}"
                    ))
                })?;

                let (auth_key, salt, time_offset) = mtproto::create_auth_key(
                    &mut transport,
                    wire_dc_id,
                    self.test_mode,
                    self.rsa_n_be.as_deref(),
                )
                .await
                .map_err(GramError::Protocol)?;

                let session = SessionData::new(
                    wire_dc_id,
                    addr.to_string(),
                    auth_key,
                    salt,
                    time_offset,
                );
                if !self.in_memory {
                    session
                        .save(&dc_session_path)
                        .map_err(GramError::Protocol)?;
                }
                (transport, session, false)
            }
        };

        let media_conn = if self.in_memory {
            Connection::start_ephemeral_with_proxy(transport, session, self.proxy())
        } else {
            Connection::start_with_proxy(transport, session, dc_session_path, self.proxy())
        };
        if self.api_id > 0 {
            let _ = media_conn
                .invoke_with_init(self.api_id, &functions::help::GetConfig {})
                .await
                .map_err(|e| GramError::from_conn_err(e, "help.getConfig"))?;
        }

        if !already_authorized {
            let exported = main_conn
                .invoke(&functions::auth::ExportAuthorization { dc_id })
                .await
                .map_err(|e| GramError::from_conn_err(e, "auth.exportAuthorization"))?;
            let enums::auth::ExportedAuthorization::ExportedAuthorization(exp) = exported;
            let _ = media_conn
                .invoke(&functions::auth::ImportAuthorization {
                    id: exp.id,
                    bytes: exp.bytes,
                })
                .await
                .map_err(|e| GramError::from_conn_err(e, "auth.importAuthorization"))?;
            let uid = main_snap.user_id;
            let is_bot = main_snap.is_bot;
            let _ = media_conn
                .update_session(|s| {
                    s.user_id = uid;
                    s.is_bot = is_bot;
                })
                .await;
        }

        Ok(media_conn)
    }

    pub(crate) async fn upload_via_pool(
        &self,
        path: &Path,
        custom_name: Option<&str>,
        workers: Option<usize>,
        progress: Option<ProgressCallback>,
    ) -> GramResult<UploadedFile> {
        let w = workers.unwrap_or(media::DEFAULT_WORKERS);
        let pool_size = desired_media_conns(w);
        let conns = self.get_media_pool(0, pool_size).await?;
        media::upload_file(&conns, path, custom_name, w, progress)
            .await
            .map_err(|e| {
                if e == media::STOP_TRANSMISSION_SENTINEL {
                    GramError::TransmissionStopped
                } else {
                    GramError::from_conn_err(e, "upload.saveFilePart")
                }
            })
    }

    async fn refresh_media_reference(&self, media_info: &MediaInfo) -> GramResult<MediaInfo> {
        let (Some(chat_id), Some(msg_id)) = (media_info.origin_chat_id, media_info.origin_message_id)
        else {
            return Err(GramError::FileReferenceExpired);
        };
        let msgs = self.get_messages(&PeerRef::Id(chat_id), vec![msg_id]).await?;
        for m in msgs {
            if let Some(fresh) = m.media {
                return Ok(fresh);
            }
        }
        Err(GramError::FileReferenceExpired)
    }

    /// Downloads media to `dest_path` using the Multi-TCP MediaPool, automatically
    /// handling cross-DC `FILE_MIGRATE_X` redirects and `FILE_REFERENCE_EXPIRED` auto-refresh!
    pub async fn download_media_to_path(
        &self,
        media_info: &MediaInfo,
        dest_path: &Path,
        workers: Option<usize>,
        progress: Option<ProgressCallback>,
    ) -> GramResult<PathBuf> {
        let w = workers.unwrap_or(media::DEFAULT_WORKERS);
        let pool_size = desired_media_conns(w);
        let mut current = media_info.clone();
        let mut dc_id = current.dc_id;
        let mut refreshed = false;

        for _ in 0..3 {
            let conns = self.get_media_pool(dc_id, pool_size).await?;
            match media::download_file_to_path(&conns, &current, Some(dest_path), w, progress.clone()).await {
                Ok(path) => return Ok(path),
                Err(DownloadFailure::MigrateDc(new_dc)) => {
                    dc_id = new_dc;
                }
                Err(DownloadFailure::FileReferenceExpired) if !refreshed => {
                    refreshed = true;
                    current = self.refresh_media_reference(&current).await?;
                    dc_id = current.dc_id;
                }
                Err(DownloadFailure::FileReferenceExpired) => {
                    return Err(GramError::FileReferenceExpired);
                }
                Err(DownloadFailure::Stopped) => {
                    return Err(GramError::TransmissionStopped);
                }
                Err(DownloadFailure::Err(e)) => {
                    return Err(GramError::from_conn_err(e, "upload.getFile"));
                }
            }
        }
        Err(GramError::Protocol(
            "media download exceeded maximum retries".to_string(),
        ))
    }

    /// Downloads media directly into memory (`Vec<u8>`) with automatic DC migration and file_reference refresh.
    pub async fn download_media_bytes(
        &self,
        media_info: &MediaInfo,
        workers: Option<usize>,
        progress: Option<ProgressCallback>,
    ) -> GramResult<Vec<u8>> {
        let w = workers.unwrap_or(media::DEFAULT_WORKERS);
        let pool_size = desired_media_conns(w);
        let mut current = media_info.clone();
        let mut dc_id = current.dc_id;
        let mut refreshed = false;

        for _ in 0..3 {
            let conns = self.get_media_pool(dc_id, pool_size).await?;
            match media::download_file_bytes(&conns, &current, w, progress.clone()).await {
                Ok((bytes, _ext)) => return Ok(bytes),
                Err(DownloadFailure::MigrateDc(new_dc)) => {
                    dc_id = new_dc;
                }
                Err(DownloadFailure::FileReferenceExpired) if !refreshed => {
                    refreshed = true;
                    current = self.refresh_media_reference(&current).await?;
                    dc_id = current.dc_id;
                }
                Err(DownloadFailure::FileReferenceExpired) => {
                    return Err(GramError::FileReferenceExpired);
                }
                Err(DownloadFailure::Stopped) => {
                    return Err(GramError::TransmissionStopped);
                }
                Err(DownloadFailure::Err(e)) => {
                    return Err(GramError::from_conn_err(e, "upload.getFile"));
                }
            }
        }
        Err(GramError::Protocol(
            "media download exceeded maximum retries".to_string(),
        ))
    }

    pub(crate) fn random_id() -> i64 {
        let mut rng = rand::rng();
        let id: i64 = rng.random();
        if id == 0 { 1 } else { id }
    }
}

pub(crate) fn entry_to_input_peer(e: &PeerEntry) -> enums::InputPeer {
    match e.kind {
        PeerKind::User => enums::InputPeer::InputPeerUser(Box::new(types::InputPeerUser {
            user_id: e.id,
            access_hash: e.access_hash,
        })),
        PeerKind::Chat => enums::InputPeer::InputPeerChat(Box::new(types::InputPeerChat {
            chat_id: -e.id,
        })),
        PeerKind::Channel => {
            enums::InputPeer::InputPeerChannel(Box::new(types::InputPeerChannel {
                channel_id: -1_000_000_000_000 - e.id,
                access_hash: e.access_hash,
            }))
        }
    }
}

fn normalize_dc_id(dc_id: i32) -> i32 {
    if dc_id > 10000 {
        dc_id - 10000
    } else {
        dc_id
    }
}

fn desired_media_conns(workers: usize) -> usize {
    let w = workers.clamp(1, media::MAX_WORKERS);
    if w <= 1 {
        1
    } else {
        (w.div_ceil(2)).clamp(2, media::DEFAULT_MEDIA_CONNS)
    }
}

fn media_session_path(base: &Path, dc_id: i32) -> PathBuf {
    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("gramrs");
    let ext = base.extension().and_then(|s| s.to_str()).unwrap_or("gramrs");
    base.with_file_name(format!("{stem}_dc{dc_id}.{ext}"))
}
