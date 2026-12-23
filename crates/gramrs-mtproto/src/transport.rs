use std::net::SocketAddr;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

/// Supported proxy protocols for MTProto connections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProxyKind {
    Socks5,
    Http,
}

/// Pure-Rust proxy configuration (SOCKS5 RFC 1928/1929 or HTTP CONNECT).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProxyConfig {
    pub kind: ProxyKind,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl ProxyConfig {
    /// Parses a proxy scheme string (`"socks5"`, `"socks5h"`, `"http"`, `"https"`).
    pub fn from_parts(
        scheme: &str,
        host: String,
        port: u16,
        username: Option<String>,
        password: Option<String>,
    ) -> Result<Self, String> {
        let kind = match scheme.trim().to_ascii_lowercase().as_str() {
            "socks5" | "socks5h" | "socks" => ProxyKind::Socks5,
            "http" | "https" => ProxyKind::Http,
            other => {
                return Err(format!(
                    "unsupported proxy scheme '{other}' (expected 'socks5' or 'http')"
                ));
            }
        };
        if host.trim().is_empty() {
            return Err("proxy host cannot be empty".to_string());
        }
        if port == 0 {
            return Err("proxy port must be > 0".to_string());
        }
        Ok(Self {
            kind,
            host,
            port,
            username,
            password,
        })
    }
}

/// MTProto Intermediate Transport over TCP (direct or via SOCKS5 / HTTP CONNECT proxy).
/// Prepends a 4-byte little-endian length prefix to each packet.
pub struct IntermediateTransport {
    stream: TcpStream,
}

/// Read half of a split Intermediate Transport connection.
pub struct TransportReader {
    reader: OwnedReadHalf,
}

/// Write half of a split Intermediate Transport connection.
pub struct TransportWriter {
    writer: OwnedWriteHalf,
}

/// Maximum allowed size of a single framed MTProto packet (32 MiB) to prevent OOM DoS.
pub const MAX_PACKET_SIZE: usize = 32 * 1024 * 1024;

impl IntermediateTransport {
    /// Connects directly to a Telegram DC and sends the Intermediate Transport header (0xeeeeeeee).
    pub async fn connect(addr: &str) -> std::io::Result<Self> {
        Self::connect_with_proxy(addr, None).await
    }

    /// Connects to a Telegram DC directly or through an optional SOCKS5 / HTTP CONNECT proxy,
    /// then sends the MTProto Intermediate Transport header (`0xeeeeeeee`).
    pub async fn connect_with_proxy(
        addr: &str,
        proxy: Option<&ProxyConfig>,
    ) -> std::io::Result<Self> {
        let mut stream = match proxy {
            None => TcpStream::connect(addr).await?,
            Some(cfg) => connect_via_proxy(addr, cfg).await?,
        };
        let _ = stream.set_nodelay(true);
        stream.write_all(&0xeeee_eeeeu32.to_le_bytes()).await?;
        Ok(Self { stream })
    }

    /// Sends a single framed MTProto packet.
    pub async fn send(&mut self, payload: &[u8]) -> std::io::Result<()> {
        let len = (payload.len() as u32).to_le_bytes();
        self.stream.write_all(&len).await?;
        self.stream.write_all(payload).await?;
        Ok(())
    }

    /// Receives a single framed MTProto packet.
    pub async fn recv(&mut self) -> std::io::Result<Vec<u8>> {
        let mut len_buf = [0u8; 4];
        self.stream.read_exact(&mut len_buf).await?;
        let len = u32::from_le_bytes(len_buf) as usize;
        if len > MAX_PACKET_SIZE {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("MTProto packet length {len} exceeds maximum allowed size ({MAX_PACKET_SIZE} bytes)"),
            ));
        }

        let mut data = vec![0u8; len];
        self.stream.read_exact(&mut data).await?;
        Ok(data)
    }

    /// Splits the transport into independent reader and writer halves for full-duplex async I/O.
    pub fn split(self) -> (TransportReader, TransportWriter) {
        let (reader, writer) = self.stream.into_split();
        (TransportReader { reader }, TransportWriter { writer })
    }
}

impl TransportWriter {
    /// Sends a single framed MTProto packet over the write half.
    pub async fn send(&mut self, payload: &[u8]) -> std::io::Result<()> {
        let len = (payload.len() as u32).to_le_bytes();
        self.writer.write_all(&len).await?;
        self.writer.write_all(payload).await?;
        Ok(())
    }
}

impl TransportReader {
    /// Receives a single framed MTProto packet from the read half.
    pub async fn recv(&mut self) -> std::io::Result<Vec<u8>> {
        let mut len_buf = [0u8; 4];
        self.reader.read_exact(&mut len_buf).await?;
        let raw_len = u32::from_le_bytes(len_buf);

        // Quick-ack or transport error (4-byte negative error code, e.g. -404).
        if raw_len == 4 {
            let mut err_buf = [0u8; 4];
            self.reader.read_exact(&mut err_buf).await?;
            let code = i32::from_le_bytes(err_buf);
            return Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionReset,
                format!("MTProto transport error code: {code}"),
            ));
        }

        let len = raw_len as usize;
        if len > MAX_PACKET_SIZE {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("MTProto packet length {len} exceeds maximum allowed size ({MAX_PACKET_SIZE} bytes)"),
            ));
        }
        let mut data = vec![0u8; len];
        self.reader.read_exact(&mut data).await?;
        Ok(data)
    }
}

async fn connect_via_proxy(target_addr: &str, cfg: &ProxyConfig) -> std::io::Result<TcpStream> {
    let proxy_addr = format!("{}:{}", cfg.host, cfg.port);
    let mut stream = TcpStream::connect(&proxy_addr).await?;
    let _ = stream.set_nodelay(true);

    match cfg.kind {
        ProxyKind::Socks5 => socks5_handshake(&mut stream, target_addr, cfg).await?,
        ProxyKind::Http => http_connect_handshake(&mut stream, target_addr, cfg).await?,
    }
    Ok(stream)
}

async fn socks5_handshake(
    stream: &mut TcpStream,
    target_addr: &str,
    cfg: &ProxyConfig,
) -> std::io::Result<()> {
    let has_auth = cfg.username.is_some() || cfg.password.is_some();
    if has_auth {
        stream.write_all(&[0x05, 0x02, 0x00, 0x02]).await?;
    } else {
        stream.write_all(&[0x05, 0x01, 0x00]).await?;
    }

    let mut greeting_resp = [0u8; 2];
    stream.read_exact(&mut greeting_resp).await?;
    if greeting_resp[0] != 0x05 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("SOCKS5 proxy returned invalid version: {}", greeting_resp[0]),
        ));
    }

    match greeting_resp[1] {
        0x00 => {}
        0x02 => {
            let user = cfg.username.as_deref().unwrap_or("").as_bytes();
            let pass = cfg.password.as_deref().unwrap_or("").as_bytes();
            if user.len() > 255 || pass.len() > 255 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "SOCKS5 username/password exceeds 255 bytes",
                ));
            }
            let mut auth_req = Vec::with_capacity(3 + user.len() + pass.len());
            auth_req.push(0x01);
            auth_req.push(user.len() as u8);
            auth_req.extend_from_slice(user);
            auth_req.push(pass.len() as u8);
            auth_req.extend_from_slice(pass);
            stream.write_all(&auth_req).await?;

            let mut auth_resp = [0u8; 2];
            stream.read_exact(&mut auth_resp).await?;
            if auth_resp[1] != 0x00 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    format!("SOCKS5 authentication failed (status {})", auth_resp[1]),
                ));
            }
        }
        0xFF => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "SOCKS5 proxy rejected all offered auth methods",
            ));
        }
        other => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("SOCKS5 proxy selected unsupported auth method: {other}"),
            ));
        }
    }

    let mut req = vec![0x05, 0x01, 0x00];
    if let Ok(sock) = target_addr.parse::<SocketAddr>() {
        match sock {
            SocketAddr::V4(v4) => {
                req.push(0x01);
                req.extend_from_slice(&v4.ip().octets());
                req.extend_from_slice(&v4.port().to_be_bytes());
            }
            SocketAddr::V6(v6) => {
                req.push(0x04);
                req.extend_from_slice(&v6.ip().octets());
                req.extend_from_slice(&v6.port().to_be_bytes());
            }
        }
    } else {
        let (host, port_str) = target_addr.rsplit_once(':').ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("invalid target address '{target_addr}'"),
            )
        })?;
        let port: u16 = port_str.parse().map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("invalid target port in '{target_addr}'"),
            )
        })?;
        let host_bytes = host.trim_matches(|c| c == '[' || c == ']').as_bytes();
        if host_bytes.len() > 255 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "SOCKS5 target hostname exceeds 255 bytes",
            ));
        }
        req.push(0x03);
        req.push(host_bytes.len() as u8);
        req.extend_from_slice(host_bytes);
        req.extend_from_slice(&port.to_be_bytes());
    }
    stream.write_all(&req).await?;

    let mut hdr = [0u8; 4];
    stream.read_exact(&mut hdr).await?;
    if hdr[0] != 0x05 || hdr[1] != 0x00 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            format!("SOCKS5 CONNECT failed with reply code {}", hdr[1]),
        ));
    }

    // Drain bound address + port.
    match hdr[3] {
        0x01 => {
            let mut skip = [0u8; 6];
            stream.read_exact(&mut skip).await?;
        }
        0x03 => {
            let mut dlen = [0u8; 1];
            stream.read_exact(&mut dlen).await?;
            let mut skip = vec![0u8; dlen[0] as usize + 2];
            stream.read_exact(&mut skip).await?;
        }
        0x04 => {
            let mut skip = [0u8; 18];
            stream.read_exact(&mut skip).await?;
        }
        atyp => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("SOCKS5 invalid reply address type: {atyp}"),
            ));
        }
    }

    Ok(())
}

async fn http_connect_handshake(
    stream: &mut TcpStream,
    target_addr: &str,
    cfg: &ProxyConfig,
) -> std::io::Result<()> {
    let mut req = format!("CONNECT {target_addr} HTTP/1.1\r\nHost: {target_addr}\r\n");
    if cfg.username.is_some() || cfg.password.is_some() {
        let creds = format!(
            "{}:{}",
            cfg.username.as_deref().unwrap_or(""),
            cfg.password.as_deref().unwrap_or("")
        );
        let encoded = b64_std_encode(creds.as_bytes());
        req.push_str(&format!("Proxy-Authorization: Basic {encoded}\r\n"));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).await?;

    let mut resp = Vec::with_capacity(256);
    let mut byte = [0u8; 1];
    while resp.len() < 8192 {
        stream.read_exact(&mut byte).await?;
        resp.push(byte[0]);
        if resp.ends_with(b"\r\n\r\n") {
            break;
        }
    }

    let text = String::from_utf8_lossy(&resp);
    let first_line = text.lines().next().unwrap_or("");
    let ok = first_line.contains(" 200 ");
    if !ok {
        return Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            format!("HTTP CONNECT proxy rejected tunnel: {first_line}"),
        ));
    }
    Ok(())
}

fn b64_std_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}
