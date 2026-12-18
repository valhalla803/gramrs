use rand::Rng;

use super::{aes_ige_decrypt, aes_ige_encrypt, kdf_v2, sha1, sha256};

/// A 2048-bit MTProto 2.0 authorization key.
#[derive(Clone)]
pub struct AuthKey {
    key: [u8; 256],
    id: i64,
    #[allow(dead_code)]
    aux_hash: [u8; 8],
}

/// Decrypted MTProto 2.0 message fields.
#[derive(Debug)]
#[allow(dead_code)]
pub struct DecryptedMessage {
    pub salt: i64,
    pub session_id: i64,
    pub msg_id: i64,
    pub seq_no: i32,
    pub payload: Vec<u8>,
}

impl AuthKey {
    pub fn from_bytes(key: [u8; 256]) -> Self {
        let hash = sha1(&[&key]);
        let aux_hash: [u8; 8] = hash[0..8].try_into().unwrap();
        let id = i64::from_le_bytes(hash[12..20].try_into().unwrap());
        Self { key, id, aux_hash }
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    #[allow(dead_code)]
    pub fn aux_hash(&self) -> &[u8; 8] {
        &self.aux_hash
    }

    #[allow(dead_code)]
    pub fn as_bytes(&self) -> &[u8; 256] {
        &self.key
    }

    /// Encrypts an outgoing MTProto 2.0 message (client -> server).
    pub fn encrypt_message(
        &self,
        salt: i64,
        session_id: i64,
        msg_id: i64,
        seq_no: i32,
        payload: &[u8],
    ) -> Result<Vec<u8>, String> {
        let header_and_body_len = 32 + payload.len();
        let mut padding_len = (16 - (header_and_body_len % 16)) % 16;
        if padding_len < 12 {
            padding_len += 16;
        }

        let mut plaintext = Vec::with_capacity(header_and_body_len + padding_len);
        plaintext.extend_from_slice(&salt.to_le_bytes());
        plaintext.extend_from_slice(&session_id.to_le_bytes());
        plaintext.extend_from_slice(&msg_id.to_le_bytes());
        plaintext.extend_from_slice(&seq_no.to_le_bytes());
        plaintext.extend_from_slice(&(payload.len() as i32).to_le_bytes());
        plaintext.extend_from_slice(payload);

        let mut padding = vec![0u8; padding_len];
        rand::rng().fill_bytes(&mut padding);
        plaintext.extend_from_slice(&padding);

        let msg_key_large = sha256(&[&self.key[88..120], &plaintext]);
        let msg_key: [u8; 16] = msg_key_large[8..24].try_into().unwrap();

        let (aes_key, aes_iv) = kdf_v2(&self.key, &msg_key, true);
        let encrypted_data = aes_ige_encrypt(&plaintext, &aes_key, &aes_iv)?;

        let mut out = Vec::with_capacity(24 + encrypted_data.len());
        out.extend_from_slice(&self.id.to_le_bytes());
        out.extend_from_slice(&msg_key);
        out.extend_from_slice(&encrypted_data);
        Ok(out)
    }

    /// Decrypts an incoming MTProto 2.0 message (server -> client).
    pub fn decrypt_message(&self, packet: &[u8]) -> Result<DecryptedMessage, String> {
        if packet.len() < 24 + 32 || (packet.len() - 24) % 16 != 0 {
            return Err(format!("invalid encrypted packet length: {}", packet.len()));
        }

        let key_id = i64::from_le_bytes(packet[0..8].try_into().unwrap());
        if key_id != self.id {
            return Err(format!(
                "auth_key_id mismatch: got 0x{key_id:016x}, expected 0x{:016x}",
                self.id
            ));
        }

        let msg_key: [u8; 16] = packet[8..24].try_into().unwrap();
        let encrypted_data = &packet[24..];

        let (aes_key, aes_iv) = kdf_v2(&self.key, &msg_key, false);
        let plaintext = aes_ige_decrypt(encrypted_data, &aes_key, &aes_iv)?;

        let expected_large = sha256(&[&self.key[96..128], &plaintext]);
        if expected_large[8..24] != msg_key {
            return Err("msg_key verification failed (corrupted or tampered packet)".to_string());
        }

        let salt = i64::from_le_bytes(plaintext[0..8].try_into().unwrap());
        let session_id = i64::from_le_bytes(plaintext[8..16].try_into().unwrap());
        let msg_id = i64::from_le_bytes(plaintext[16..24].try_into().unwrap());
        let seq_no = i32::from_le_bytes(plaintext[24..28].try_into().unwrap());
        let msg_len = i32::from_le_bytes(plaintext[28..32].try_into().unwrap());

        if msg_len < 0 || (32 + msg_len as usize) > plaintext.len() {
            return Err(format!("invalid inner message length: {msg_len}"));
        }

        let padding_len = plaintext.len() - (32 + msg_len as usize);
        if !(12..=1024).contains(&padding_len) {
            return Err(format!("invalid MTProto 2.0 padding length: {padding_len}"));
        }

        let payload = plaintext[32..32 + msg_len as usize].to_vec();
        Ok(DecryptedMessage {
            salt,
            session_id,
            msg_id,
            seq_no,
            payload,
        })
    }
}
