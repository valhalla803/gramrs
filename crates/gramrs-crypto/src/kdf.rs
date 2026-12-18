use super::{sha1, sha256};

/// MTProto 2.0 KDF v2: derives `(aes_key, aes_iv)` from `auth_key` and `msg_key`.
pub fn kdf_v2(auth_key: &[u8; 256], msg_key: &[u8; 16], from_client: bool) -> ([u8; 32], [u8; 32]) {
    let x = if from_client { 0 } else { 8 };

    let sha256_a = sha256(&[msg_key, &auth_key[x..x + 36]]);
    let sha256_b = sha256(&[&auth_key[40 + x..40 + x + 36], msg_key]);

    let mut aes_key = [0u8; 32];
    aes_key[0..8].copy_from_slice(&sha256_a[0..8]);
    aes_key[8..24].copy_from_slice(&sha256_b[8..24]);
    aes_key[24..32].copy_from_slice(&sha256_a[24..32]);

    let mut aes_iv = [0u8; 32];
    aes_iv[0..8].copy_from_slice(&sha256_b[0..8]);
    aes_iv[8..24].copy_from_slice(&sha256_a[8..24]);
    aes_iv[24..32].copy_from_slice(&sha256_b[24..32]);

    (aes_key, aes_iv)
}

/// Derives temporary `(tmp_aes_key, tmp_aes_iv)` used during Diffie-Hellman key exchange.
pub fn tmp_aes_key_iv(new_nonce: &[u8; 32], server_nonce: &[u8; 16]) -> ([u8; 32], [u8; 32]) {
    let h1 = sha1(&[new_nonce, server_nonce]);
    let h2 = sha1(&[server_nonce, new_nonce]);
    let h3 = sha1(&[new_nonce, new_nonce]);

    let mut key = [0u8; 32];
    key[0..20].copy_from_slice(&h1);
    key[20..32].copy_from_slice(&h2[0..12]);

    let mut iv = [0u8; 32];
    iv[0..8].copy_from_slice(&h2[12..20]);
    iv[8..28].copy_from_slice(&h3);
    iv[28..32].copy_from_slice(&new_nonce[0..4]);

    (key, iv)
}
