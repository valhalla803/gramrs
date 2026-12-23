use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use flate2::Crc;
use gramrs_crypto::AuthKey;

use crate::errors::{GramError, GramResult};

const SESSION_MAGIC: &[u8; 4] = b"GRMS";
const SESSION_VERSION_V1: u16 = 1;
const SESSION_VERSION_V2: u16 = 2;
const SESSION_VERSION_V3: u16 = 3;
const MIN_SESSION_V1_SIZE: usize = 4 + 2 + 4 + 8 + 256 + 2;

/// Entity kind cached in the session's peer table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PeerKind {
    User = 1,
    Chat = 2,
    Channel = 3,
}

impl PeerKind {
    fn from_u8(v: u8) -> Result<Self, String> {
        match v {
            1 => Ok(Self::User),
            2 => Ok(Self::Chat),
            3 => Ok(Self::Channel),
            _ => Err(format!("invalid PeerKind tag in session file: {v}")),
        }
    }
}

/// Cached Telegram peer metadata required to construct InputPeer without extra RPC calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerEntry {
    pub id: i64,
    pub kind: PeerKind,
    pub access_hash: i64,
    pub username: Option<String>,
}

/// Persistent MTProto 2.0 session data stored atomically on disk as `<name>.gramrs` (v3 with CRC32)
/// or exported/imported via compact URL-safe Base64 `session_string`.
#[derive(Clone)]
pub struct SessionData {
    pub dc_id: i32,
    pub addr: String,
    pub auth_key: AuthKey,
    pub salt: i64,
    pub time_offset: i32,
    pub user_id: i64,
    pub is_bot: bool,
    pub pts: i32,
    pub qts: i32,
    pub date: i32,
    pub seq: i32,
    pub channel_pts: HashMap<i64, i32>,
    pub peers: HashMap<i64, PeerEntry>,
}

impl SessionData {
    /// Creates a new unauthenticated SessionData after a fresh DH key exchange.
    pub fn new(dc_id: i32, addr: String, auth_key: AuthKey, salt: i64, time_offset: i32) -> Self {
        Self {
            dc_id,
            addr,
            auth_key,
            salt,
            time_offset,
            user_id: 0,
            is_bot: false,
            pts: 0,
            qts: 0,
            date: 0,
            seq: 0,
            channel_pts: HashMap::new(),
            peers: HashMap::new(),
        }
    }

    /// Inserts or updates a cached peer entry.
    pub fn upsert_peer(&mut self, entry: PeerEntry) {
        self.peers.insert(entry.id, entry);
    }

    /// Looks up a cached peer by numeric Telegram ID.
    pub fn get_peer(&self, id: i64) -> Option<&PeerEntry> {
        self.peers.get(&id)
    }

    /// Looks up a cached peer by username (case-insensitive, optional leading `@`).
    pub fn get_peer_by_username(&self, username: &str) -> Option<&PeerEntry> {
        let needle = username.trim_start_matches('@');
        self.peers.values().find(|p| {
            p.username
                .as_deref()
                .is_some_and(|u| u.eq_ignore_ascii_case(needle))
        })
    }

    /// Loads a v1, v2, or v3 session file if it exists, or returns `Ok(None)` if not found.
    pub fn load(path: &Path) -> Result<Option<Self>, String> {
        if !path.exists() {
            return Ok(None);
        }

        let data = fs::read(path)
            .map_err(|e| format!("failed to read session file '{}': {e}", path.display()))?;
        Self::from_bytes(&data).map(Some)
    }

    /// Decodes a v1, v2, or v3 binary session payload from raw bytes.
    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        if data.len() < MIN_SESSION_V1_SIZE {
            return Err(format!(
                "corrupted session data: too short ({} bytes)",
                data.len()
            ));
        }

        if &data[0..4] != SESSION_MAGIC {
            return Err("invalid session magic header".to_string());
        }

        let version = u16::from_le_bytes(data[4..6].try_into().unwrap());
        match version {
            SESSION_VERSION_V1 => Self::decode_v1(data),
            SESSION_VERSION_V2 => Self::decode_v2(data),
            SESSION_VERSION_V3 => Self::decode_v3(data),
            _ => Err(format!(
                "unsupported session file version {version} (supported: 1, 2, 3)"
            )),
        }
    }

    fn decode_v1(data: &[u8]) -> Result<Self, String> {
        let dc_id = i32::from_le_bytes(data[6..10].try_into().unwrap());
        let salt = i64::from_le_bytes(data[10..18].try_into().unwrap());

        let mut key_bytes = [0u8; 256];
        key_bytes.copy_from_slice(&data[18..274]);
        let auth_key = AuthKey::from_bytes(key_bytes);

        let addr_len = u16::from_le_bytes(data[274..276].try_into().unwrap()) as usize;
        if data.len() < 276 + addr_len {
            return Err("corrupted v1 session file: truncated DC address".to_string());
        }
        let addr = String::from_utf8(data[276..276 + addr_len].to_vec())
            .map_err(|e| format!("invalid UTF-8 DC address in session file: {e}"))?;

        Ok(Self::new(dc_id, addr, auth_key, salt, 0))
    }

    fn decode_v2(data: &[u8]) -> Result<Self, String> {
        let mut pos = 6usize;
        let read = |pos: &mut usize, n: usize| -> Result<&[u8], String> {
            if *pos + n > data.len() {
                return Err("corrupted v2 session file: unexpected EOF".to_string());
            }
            let slice = &data[*pos..*pos + n];
            *pos += n;
            Ok(slice)
        };

        let dc_id = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());
        let salt = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
        let time_offset = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());

        let mut key_bytes = [0u8; 256];
        key_bytes.copy_from_slice(read(&mut pos, 256)?);
        let auth_key = AuthKey::from_bytes(key_bytes);

        let addr_len = u16::from_le_bytes(read(&mut pos, 2)?.try_into().unwrap()) as usize;
        let addr = String::from_utf8(read(&mut pos, addr_len)?.to_vec())
            .map_err(|e| format!("invalid UTF-8 DC address in v2 session file: {e}"))?;

        let user_id = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
        let is_bot = read(&mut pos, 1)?[0] != 0;

        let peer_count = u32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap()) as usize;
        let max_peers = data.len().saturating_sub(pos) / 19;
        if peer_count > max_peers {
            return Err(format!(
                "corrupted v2 session file: peer_count ({peer_count}) exceeds remaining data"
            ));
        }
        let mut peers = HashMap::with_capacity(peer_count);
        for _ in 0..peer_count {
            let id = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
            let kind = PeerKind::from_u8(read(&mut pos, 1)?[0])?;
            let access_hash = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
            let ulen = u16::from_le_bytes(read(&mut pos, 2)?.try_into().unwrap()) as usize;
            let username = if ulen == 0 {
                None
            } else {
                Some(
                    String::from_utf8(read(&mut pos, ulen)?.to_vec())
                        .map_err(|e| format!("invalid UTF-8 peer username: {e}"))?,
                )
            };
            peers.insert(
                id,
                PeerEntry {
                    id,
                    kind,
                    access_hash,
                    username,
                },
            );
        }

        Ok(Self {
            dc_id,
            addr,
            auth_key,
            salt,
            time_offset,
            user_id,
            is_bot,
            pts: 0,
            qts: 0,
            date: 0,
            seq: 0,
            channel_pts: HashMap::new(),
            peers,
        })
    }

    fn decode_v3(data: &[u8]) -> Result<Self, String> {
        if data.len() < MIN_SESSION_V1_SIZE + 4 {
            return Err("corrupted v3 session: missing CRC32 trailer".to_string());
        }
        let body = &data[..data.len() - 4];
        let stored_crc = u32::from_le_bytes(data[data.len() - 4..].try_into().unwrap());
        let computed_crc = crc32_bytes(body);
        if stored_crc != computed_crc {
            return Err(format!(
                "corrupted v3 session: CRC32 mismatch (expected {stored_crc:#010x}, got {computed_crc:#010x})"
            ));
        }

        let mut pos = 6usize;
        let read = |pos: &mut usize, n: usize| -> Result<&[u8], String> {
            if *pos + n > body.len() {
                return Err("corrupted v3 session: unexpected EOF".to_string());
            }
            let slice = &body[*pos..*pos + n];
            *pos += n;
            Ok(slice)
        };

        let dc_id = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());
        let salt = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
        let time_offset = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());

        let mut key_bytes = [0u8; 256];
        key_bytes.copy_from_slice(read(&mut pos, 256)?);
        let auth_key = AuthKey::from_bytes(key_bytes);

        let addr_len = u16::from_le_bytes(read(&mut pos, 2)?.try_into().unwrap()) as usize;
        let addr = String::from_utf8(read(&mut pos, addr_len)?.to_vec())
            .map_err(|e| format!("invalid UTF-8 DC address in v3 session: {e}"))?;

        let user_id = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
        let is_bot = read(&mut pos, 1)?[0] != 0;

        let pts = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());
        let qts = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());
        let date = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());
        let seq = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());

        let ch_count = u32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap()) as usize;
        let max_channels = body.len().saturating_sub(pos) / 12;
        if ch_count > max_channels {
            return Err(format!(
                "corrupted v3 session: channel_count ({ch_count}) exceeds remaining data"
            ));
        }
        let mut channel_pts = HashMap::with_capacity(ch_count);
        for _ in 0..ch_count {
            let cid = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
            let cpts = i32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap());
            channel_pts.insert(cid, cpts);
        }

        let peer_count = u32::from_le_bytes(read(&mut pos, 4)?.try_into().unwrap()) as usize;
        let max_peers = body.len().saturating_sub(pos) / 19;
        if peer_count > max_peers {
            return Err(format!(
                "corrupted v3 session: peer_count ({peer_count}) exceeds remaining data"
            ));
        }
        let mut peers = HashMap::with_capacity(peer_count);
        for _ in 0..peer_count {
            let id = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
            let kind = PeerKind::from_u8(read(&mut pos, 1)?[0])?;
            let access_hash = i64::from_le_bytes(read(&mut pos, 8)?.try_into().unwrap());
            let ulen = u16::from_le_bytes(read(&mut pos, 2)?.try_into().unwrap()) as usize;
            let username = if ulen == 0 {
                None
            } else {
                Some(
                    String::from_utf8(read(&mut pos, ulen)?.to_vec())
                        .map_err(|e| format!("invalid UTF-8 peer username: {e}"))?,
                )
            };
            peers.insert(
                id,
                PeerEntry {
                    id,
                    kind,
                    access_hash,
                    username,
                },
            );
        }

        Ok(Self {
            dc_id,
            addr,
            auth_key,
            salt,
            time_offset,
            user_id,
            is_bot,
            pts,
            qts,
            date,
            seq,
            channel_pts,
            peers,
        })
    }

    /// Serializes this session into binary v3 format with a trailing CRC32 integrity checksum.
    pub fn to_bytes_v3(&self, include_peers: bool) -> Result<Vec<u8>, String> {
        let addr_bytes = self.addr.as_bytes();
        if addr_bytes.len() > u16::MAX as usize {
            return Err("DC address exceeds maximum length".to_string());
        }

        let peer_len = if include_peers { self.peers.len() } else { 0 };
        let ch_len = if include_peers { self.channel_pts.len() } else { 0 };
        let mut buf = Vec::with_capacity(340 + addr_bytes.len() + peer_len * 32 + ch_len * 12);

        buf.extend_from_slice(SESSION_MAGIC);
        buf.extend_from_slice(&SESSION_VERSION_V3.to_le_bytes());
        buf.extend_from_slice(&self.dc_id.to_le_bytes());
        buf.extend_from_slice(&self.salt.to_le_bytes());
        buf.extend_from_slice(&self.time_offset.to_le_bytes());
        buf.extend_from_slice(self.auth_key.as_bytes());
        buf.extend_from_slice(&(addr_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(addr_bytes);
        buf.extend_from_slice(&self.user_id.to_le_bytes());
        buf.push(u8::from(self.is_bot));

        buf.extend_from_slice(&self.pts.to_le_bytes());
        buf.extend_from_slice(&self.qts.to_le_bytes());
        buf.extend_from_slice(&self.date.to_le_bytes());
        buf.extend_from_slice(&self.seq.to_le_bytes());

        buf.extend_from_slice(&(ch_len as u32).to_le_bytes());
        if include_peers {
            for (&cid, &cpts) in &self.channel_pts {
                buf.extend_from_slice(&cid.to_le_bytes());
                buf.extend_from_slice(&cpts.to_le_bytes());
            }
        }

        buf.extend_from_slice(&(peer_len as u32).to_le_bytes());
        if include_peers {
            for peer in self.peers.values() {
                buf.extend_from_slice(&peer.id.to_le_bytes());
                buf.push(peer.kind as u8);
                buf.extend_from_slice(&peer.access_hash.to_le_bytes());
                match &peer.username {
                    Some(u) => {
                        let ub = u.as_bytes();
                        if ub.len() > u16::MAX as usize {
                            return Err("peer username exceeds maximum length".to_string());
                        }
                        buf.extend_from_slice(&(ub.len() as u16).to_le_bytes());
                        buf.extend_from_slice(ub);
                    }
                    None => buf.extend_from_slice(&0u16.to_le_bytes()),
                }
            }
        }

        let crc = crc32_bytes(&buf);
        buf.extend_from_slice(&crc.to_le_bytes());
        Ok(buf)
    }

    /// Exports a compact, portable URL-safe Base64 session string (without bloated peer tables).
    pub fn to_session_string(&self) -> Result<String, String> {
        let bytes = self.to_bytes_v3(false)?;
        Ok(b64url_encode(&bytes))
    }

    /// Imports a session from a GramRs, Pyrogram/Kurigram, or Telethon session string.
    pub fn from_session_string(s: &str) -> Result<Self, String> {
        let trimmed = s.trim();
        if let Ok(raw) = b64url_decode(trimmed) {
            if let Ok(sess) = Self::from_bytes(&raw) {
                return Ok(sess);
            }
        }
        if let Ok(sess) = Self::from_pyrogram_session(trimmed) {
            return Ok(sess);
        }
        if let Ok(sess) = Self::from_telethon_session(trimmed) {
            return Ok(sess);
        }
        Err("invalid session string: expected GramRs, Pyrogram/Kurigram, or Telethon format".to_string())
    }

    /// Decodes a Pyrogram / Kurigram session string (v2 271-byte, v1 267-byte, or legacy 263-byte)
    /// into a native GramRs `SessionData` without needing SQLite.
    pub fn from_pyrogram_session(s: &str) -> Result<Self, String> {
        let raw = b64url_decode(s.trim())
            .map_err(|e| format!("invalid Pyrogram session base64: {e}"))?;

        let (dc_id, test_mode, auth_key_slice, user_id, is_bot) = match raw.len() {
            // Pyrogram v2: >BI?256sQ?
            271 => {
                let dc_id = raw[0] as i32;
                let test_mode = raw[5] != 0;
                let key = &raw[6..262];
                let uid = u64::from_be_bytes(raw[262..270].try_into().unwrap()) as i64;
                let bot = raw[270] != 0;
                (dc_id, test_mode, key, uid, bot)
            }
            // Pyrogram v1 (32-bit user_id): >BI?256sI?
            267 => {
                let dc_id = raw[0] as i32;
                let test_mode = raw[5] != 0;
                let key = &raw[6..262];
                let uid = u32::from_be_bytes(raw[262..266].try_into().unwrap()) as i64;
                let bot = raw[266] != 0;
                (dc_id, test_mode, key, uid, bot)
            }
            // Legacy Pyrogram (no api_id): >B?256sI?
            263 => {
                let dc_id = raw[0] as i32;
                let test_mode = raw[1] != 0;
                let key = &raw[2..258];
                let uid = u32::from_be_bytes(raw[258..262].try_into().unwrap()) as i64;
                let bot = raw[262] != 0;
                (dc_id, test_mode, key, uid, bot)
            }
            n => {
                return Err(format!(
                    "unrecognized Pyrogram session length ({n} bytes; expected 271, 267, or 263)"
                ));
            }
        };

        let (wire_dc_id, addr) = crate::dc::resolve_dc(dc_id, test_mode)?;
        let mut key_bytes = [0u8; 256];
        key_bytes.copy_from_slice(auth_key_slice);

        let mut sess = Self::new(
            wire_dc_id,
            addr.to_string(),
            AuthKey::from_bytes(key_bytes),
            0,
            0,
        );
        sess.user_id = user_id;
        sess.is_bot = is_bot;
        Ok(sess)
    }

    /// Decodes a Telethon `StringSession` (`"1" + base64(dc_id, ip, port, auth_key)`)
    /// into a native GramRs `SessionData`.
    pub fn from_telethon_session(s: &str) -> Result<Self, String> {
        let trimmed = s.trim();
        let rest = trimmed
            .strip_prefix('1')
            .ok_or_else(|| "invalid Telethon StringSession: must start with '1'".to_string())?;
        let raw = b64url_decode(rest)
            .map_err(|e| format!("invalid Telethon session base64: {e}"))?;

        let (dc_id, addr, auth_key_slice) = match raw.len() {
            // IPv4: dc_id(1) + ipv4(4) + port(2) + auth_key(256) = 263
            263 => {
                let dc_id = raw[0] as i32;
                let ip = std::net::Ipv4Addr::new(raw[1], raw[2], raw[3], raw[4]);
                let port = u16::from_be_bytes([raw[5], raw[6]]);
                (dc_id, format!("{ip}:{port}"), &raw[7..263])
            }
            // IPv6: dc_id(1) + ipv6(16) + port(2) + auth_key(256) = 275
            275 => {
                let dc_id = raw[0] as i32;
                let mut octets = [0u8; 16];
                octets.copy_from_slice(&raw[1..17]);
                let ip = std::net::Ipv6Addr::from(octets);
                let port = u16::from_be_bytes([raw[17], raw[18]]);
                (dc_id, format!("[{ip}]:{port}"), &raw[19..275])
            }
            n => {
                return Err(format!(
                    "unrecognized Telethon session length ({n} bytes; expected 263 or 275)"
                ));
            }
        };

        let mut key_bytes = [0u8; 256];
        key_bytes.copy_from_slice(auth_key_slice);
        Ok(Self::new(
            dc_id,
            addr,
            AuthKey::from_bytes(key_bytes),
            0,
            0,
        ))
    }

    /// Saves the session atomically to disk in v3 format so a crash cannot corrupt it.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let buf = self.to_bytes_v3(true)?;
        let tmp_path = path.with_extension("gramrs.tmp");
        fs::write(&tmp_path, &buf)
            .map_err(|e| format!("failed to write temp session '{}': {e}", tmp_path.display()))?;
        fs::rename(&tmp_path, path)
            .map_err(|e| format!("failed to finalize session '{}': {e}", path.display()))?;
        Ok(())
    }
}

/// Exclusive PID lockfile preventing two processes from corrupting the same `.gramrs` session.
pub struct SessionLock {
    lock_path: PathBuf,
}

impl SessionLock {
    /// Acquires `<session_path>.lock` atomically, auto-cleaning stale lockfiles from dead processes.
    pub fn acquire(session_path: &Path) -> GramResult<Self> {
        let mut name = session_path
            .file_name()
            .map(|s| s.to_os_string())
            .unwrap_or_else(|| "session.gramrs".into());
        name.push(".lock");
        let lock_path = session_path.with_file_name(name);

        for attempt in 0..2 {
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock_path)
            {
                Ok(mut f) => {
                    let _ = write!(f, "{}", std::process::id());
                    return Ok(Self { lock_path });
                }
                Err(_) => {
                    let pid = fs::read_to_string(&lock_path)
                        .ok()
                        .and_then(|s| s.trim().parse::<u32>().ok());
                    if attempt == 0 && is_pid_stale(pid) {
                        let _ = fs::remove_file(&lock_path);
                        continue;
                    }
                    return Err(GramError::SessionLocked {
                        path: session_path.display().to_string(),
                        pid,
                    });
                }
            }
        }

        Err(GramError::SessionLocked {
            path: session_path.display().to_string(),
            pid: None,
        })
    }
}

impl Drop for SessionLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock_path);
    }
}

fn is_pid_stale(pid: Option<u32>) -> bool {
    let Some(p) = pid else {
        return true;
    };
    if p == std::process::id() {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        !Path::new(&format!("/proc/{p}")).exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

fn crc32_bytes(data: &[u8]) -> u32 {
    let mut crc = Crc::new();
    crc.update(data);
    crc.sum()
}

/// Pure-Rust URL-safe Base64 encoder (no padding, RFC 4648 §5).
pub fn b64url_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut i = 0;
    while i + 3 <= input.len() {
        let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8) | (input[i + 2] as u32);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = input.len() - i;
    if rem == 1 {
        let n = (input[i] as u32) << 16;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
    }
    out
}

/// Pure-Rust URL-safe Base64 decoder (accepts padded or unpadded input).
pub fn b64url_decode(input: &str) -> Result<Vec<u8>, String> {
    let s = input.trim_end_matches('=');
    let mut out = Vec::with_capacity((s.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;

    for b in s.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'\n' | b'\r' | b' ' => continue,
            _ => return Err(format!("invalid base64url character: {:?}", b as char)),
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}
