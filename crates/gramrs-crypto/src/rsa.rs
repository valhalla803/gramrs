use num_bigint::BigUint;
use rand::Rng;

use super::{aes_ige_encrypt, sha1, sha256};

/// Computes the 64-bit MTProto RSA public key fingerprint.
pub fn key_fingerprint(n_be: &[u8], e_be: &[u8]) -> i64 {
    let mut buf = Vec::new();
    write_tl_bytes(&mut buf, n_be);
    write_tl_bytes(&mut buf, e_be);
    let digest = sha1(&[&buf]);
    i64::from_le_bytes(digest[12..20].try_into().unwrap())
}

/// Raw modular exponentiation `data^e mod n`, padded to 256 big-endian bytes.
pub fn rsa_encrypt_raw(data: &[u8; 256], n_be: &[u8], e: u64) -> Result<[u8; 256], String> {
    let n = BigUint::from_bytes_be(n_be);
    let m = BigUint::from_bytes_be(data);
    if m >= n {
        return Err("RSA plaintext integer must be strictly less than modulus n".to_string());
    }

    let c = m.modpow(&BigUint::from(e), &n);
    let bytes = c.to_bytes_be();
    if bytes.len() > 256 {
        return Err(format!(
            "RSA ciphertext exceeds 256 bytes: got {}",
            bytes.len()
        ));
    }

    let mut out = [0u8; 256];
    out[256 - bytes.len()..].copy_from_slice(&bytes);
    Ok(out)
}

/// MTProto 2.0 RSA_PAD encryption used for `req_DH_params`.
pub fn rsa_pad_encrypt(data: &[u8], n_be: &[u8], e: u64) -> Result<[u8; 256], String> {
    if data.len() > 144 {
        return Err(format!(
            "RSA_PAD input must be at most 144 bytes, got {}",
            data.len()
        ));
    }

    let n = BigUint::from_bytes_be(n_be);
    let mut rng = rand::rng();

    let mut data_with_padding = [0u8; 192];
    data_with_padding[..data.len()].copy_from_slice(data);
    rng.fill_bytes(&mut data_with_padding[data.len()..]);

    let mut data_pad_reversed = data_with_padding;
    data_pad_reversed.reverse();

    for _ in 0..100 {
        let mut temp_key = [0u8; 32];
        rng.fill_bytes(&mut temp_key);

        let hash = sha256(&[&temp_key, &data_with_padding]);

        let mut data_with_hash = [0u8; 224];
        data_with_hash[..192].copy_from_slice(&data_pad_reversed);
        data_with_hash[192..224].copy_from_slice(&hash);

        let aes_encrypted = aes_ige_encrypt(&data_with_hash, &temp_key, &[0u8; 32])?;
        let aes_hash = sha256(&[&aes_encrypted]);

        let mut key_aes_encrypted = [0u8; 256];
        for i in 0..32 {
            key_aes_encrypted[i] = temp_key[i] ^ aes_hash[i];
        }
        key_aes_encrypted[32..256].copy_from_slice(&aes_encrypted);

        if BigUint::from_bytes_be(&key_aes_encrypted) < n {
            return rsa_encrypt_raw(&key_aes_encrypted, n_be, e);
        }
    }

    Err("RSA_PAD failed to generate a value smaller than modulus n".to_string())
}

fn write_tl_bytes(buf: &mut Vec<u8>, data: &[u8]) {
    let len = data.len();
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
    buf.extend_from_slice(data);
    let padding = (4 - ((header_len + len) % 4)) % 4;
    buf.resize(buf.len() + padding, 0);
}
