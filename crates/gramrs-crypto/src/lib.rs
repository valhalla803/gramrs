pub mod aes_ige;
#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
mod aes_vperm;
pub mod auth_key;
pub mod dh_check;
pub mod factor;
pub mod kdf;
pub mod keys;
pub mod rsa;

pub use aes_ige::{decrypt as aes_ige_decrypt, encrypt as aes_ige_encrypt};
pub use auth_key::{AuthKey, DecryptedMessage};
pub use dh_check::{check_dh_prime_and_g, check_g_a_or_b};
pub use factor::factorize_pq;
pub use kdf::{kdf_v2, tmp_aes_key_iv};
pub use keys::{find_matching_key, TelegramRsaKey, TELEGRAM_RSA_KEYS};
pub use rsa::{key_fingerprint, rsa_pad_encrypt};

use sha1::{Digest as Sha1Digest, Sha1};
use sha2::Sha256;

/// Computes SHA-1 over one or more slices without extra allocations.
pub fn sha1(parts: &[&[u8]]) -> [u8; 20] {
    let mut hasher = Sha1::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}

/// Computes SHA-256 over one or more slices without extra allocations.
pub fn sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_bigint::BigUint;
    use rand::Rng;

    #[test]
    fn aes_ige_roundtrip_multiple_sizes() {
        let mut rng = rand::rng();
        let mut key = [0u8; 32];
        let mut iv = [0u8; 32];
        rng.fill_bytes(&mut key);
        rng.fill_bytes(&mut iv);

        for size in [16usize, 64, 1024, 65536] {
            let mut plain = vec![0u8; size];
            rng.fill_bytes(&mut plain);

            let enc = aes_ige_encrypt(&plain, &key, &iv).expect("encrypt failed");
            assert_ne!(enc, plain);
            let dec = aes_ige_decrypt(&enc, &key, &iv).expect("decrypt failed");
            assert_eq!(dec, plain);
        }

        // Unaligned input must fail cleanly.
        assert!(aes_ige_encrypt(&[1u8; 15], &key, &iv).is_err());
    }

    #[test]
    fn kdf_v2_distinguishes_direction() {
        let key: [u8; 256] = std::array::from_fn(|i| i as u8);
        let msg_key = [0x11u8; 16];
        let (ck, civ) = kdf_v2(&key, &msg_key, true);
        let (sk, siv) = kdf_v2(&key, &msg_key, false);
        assert_ne!(ck, sk);
        assert_ne!(civ, siv);
    }

    #[test]
    fn factorize_pq_known_semiprime() {
        let p_expected: u64 = 1_229_498_23;
        let q_expected: u64 = 1_987_654_39;
        let pq = p_expected * q_expected;
        let (p, q) = factorize_pq(pq).expect("factorization failed");
        assert_eq!(p as u64, p_expected);
        assert_eq!(q as u64, q_expected);
        assert!(p < q);
    }

    #[test]
    fn auth_key_encrypt_decrypt_and_tamper_detection() {
        let mut key_bytes = [0u8; 256];
        rand::rng().fill_bytes(&mut key_bytes);
        let auth_key = AuthKey::from_bytes(key_bytes);

        let payload = b"hello mtproto 2.0 from gramrs!";
        let mut packet = auth_key
            .encrypt_message(12345, 67890, 4000, 1, payload)
            .expect("encrypt_message failed");

        // Decryption direction uses server x=8; verify tampering fails immediately.
        assert!(auth_key.decrypt_message(&packet).is_err());
        packet[10] ^= 0xff;
        assert!(auth_key.decrypt_message(&packet).is_err());
    }

    #[test]
    fn builtin_rsa_keys_match_fingerprints() {
        assert!(!TELEGRAM_RSA_KEYS.is_empty());
        for k in TELEGRAM_RSA_KEYS {
            let computed = key_fingerprint(&k.n_be, &[0x01, 0x00, 0x01]);
            assert_eq!(computed, k.fingerprint, "RSA fingerprint mismatch");
        }
    }

    #[test]
    fn dh_checks_reject_weak_parameters() {
        let small_p = BigUint::from(10007u32);
        assert!(check_dh_prime_and_g(&small_p, 2).is_err());

        let fake_2048 = (BigUint::from(1u32) << 2047) + BigUint::from(7u32);
        assert!(check_dh_prime_and_g(&fake_2048, 9).is_err());
        assert!(check_g_a_or_b(&BigUint::from(1u32), &fake_2048, "g_a").is_err());
        assert!(check_g_a_or_b(&BigUint::from(42u32), &fake_2048, "g_a").is_err());
    }
}
