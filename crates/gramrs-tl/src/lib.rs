use std::fmt;

const BOOL_FALSE: u32 = 0xbc79_9737;
const BOOL_TRUE: u32 = 0x9972_75b5;
const VECTOR_ID: u32 = 0x1cb5_c415;

/// Errors that can occur when deserializing a TL binary buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeserializeError {
    UnexpectedEof,
    UnexpectedConstructor(u32),
    InvalidLength(i32),
    InvalidUtf8,
}

impl fmt::Display for DeserializeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => write!(f, "unexpected end of TL buffer"),
            Self::UnexpectedConstructor(id) => {
                write!(f, "unexpected TL constructor 0x{id:08x} ({})", name_for_id(*id))
            }
            Self::InvalidLength(len) => write!(f, "invalid TL length: {len}"),
            Self::InvalidUtf8 => write!(f, "invalid UTF-8 in TL string"),
        }
    }
}

impl std::error::Error for DeserializeError {}

/// Zero-copy binary cursor over a TL-encoded byte slice.
pub struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn read_exact(&mut self, n: usize) -> Result<&'a [u8], DeserializeError> {
        if self.pos + n > self.data.len() {
            return Err(DeserializeError::UnexpectedEof);
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    pub fn read_remaining(&mut self) -> &'a [u8] {
        let slice = &self.data[self.pos..];
        self.pos = self.data.len();
        slice
    }
}

/// Identifies a concrete TL constructor or RPC function by its 32-bit CRC ID.
pub trait Identifiable {
    const CONSTRUCTOR_ID: u32;
}

/// Serializes a TL type or function into Telegram's binary format.
pub trait Serializable {
    fn serialize(&self, buf: &mut Vec<u8>);

    fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        self.serialize(&mut buf);
        buf
    }
}

/// Deserializes a TL type from Telegram's binary format.
pub trait Deserializable: Sized {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError>;

    fn from_bytes(data: &[u8]) -> Result<Self, DeserializeError> {
        let mut cursor = Cursor::new(data);
        Self::deserialize(&mut cursor)
    }
}

/// Marker trait implemented by every generated Telegram RPC function (`functions::*`).
pub trait RemoteCall: Serializable {
    type Return: Deserializable;
}

/// Raw unparsed TL response bytes (used as the return type of generic wrappers like `invokeWithLayer`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blob(pub Vec<u8>);

impl Serializable for Blob {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.0);
    }
}

impl Deserializable for Blob {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(Self(buf.read_remaining().to_vec()))
    }
}

// --- Built-in TL primitive implementations ---

impl Serializable for u32 {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Deserializable for u32 {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(u32::from_le_bytes(buf.read_exact(4)?.try_into().unwrap()))
    }
}

impl Serializable for i32 {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Deserializable for i32 {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(i32::from_le_bytes(buf.read_exact(4)?.try_into().unwrap()))
    }
}

impl Serializable for i64 {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Deserializable for i64 {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(i64::from_le_bytes(buf.read_exact(8)?.try_into().unwrap()))
    }
}

impl Serializable for f64 {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
    }
}

impl Deserializable for f64 {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(f64::from_le_bytes(buf.read_exact(8)?.try_into().unwrap()))
    }
}

impl Serializable for [u8; 16] {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self);
    }
}

impl Deserializable for [u8; 16] {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(buf.read_exact(16)?.try_into().unwrap())
    }
}

impl Serializable for [u8; 32] {
    fn serialize(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self);
    }
}

impl Deserializable for [u8; 32] {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(buf.read_exact(32)?.try_into().unwrap())
    }
}

impl Serializable for bool {
    fn serialize(&self, buf: &mut Vec<u8>) {
        let id = if *self { BOOL_TRUE } else { BOOL_FALSE };
        id.serialize(buf);
    }
}

impl Deserializable for bool {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        match u32::deserialize(buf)? {
            BOOL_TRUE => Ok(true),
            BOOL_FALSE => Ok(false),
            other => Err(DeserializeError::UnexpectedConstructor(other)),
        }
    }
}

impl Serializable for Vec<u8> {
    fn serialize(&self, buf: &mut Vec<u8>) {
        let len = self.len();
        let header_len = if len < 254 {
            buf.push(len as u8);
            1
        } else {
            buf.push(0xfe);
            buf.push((len & 0xff) as u8);
            buf.push(((len >> 8) & 0xff) as u8);
            buf.push(((len >> 16) & 0xff) as u8);
            4
        };
        buf.extend_from_slice(self);
        let padding = (4 - ((header_len + len) % 4)) % 4;
        buf.resize(buf.len() + padding, 0);
    }
}

impl Deserializable for Vec<u8> {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        let first = buf.read_exact(1)?[0];
        let (len, header_len) = if first < 254 {
            (first as usize, 1usize)
        } else if first == 254 {
            let b = buf.read_exact(3)?;
            let len = (b[0] as usize) | ((b[1] as usize) << 8) | ((b[2] as usize) << 16);
            (len, 4usize)
        } else {
            return Err(DeserializeError::InvalidLength(first as i32));
        };
        let payload = buf.read_exact(len)?.to_vec();
        let padding = (4 - ((header_len + len) % 4)) % 4;
        if padding > 0 {
            buf.read_exact(padding)?;
        }
        Ok(payload)
    }
}

impl Serializable for String {
    fn serialize(&self, buf: &mut Vec<u8>) {
        self.as_bytes().to_vec().serialize(buf);
    }
}

impl Deserializable for String {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        let bytes = Vec::<u8>::deserialize(buf)?;
        String::from_utf8(bytes).map_err(|_| DeserializeError::InvalidUtf8)
    }
}

impl<T: Serializable> Serializable for Vec<T> {
    fn serialize(&self, buf: &mut Vec<u8>) {
        VECTOR_ID.serialize(buf);
        (self.len() as i32).serialize(buf);
        for item in self {
            item.serialize(buf);
        }
    }
}

impl<T: Deserializable> Deserializable for Vec<T> {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        let id = u32::deserialize(buf)?;
        if id != VECTOR_ID {
            return Err(DeserializeError::UnexpectedConstructor(id));
        }
        let count = i32::deserialize(buf)?;
        if count < 0 {
            return Err(DeserializeError::InvalidLength(count));
        }
        let mut out = Vec::with_capacity(count as usize);
        for _ in 0..count {
            out.push(T::deserialize(buf)?);
        }
        Ok(out)
    }
}

impl<T: Serializable> Serializable for Box<T> {
    fn serialize(&self, buf: &mut Vec<u8>) {
        (**self).serialize(buf);
    }
}

impl<T: Deserializable> Deserializable for Box<T> {
    fn deserialize(buf: &mut Cursor<'_>) -> Result<Self, DeserializeError> {
        Ok(Box::new(T::deserialize(buf)?))
    }
}

// --- Generated Telegram Layer 222 schema modules (split by namespace into src/generated/) ---

mod generated;
pub use generated::{LAYER, enums, functions, name_for_id, types};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_layer_is_222() {
        assert_eq!(LAYER, 222);
        assert_eq!(name_for_id(functions::InvokeWithLayer::CONSTRUCTOR_ID), "invokeWithLayer");
        assert_eq!(name_for_id(functions::help::GetConfig::CONSTRUCTOR_ID), "help.getConfig");
    }

    #[test]
    fn generated_enum_and_struct_roundtrip() {
        let peer: enums::InputPeer = types::InputPeerUser {
            user_id: 123456789,
            access_hash: 9876543210,
        }
        .into();

        let bytes = peer.to_bytes();
        let decoded = enums::InputPeer::from_bytes(&bytes).expect("failed to decode InputPeer");
        assert_eq!(decoded, peer);
    }

    #[test]
    fn generated_invoke_with_layer_wraps_init_connection() {
        let get_config = functions::help::GetConfig {};
        let init = functions::InitConnection {
            api_id: 12345,
            device_model: "GramRs".to_string(),
            system_version: "Linux".to_string(),
            app_version: "0.1.0".to_string(),
            system_lang_code: "en".to_string(),
            lang_pack: "".to_string(),
            lang_code: "en".to_string(),
            proxy: None,
            params: None,
            query: get_config.to_bytes(),
        };
        let wrapped = functions::InvokeWithLayer {
            layer: LAYER,
            query: init.to_bytes(),
        };
        let raw = wrapped.to_bytes();
        // First 4 bytes must be invokeWithLayer constructor ID (0xda9b0d0d).
        assert_eq!(u32::from_le_bytes(raw[0..4].try_into().unwrap()), 0xda9b_0d0d);
        // Next 4 bytes must be LAYER (222).
        assert_eq!(i32::from_le_bytes(raw[4..8].try_into().unwrap()), 222);
    }
}
