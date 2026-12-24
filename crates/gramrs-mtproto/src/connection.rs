use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use flate2::read::GzDecoder;
use gramrs_crypto::AuthKey;
use gramrs_tl::{Deserializable, LAYER, RemoteCall, Serializable, functions};
use rand::RngExt;
use tokio::sync::{Mutex, broadcast, mpsc, oneshot, watch};
use tokio::task::JoinHandle;

use crate::session::SessionData;
use crate::tl::{TlReader, TlWriter};
use crate::transport::{IntermediateTransport, ProxyConfig, TransportReader, TransportWriter};

const MSG_CONTAINER: u32 = 0x73f1_f8dc;
const GZIP_PACKED: u32 = 0x3072_cfa1;
const RPC_RESULT: u32 = 0xf35c_6d01;
const RPC_ERROR: u32 = 0x2144_ca19;
const MSGS_ACK: u32 = 0x62d6_b459;
const NEW_SESSION_CREATED: u32 = 0x9ec2_0908;
const BAD_MSG_NOTIFICATION: u32 = 0xa7ef_f811;
const BAD_SERVER_SALT: u32 = 0xedab_447b;
const PING: u32 = 0x7abe_77ec;
const PING_DELAY_DISCONNECT: u32 = 0xf342_7b8c;
const PONG: u32 = 0x3477_73c5;

// Telegram Updates constructor IDs pushed unsolicited from the server.
const UPDATES_TOO_LONG: u32 = 0xe317_af7e;
const UPDATE_SHORT_MESSAGE: u32 = 0x313b_c7f8;
const UPDATE_SHORT_CHAT_MESSAGE: u32 = 0x4d6d_eea5;
const UPDATE_SHORT: u32 = 0x78d4_dec1;
const UPDATES_COMBINED: u32 = 0x725b_04c3;
const UPDATES: u32 = 0x74ae_4240;
const UPDATE_SHORT_SENT_MESSAGE: u32 = 0x9015_e101;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(45);
const HEARTBEAT_DISCONNECT_DELAY: i32 = 75;
const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_CONTAINER_ITEMS: usize = 16;
const MAX_CONTAINER_BYTES: usize = 32 * 1024;

/// Parsed Telegram RPC error details (including FLOOD_WAIT and DC migration codes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RpcErrorInfo {
    pub code: i32,
    pub message: String,
    pub flood_wait_secs: Option<u64>,
    pub migrate_dc: Option<i32>,
}

impl RpcErrorInfo {
    pub fn parse(code: i32, message: String) -> Self {
        let flood_wait_secs = message
            .strip_prefix("FLOOD_WAIT_")
            .or_else(|| message.strip_prefix("FLOOD_PREMIUM_WAIT_"))
            .and_then(|s| s.parse::<u64>().ok());

        let migrate_dc = ["PHONE_MIGRATE_", "USER_MIGRATE_", "NETWORK_MIGRATE_", "FILE_MIGRATE_"]
            .iter()
            .find_map(|prefix| message.strip_prefix(prefix))
            .and_then(|s| s.parse::<i32>().ok());

        Self {
            code,
            message,
            flood_wait_secs,
            migrate_dc,
        }
    }

    /// Parses an error string formatted as `"Telegram RPC Error <code>: <message>"`.
    pub fn from_error_str(err: &str) -> Option<Self> {
        let rest = err.strip_prefix("Telegram RPC Error ")?;
        let (code_str, msg) = rest.split_once(": ")?;
        let code = code_str.parse::<i32>().ok()?;
        Some(Self::parse(code, msg.to_string()))
    }
}

pub(crate) struct OutboundFrame {
    pub msg_id: i64,
    pub seq_no: i32,
    pub payload: Vec<u8>,
}

struct PendingRpc {
    payload: Vec<u8>,
    content_related: bool,
    reply_tx: oneshot::Sender<Result<Vec<u8>, String>>,
}

struct SharedState {
    auth_key: AuthKey,
    addr: String,
    proxy: Option<ProxyConfig>,
    api_id: AtomicI32,
    session_id: AtomicI64,
    session_path: Option<PathBuf>,
    session: Mutex<SessionData>,
    salt: AtomicI64,
    time_offset: AtomicI32,
    last_msg_id: AtomicI64,
    seq_state: AtomicI32,
    reconnect_count: AtomicU64,
    pending: Mutex<HashMap<i64, PendingRpc>>,
    out_tx: mpsc::Sender<OutboundFrame>,
    updates_tx: broadcast::Sender<Vec<u8>>,
}

impl SharedState {
    /// Generates a strictly monotonic MTProto 2.0 client msg_id (divisible by 4).
    fn next_msg_id(&self) -> i64 {
        let dur = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before UNIX_EPOCH");
        let offset = self.time_offset.load(Ordering::Relaxed) as i64;
        let secs = (dur.as_secs() as i64) + offset;
        let frac = ((dur.subsec_nanos() as i64) << 32) / 1_000_000_000;
        let candidate = ((secs << 32) | (frac & 0xffff_fffc)) & !3;

        loop {
            let prev = self.last_msg_id.load(Ordering::Relaxed);
            let next = if candidate > prev { candidate } else { prev + 4 };
            if self
                .last_msg_id
                .compare_exchange_weak(prev, next, Ordering::SeqCst, Ordering::Relaxed)
                .is_ok()
            {
                return next;
            }
        }
    }

    /// Generates the next MTProto 2.0 seq_no (odd for content-related, even for service msgs).
    fn next_seq_no(&self, content_related: bool) -> i32 {
        if content_related {
            let prev = self.seq_state.fetch_add(1, Ordering::SeqCst);
            prev * 2 + 1
        } else {
            self.seq_state.load(Ordering::SeqCst) * 2
        }
    }

    async fn update_salt(&self, new_salt: i64) {
        let old = self.salt.swap(new_salt, Ordering::SeqCst);
        if old != new_salt {
            let mut session = self.session.lock().await;
            session.salt = new_salt;
            if let Some(p) = &self.session_path {
                let _ = session.save(p);
            }
        }
    }

    async fn sync_time_from_server_msg_id(&self, server_msg_id: i64) {
        let new_offset = compute_time_offset_from_msg_id(server_msg_id);
        self.time_offset.store(new_offset, Ordering::SeqCst);
        self.last_msg_id.store(0, Ordering::SeqCst);

        let mut session = self.session.lock().await;
        if session.time_offset != new_offset {
            session.time_offset = new_offset;
            if let Some(p) = &self.session_path {
                let _ = session.save(p);
            }
        }
    }

    /// Re-assigns fresh msg_id/seq_no to all in-flight RPCs and re-queues them after reconnect.
    async fn requeue_pending_rpcs(&self) {
        let mut pending = self.pending.lock().await;
        let old_entries: Vec<PendingRpc> = pending.drain().map(|(_, v)| v).collect();
        let mut frames = Vec::with_capacity(old_entries.len());

        for rpc in old_entries {
            let msg_id = self.next_msg_id();
            let seq_no = self.next_seq_no(rpc.content_related);
            frames.push(OutboundFrame {
                msg_id,
                seq_no,
                payload: rpc.payload.clone(),
            });
            pending.insert(msg_id, rpc);
        }
        drop(pending);

        for frame in frames {
            let _ = self.out_tx.try_send(frame);
        }
    }
}

/// Computes `server_time - local_time` (seconds) from a server-generated MTProto `msg_id`.
pub fn compute_time_offset_from_msg_id(server_msg_id: i64) -> i32 {
    let server_secs = (server_msg_id as u64 >> 32) as i64;
    let local_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX_EPOCH")
        .as_secs() as i64;
    (server_secs - local_secs) as i32
}

/// Packs 2 or more outbound frames into a single MTProto `msg_container#73f1f8dc`.
pub(crate) fn pack_msg_container(frames: &[OutboundFrame]) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_u32(MSG_CONTAINER);
    w.write_i32(frames.len() as i32);
    for f in frames {
        w.write_i64(f.msg_id);
        w.write_i32(f.seq_no);
        w.write_i32(f.payload.len() as i32);
        w.write_raw(&f.payload);
    }
    w.into_bytes()
}

fn build_init_connection_payload(api_id: i32, query_bytes: Vec<u8>) -> Vec<u8> {
    let init = functions::InitConnection {
        api_id,
        device_model: "GramRs".to_string(),
        system_version: std::env::consts::OS.to_string(),
        app_version: "0.1.0".to_string(),
        system_lang_code: "en".to_string(),
        lang_pack: String::new(),
        lang_code: "en".to_string(),
        proxy: None,
        params: None,
        query: query_bytes,
    };
    let wrapped = functions::InvokeWithLayer {
        layer: LAYER,
        query: init.to_bytes(),
    };
    wrapped.to_bytes()
}

/// Full-duplex async MTProto 2.0 RPC connection with auto-reconnect, keepalive,
/// outbound msg_container batching, real-time update broadcast, and salt/time_offset recovery.
pub struct Connection {
    state: Arc<SharedState>,
    shutdown_tx: watch::Sender<bool>,
    supervisor_task: Mutex<Option<JoinHandle<()>>>,
}

impl Connection {
    /// Starts the supervised connection lifecycle on an open transport with disk session persistence.
    pub fn start(
        transport: IntermediateTransport,
        session: SessionData,
        session_path: PathBuf,
    ) -> Arc<Self> {
        Self::start_inner(transport, session, Some(session_path), None)
    }

    /// Starts the supervised connection lifecycle with an optional proxy for auto-reconnects.
    pub fn start_with_proxy(
        transport: IntermediateTransport,
        session: SessionData,
        session_path: PathBuf,
        proxy: Option<ProxyConfig>,
    ) -> Arc<Self> {
        Self::start_inner(transport, session, Some(session_path), proxy)
    }

    /// Starts a supervised ephemeral connection (for parallel media pool workers) without writing to disk.
    pub fn start_ephemeral(transport: IntermediateTransport, session: SessionData) -> Arc<Self> {
        Self::start_inner(transport, session, None, None)
    }

    /// Starts a supervised ephemeral connection with an optional proxy for auto-reconnects.
    pub fn start_ephemeral_with_proxy(
        transport: IntermediateTransport,
        session: SessionData,
        proxy: Option<ProxyConfig>,
    ) -> Arc<Self> {
        Self::start_inner(transport, session, None, proxy)
    }

    fn start_inner(
        transport: IntermediateTransport,
        session: SessionData,
        session_path: Option<PathBuf>,
        proxy: Option<ProxyConfig>,
    ) -> Arc<Self> {
        let (out_tx, out_rx) = mpsc::channel::<OutboundFrame>(256);
        let (updates_tx, _) = broadcast::channel::<Vec<u8>>(256);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let session_id: i64 = rand::rng().random();

        let auth_key = session.auth_key.clone();
        let addr = session.addr.clone();
        let initial_salt = session.salt;
        let initial_offset = session.time_offset;

        let state = Arc::new(SharedState {
            auth_key,
            addr,
            proxy,
            api_id: AtomicI32::new(0),
            session_id: AtomicI64::new(session_id),
            session_path,
            session: Mutex::new(session),
            salt: AtomicI64::new(initial_salt),
            time_offset: AtomicI32::new(initial_offset),
            last_msg_id: AtomicI64::new(0),
            seq_state: AtomicI32::new(0),
            reconnect_count: AtomicU64::new(0),
            pending: Mutex::new(HashMap::new()),
            out_tx,
            updates_tx,
        });

        let sup_state = Arc::clone(&state);
        let supervisor_handle = tokio::spawn(async move {
            supervisor_loop(transport, out_rx, shutdown_rx, sup_state).await;
        });

        Arc::new(Self {
            state,
            shutdown_tx,
            supervisor_task: Mutex::new(Some(supervisor_handle)),
        })
    }

    /// Subscribes to raw Telegram `Updates` payloads pushed by the server.
    pub fn subscribe_updates(&self) -> broadcast::Receiver<Vec<u8>> {
        self.state.updates_tx.subscribe()
    }

    /// Returns a cloned snapshot of the current session data.
    pub async fn session_snapshot(&self) -> SessionData {
        self.state.session.lock().await.clone()
    }

    /// Mutates the session data in memory and persists it atomically to disk.
    pub async fn update_session<F: FnOnce(&mut SessionData)>(&self, f: F) -> Result<(), String> {
        let mut session = self.state.session.lock().await;
        f(&mut session);
        if let Some(p) = &self.state.session_path {
            session.save(p)?;
        }
        Ok(())
    }

    /// Returns how many times the connection has automatically reconnected.
    pub fn reconnect_count(&self) -> u64 {
        self.state.reconnect_count.load(Ordering::Relaxed)
    }

    /// Wraps an RPC inside `invokeWithLayer(LAYER, initConnection(api_id, ...))` and stores `api_id`
    /// so automatic reconnects re-initialize the layer seamlessly.
    pub async fn invoke_with_init<R: RemoteCall>(
        &self,
        api_id: i32,
        call: &R,
    ) -> Result<R::Return, String> {
        self.state.api_id.store(api_id, Ordering::SeqCst);
        let wrapped = build_init_connection_payload(api_id, call.to_bytes());
        let raw = self.invoke_raw(wrapped).await?;
        R::Return::from_bytes(&raw)
            .map_err(|e| format!("failed to deserialize TL response: {e}"))
    }

    /// Invokes a strongly-typed generated TL RPC function and deserializes its return type.
    pub async fn invoke<R: RemoteCall>(&self, call: &R) -> Result<R::Return, String> {
        let raw = self.invoke_raw(call.to_bytes()).await?;
        R::Return::from_bytes(&raw)
            .map_err(|e| format!("failed to deserialize TL response: {e}"))
    }

    /// Sends any raw TL RPC payload and awaits the decrypted, unpacked response bytes.
    pub async fn invoke_raw(&self, payload: Vec<u8>) -> Result<Vec<u8>, String> {
        send_and_await(&self.state, payload, true, Duration::from_secs(30)).await
    }

    /// Sends an encrypted MTProto `ping` and returns `(ping_id, rtt_ms)`.
    pub async fn ping(&self) -> Result<(i64, f64), String> {
        let ping_id: i64 = rand::rng().random();
        let mut w = TlWriter::new();
        w.write_u32(PING);
        w.write_i64(ping_id);

        let start = Instant::now();
        let reply =
            send_and_await(&self.state, w.into_bytes(), false, Duration::from_secs(15)).await?;
        let rtt_ms = start.elapsed().as_secs_f64() * 1000.0;

        let mut r = TlReader::new(&reply);
        let cid = r.read_u32()?;
        if cid != PONG {
            return Err(format!("expected pong (0x{PONG:08x}), got 0x{cid:08x}"));
        }
        let _req_msg_id = r.read_i64()?;
        let recv_ping_id = r.read_i64()?;
        if recv_ping_id != ping_id {
            return Err(format!(
                "pong ping_id mismatch: expected {ping_id}, got {recv_ping_id}"
            ));
        }

        Ok((recv_ping_id, rtt_ms))
    }

    /// Gracefully stops the supervisor task and closes the TCP connection.
    pub async fn close(&self) {
        let _ = self.shutdown_tx.send(true);
        if let Some(h) = self.supervisor_task.lock().await.take() {
            let _ = h.await;
        }
        let mut pending = self.state.pending.lock().await;
        for (_, rpc) in pending.drain() {
            let _ = rpc.reply_tx.send(Err("client disconnected".to_string()));
        }
    }
}

async fn send_and_await(
    state: &Arc<SharedState>,
    payload: Vec<u8>,
    content_related: bool,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let msg_id = state.next_msg_id();
    let seq_no = state.next_seq_no(content_related);
    let (reply_tx, reply_rx) = oneshot::channel();

    {
        let mut pending = state.pending.lock().await;
        pending.insert(
            msg_id,
            PendingRpc {
                payload: payload.clone(),
                content_related,
                reply_tx,
            },
        );
    }

    if state
        .out_tx
        .send(OutboundFrame {
            msg_id,
            seq_no,
            payload,
        })
        .await
        .is_err()
    {
        state.pending.lock().await.remove(&msg_id);
        return Err("connection writer loop is closed".to_string());
    }

    match tokio::time::timeout(timeout, reply_rx).await {
        Ok(Ok(res)) => res,
        Ok(Err(_)) => Err("connection closed before receiving RPC response".to_string()),
        Err(_) => {
            state.pending.lock().await.remove(&msg_id);
            Err("MTProto RPC request timed out".to_string())
        }
    }
}

async fn supervisor_loop(
    initial_transport: IntermediateTransport,
    mut out_rx: mpsc::Receiver<OutboundFrame>,
    mut shutdown_rx: watch::Receiver<bool>,
    state: Arc<SharedState>,
) {
    let mut current_transport = Some(initial_transport);
    let mut backoff_secs = 1u64;

    loop {
        if *shutdown_rx.borrow() {
            break;
        }

        let transport = match current_transport.take() {
            Some(t) => t,
            None => {
                // Reconnect with exponential backoff (1s -> 2s -> 4s -> ... -> 30s).
                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_secs(backoff_secs)) => {}
                    _ = shutdown_rx.changed() => break,
                }
                if *shutdown_rx.borrow() {
                    break;
                }

                match IntermediateTransport::connect_with_proxy(&state.addr, state.proxy.as_ref()).await {
                    Ok(t) => {
                        backoff_secs = 1;
                        let new_sid: i64 = rand::rng().random();
                        state.session_id.store(new_sid, Ordering::SeqCst);
                        state.seq_state.store(0, Ordering::SeqCst);
                        state.reconnect_count.fetch_add(1, Ordering::Relaxed);
                        state.requeue_pending_rpcs().await;

                        // Re-bind layer on the fresh MTProto session if api_id is configured.
                        let api_id = state.api_id.load(Ordering::Relaxed);
                        if api_id > 0 {
                            let init_state = Arc::clone(&state);
                            tokio::spawn(async move {
                                let payload = build_init_connection_payload(
                                    api_id,
                                    functions::help::GetConfig {}.to_bytes(),
                                );
                                let _ = send_and_await(
                                    &init_state,
                                    payload,
                                    true,
                                    Duration::from_secs(15),
                                )
                                .await;
                            });
                        }
                        t
                    }
                    Err(_) => {
                        backoff_secs = (backoff_secs * 2).min(30);
                        continue;
                    }
                }
            }
        };

        let (mut reader, mut writer) = transport.split();

        tokio::select! {
            _ = reader_loop(&mut reader, &state) => {}
            _ = writer_loop(&mut writer, &mut out_rx, &state) => {}
            _ = heartbeat_loop(&state) => {}
            _ = shutdown_rx.changed() => {
                break;
            }
        }
    }
}

async fn heartbeat_loop(state: &Arc<SharedState>) {
    loop {
        tokio::time::sleep(HEARTBEAT_INTERVAL).await;

        let ping_id: i64 = rand::rng().random();
        let mut w = TlWriter::new();
        w.write_u32(PING_DELAY_DISCONNECT);
        w.write_i64(ping_id);
        w.write_i32(HEARTBEAT_DISCONNECT_DELAY);

        if send_and_await(state, w.into_bytes(), false, HEARTBEAT_TIMEOUT)
            .await
            .is_err()
        {
            return;
        }
    }
}

async fn writer_loop(
    writer: &mut TransportWriter,
    rx: &mut mpsc::Receiver<OutboundFrame>,
    state: &Arc<SharedState>,
) {
    while let Some(first) = rx.recv().await {
        let mut batch = vec![first];
        let mut total_bytes = batch[0].payload.len();

        while batch.len() < MAX_CONTAINER_ITEMS && total_bytes < MAX_CONTAINER_BYTES {
            match rx.try_recv() {
                Ok(next) => {
                    total_bytes += next.payload.len();
                    batch.push(next);
                }
                Err(_) => break,
            }
        }

        let (msg_id, seq_no, body) = if batch.len() == 1 {
            let single = batch.pop().unwrap();
            (single.msg_id, single.seq_no, single.payload)
        } else {
            let container = pack_msg_container(&batch);
            (state.next_msg_id(), state.next_seq_no(false), container)
        };

        let salt = state.salt.load(Ordering::SeqCst);
        let session_id = state.session_id.load(Ordering::SeqCst);
        let encrypted = match state
            .auth_key
            .encrypt_message(salt, session_id, msg_id, seq_no, &body)
        {
            Ok(pkt) => pkt,
            Err(_) => continue,
        };

        if writer.send(&encrypted).await.is_err() {
            return;
        }
    }
}

async fn reader_loop(reader: &mut TransportReader, state: &Arc<SharedState>) {
    loop {
        let packet = match reader.recv().await {
            Ok(pkt) => pkt,
            Err(_) => return,
        };

        let dec = match state.auth_key.decrypt_message(&packet) {
            Ok(m) => m,
            Err(_) => continue,
        };

        let mut ack_ids = Vec::new();
        if (dec.seq_no & 1) == 1 {
            ack_ids.push(dec.msg_id);
        }

        handle_payload(&dec.payload, dec.msg_id, state, &mut ack_ids).await;

        if !ack_ids.is_empty() {
            let mut ack = TlWriter::new();
            ack.write_u32(MSGS_ACK);
            ack.write_vec_i64(&ack_ids);
            let _ = state
                .out_tx
                .try_send(OutboundFrame {
                    msg_id: state.next_msg_id(),
                    seq_no: state.next_seq_no(false),
                    payload: ack.into_bytes(),
                });
        }
    }
}

const MAX_DECOMPRESSED_BYTES: usize = 32 * 1024 * 1024;
const MAX_PAYLOAD_DEPTH: usize = 16;
const MAX_INCOMING_CONTAINER_ITEMS: usize = 4096;

fn gunzip(data: &[u8]) -> Result<Vec<u8>, String> {
    let decoder = GzDecoder::new(data);
    let mut limited = decoder.take((MAX_DECOMPRESSED_BYTES as u64) + 1);
    let mut out = Vec::new();
    limited
        .read_to_end(&mut out)
        .map_err(|e| format!("failed to decompress gzip_packed payload: {e}"))?;
    if out.len() > MAX_DECOMPRESSED_BYTES {
        return Err(format!(
            "gzip_packed payload exceeds maximum decompressed size ({MAX_DECOMPRESSED_BYTES} bytes)"
        ));
    }
    Ok(out)
}

async fn retry_pending_rpc(state: &Arc<SharedState>, failed_msg_id: i64) {
    let retry = state.pending.lock().await.remove(&failed_msg_id);
    if let Some(rpc) = retry {
        let new_msg_id = state.next_msg_id();
        let new_seq_no = state.next_seq_no(rpc.content_related);
        let payload_clone = rpc.payload.clone();
        state.pending.lock().await.insert(new_msg_id, rpc);
        let _ = state.out_tx.try_send(OutboundFrame {
            msg_id: new_msg_id,
            seq_no: new_seq_no,
            payload: payload_clone,
        });
    }
}

async fn handle_payload(
    payload: &[u8],
    outer_msg_id: i64,
    state: &Arc<SharedState>,
    ack_ids: &mut Vec<i64>,
) {
    let mut stack: Vec<(Vec<u8>, i64, usize)> = vec![(payload.to_vec(), outer_msg_id, 0)];

    while let Some((buf, current_msg_id, depth)) = stack.pop() {
        if depth >= MAX_PAYLOAD_DEPTH {
            continue;
        }
        let mut r = TlReader::new(&buf);
        let Ok(cid) = r.read_u32() else {
            continue;
        };

        match cid {
            MSG_CONTAINER => {
                let Ok(count) = r.read_i32() else { continue };
                if count < 0 {
                    continue;
                }
                let count = count as usize;
                let max_possible = r.remaining().len() / 16;
                if count > MAX_INCOMING_CONTAINER_ITEMS || count > max_possible {
                    continue;
                }
                let mut items = Vec::with_capacity(count);
                for _ in 0..count {
                    let Ok(inner_msg_id) = r.read_i64() else { break };
                    let Ok(inner_seq_no) = r.read_i32() else { break };
                    let Ok(inner_len) = r.read_i32() else { break };
                    if inner_len < 0 {
                        break;
                    }
                    let Ok(body) = r.read_exact(inner_len as usize) else {
                        break;
                    };
                    if (inner_seq_no & 1) == 1 {
                        ack_ids.push(inner_msg_id);
                    }
                    items.push((body.to_vec(), inner_msg_id, depth + 1));
                }
                for item in items.into_iter().rev() {
                    stack.push(item);
                }
            }
            GZIP_PACKED => {
                if let Ok(compressed) = r.read_bytes()
                    && let Ok(decompressed) = gunzip(&compressed)
                {
                    stack.push((decompressed, current_msg_id, depth + 1));
                }
            }
            NEW_SESSION_CREATED => {
                if let (Ok(_first_msg_id), Ok(_unique_id), Ok(server_salt)) =
                    (r.read_i64(), r.read_i64(), r.read_i64())
                {
                    state.update_salt(server_salt).await;
                }
            }
            BAD_SERVER_SALT => {
                if let (Ok(bad_msg_id), Ok(_bad_seqno), Ok(_err_code), Ok(new_salt)) =
                    (r.read_i64(), r.read_i32(), r.read_i32(), r.read_i64())
                {
                    state.update_salt(new_salt).await;
                    retry_pending_rpc(state, bad_msg_id).await;
                }
            }
            BAD_MSG_NOTIFICATION => {
                if let (Ok(bad_msg_id), Ok(_bad_seqno), Ok(err_code)) =
                    (r.read_i64(), r.read_i32(), r.read_i32())
                {
                    if err_code == 16 || err_code == 17 {
                        state.sync_time_from_server_msg_id(current_msg_id).await;
                        retry_pending_rpc(state, bad_msg_id).await;
                    } else if let Some(rpc) = state.pending.lock().await.remove(&bad_msg_id) {
                        let _ = rpc.reply_tx.send(Err(format!(
                            "MTProto bad_msg_notification: error_code={err_code}"
                        )));
                    }
                }
            }
            PONG => {
                if let Ok(req_msg_id) = r.read_i64()
                    && let Some(rpc) = state.pending.lock().await.remove(&req_msg_id)
                {
                    let _ = rpc.reply_tx.send(Ok(buf));
                }
            }
            RPC_RESULT => {
                if let Ok(req_msg_id) = r.read_i64() {
                    let mut result_body = r.remaining().to_vec();

                    if result_body.len() >= 4 {
                        let inner_cid = u32::from_le_bytes(result_body[0..4].try_into().unwrap());
                        if inner_cid == GZIP_PACKED {
                            let mut gr = TlReader::new(&result_body[4..]);
                            if let Ok(compressed) = gr.read_bytes()
                                && let Ok(decompressed) = gunzip(&compressed)
                            {
                                result_body = decompressed;
                            }
                        }
                    }

                    if let Some(rpc) = state.pending.lock().await.remove(&req_msg_id) {
                        if result_body.len() >= 4
                            && u32::from_le_bytes(result_body[0..4].try_into().unwrap())
                                == RPC_ERROR
                        {
                            let mut er = TlReader::new(&result_body[4..]);
                            let code = er.read_i32().unwrap_or(0);
                            let msg = er.read_string().unwrap_or_else(|_| "UNKNOWN".to_string());
                            let info = RpcErrorInfo::parse(code, msg);
                            let _ = rpc.reply_tx.send(Err(format!(
                                "Telegram RPC Error {}: {}",
                                info.code, info.message
                            )));
                        } else {
                            let _ = rpc.reply_tx.send(Ok(result_body));
                        }
                    }
                }
            }
            UPDATES_TOO_LONG
            | UPDATE_SHORT_MESSAGE
            | UPDATE_SHORT_CHAT_MESSAGE
            | UPDATE_SHORT
            | UPDATES_COMBINED
            | UPDATES
            | UPDATE_SHORT_SENT_MESSAGE => {
                let _ = state.updates_tx.send(buf);
            }
            MSGS_ACK => {}
            _ => {}
        }
    }
}
