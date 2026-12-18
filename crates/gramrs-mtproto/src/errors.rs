use std::fmt;

use crate::connection::RpcErrorInfo;

/// Convenient result alias using GramRs's typed `GramError`.
pub type GramResult<T> = Result<T, GramError>;

/// DC migration category parsed from Telegram `303 *_MIGRATE_X` RPC errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrateKind {
    Phone,
    User,
    Network,
    File,
    Stats,
}

/// Structured Telegram MTProto RPC error (`code`, canonical `message`, and optional numeric `value`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
    pub value: Option<u64>,
    pub method: String,
}

/// Unified typed error enum across the entire GramRs MTProto engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GramError {
    Rpc(RpcError),
    FloodWait { seconds: u64, method: String },
    Migrate { dc_id: i32, kind: MigrateKind },
    PeerIdInvalid(String),
    FileReferenceExpired,
    MessageNotModified,
    SessionPasswordNeeded,
    PhoneCodeInvalid,
    PhoneCodeExpired,
    ChatAdminRequired(String),
    UserAdminInvalid(String),
    SessionLocked { path: String, pid: Option<u32> },
    Timeout(String),
    Connection(String),
    Protocol(String),
    InvalidArgument(String),
    TransmissionStopped,
}

impl GramError {
    /// Classifies a Telegram RPC `(code, message)` pair into a strongly-typed `GramError`.
    pub fn from_rpc(code: i32, message: String, method: &str) -> Self {
        let info = RpcErrorInfo::parse(code, message.clone());

        if let Some(secs) = info.flood_wait_secs {
            return Self::FloodWait {
                seconds: secs,
                method: method.to_string(),
            };
        }

        if let Some(secs) = message
            .strip_prefix("SLOWMODE_WAIT_")
            .and_then(|s| s.parse::<u64>().ok())
        {
            return Self::FloodWait {
                seconds: secs,
                method: method.to_string(),
            };
        }

        if let Some(dc_id) = info.migrate_dc {
            let kind = if message.starts_with("PHONE_MIGRATE_") {
                MigrateKind::Phone
            } else if message.starts_with("USER_MIGRATE_") {
                MigrateKind::User
            } else if message.starts_with("NETWORK_MIGRATE_") {
                MigrateKind::Network
            } else if message.starts_with("FILE_MIGRATE_") {
                MigrateKind::File
            } else {
                MigrateKind::Stats
            };
            return Self::Migrate { dc_id, kind };
        }

        if let Some(dc_id) = message
            .strip_prefix("STATS_MIGRATE_")
            .and_then(|s| s.parse::<i32>().ok())
        {
            return Self::Migrate {
                dc_id,
                kind: MigrateKind::Stats,
            };
        }

        if message == "PEER_ID_INVALID"
            || message == "CHANNEL_INVALID"
            || message == "USER_ID_INVALID"
            || message == "CHAT_ID_INVALID"
        {
            return Self::PeerIdInvalid(message);
        }

        if message.starts_with("FILE_REFERENCE_") || message == "FILEREF_UPGRADE_NEEDED" {
            return Self::FileReferenceExpired;
        }

        if message == "MESSAGE_NOT_MODIFIED" {
            return Self::MessageNotModified;
        }

        if message == "SESSION_PASSWORD_NEEDED" {
            return Self::SessionPasswordNeeded;
        }

        if message == "PHONE_CODE_INVALID" {
            return Self::PhoneCodeInvalid;
        }

        if message == "PHONE_CODE_EXPIRED" {
            return Self::PhoneCodeExpired;
        }

        if message == "CHAT_ADMIN_REQUIRED" || message == "CHAT_WRITE_FORBIDDEN" {
            return Self::ChatAdminRequired(message);
        }

        if message == "USER_ADMIN_INVALID" {
            return Self::UserAdminInvalid(message);
        }

        let value = extract_trailing_u64(&message);
        Self::Rpc(RpcError {
            code,
            message,
            value,
            method: method.to_string(),
        })
    }

    /// Converts a legacy connection string error into a typed `GramError`.
    pub fn from_conn_err(err: String, method: &str) -> Self {
        if let Some(info) = RpcErrorInfo::from_error_str(&err) {
            return Self::from_rpc(info.code, info.message, method);
        }
        let lower = err.to_ascii_lowercase();
        if lower.contains("timed out") || lower.contains("timeout") {
            return Self::Timeout(err);
        }
        if lower.contains("not connected")
            || lower.contains("closed")
            || lower.contains("failed to connect")
            || lower.contains("broken pipe")
            || lower.contains("reset")
        {
            return Self::Connection(err);
        }
        Self::Protocol(err)
    }

    /// Returns true if this error is a transient Telegram server fault safe to retry.
    pub fn is_transient_server_error(&self) -> bool {
        match self {
            Self::Rpc(r) => {
                r.code >= 500
                    || r.message == "RPC_CALL_FAIL"
                    || r.message == "RPC_MCGET_FAIL"
                    || r.message.starts_with("INTERDC_CALL_")
                    || r.message == "TIMEOUT"
            }
            _ => false,
        }
    }
}

fn extract_trailing_u64(msg: &str) -> Option<u64> {
    msg.rsplit('_').next()?.parse::<u64>().ok()
}

impl fmt::Display for GramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rpc(r) => {
                if r.method.is_empty() {
                    write!(f, "Telegram RPC Error {}: {}", r.code, r.message)
                } else {
                    write!(
                        f,
                        "Telegram RPC Error {} in {}: {}",
                        r.code, r.method, r.message
                    )
                }
            }
            Self::FloodWait { seconds, method } => {
                if method.is_empty() {
                    write!(f, "FLOOD_WAIT_{seconds}: retry after {seconds}s")
                } else {
                    write!(f, "FLOOD_WAIT_{seconds} in {method}: retry after {seconds}s")
                }
            }
            Self::Migrate { dc_id, kind } => write!(f, "DC migration required ({kind:?} -> DC{dc_id})"),
            Self::PeerIdInvalid(msg) => write!(f, "PeerIdInvalid: {msg}"),
            Self::FileReferenceExpired => write!(f, "FILE_REFERENCE_EXPIRED"),
            Self::MessageNotModified => write!(f, "MESSAGE_NOT_MODIFIED"),
            Self::SessionPasswordNeeded => write!(f, "SESSION_PASSWORD_NEEDED (2FA password required)"),
            Self::PhoneCodeInvalid => write!(f, "PHONE_CODE_INVALID"),
            Self::PhoneCodeExpired => write!(f, "PHONE_CODE_EXPIRED"),
            Self::ChatAdminRequired(msg) => write!(f, "ChatAdminRequired: {msg}"),
            Self::UserAdminInvalid(msg) => write!(f, "UserAdminInvalid: {msg}"),
            Self::SessionLocked { path, pid } => match pid {
                Some(p) => write!(f, "Session '{path}' is already locked by process PID {p}"),
                None => write!(f, "Session '{path}' is already locked by another process"),
            },
            Self::Timeout(msg) => write!(f, "Timeout: {msg}"),
            Self::Connection(msg) => write!(f, "Connection error: {msg}"),
            Self::Protocol(msg) => write!(f, "Protocol error: {msg}"),
            Self::InvalidArgument(msg) => write!(f, "Invalid argument: {msg}"),
            Self::TransmissionStopped => write!(f, "Transmission stopped by user"),
        }
    }
}

impl std::error::Error for GramError {}

impl From<String> for GramError {
    fn from(s: String) -> Self {
        Self::from_conn_err(s, "")
    }
}

impl From<GramError> for String {
    fn from(e: GramError) -> Self {
        e.to_string()
    }
}
