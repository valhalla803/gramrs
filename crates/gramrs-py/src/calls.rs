//! `gramrs.calls` — 100% Pure-Rust Group Voice Chat Engine (Phase 1: Audio Streaming).
//!
//! Zero OpenSSL, zero C/C++ dependencies, zero external `ffmpeg` required for audio:
//! - WebRTC (ICE + DTLS 1.2 + SRTP + RTP): `str0m` with `rust-crypto` (`dimpl` + `RustCrypto`)
//! - Audio decoding (MP3, WAV, OGG/Vorbis, FLAC, AAC/M4A): `symphonia`
//! - Opus encoding (48 kHz stereo, 20 ms frames): `opus-rs` (pure Rust RFC 6716)
//! - Jitter-free streaming: 2-second bounded Rust ring buffer + exact 20 ms Tokio RTP pacer

use std::collections::HashMap;
use std::fs::File;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gramrs_mtproto::{GroupCallRef, TelegramClient};
use opus_rs::{Application, Bandwidth, OpusEncoder, Signal};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use serde_json::Value as JsonValue;
use str0m::ice::IceCreds;
use str0m::media::{MediaKind, Mid, Pt};
use str0m::net::{Protocol, Receive};
use str0m::rtp::{RtpWrite, Ssrc};
use str0m::{Candidate, Event, Input, Output, Rtc};
use rubato::{FftFixedIn, Resampler};
use symphonia::core::audio::{Channels, SampleBuffer};
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, oneshot};

use crate::errors::to_py_err;
use crate::types::extract_peer_ref;

const OPUS_SAMPLE_RATE: usize = 48_000;
const OPUS_CHANNELS: usize = 2;
const OPUS_FRAME_SAMPLES: usize = 960; // 20 ms @ 48 kHz per channel
const OPUS_SILENCE_FRAME: [u8; 3] = [0xF8, 0xFF, 0xFE];

fn calls_debug_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("GRAMRS_CALLS_DEBUG")
            .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
            .unwrap_or(false)
    })
}

macro_rules! calls_debug {
    ($($arg:tt)*) => {
        if calls_debug_enabled() {
            eprintln!($($arg)*);
        }
    };
}
const DEFAULT_OPUS_BITRATE: i32 = 128_000;
const RING_BUFFER_FRAMES: usize = 100; // 2.0 seconds of pre-buffered 20 ms Opus frames

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlaybackState {
    Connecting,
    Idle,
    Playing,
    Paused,
}

impl PlaybackState {
    fn as_str(&self) -> &'static str {
        match self {
            PlaybackState::Connecting => "connecting",
            PlaybackState::Idle => "idle",
            PlaybackState::Playing => "playing",
            PlaybackState::Paused => "paused",
        }
    }
}

enum CallCommand {
    Play {
        path: PathBuf,
        bitrate: i32,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Pause,
    Resume,
    Stop,
    Leave,
}

#[derive(Clone)]
struct SharedCallState {
    chat_id: i64,
    call_ref: GroupCallRef,
    ssrc: i32,
    state: PlaybackState,
    current_file: Option<String>,
    bitrate: i32,
    is_connected: bool,
}

struct ActiveCallHandle {
    cmd_tx: mpsc::UnboundedSender<CallCommand>,
    shared: Arc<Mutex<SharedCallState>>,
}

/// Process-local registry of active group voice chats owned by a `Client`.
#[derive(Default)]
pub struct CallRegistry {
    calls: Mutex<HashMap<i64, ActiveCallHandle>>,
}

impl CallRegistry {
    pub fn new() -> Self {
        Self {
            calls: Mutex::new(HashMap::new()),
        }
    }

    fn get_handle(&self, chat_id: i64) -> Option<(mpsc::UnboundedSender<CallCommand>, Arc<Mutex<SharedCallState>>)> {
        let guard = self.calls.lock().ok()?;
        guard
            .get(&chat_id)
            .map(|h| (h.cmd_tx.clone(), Arc::clone(&h.shared)))
    }

    fn snapshot(&self, chat_id: i64) -> Option<CallInfo> {
        let guard = self.calls.lock().ok()?;
        let h = guard.get(&chat_id)?;
        let st = h.shared.lock().ok()?;
        Some(CallInfo::from_state(&st))
    }

    fn snapshot_all(&self) -> Vec<CallInfo> {
        let Ok(guard) = self.calls.lock() else {
            return Vec::new();
        };
        guard
            .values()
            .filter_map(|h| h.shared.lock().ok().map(|st| CallInfo::from_state(&st)))
            .collect()
    }
}

/// Snapshot of an active group voice chat session.
#[pyclass(from_py_object, name = "CallInfo", module = "gramrs.calls")]
#[derive(Clone)]
pub struct CallInfo {
    #[pyo3(get)]
    pub chat_id: i64,
    #[pyo3(get)]
    pub call_id: i64,
    #[pyo3(get)]
    pub ssrc: i32,
    #[pyo3(get)]
    pub state: String,
    #[pyo3(get)]
    pub current_file: Option<String>,
    #[pyo3(get)]
    pub bitrate: i32,
    #[pyo3(get)]
    pub is_connected: bool,
}

impl CallInfo {
    fn from_state(st: &SharedCallState) -> Self {
        Self {
            chat_id: st.chat_id,
            call_id: st.call_ref.id,
            ssrc: st.ssrc,
            state: st.state.as_str().to_string(),
            current_file: st.current_file.clone(),
            bitrate: st.bitrate,
            is_connected: st.is_connected,
        }
    }
}

#[pymethods]
impl CallInfo {
    fn __repr__(&self) -> String {
        format!(
            "CallInfo(chat_id={}, call_id={}, state={:?}, connected={}, file={:?})",
            self.chat_id, self.call_id, self.state, self.is_connected, self.current_file
        )
    }
}

/// Pure-Rust Group Voice Chat manager exposed as `app.calls`.
#[pyclass(from_py_object, name = "CallManager", module = "gramrs.calls")]
#[derive(Clone)]
pub struct CallManager {
    pub(crate) client: Arc<TelegramClient>,
    pub(crate) registry: Arc<CallRegistry>,
}

#[pymethods]
impl CallManager {
    /// Joins the active group voice chat in `chat_id` without starting playback yet.
    ///
    /// Note: Telegram only allows user accounts (not bots) to join group voice chats.
    /// Creates a new group voice chat in `chat_id` (requires admin privileges).
    #[pyo3(signature = (chat_id, title=None))]
    pub fn create<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        title: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let client = Arc::clone(&self.client);
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (_, call_ref) = client
                .create_group_call(&peer, title)
                .await
                .map_err(to_py_err)?;
            Ok(call_ref.id)
        })
    }

    #[pyo3(signature = (chat_id, muted=false, invite_hash=None, auto_create=true, title=None))]
    pub fn join<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        muted: bool,
        invite_hash: Option<String>,
        auto_create: bool,
        title: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let client = Arc::clone(&self.client);
        let registry = Arc::clone(&self.registry);

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let info = join_call_inner(client, registry, peer, muted, invite_hash, auto_create, title)
                .await
                .map_err(PyRuntimeError::new_err)?;
            Ok(info)
        })
    }

    /// Plays a local audio file (MP3, WAV, OGG/Vorbis, FLAC, AAC/M4A) in `chat_id`'s voice chat.
    ///
    /// Automatically joins the voice chat if not already connected, or seamlessly switches
    /// the playing track if already in the call. Zero external `ffmpeg` required.
    #[pyo3(signature = (chat_id, path, bitrate=DEFAULT_OPUS_BITRATE, invite_hash=None, auto_create=true, title=None))]
    pub fn play<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
        path: String,
        bitrate: i32,
        invite_hash: Option<String>,
        auto_create: bool,
        title: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if !(6_000..=510_000).contains(&bitrate) {
            return Err(PyValueError::new_err(
                "bitrate must be between 6000 and 510000 bps",
            ));
        }
        let file_path = PathBuf::from(&path);
        if !file_path.is_file() {
            return Err(PyValueError::new_err(format!(
                "Audio file not found: {path}"
            )));
        }

        let peer = extract_peer_ref(chat_id)?;
        let client = Arc::clone(&self.client);
        let registry = Arc::clone(&self.registry);

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (canonical_id, call_ref) = client
                .get_or_create_group_call(&peer, auto_create, title)
                .await
                .map_err(to_py_err)?;

            let existing = registry.get_handle(canonical_id);
            let cmd_tx = match existing {
                Some((tx, _)) => tx,
                None => {
                    let _ = join_call_with_ref(
                        Arc::clone(&client),
                        Arc::clone(&registry),
                        canonical_id,
                        call_ref,
                        false,
                        invite_hash,
                    )
                    .await
                    .map_err(PyRuntimeError::new_err)?;
                    registry
                        .get_handle(canonical_id)
                        .map(|(tx, _)| tx)
                        .ok_or_else(|| {
                            PyRuntimeError::new_err("Call session exited unexpectedly after join")
                        })?
                }
            };

            let (reply_tx, reply_rx) = oneshot::channel();
            cmd_tx
                .send(CallCommand::Play {
                    path: file_path,
                    bitrate,
                    reply: reply_tx,
                })
                .map_err(|_| PyRuntimeError::new_err("Call session is no longer active"))?;

            match reply_rx.await {
                Ok(Ok(())) => {}
                Ok(Err(e)) => return Err(PyRuntimeError::new_err(e)),
                Err(_) => {
                    return Err(PyRuntimeError::new_err(
                        "Call session terminated while starting playback",
                    ))
                }
            }

            // Ensure our mic state is unmuted in Telegram when starting playback.
            let _ = client.set_group_call_muted(call_ref, false).await;

            registry
                .snapshot(canonical_id)
                .ok_or_else(|| PyRuntimeError::new_err("Call session ended"))
        })
    }

    /// Pauses audio playback in `chat_id` while staying connected to the voice chat.
    pub fn pause<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let client = Arc::clone(&self.client);
        let registry = Arc::clone(&self.registry);

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (canonical_id, call_ref) = resolve_active_chat(&client, &registry, &peer).await?;
            if let Some((tx, _)) = registry.get_handle(canonical_id) {
                let _ = tx.send(CallCommand::Pause);
                let _ = client.set_group_call_muted(call_ref, true).await;
                Ok(())
            } else {
                Err(PyRuntimeError::new_err("Not connected to a call in this chat"))
            }
        })
    }

    /// Resumes paused audio playback in `chat_id`.
    pub fn resume<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let client = Arc::clone(&self.client);
        let registry = Arc::clone(&self.registry);

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (canonical_id, call_ref) = resolve_active_chat(&client, &registry, &peer).await?;
            if let Some((tx, _)) = registry.get_handle(canonical_id) {
                let _ = tx.send(CallCommand::Resume);
                let _ = client.set_group_call_muted(call_ref, false).await;
                Ok(())
            } else {
                Err(PyRuntimeError::new_err("Not connected to a call in this chat"))
            }
        })
    }

    /// Stops current audio playback in `chat_id` while remaining in the voice chat.
    pub fn stop<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let client = Arc::clone(&self.client);
        let registry = Arc::clone(&self.registry);

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (canonical_id, call_ref) = resolve_active_chat(&client, &registry, &peer).await?;
            if let Some((tx, _)) = registry.get_handle(canonical_id) {
                let _ = tx.send(CallCommand::Stop);
                let _ = client.set_group_call_muted(call_ref, true).await;
                Ok(())
            } else {
                Err(PyRuntimeError::new_err("Not connected to a call in this chat"))
            }
        })
    }

    /// Leaves the group voice chat in `chat_id` and releases all WebRTC/audio resources.
    pub fn leave<'py>(
        &self,
        py: Python<'py>,
        chat_id: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let peer = extract_peer_ref(chat_id)?;
        let client = Arc::clone(&self.client);
        let registry = Arc::clone(&self.registry);

        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let (canonical_id, call_ref) = resolve_active_chat(&client, &registry, &peer).await?;
            let removed = {
                let mut guard = registry
                    .calls
                    .lock()
                    .map_err(|_| PyRuntimeError::new_err("CallRegistry lock poisoned"))?;
                guard.remove(&canonical_id)
            };
            if let Some(handle) = removed {
                let ssrc = handle.shared.lock().map(|s| s.ssrc).unwrap_or(0);
                let _ = handle.cmd_tx.send(CallCommand::Leave);
                let _ = client.leave_group_call_signaling(call_ref, ssrc).await;
                Ok(())
            } else {
                Err(PyRuntimeError::new_err("Not connected to a call in this chat"))
            }
        })
    }

    /// Returns a list of all active voice chat sessions managed by this client.
    pub fn active_calls(&self) -> Vec<CallInfo> {
        self.registry.snapshot_all()
    }

    /// Returns the active `CallInfo` for a numeric `chat_id`, or `None`.
    pub fn get_call(&self, chat_id: i64) -> Option<CallInfo> {
        self.registry.snapshot(chat_id)
    }

    fn __repr__(&self) -> String {
        let count = self.registry.snapshot_all().len();
        format!("CallManager(active_calls={count})")
    }
}

// ============================================================================
// Core Signaling + Pure-Rust WebRTC (`str0m`) Transport Engine
// ============================================================================

async fn resolve_active_chat(
    client: &Arc<TelegramClient>,
    registry: &Arc<CallRegistry>,
    peer: &gramrs_mtproto::PeerRef,
) -> PyResult<(i64, GroupCallRef)> {
    // Fast path: if numeric ID is already in registry, avoid an extra MTProto round-trip.
    if let gramrs_mtproto::PeerRef::Id(id) = peer {
        if let Some((_, shared)) = registry.get_handle(*id) {
            if let Ok(st) = shared.lock() {
                return Ok((st.chat_id, st.call_ref));
            }
        }
    }
    client
        .get_group_call_for_peer(peer)
        .await
        .map_err(to_py_err)
}

async fn join_call_inner(
    client: Arc<TelegramClient>,
    registry: Arc<CallRegistry>,
    peer: gramrs_mtproto::PeerRef,
    muted: bool,
    invite_hash: Option<String>,
    auto_create: bool,
    title: Option<String>,
) -> Result<CallInfo, String> {
    let (canonical_id, call_ref) = client
        .get_or_create_group_call(&peer, auto_create, title)
        .await
        .map_err(|e| format!("{e}"))?;

    if let Some(existing) = registry.snapshot(canonical_id) {
        return Ok(existing);
    }

    join_call_with_ref(client, registry, canonical_id, call_ref, muted, invite_hash).await
}

async fn join_call_with_ref(
    client: Arc<TelegramClient>,
    registry: Arc<CallRegistry>,
    chat_id: i64,
    call_ref: GroupCallRef,
    muted: bool,
    invite_hash: Option<String>,
) -> Result<CallInfo, String> {
    // 1. Bind local UDP socket and discover outbound interface IP for ICE host candidate.
    let socket = UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0))
        .await
        .map_err(|e| format!("Failed to bind UDP socket: {e}"))?;
    let local_port = socket
        .local_addr()
        .map_err(|e| format!("Failed to read UDP local_addr: {e}"))?
        .port();
    let local_ip = detect_local_ipv4().unwrap_or(Ipv4Addr::LOCALHOST);
    let local_addr = SocketAddr::new(IpAddr::V4(local_ip), local_port);

    // 2. Initialize pure-Rust str0m Rtc instance in RTP mode (uses str0m-rust-crypto).
    let now = Instant::now();
    let mut rtc = Rtc::builder()
        .set_rtp_mode(true)
        .set_dtls_version(str0m::config::DtlsVersion::Dtls12)
        .build(now);

    let local_cand = Candidate::host(local_addr, "udp")
        .map_err(|e| format!("Failed to create local ICE candidate: {e}"))?;
    rtc.add_local_candidate(local_cand);

    let local_creds = rtc.direct_api().local_ice_credentials();
    let local_fp_str = rtc.direct_api().local_dtls_fingerprint().to_string();
    let (fp_hash, fp_value) = parse_sdp_fingerprint_string(&local_fp_str)?;

    // Generate a random non-zero positive 32-bit SSRC (Telegram requires signed int32 != 0).
    let ssrc_i32 = generate_random_ssrc();

    // 3. Build Telegram's DataJSON join payload and call phone.joinGroupCall.
    let join_payload = serde_json::json!({
        "ufrag": local_creds.ufrag,
        "pwd": local_creds.pass,
        "fingerprints": [
            {
                "hash": fp_hash,
                "setup": "passive",
                "fingerprint": fp_value
            }
        ],
        "ssrc": ssrc_i32
    });

    let remote_json_str = client
        .join_group_call_signaling(call_ref, join_payload.to_string(), muted, invite_hash, None)
        .await
        .map_err(|e| format!("phone.joinGroupCall failed: {e}"))?;

    // 4. Parse Telegram's UpdateGroupCallConnection transport & audio parameters.
    calls_debug!("[gramrs.calls] local_addr={local_addr} ssrc={ssrc_i32} remote_json={remote_json_str}");
    let remote_cfg = parse_telegram_connection_json(&remote_json_str)?;
    calls_debug!("[gramrs.calls] parsed opus_pt={} candidates={:?}", remote_cfg.opus_pt, remote_cfg.candidates);

    rtc.direct_api().set_remote_ice_credentials(IceCreds {
        ufrag: remote_cfg.ufrag,
        pass: remote_cfg.pwd,
    });
    let remote_fp = remote_cfg
        .fingerprint_sdp
        .parse()
        .map_err(|e| format!("Failed to parse remote DTLS fingerprint: {e:?}"))?;
    rtc.direct_api().set_remote_fingerprint(remote_fp);

    let mut added_candidates = 0usize;
    for cand_addr in remote_cfg.candidates {
        // Match our IPv4 socket family.
        if cand_addr.is_ipv4() {
            if let Ok(cand) = Candidate::host(cand_addr, "udp") {
                rtc.add_remote_candidate(cand);
                added_candidates += 1;
            }
        }
    }
    if added_candidates == 0 {
        return Err("Telegram returned no usable IPv4 UDP candidates for this group call".to_string());
    }

    let we_are_active = !remote_cfg.remote_is_active;
    calls_debug!("[gramrs.calls] DTLS role: we_are_active={we_are_active} (telegram_active={})", remote_cfg.remote_is_active);
    rtc.direct_api().set_ice_controlling(we_are_active);
    rtc.direct_api()
        .start_dtls(we_are_active)
        .map_err(|e| format!("Failed to start DTLS handshake: {e}"))?;

    // Declare our outbound audio track with the exact SSRC we advertised to Telegram.
    let mid: Mid = "0".into();
    let ssrc: Ssrc = (ssrc_i32 as u32).into();
    rtc.direct_api().declare_media(mid, MediaKind::Audio);
    rtc.direct_api().declare_stream_tx(ssrc, None, mid, None);

    // 5. Register call state and spawn the background Tokio WebRTC + 20ms RTP pacer task.
    let shared = Arc::new(Mutex::new(SharedCallState {
        chat_id,
        call_ref,
        ssrc: ssrc_i32,
        state: PlaybackState::Connecting,
        current_file: None,
        bitrate: DEFAULT_OPUS_BITRATE,
        is_connected: false,
    }));

    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
    let info = {
        let st = shared.lock().map_err(|_| "State lock poisoned")?;
        CallInfo::from_state(&st)
    };

    {
        let mut guard = registry.calls.lock().map_err(|_| "Registry lock poisoned")?;
        guard.insert(
            chat_id,
            ActiveCallHandle {
                cmd_tx,
                shared: Arc::clone(&shared),
            },
        );
    }

    let opus_pt = Pt::new_with_value(remote_cfg.opus_pt);
    let registry_bg = Arc::clone(&registry);
    let shared_bg = Arc::clone(&shared);

    tokio::spawn(async move {
        run_webrtc_call_loop(
            rtc,
            socket,
            local_addr,
            ssrc,
            opus_pt,
            cmd_rx,
            shared_bg,
        )
        .await;
        if let Ok(mut guard) = registry_bg.calls.lock() {
            guard.remove(&chat_id);
        }
    });

    Ok(info)
}

async fn run_webrtc_call_loop(
    mut rtc: Rtc,
    socket: UdpSocket,
    local_addr: SocketAddr,
    ssrc: Ssrc,
    opus_pt: Pt,
    mut cmd_rx: mpsc::UnboundedReceiver<CallCommand>,
    shared: Arc<Mutex<SharedCallState>>,
) {
    let mut udp_buf = vec![0u8; 4096];
    let mut seq_no: u64 = 1;
    let mut rtp_ts: u32 = 0;

    let mut frame_rx: Option<mpsc::Receiver<Vec<u8>>> = None;
    let mut decoder_abort: Option<tokio::task::JoinHandle<()>> = None;
    let mut state = PlaybackState::Connecting;
    let mut connected = false;
    let mut rx_udp_count: u64 = 0;
    let mut tx_rtp_count: u64 = 0;

    let mut pacer = tokio::time::interval(Duration::from_millis(20));
    pacer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        // Drain all str0m outputs (transmits, events, next timeout).
        let timeout_at = match drain_str0m_outputs(&mut rtc, &socket, &shared, &mut connected, &mut state).await {
            Ok(Some(t)) => t,
            Ok(None) => {
                calls_debug!("[gramrs.calls] loop exit: rtc.is_alive() == false");
                break;
            }
            Err(e) => {
                eprintln!("[gramrs.calls] loop exit error: {e}");
                break;
            }
        };

        let now_check = Instant::now();
        if now_check >= timeout_at {
            let _ = rtc.handle_input(Input::Timeout(now_check));
            continue;
        }
        let sleep_dur = timeout_at.saturating_duration_since(now_check);

        tokio::select! {
            // 1. Incoming UDP packet (STUN / DTLS / SRTCP)
            recv_res = socket.recv_from(&mut udp_buf) => {
                if let Ok((n, src)) = recv_res {
                    rx_udp_count += 1;
                    if calls_debug_enabled() && rx_udp_count <= 5 {
                        let hdr: Vec<String> = udp_buf[..n.min(16)].iter().map(|b| format!("{b:02x}")).collect();
                        eprintln!("[gramrs.calls] UDP RX #{rx_udp_count}: {n} bytes from {src} hex={}", hdr.join(" "));
                    }
                    let now = Instant::now();
                    match Receive::new(Protocol::Udp, src, local_addr, &udp_buf[..n]) {
                        Ok(receive) => {
                            if let Err(e) = rtc.handle_input(Input::Receive(now, receive)) {
                                calls_debug!("[gramrs.calls] handle_input err: {e}");
                            }
                        }
                        Err(e) => calls_debug!("[gramrs.calls] Receive::new err: {e}"),
                    }
                }
            }

            // 2. Exact 20 ms RTP Opus Pacer (zero Python GIL jitter!)
            _ = pacer.tick(), if connected => {
                if connected {
                    let now = Instant::now();
                    let packet_to_send: Option<Vec<u8>> = match state {
                        PlaybackState::Playing => {
                            if let Some(ref mut rx) = frame_rx {
                                match rx.try_recv() {
                                    Ok(pkt) => Some(pkt),
                                    Err(mpsc::error::TryRecvError::Empty) => {
                                        // Brief underrun protection: send comfort silence
                                        Some(OPUS_SILENCE_FRAME.to_vec())
                                    }
                                    Err(mpsc::error::TryRecvError::Disconnected) => {
                                        // Track finished cleanly
                                        frame_rx = None;
                                        state = PlaybackState::Idle;
                                        if let Ok(mut st) = shared.lock() {
                                            st.state = PlaybackState::Idle;
                                            st.current_file = None;
                                        }
                                        Some(OPUS_SILENCE_FRAME.to_vec())
                                    }
                                }
                            } else {
                                Some(OPUS_SILENCE_FRAME.to_vec())
                            }
                        }
                        PlaybackState::Paused | PlaybackState::Idle => {
                            // Keep NAT mapping & Telegram speaking slot alive cleanly
                            Some(OPUS_SILENCE_FRAME.to_vec())
                        }
                        PlaybackState::Connecting => None,
                    };

                    if let Some(payload) = packet_to_send {
                        let payload_len = payload.len();
                        if let Some(stream) = rtc.direct_api().stream_tx(&ssrc) {
                            stream.write_rtp(RtpWrite::new(
                                opus_pt,
                                seq_no.into(),
                                rtp_ts,
                                now,
                                payload,
                            ));
                            tx_rtp_count += 1;
                            if tx_rtp_count <= 5 || tx_rtp_count % 250 == 0 {
                                calls_debug!("[gramrs.calls] RTP TX #{tx_rtp_count} state={state:?} len={}", payload_len);
                            }
                            seq_no = seq_no.wrapping_add(1);
                            rtp_ts = rtp_ts.wrapping_add(OPUS_FRAME_SAMPLES as u32);
                        }
                    }
                }
            }

            // 3. str0m internal timer (ICE consent, DTLS retransmit, RTCP)
            _ = tokio::time::sleep(sleep_dur) => {
                let _ = rtc.handle_input(Input::Timeout(Instant::now()));
            }

            // 4. Control commands from Python (`play`, `pause`, `resume`, `stop`, `leave`)
            cmd_opt = cmd_rx.recv() => {
                match cmd_opt {
                    Some(CallCommand::Play { path, bitrate, reply }) => {
                        // Cancel any previous decoder thread cleanly.
                        if let Some(jh) = decoder_abort.take() {
                            jh.abort();
                        }
                        frame_rx = None;

                        match start_audio_decoder_pipeline(path.clone(), bitrate) {
                            Ok((rx, jh)) => {
                                frame_rx = Some(rx);
                                decoder_abort = Some(jh);
                                state = PlaybackState::Playing;
                                if let Ok(mut st) = shared.lock() {
                                    st.state = PlaybackState::Playing;
                                    st.current_file = Some(path.to_string_lossy().into_owned());
                                    st.bitrate = bitrate;
                                }
                                let _ = reply.send(Ok(()));
                            }
                            Err(err) => {
                                let _ = reply.send(Err(err));
                            }
                        }
                    }
                    Some(CallCommand::Pause) => {
                        if state == PlaybackState::Playing {
                            state = PlaybackState::Paused;
                            if let Ok(mut st) = shared.lock() {
                                st.state = PlaybackState::Paused;
                            }
                        }
                    }
                    Some(CallCommand::Resume) => {
                        if state == PlaybackState::Paused && frame_rx.is_some() {
                            state = PlaybackState::Playing;
                            if let Ok(mut st) = shared.lock() {
                                st.state = PlaybackState::Playing;
                            }
                        }
                    }
                    Some(CallCommand::Stop) => {
                        if let Some(jh) = decoder_abort.take() {
                            jh.abort();
                        }
                        frame_rx = None;
                        state = PlaybackState::Idle;
                        if let Ok(mut st) = shared.lock() {
                            st.state = PlaybackState::Idle;
                            st.current_file = None;
                        }
                    }
                    Some(CallCommand::Leave) | None => {
                        if let Some(jh) = decoder_abort.take() {
                            jh.abort();
                        }
                        rtc.disconnect();
                        break;
                    }
                }
            }
        }
    }
}

async fn drain_str0m_outputs(
    rtc: &mut Rtc,
    socket: &UdpSocket,
    shared: &Arc<Mutex<SharedCallState>>,
    connected: &mut bool,
    state: &mut PlaybackState,
) -> Result<Option<Instant>, String> {
    loop {
        if !rtc.is_alive() {
            return Ok(None);
        }
        match rtc.poll_output() {
            Ok(Output::Timeout(t)) => return Ok(Some(t)),
            Ok(Output::Transmit(transmit)) => {
                if calls_debug_enabled() {
                    let first = transmit.contents.first().copied().unwrap_or(0);
                    let kind = match first {
                        0..=3 => "STUN",
                        20..=63 => "DTLS",
                        128..=191 => "RTP/RTCP",
                        _ => "OTHER",
                    };
                    if kind == "DTLS" {
                        eprintln!("[gramrs.calls] UDP TX {kind} ({} bytes) -> {}", transmit.contents.len(), transmit.destination);
                    }
                }
                let _ = socket.send_to(&transmit.contents, transmit.destination).await;
            }
            Ok(Output::Event(ev)) => {
                calls_debug!("[gramrs.calls] str0m event: {ev:?}");
                match ev {
                Event::Connected => {
                    *connected = true;
                    if *state == PlaybackState::Connecting {
                        *state = PlaybackState::Idle;
                    }
                    if let Ok(mut st) = shared.lock() {
                        st.is_connected = true;
                        if st.state == PlaybackState::Connecting {
                            st.state = PlaybackState::Idle;
                        }
                    }
                }
                Event::IceConnectionStateChange(ice_state) => {
                    if format!("{ice_state:?}").contains("Disconnected") {
                        *connected = false;
                        if let Ok(mut st) = shared.lock() {
                            st.is_connected = false;
                        }
                    }
                }
                _ => {}
                }
            },
            Err(e) => return Err(format!("str0m error: {e}")),
        }
    }
}

// ============================================================================
// Pure-Rust Audio Pipeline: Symphonia Decoder -> 48kHz Stereo Resampler -> Opus
// ============================================================================

fn start_audio_decoder_pipeline(
    path: PathBuf,
    bitrate: i32,
) -> Result<(mpsc::Receiver<Vec<u8>>, tokio::task::JoinHandle<()>), String> {
    // Probe file upfront on the calling thread so invalid files fail fast with a clear error.
    let file = File::open(&path).map_err(|e| format!("Cannot open audio file: {e}"))?;
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Unsupported or invalid audio format: {e}"))?;

    let mut format_reader = probed.format;
    let track = format_reader
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| "No playable audio track found in file".to_string())?;

    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(48_000) as usize;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Unsupported audio codec: {e}"))?;

    let mut encoder = OpusEncoder::new(48_000, 2, Application::Audio)
        .map_err(|e| format!("Failed to initialize pure-Rust Opus encoder: {e:?}"))?;
    encoder.bitrate_bps = bitrate as _;
    encoder.set_signal(Signal::Music);
    encoder.set_max_bandwidth(Bandwidth::Fullband);
    encoder.set_dtx(false);

    // 2.0-second bounded ring buffer (100 x 20ms frames) decouples disk I/O from real-time RTP.
    let (tx, rx) = mpsc::channel::<Vec<u8>>(RING_BUFFER_FRAMES);

    // Built up front so an unsupported sample rate fails fast with a clear error.
    let mut resampler = StereoResampler::new(src_rate, OPUS_SAMPLE_RATE)?;

    let handle = tokio::task::spawn_blocking(move || {
        let mut pcm_accum: Vec<f32> = Vec::with_capacity(OPUS_FRAME_SAMPLES * OPUS_CHANNELS * 4);
        let mut opus_out = vec![0u8; 4000];
        let mut sample_buf: Option<SampleBuffer<f32>> = None;

        loop {
            let packet = match format_reader.next_packet() {
                Ok(p) => p,
                Err(SymphoniaError::IoError(ref e))
                    if e.kind() == std::io::ErrorKind::UnexpectedEof =>
                {
                    break;
                }
                Err(_) => break,
            };

            if packet.track_id() != track_id {
                continue;
            }

            let decoded = match decoder.decode(&packet) {
                Ok(d) => d,
                Err(SymphoniaError::DecodeError(_)) => continue, // skip corrupt frame cleanly
                Err(_) => break,
            };

            let spec = *decoded.spec();
            let channels = spec.channels.count().max(1);
            let duration = decoded.capacity() as u64;

            let sbuf = sample_buf.get_or_insert_with(|| SampleBuffer::<f32>::new(duration, spec));
            if sbuf.capacity() < decoded.capacity() {
                *sbuf = SampleBuffer::<f32>::new(duration, spec);
            }
            sbuf.copy_interleaved_ref(decoded);

            // Convert arbitrary channel layout to interleaved stereo f32 and resample to 48 kHz.
            let samples = sbuf.samples();
            let stereo_in = to_interleaved_stereo(samples, channels, spec.channels);
            resampler.process(&stereo_in, &mut pcm_accum);

            // Slice exact 20 ms frames (960 stereo frames = 1920 f32 samples) and Opus-encode.
            let frame_len = OPUS_FRAME_SAMPLES * OPUS_CHANNELS;
            while pcm_accum.len() >= frame_len {
                let frame = &pcm_accum[..frame_len];
                if let Ok(encoded_len) = encoder.encode(frame, OPUS_FRAME_SAMPLES, &mut opus_out) {
                    if tx.blocking_send(opus_out[..encoded_len].to_vec()).is_err() {
                        return; // Call stopped or left
                    }
                }
                pcm_accum.drain(..frame_len);
            }
        }

        // Drain the resampler's internal buffer (its last partial chunk + filter delay),
        // encode every full frame, then pad the final partial frame with silence.
        resampler.finish(&mut pcm_accum);
        let frame_len = OPUS_FRAME_SAMPLES * OPUS_CHANNELS;
        while pcm_accum.len() >= frame_len {
            if let Ok(encoded_len) = encoder.encode(&pcm_accum[..frame_len], OPUS_FRAME_SAMPLES, &mut opus_out) {
                if tx.blocking_send(opus_out[..encoded_len].to_vec()).is_err() {
                    return;
                }
            }
            pcm_accum.drain(..frame_len);
        }
        if !pcm_accum.is_empty() {
            pcm_accum.resize(frame_len, 0.0f32);
            if let Ok(encoded_len) = encoder.encode(&pcm_accum, OPUS_FRAME_SAMPLES, &mut opus_out) {
                let _ = tx.blocking_send(opus_out[..encoded_len].to_vec());
            }
        }
    });

    Ok((rx, handle))
}

/// Converts mono, stereo, or multi-channel interleaved `f32` audio into interleaved stereo `f32`.
///
/// More than two channels are downmixed by speaker position (ITU-R BS.775 style), not truncated:
/// `L = FL + 0.707·FC + 0.707·(SL|RL)`, `R` likewise, LFE dropped, unknown positions spread
/// equally to both sides. Coefficients are normalised so full-scale input in every channel cannot
/// exceed 1.0 — the same rule as FFmpeg's default `-ac 2` downmix. Taking only the first two
/// channels (the previous behaviour) silently dropped the centre channel, i.e. film dialogue.
fn to_interleaved_stereo(samples: &[f32], channels: usize, layout: Channels) -> Vec<f32> {
    if channels == 2 {
        return samples.to_vec();
    }
    if channels == 1 {
        let mut out = Vec::with_capacity(samples.len() * 2);
        for &s in samples {
            out.push(s);
            out.push(s);
        }
        return out;
    }

    let (wl, wr) = downmix_weights(channels, layout);
    let frames = samples.len() / channels;
    let mut out = Vec::with_capacity(frames * 2);
    for frame in samples.chunks_exact(channels) {
        out.push(frame.iter().zip(&wl).map(|(s, w)| s * w).sum());
        out.push(frame.iter().zip(&wr).map(|(s, w)| s * w).sum());
    }
    out
}

/// Per-channel (left, right) weights for a stereo downmix, normalised to avoid clipping.
fn downmix_weights(channels: usize, layout: Channels) -> (Vec<f32>, Vec<f32>) {
    const MINUS_3DB: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let positions: Vec<Channels> = layout.iter().collect();
    let mut wl = vec![0.0f32; channels];
    let mut wr = vec![0.0f32; channels];
    for i in 0..channels {
        // A stream may report more channels than its layout names; treat extras as unknown.
        let pos = positions.get(i).copied().unwrap_or(Channels::empty());
        if pos == Channels::FRONT_LEFT {
            wl[i] = 1.0;
        } else if pos == Channels::FRONT_RIGHT {
            wr[i] = 1.0;
        } else if pos == Channels::FRONT_CENTRE {
            wl[i] = MINUS_3DB;
            wr[i] = MINUS_3DB;
        } else if pos == Channels::SIDE_LEFT || pos == Channels::REAR_LEFT || pos == Channels::FRONT_LEFT_WIDE {
            wl[i] = MINUS_3DB;
        } else if pos == Channels::SIDE_RIGHT || pos == Channels::REAR_RIGHT || pos == Channels::FRONT_RIGHT_WIDE {
            wr[i] = MINUS_3DB;
        } else if pos == Channels::LFE1 {
            // Dropped: stereo playback has no subwoofer channel.
        } else {
            wl[i] = 0.5;
            wr[i] = 0.5;
        }
    }
    let norm = wl.iter().sum::<f32>().max(wr.iter().sum::<f32>()).max(1.0);
    wl.iter_mut().for_each(|w| *w /= norm);
    wr.iter_mut().for_each(|w| *w /= norm);
    (wl, wr)
}

/// Band-limited stereo resampler to 48 kHz (`rubato` FFT resampler), plus a fixed headroom trim.
///
/// Replaces a 4-point Catmull-Rom interpolator that had no anti-aliasing filter: measured on a
/// 44.1 kHz track it lost ~0.9 dB at 12–16 kHz and left artifacts at −58 dB above 16.5 kHz
/// (this resampler: +0.0 dB and −106 dB, matching soxr).
///
/// The 0.85 (−1.4 dB) trim and ±0.98 clamp are kept on purpose: tests on a heavily limited master
/// showed the trim keeps inter-sample peaks below the clamp, while removing it caused clipping.
struct StereoResampler {
    /// `None` when the source is already 48 kHz (pass-through).
    inner: Option<FftFixedIn<f32>>,
    in_l: Vec<f32>,
    in_r: Vec<f32>,
    /// Output frames still to discard at the start, so the stream is not shifted by filter delay.
    delay_frames: usize,
}

/// Headroom trim applied after resampling (see `StereoResampler` docs).
const HEADROOM_GAIN: f32 = 0.85;
const CLAMP_LIMIT: f32 = 0.98;
/// Input chunk handed to the FFT resampler, in frames (~23 ms at 44.1 kHz).
const RESAMPLER_CHUNK_FRAMES: usize = 1024;

impl StereoResampler {
    fn new(src_rate: usize, dst_rate: usize) -> Result<Self, String> {
        if src_rate == dst_rate {
            return Ok(Self { inner: None, in_l: Vec::new(), in_r: Vec::new(), delay_frames: 0 });
        }
        let inner = FftFixedIn::<f32>::new(src_rate, dst_rate, RESAMPLER_CHUNK_FRAMES, 2, 2)
            .map_err(|e| format!("Cannot resample {src_rate} Hz audio to {dst_rate} Hz: {e}"))?;
        let delay_frames = inner.output_delay();
        Ok(Self {
            inner: Some(inner),
            in_l: Vec::with_capacity(RESAMPLER_CHUNK_FRAMES * 2),
            in_r: Vec::with_capacity(RESAMPLER_CHUNK_FRAMES * 2),
            delay_frames,
        })
    }

    #[inline]
    fn headroom(sample: f32) -> f32 {
        (sample * HEADROOM_GAIN).clamp(-CLAMP_LIMIT, CLAMP_LIMIT)
    }

    /// Appends resampled, interleaved stereo output for interleaved stereo input.
    fn process(&mut self, stereo_in: &[f32], out: &mut Vec<f32>) {
        let Some(inner) = self.inner.as_mut() else {
            out.extend(stereo_in.iter().map(|&s| Self::headroom(s)));
            return;
        };
        for frame in stereo_in.chunks_exact(2) {
            self.in_l.push(frame[0]);
            self.in_r.push(frame[1]);
        }
        loop {
            let needed = inner.input_frames_next();
            if self.in_l.len() < needed {
                break;
            }
            let left: Vec<f32> = self.in_l.drain(..needed).collect();
            let right: Vec<f32> = self.in_r.drain(..needed).collect();
            match inner.process(&[left, right], None) {
                Ok(planes) => Self::emit(&planes, &mut self.delay_frames, out),
                Err(_) => break, // cannot happen with correctly sized chunks; drop rather than panic
            }
        }
    }

    /// Flushes buffered input and the filter's delay line at end of stream.
    fn finish(&mut self, out: &mut Vec<f32>) {
        let Some(inner) = self.inner.as_mut() else { return };
        // The last partial chunk, zero-padded by rubato.
        if !self.in_l.is_empty() {
            let left = std::mem::take(&mut self.in_l);
            let right = std::mem::take(&mut self.in_r);
            if let Ok(planes) = inner.process_partial(Some(&[left, right]), None) {
                Self::emit(&planes, &mut self.delay_frames, out);
            }
        }
        // Push out what is still inside the filter.
        if let Ok(planes) = inner.process_partial::<Vec<f32>>(None, None) {
            Self::emit(&planes, &mut self.delay_frames, out);
        }
    }

    fn emit(planes: &[Vec<f32>], delay_frames: &mut usize, out: &mut Vec<f32>) {
        let frames = planes[0].len();
        let skip = (*delay_frames).min(frames);
        *delay_frames -= skip;
        for i in skip..frames {
            out.push(Self::headroom(planes[0][i]));
            out.push(Self::headroom(planes[1][i]));
        }
    }
}

// ============================================================================
// Signaling JSON Helpers & Utilities
// ============================================================================

struct TelegramConnectionConfig {
    ufrag: String,
    pwd: String,
    fingerprint_sdp: String,
    candidates: Vec<SocketAddr>,
    opus_pt: u8,
    remote_is_active: bool,
}

fn parse_sdp_fingerprint_string(s: &str) -> Result<(String, String), String> {
    let mut parts = s.split_whitespace();
    let hash = parts
        .next()
        .ok_or_else(|| format!("Invalid DTLS fingerprint string: {s}"))?;
    let val = parts
        .next()
        .ok_or_else(|| format!("Invalid DTLS fingerprint string: {s}"))?;
    Ok((hash.to_lowercase(), val.to_uppercase()))
}

fn parse_telegram_connection_json(raw: &str) -> Result<TelegramConnectionConfig, String> {
    let root: JsonValue =
        serde_json::from_str(raw).map_err(|e| format!("Invalid Telegram connection JSON: {e}"))?;

    let transport = root
        .get("transport")
        .ok_or_else(|| "Missing 'transport' object in UpdateGroupCallConnection".to_string())?;

    let ufrag = transport
        .get("ufrag")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'transport.ufrag'".to_string())?
        .to_string();
    let pwd = transport
        .get("pwd")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'transport.pwd'".to_string())?
        .to_string();

    let fp_entry = transport
        .get("fingerprints")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .ok_or_else(|| "Missing 'transport.fingerprints'".to_string())?;

    let fp_hash = fp_entry
        .get("hash")
        .and_then(|v| v.as_str())
        .unwrap_or("sha-256");
    let fp_hex = fp_entry
        .get("fingerprint")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing 'transport.fingerprints[0].fingerprint'".to_string())?;
    let remote_is_active = fp_entry
        .get("setup")
        .and_then(|v| v.as_str())
        .map(|v| v.eq_ignore_ascii_case("active"))
        .unwrap_or(false);

    let fingerprint_sdp = format!("{fp_hash} {fp_hex}");

    let mut candidates = Vec::new();
    if let Some(arr) = transport.get("candidates").and_then(|v| v.as_array()) {
        for c in arr {
            let proto = c.get("protocol").and_then(|v| v.as_str()).unwrap_or("udp");
            if !proto.eq_ignore_ascii_case("udp") {
                continue;
            }
            let ip_str = match c.get("ip").and_then(|v| v.as_str()) {
                Some(s) => s,
                None => continue,
            };
            let port: u16 = match c.get("port") {
                Some(JsonValue::Number(n)) => n.as_u64().unwrap_or(0) as u16,
                Some(JsonValue::String(s)) => s.parse().unwrap_or(0),
                _ => 0,
            };
            if port == 0 {
                continue;
            }
            if let Ok(ip) = ip_str.parse::<IpAddr>() {
                candidates.push(SocketAddr::new(ip, port));
            }
        }
    }

    // Extract Opus payload type ID from `audio.payload-types` (defaults to 111).
    let mut opus_pt: u8 = 111;
    if let Some(pts) = root
        .get("audio")
        .and_then(|a| a.get("payload-types"))
        .and_then(|v| v.as_array())
    {
        for pt in pts {
            let name = pt.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if name.eq_ignore_ascii_case("opus") {
                if let Some(id) = pt.get("id").and_then(|v| v.as_u64()) {
                    if (96..=127).contains(&id) {
                        opus_pt = id as u8;
                        break;
                    }
                }
            }
        }
    }

    Ok(TelegramConnectionConfig {
        ufrag,
        pwd,
        fingerprint_sdp,
        candidates,
        opus_pt,
        remote_is_active,
    })
}

fn detect_local_ipv4() -> Option<Ipv4Addr> {
    let sock = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    sock.connect((Ipv4Addr::new(149, 154, 167, 50), 443)).ok()?;
    match sock.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        _ => None,
    }
}

fn generate_random_ssrc() -> i32 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1),
    );
    let raw = (hasher.finish() & 0x7FFF_FFFF) as i32;
    if raw == 0 { 1 } else { raw }
}

/// Registers the `gramrs.calls` Python submodule.
pub fn register_calls_submodule(py: Python<'_>, parent: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(py, "calls")?;
    sub.add_class::<CallManager>()?;
    sub.add_class::<CallInfo>()?;
    parent.add_submodule(&sub)?;
    py.import("sys")?
        .getattr("modules")?
        .set_item("gramrs.calls", &sub)?;
    Ok(())
}
